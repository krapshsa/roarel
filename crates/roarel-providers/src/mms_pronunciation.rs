use crate::ProviderError;
use crate::g2p_en::{EnglishLexicon, arpabet_phone_to_ipa};
use crate::ort_init::load_session;
use crate::traits::PronunciationProvider;
use async_trait::async_trait;
use roarel_domain::config::TargetAccent;
use roarel_domain::models::{Millis, PhonemeScore, SampleRateHz, TrafficLight, WordTiming};
use ndarray::Array2;
use ort::environment::Environment;
use ort::session::Session;
use ort::value::Tensor;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// Offline Forced Alignment + CTC Acoustic GOP scorer using Meta MMS-300M INT8 ONNX + CMUdict / Britfone.
pub struct MmsPronunciationScorer {
	session: Arc<Mutex<Session>>,
	vocab: Arc<HashMap<char, usize>>,
	id_to_char: Arc<HashMap<usize, char>>,
	blank_id: usize,
	lexicon: Arc<EnglishLexicon>,
}

impl MmsPronunciationScorer {
	pub fn load(
		model_path: &Path,
		vocab_path: &Path,
		lexicon: Arc<EnglishLexicon>,
		env: Environment,
		threads: usize,
	) -> Result<Self, ProviderError> {
		for p in [model_path, vocab_path] {
			if !p.exists() {
				return Err(ProviderError::MissingAsset {
					path: p.display().to_string(),
					hint: "Run scripts/fetch-models.ps1 to download MMS-300M Forced Aligner ONNX."
						.into(),
				});
			}
		}
		let vocab_raw: HashMap<String, usize> =
			serde_json::from_str(&std::fs::read_to_string(vocab_path)?)
				.map_err(|e| ProviderError::Runtime(format!("invalid mms vocab.json: {e}")))?;

		let blank_id = vocab_raw
			.get("<blank>")
			.or_else(|| vocab_raw.get("<pad>"))
			.or_else(|| vocab_raw.get("-"))
			.copied()
			.unwrap_or(0);

		let mut vocab = HashMap::new();
		let mut id_to_char = HashMap::new();
		for (k, v) in vocab_raw {
			let mut chars = k.chars();
			if let (Some(c), None) = (chars.next(), chars.next()) {
				let lower = c.to_ascii_lowercase();
				vocab.insert(lower, v);
				id_to_char.insert(v, lower);
			}
		}

		let session = load_session(&env, model_path, threads, "MMS-300M ONNX")?;

		Ok(Self {
			session: Arc::new(Mutex::new(session)),
			vocab: Arc::new(vocab),
			id_to_char: Arc::new(id_to_char),
			blank_id,
			lexicon,
		})
	}
}

#[async_trait]
impl PronunciationProvider for MmsPronunciationScorer {
	async fn score_words(
		&self,
		samples_i16: &[i16],
		sample_rate: SampleRateHz,
		transcript: &str,
		accent: TargetAccent,
	) -> Result<Vec<WordTiming>, ProviderError> {
		let words_raw: Vec<String> = transcript
			.split_whitespace()
			.map(|s| s.to_string())
			.collect();
		if words_raw.is_empty() || samples_i16.is_empty() {
			return Ok(Vec::new());
		}

		let mut audio_f32: Vec<f32> = samples_i16.iter().map(|&s| s as f32 / 32768.0).collect();
		if sample_rate.0 != 16_000 && sample_rate.0 > 0 {
			let ratio = sample_rate.0 as f64 / 16_000.0;
			let out_len = ((audio_f32.len() as f64) / ratio).round().max(1.0) as usize;
			let mut resampled = Vec::with_capacity(out_len);
			for i in 0..out_len {
				let pos = i as f64 * ratio;
				let idx = pos.floor() as usize;
				resampled.push(audio_f32[idx.min(audio_f32.len() - 1)]);
			}
			audio_f32 = resampled;
		}
		let duration_ms = ((audio_f32.len() as u64) * 1000 / 16_000).max(200) as u32;

		// Zero-mean, unit-variance normalization required by Wav2Vec2 / MMS-300M.
		let mean = audio_f32.iter().sum::<f32>() / audio_f32.len() as f32;
		let var = audio_f32
			.iter()
			.map(|&x| (x - mean) * (x - mean))
			.sum::<f32>()
			/ audio_f32.len() as f32;
		let inv_std = 1.0 / (var + 1e-7).sqrt();
		for x in &mut audio_f32 {
			*x = (*x - mean) * inv_std;
		}

		let session = Arc::clone(&self.session);
		let vocab = Arc::clone(&self.vocab);
		let id_to_char = Arc::clone(&self.id_to_char);
		let lexicon = Arc::clone(&self.lexicon);
		let blank_id = self.blank_id;

		tokio::task::spawn_blocking(move || -> Result<Vec<WordTiming>, ProviderError> {
			let n_samples = audio_f32.len();
			let arr = Array2::from_shape_vec((1, n_samples), audio_f32)
				.map_err(|e| ProviderError::Runtime(e.to_string()))?;
			let input_tensor = Tensor::from_array(arr)
				.map_err(|e| ProviderError::Runtime(e.to_string()))?;

			let mut guard = session
				.lock()
				.map_err(|_| ProviderError::Runtime("MMS session poisoned".into()))?;
			let input_name = guard
				.inputs()
				.first()
				.map(|i| i.name().to_string())
				.unwrap_or_else(|| "input_values".to_string());
			let needs_mask = guard.inputs().iter().any(|i| i.name() == "attention_mask");
			let outputs = if needs_mask {
				let mask_arr = Array2::from_elem((1, n_samples), 1i64);
				let mask_tensor = Tensor::from_array(mask_arr)
					.map_err(|e| ProviderError::Runtime(e.to_string()))?;
				guard
					.run(ort::inputs![
						input_name.as_str() => input_tensor,
						"attention_mask" => mask_tensor,
					])
					.map_err(|e| ProviderError::Runtime(format!("MMS inference failed: {e}")))?
			} else {
				guard
					.run(ort::inputs![input_name.as_str() => input_tensor])
					.map_err(|e| ProviderError::Runtime(format!("MMS inference failed: {e}")))?
			};

			let (shape, logits) = outputs[0]
				.try_extract_tensor::<f32>()
				.map_err(|e| ProviderError::Runtime(format!("MMS output extract failed: {e}")))?;
			let dims = shape.as_ref();
			if dims.len() != 3 {
				return Err(ProviderError::Runtime(format!(
					"unexpected MMS output shape {dims:?}"
				)));
			}
			let num_frames = dims[1] as usize;
			let vocab_size = dims[2] as usize;

			let mut log_probs = vec![0.0f32; num_frames * vocab_size];
			for t in 0..num_frames {
				let row = &logits[t * vocab_size..(t + 1) * vocab_size];
				let max_v = row.iter().copied().fold(f32::NEG_INFINITY, f32::max);
				let sum_exp: f32 = row.iter().map(|&x| (x - max_v).exp()).sum();
				let log_denom = max_v + sum_exp.ln();
				for v in 0..vocab_size {
					log_probs[t * vocab_size + v] = row[v] - log_denom;
				}
			}

			let mut tokens: Vec<usize> = Vec::new();
			let mut token_chars: Vec<char> = Vec::new();
			let mut token_word_idx: Vec<usize> = Vec::new();
			for (wi, w) in words_raw.iter().enumerate() {
				for ch in w.chars() {
					let lower = ch.to_ascii_lowercase();
					if let Some(&tid) = vocab.get(&lower) {
						tokens.push(tid);
						token_chars.push(lower);
						token_word_idx.push(wi);
					}
				}
			}

			let spans = ctc_viterbi_align(&log_probs, num_frames, vocab_size, &tokens, blank_id);
			let frame_ms = duration_ms as f32 / num_frames.max(1) as f32;
			let emission = CtcEmissionContext {
				log_probs: &log_probs,
				num_frames,
				vocab_size,
				blank_id,
				id_to_char: &id_to_char,
				frame_ms,
			};

			let mut word_timings = Vec::with_capacity(words_raw.len());
			for (wi, w) in words_raw.iter().enumerate() {
				let mut char_spans: Vec<CharSpan> = Vec::new();
				for (ti, &owner) in token_word_idx.iter().enumerate() {
					if owner == wi
						&& let Some(&span) = spans.get(ti)
					{
						char_spans.push(CharSpan {
							ch: token_chars[ti],
							token_id: tokens[ti],
							span,
						});
					}
				}

				let arpabet = lexicon.lookup_arpabet_for_accent(w, accent);
				let (start_ms, end_ms, word_score, phonemes) = if !char_spans.is_empty() {
					let min_f = char_spans
						.iter()
						.map(|c| c.span.start_frame)
						.min()
						.unwrap_or(0);
					let max_f = char_spans
						.iter()
						.map(|c| c.span.end_frame)
						.max()
						.unwrap_or(min_f);
					let s_ms = (min_f as f32 * frame_ms).round() as u32;
					let e_ms = (((max_f + 1) as f32 * frame_ms).round() as u32).max(s_ms + 60);
					let phones = build_localized_phoneme_scores(
						&arpabet,
						&char_spans,
						&emission,
						(s_ms, e_ms),
						accent,
					);
					let word_gop = if phones.is_empty() {
						char_spans
							.iter()
							.map(|c| calibrate_ctc_gop(c.span.mean_log_prob))
							.sum::<f32>() / char_spans.len() as f32
					} else {
						let mean_p: f32 =
							phones.iter().map(|p| p.gop_score).sum::<f32>() / phones.len() as f32;
						let min_p: f32 = phones
							.iter()
							.map(|p| p.gop_score)
							.fold(1.0f32, f32::min);
						(0.75 * mean_p + 0.25 * min_p).clamp(0.15, 0.99)
					};
					(s_ms, e_ms, word_gop, phones)
				} else {
					let step = duration_ms / words_raw.len().max(1) as u32;
					let s = wi as u32 * step;
					let e = (s + step).min(duration_ms);
					let phone_count = arpabet.len().max(1) as u32;
					let phone_step = (e.saturating_sub(s) / phone_count).max(20);
					let phones = arpabet
						.iter()
						.enumerate()
						.map(|(pi, arpa)| {
							let ps = s + (pi as u32) * phone_step;
							let pe = (ps + phone_step).min(e);
							PhonemeScore {
								expected_arpabet: arpa.clone(),
								expected_ipa: arpabet_phone_to_ipa(arpa, accent).to_string(),
								observed_ipa: None,
								gop_score: 0.72,
								start_ms: Millis(ps),
								end_ms: Millis(pe),
							}
						})
						.collect();
					(s, e, 0.72, phones)
				};

				word_timings.push(WordTiming {
					word: w.clone(),
					start_ms: Millis(start_ms),
					end_ms: Millis(end_ms),
					pronunciation_score: word_score,
					traffic_light: TrafficLight::from_score(word_score),
					phonemes,
				});
			}

			Ok(word_timings)
		})
		.await
		.map_err(|e| ProviderError::Runtime(format!("MMS task error: {e}")))?
	}
}

#[derive(Clone, Copy)]
struct AlignedSpan {
	start_frame: usize,
	end_frame: usize,
	mean_log_prob: f32,
}

#[derive(Clone, Copy)]
struct CharSpan {
	ch: char,
	token_id: usize,
	span: AlignedSpan,
}

struct CtcEmissionContext<'a> {
	log_probs: &'a [f32],
	num_frames: usize,
	vocab_size: usize,
	blank_id: usize,
	id_to_char: &'a HashMap<usize, char>,
	frame_ms: f32,
}

fn ctc_viterbi_align(
	log_probs: &[f32],
	num_frames: usize,
	vocab_size: usize,
	tokens: &[usize],
	blank_id: usize,
) -> Vec<AlignedSpan> {
	let n = tokens.len();
	if n == 0 || num_frames == 0 {
		return Vec::new();
	}

	let s_len = 2 * n + 1;
	let mut seq = vec![blank_id; s_len];
	for (i, &tok) in tokens.iter().enumerate() {
		seq[2 * i + 1] = tok;
	}

	let neg_inf = -1e20f32;
	let mut dp = vec![neg_inf; num_frames * s_len];
	let mut back = vec![0usize; num_frames * s_len];

	dp[0] = log_probs[seq[0]];
	if s_len > 1 {
		dp[1] = log_probs[seq[1]];
	}

	for t in 1..num_frames {
		let row = &log_probs[t * vocab_size..(t + 1) * vocab_size];
		for s in 0..s_len {
			let emit = row[seq[s]];
			let mut best_prev = s;
			let mut best_val = dp[(t - 1) * s_len + s];

			if s >= 1 {
				let v = dp[(t - 1) * s_len + (s - 1)];
				if v > best_val {
					best_val = v;
					best_prev = s - 1;
				}
			}
			if s >= 2 && seq[s] != blank_id && seq[s] != seq[s - 2] {
				let v = dp[(t - 1) * s_len + (s - 2)];
				if v > best_val {
					best_val = v;
					best_prev = s - 2;
				}
			}
			dp[t * s_len + s] = best_val + emit;
			back[t * s_len + s] = best_prev;
		}
	}

	let mut cur_s = if s_len >= 2
		&& dp[(num_frames - 1) * s_len + (s_len - 2)] > dp[(num_frames - 1) * s_len + (s_len - 1)]
	{
		s_len - 2
	} else {
		s_len - 1
	};

	let mut path = vec![0usize; num_frames];
	for t in (0..num_frames).rev() {
		path[t] = cur_s;
		if t > 0 {
			cur_s = back[t * s_len + cur_s];
		}
	}

	let mut spans = vec![(usize::MAX, 0usize, 0.0f32, 0usize); n];
	for (t, &s) in path.iter().enumerate() {
		if s % 2 == 1 {
			let tok_idx = s / 2;
			let lp = log_probs[t * vocab_size + seq[s]];
			let entry = &mut spans[tok_idx];
			entry.0 = entry.0.min(t);
			entry.1 = entry.1.max(t);
			entry.2 += lp;
			entry.3 += 1;
		}
	}

	spans
		.into_iter()
		.enumerate()
		.map(|(i, (sf, ef, lp_sum, cnt))| {
			if cnt > 0 {
				AlignedSpan {
					start_frame: sf,
					end_frame: ef,
					mean_log_prob: lp_sum / cnt as f32,
				}
			} else {
				let fallback_f = (i * num_frames) / n.max(1);
				AlignedSpan {
					start_frame: fallback_f,
					end_frame: fallback_f,
					mean_log_prob: -2.5,
				}
			}
		})
		.collect()
}

fn calibrate_ctc_gop(mean_log_prob: f32) -> f32 {
	(mean_log_prob / 3.5).exp().clamp(0.15, 0.99)
}

fn char_to_approx_ipa(ch: char) -> &'static str {
	match ch {
		's' => "s",
		'z' => "z",
		'f' => "f",
		'v' => "v",
		'd' => "d",
		't' => "t",
		'l' => "l",
		'r' => "ɹ",
		'w' => "w",
		'n' => "n",
		'm' => "m",
		'p' => "p",
		'b' => "b",
		'k' | 'c' => "k",
		'g' => "ɡ",
		'h' => "h",
		'i' => "ɪ",
		'e' => "ɛ",
		'a' => "æ",
		'o' => "ɑ",
		'u' => "ʌ",
		_ => "",
	}
}

fn build_localized_phoneme_scores(
	arpabet: &[String],
	char_spans: &[CharSpan],
	emission: &CtcEmissionContext<'_>,
	word_ms_bounds: (u32, u32),
	accent: TargetAccent,
) -> Vec<PhonemeScore> {
	if arpabet.is_empty() || char_spans.is_empty() {
		return Vec::new();
	}
	let (word_start_ms, word_end_ms) = word_ms_bounds;

	let mut clusters: Vec<(usize, usize)> = Vec::new();
	let mut ci = 0usize;
	let mut end_limit = char_spans.len();
	let last_phone_is_consonant = arpabet
		.last()
		.map(|p| !p.bytes().last().map(|b| b.is_ascii_digit()).unwrap_or(false))
		.unwrap_or(false);
	if end_limit >= 4
		&& char_spans[end_limit - 1].ch == 'e'
		&& !matches!(char_spans[end_limit - 2].ch, 'e' | 'l')
		&& last_phone_is_consonant
	{
		end_limit -= 1;
	}
	if end_limit >= 3 {
		let lead = (char_spans[0].ch, char_spans[1].ch);
		if matches!(lead, ('k', 'n') | ('w', 'r') | ('p', 's') | ('p', 'n')) {
			ci = 1;
		}
	}
	while ci < end_limit {
		if ci + 1 < end_limit {
			let a = char_spans[ci].ch;
			let b = char_spans[ci + 1].ch;
			let is_digraph = matches!(
				(a, b),
				('t', 'h')
					| ('s', 'h')
					| ('c', 'h')
					| ('n', 'g')
					| ('p', 'h')
					| ('w', 'h')
					| ('c', 'k')
					| ('g', 'h')
					| ('e', 'e')
					| ('e', 'a')
					| ('o', 'o')
					| ('o', 'u')
					| ('o', 'w')
					| ('a', 'i')
					| ('a', 'y')
					| ('o', 'a')
					| ('o', 'i')
					| ('o', 'y')
					| ('a', 'u')
					| ('a', 'w')
					| ('e', 'r')
					| ('i', 'r')
					| ('u', 'r')
					| ('a', 'r')
					| ('o', 'r')
			) || (a == b && a.is_ascii_alphabetic());
			if is_digraph {
				clusters.push((ci, ci + 1));
				ci += 2;
				continue;
			}
		}
		clusters.push((ci, ci));
		ci += 1;
	}
	if clusters.is_empty() {
		clusters.push((0, char_spans.len() - 1));
	}

	let n_phones = arpabet.len();
	let n_clusters = clusters.len();
	let mut out = Vec::with_capacity(n_phones);

	for (pi, arpa) in arpabet.iter().enumerate() {
		let c_idx = (pi * n_clusters / n_phones).min(n_clusters - 1);
		let (lo, hi) = clusters[c_idx];
		let slice = &char_spans[lo..=hi];

		let sf = slice
			.iter()
			.map(|s| s.span.start_frame)
			.min()
			.unwrap_or(0);
		let ef = slice
			.iter()
			.map(|s| s.span.end_frame)
			.max()
			.unwrap_or(sf);
		let mean_lp =
			slice.iter().map(|s| s.span.mean_log_prob).sum::<f32>() / slice.len() as f32;
		let gop = calibrate_ctc_gop(mean_lp);

		let ps = ((sf as f32 * emission.frame_ms).round() as u32).clamp(word_start_ms, word_end_ms);
		let pe = (((ef + 1) as f32 * emission.frame_ms).round() as u32)
			.clamp(ps, word_end_ms.max(ps + 20));

		let expected_ipa = arpabet_phone_to_ipa(arpa, accent);
		let expected_ids: Vec<usize> = slice.iter().map(|s| s.token_id).collect();
		let observed_ipa = if gop < 0.72 && sf < emission.num_frames {
			detect_competing_sound(
				emission,
				(sf, ef.min(emission.num_frames.saturating_sub(1))),
				&expected_ids,
				mean_lp,
				expected_ipa,
			)
		} else {
			None
		};

		out.push(PhonemeScore {
			expected_arpabet: arpa.clone(),
			expected_ipa: expected_ipa.to_string(),
			observed_ipa,
			gop_score: gop,
			start_ms: Millis(ps),
			end_ms: Millis(pe),
		});
	}
	out
}

fn detect_competing_sound(
	emission: &CtcEmissionContext<'_>,
	frame_range: (usize, usize),
	expected_ids: &[usize],
	expected_mean_lp: f32,
	expected_ipa: &str,
) -> Option<String> {
	let (sf, ef) = frame_range;
	let frames = ef.saturating_sub(sf) + 1;
	if frames == 0 {
		return None;
	}
	let mut best_id = None;
	let mut best_lp = f32::NEG_INFINITY;
	for (&vid, &ch) in emission.id_to_char {
		if vid == emission.blank_id || expected_ids.contains(&vid) || !ch.is_ascii_alphabetic() {
			continue;
		}
		let mut sum = 0.0f32;
		for t in sf..=ef {
			sum += emission.log_probs[t * emission.vocab_size + vid];
		}
		let mean = sum / frames as f32;
		if mean > best_lp {
			best_lp = mean;
			best_id = Some(vid);
		}
	}
	if let Some(vid) = best_id
		&& best_lp > expected_mean_lp + 0.35
		&& let Some(&ch) = emission.id_to_char.get(&vid)
	{
		let obs = char_to_approx_ipa(ch);
		if !obs.is_empty() && obs != expected_ipa {
			return Some(obs.to_string());
		}
	}
	None
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn localized_phoneme_gop_isolates_weak_th_and_detects_competing_s() {
		let vocab_size = 7;
		let num_frames = 5;
		let mut log_probs = vec![-5.0f32; num_frames * vocab_size];
		log_probs[6] = -0.1;
		log_probs[1] = -3.8;
		log_probs[vocab_size + 6] = -0.1;
		log_probs[vocab_size + 2] = -3.8;
		log_probs[2 * vocab_size + 3] = -0.1;
		log_probs[3 * vocab_size + 4] = -0.1;
		log_probs[4 * vocab_size + 5] = -0.1;

		let mut id_to_char = HashMap::new();
		id_to_char.insert(1, 't');
		id_to_char.insert(2, 'h');
		id_to_char.insert(3, 'i');
		id_to_char.insert(4, 'n');
		id_to_char.insert(5, 'k');
		id_to_char.insert(6, 's');

		let char_spans = vec![
			CharSpan {
				ch: 't',
				token_id: 1,
				span: AlignedSpan {
					start_frame: 0,
					end_frame: 0,
					mean_log_prob: -3.8,
				},
			},
			CharSpan {
				ch: 'h',
				token_id: 2,
				span: AlignedSpan {
					start_frame: 1,
					end_frame: 1,
					mean_log_prob: -3.8,
				},
			},
			CharSpan {
				ch: 'i',
				token_id: 3,
				span: AlignedSpan {
					start_frame: 2,
					end_frame: 2,
					mean_log_prob: -0.1,
				},
			},
			CharSpan {
				ch: 'n',
				token_id: 4,
				span: AlignedSpan {
					start_frame: 3,
					end_frame: 3,
					mean_log_prob: -0.1,
				},
			},
			CharSpan {
				ch: 'k',
				token_id: 5,
				span: AlignedSpan {
					start_frame: 4,
					end_frame: 4,
					mean_log_prob: -0.1,
				},
			},
		];
		let arpabet = vec!["TH".into(), "IH1".into(), "NG".into(), "K".into()];
		let emission = CtcEmissionContext {
			log_probs: &log_probs,
			num_frames,
			vocab_size,
			blank_id: 0,
			id_to_char: &id_to_char,
			frame_ms: 40.0,
		};
		let phones = build_localized_phoneme_scores(
			&arpabet,
			&char_spans,
			&emission,
			(0, 200),
			TargetAccent::GeneralAmerican,
		);
		assert_eq!(phones.len(), 4);
		assert!(phones[0].gop_score < 0.45, "TH must be flagged weak: {:?}", phones[0]);
		assert_eq!(phones[0].observed_ipa.as_deref(), Some("s"));
		assert!(phones[1].gop_score > 0.90, "IH1 must stay strong: {:?}", phones[1]);
		assert!(phones[3].gop_score > 0.90, "K must stay strong: {:?}", phones[3]);
	}

	#[test]
	fn silent_letter_clustering_strips_silent_e_and_kn_but_preserves_syllabic_le() {
		let make_spans = |word: &str| -> Vec<CharSpan> {
			word.chars()
				.enumerate()
				.map(|(i, ch)| CharSpan {
					ch,
					token_id: i + 1,
					span: AlignedSpan {
						start_frame: i,
						end_frame: i,
						mean_log_prob: -0.2,
					},
				})
				.collect()
		};
		let id_to_char = HashMap::new();
		let log_probs = vec![-0.2f32; 10 * 10];
		let emission = CtcEmissionContext {
			log_probs: &log_probs,
			num_frames: 10,
			vocab_size: 10,
			blank_id: 0,
			id_to_char: &id_to_char,
			frame_ms: 40.0,
		};

		let make_phones = build_localized_phoneme_scores(
			&["M".into(), "EY1".into(), "K".into()],
			&make_spans("make"),
			&emission,
			(0, 160),
			TargetAccent::GeneralAmerican,
		);
		assert_eq!(make_phones[2].start_ms.0, 80);

		let know_phones = build_localized_phoneme_scores(
			&["N".into(), "OW1".into()],
			&make_spans("know"),
			&emission,
			(0, 160),
			TargetAccent::GeneralAmerican,
		);
		assert_eq!(know_phones[0].start_ms.0, 40);

		let table_phones = build_localized_phoneme_scores(
			&["T".into(), "EY1".into(), "B".into(), "AH0".into(), "L".into()],
			&make_spans("table"),
			&emission,
			(0, 200),
			TargetAccent::GeneralAmerican,
		);
		assert_eq!(table_phones[4].start_ms.0, 160);
	}
}
