use crate::models::{
	ABNORMAL_PAUSE_THRESHOLD_MS, EndingContour, Millis, PauseEvent, ProsodySummary,
	StressMismatch, WordTiming,
};

pub fn median_voiced_f0(contour_hz: &[(Millis, Option<f32>)]) -> Option<f32> {
	let mut voiced: Vec<f32> = contour_hz
		.iter()
		.filter_map(|(_, f0)| f0.filter(|v| v.is_finite() && *v > 40.0 && *v < 800.0))
		.collect();
	if voiced.is_empty() {
		return None;
	}
	voiced.sort_by(|a, b| a.total_cmp(b));
	let mid = voiced.len() / 2;
	if voiced.len() % 2 == 1 {
		Some(voiced[mid])
	} else {
		Some((voiced[mid - 1] + voiced[mid]) * 0.5)
	}
}

pub fn normalize_f0_to_semitones(
	contour_hz: &[(Millis, Option<f32>)],
) -> (Option<f32>, Vec<(Millis, Option<f32>)>) {
	let Some(median) = median_voiced_f0(contour_hz) else {
		return (
			None,
			contour_hz.iter().map(|(t, _)| (*t, None)).collect(),
		);
	};
	let normalized = contour_hz
		.iter()
		.map(|(t, f0)| {
			let st = f0
				.filter(|v| v.is_finite() && *v > 40.0 && *v < 800.0)
				.map(|v| 12.0 * (v / median).log2());
			(*t, st)
		})
		.collect();
	(Some(median), normalized)
}

pub fn classify_ending_contour(pitch_semitones: &[(Millis, Option<f32>)]) -> EndingContour {
	let voiced: Vec<f32> = pitch_semitones
		.iter()
		.filter_map(|(_, st)| *st)
		.collect();
	if voiced.len() < 4 {
		return EndingContour::Flat;
	}
	let tail_len = (voiced.len() / 4).max(4).min(voiced.len());
	let tail = &voiced[voiced.len() - tail_len..];
	let split = tail.len() / 2;
	let first_half_avg = tail[..split].iter().sum::<f32>() / split as f32;
	let second_half_avg = tail[split..].iter().sum::<f32>() / (tail.len() - split) as f32;
	let delta = second_half_avg - first_half_avg;

	if delta >= 1.5 {
		EndingContour::Rising
	} else if delta <= -1.5 {
		EndingContour::Falling
	} else {
		EndingContour::Flat
	}
}

pub fn compute_wpm(word_count: usize, duration_ms: u32) -> f32 {
	if word_count == 0 || duration_ms == 0 {
		return 0.0;
	}
	(word_count as f32) * 60_000.0 / (duration_ms as f32)
}

pub fn detect_abnormal_pauses(words: &[WordTiming], threshold_ms: u32) -> Vec<PauseEvent> {
	let mut pauses = Vec::new();
	for pair in words.windows(2) {
		let gap = pair[1].start_ms.0.saturating_sub(pair[0].end_ms.0);
		if gap >= threshold_ms {
			pauses.push(PauseEvent {
				after_word: pair[0].word.clone(),
				start_ms: pair[0].end_ms,
				duration_ms: Millis(gap),
			});
		}
	}
	pauses
}

/// Normalized Pairwise Variability Index (nPVI) over consecutive durations.
/// Stress-timed English typically scores higher (~55-75) than syllable-timed speech (~30-45).
pub fn compute_npvi(durations_ms: &[u32]) -> f32 {
	let valid: Vec<f32> = durations_ms
		.iter()
		.copied()
		.filter(|&d| d > 0)
		.map(|d| d as f32)
		.collect();
	if valid.len() < 2 {
		return 0.0;
	}
	let mut sum = 0.0f32;
	for pair in valid.windows(2) {
		let avg = (pair[0] + pair[1]) * 0.5;
		if avg > 0.0 {
			sum += (pair[0] - pair[1]).abs() / avg;
		}
	}
	100.0 * sum / ((valid.len() - 1) as f32)
}

#[derive(Debug, Clone, PartialEq)]
pub struct DtwAlignment {
	pub path: Vec<(usize, usize)>,
	pub mean_abs_semitone_error: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ShadowingOverlay {
	/// Normalized `[0.0..=1.0]` time axis aligned via DTW: `(t_norm, ref_semitones, learner_semitones)`.
	pub aligned_points: Vec<(f32, f32, f32)>,
	pub mean_abs_semitone_error: f32,
	pub similarity_pct: f32,
}

/// Builds a DTW-aligned dual F0 contour overlay between native reference and learner semitones,
/// resampled to at most `max_points` evenly spaced steps for smooth GPUI Canvas rendering.
pub fn build_shadowing_overlay(
	reference_semitones: &[(Millis, Option<f32>)],
	learner_semitones: &[(Millis, Option<f32>)],
	max_points: usize,
) -> ShadowingOverlay {
	let ref_voiced: Vec<f32> = reference_semitones
		.iter()
		.filter_map(|(_, v)| *v)
		.collect();
	let lrn_voiced: Vec<f32> = learner_semitones.iter().filter_map(|(_, v)| *v).collect();
	if ref_voiced.is_empty() || lrn_voiced.is_empty() {
		return ShadowingOverlay {
			aligned_points: Vec::new(),
			mean_abs_semitone_error: 0.0,
			similarity_pct: 0.0,
		};
	}

	let aligned = dtw_align_semitones(&ref_voiced, &lrn_voiced);
	let total = aligned.path.len().max(1);
	let target_n = total.min(max_points.max(2));
	let mut points = Vec::with_capacity(target_n);

	for i in 0..target_n {
		let idx = if target_n == 1 {
			0
		} else {
			i * (total - 1) / (target_n - 1)
		};
		let (ri, li) = aligned.path[idx];
		let t_norm = i as f32 / (target_n - 1).max(1) as f32;
		points.push((t_norm, ref_voiced[ri], lrn_voiced[li]));
	}

	// Map 0 semitone error -> 100%, ~6 semitones error -> 20%.
	let similarity_pct = (100.0 * (-aligned.mean_abs_semitone_error / 4.5).exp()).clamp(0.0, 100.0);
	ShadowingOverlay {
		aligned_points: points,
		mean_abs_semitone_error: aligned.mean_abs_semitone_error,
		similarity_pct,
	}
}

/// Aligns two voiced semitone sequences via Dynamic Time Warping for Shadowing F0 overlays.
pub fn dtw_align_semitones(reference: &[f32], learner: &[f32]) -> DtwAlignment {
	let n = reference.len();
	let m = learner.len();
	if n == 0 || m == 0 {
		return DtwAlignment {
			path: Vec::new(),
			mean_abs_semitone_error: 0.0,
		};
	}

	let cols = m + 1;
	let mut dp = vec![f32::INFINITY; (n + 1) * cols];
	dp[0] = 0.0;

	for i in 1..=n {
		for j in 1..=m {
			let cost = (reference[i - 1] - learner[j - 1]).abs();
			let prev = dp[(i - 1) * cols + j]
				.min(dp[i * cols + (j - 1)])
				.min(dp[(i - 1) * cols + (j - 1)]);
			dp[i * cols + j] = cost + prev;
		}
	}

	let mut path = Vec::with_capacity(n + m);
	let mut i = n;
	let mut j = m;
	while i > 0 && j > 0 {
		path.push((i - 1, j - 1));
		let diag = dp[(i - 1) * cols + (j - 1)];
		let up = dp[(i - 1) * cols + j];
		let left = dp[i * cols + (j - 1)];
		if diag <= up && diag <= left {
			i -= 1;
			j -= 1;
		} else if up <= left {
			i -= 1;
		} else {
			j -= 1;
		}
	}
	path.reverse();

	let total_err: f32 = path
		.iter()
		.map(|&(ri, li)| (reference[ri] - learner[li]).abs())
		.sum();
	let mean_abs_semitone_error = total_err / (path.len() as f32);
	DtwAlignment {
		path,
		mean_abs_semitone_error,
	}
}

const MICRO_PAUSE_THRESHOLD_MS: u32 = 250;

fn clean_alpha_word(word: &str) -> String {
	word.trim_matches(|c: char| !c.is_ascii_alphabetic())
		.to_ascii_lowercase()
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CafFluencyMetrics {
	pub articulation_rate_wpm: f32,
	pub mean_length_of_run: f32,
	pub phonation_time_ratio: f32,
	pub filler_count: u32,
	pub repetition_count: u32,
}

pub fn compute_caf_fluency(words: &[WordTiming], duration_ms: u32) -> CafFluencyMetrics {
	if words.is_empty() || duration_ms == 0 {
		return CafFluencyMetrics::default();
	}

	let mut silent_pause_ms: u32 = 0;
	let mut filler_count: u32 = 0;
	let mut repetition_count: u32 = 0;
	let mut run_lengths: Vec<usize> = Vec::new();
	let mut cur_run = 0usize;
	let mut prev_clean: Option<String> = None;

	for (idx, w) in words.iter().enumerate() {
		if idx > 0 {
			let gap = w.start_ms.0.saturating_sub(words[idx - 1].end_ms.0);
			if gap >= MICRO_PAUSE_THRESHOLD_MS {
				silent_pause_ms = silent_pause_ms.saturating_add(gap);
				if cur_run > 0 {
					run_lengths.push(cur_run);
					cur_run = 0;
				}
			}
		}

		if is_filler_word(&w.word) {
			filler_count += 1;
			if cur_run > 0 {
				run_lengths.push(cur_run);
				cur_run = 0;
			}
			prev_clean = None;
			continue;
		}

		let clean = clean_alpha_word(&w.word);
		if !clean.is_empty() {
			if prev_clean.as_deref() == Some(clean.as_str()) {
				repetition_count += 1;
			}
			prev_clean = Some(clean);
		}
		cur_run += 1;
	}
	if cur_run > 0 {
		run_lengths.push(cur_run);
	}

	let non_filler_words = words.len().saturating_sub(filler_count as usize);
	let phonation_ms = duration_ms.saturating_sub(silent_pause_ms).max(1);
	let articulation_rate_wpm = if non_filler_words == 0 {
		0.0
	} else {
		(non_filler_words as f32) * 60_000.0 / (phonation_ms as f32)
	};
	let mean_length_of_run = if run_lengths.is_empty() {
		0.0
	} else {
		run_lengths.iter().sum::<usize>() as f32 / run_lengths.len() as f32
	};
	let phonation_time_ratio = (phonation_ms as f32 / duration_ms as f32).clamp(0.0, 1.0);

	CafFluencyMetrics {
		articulation_rate_wpm,
		mean_length_of_run,
		phonation_time_ratio,
		filler_count,
		repetition_count,
	}
}

pub fn detect_lexical_stress_mismatches(
	words: &[WordTiming],
	samples_i16: &[i16],
	sample_rate_hz: u32,
	pitch_semitones: &[(Millis, Option<f32>)],
) -> Vec<StressMismatch> {
	if words.is_empty() || samples_i16.is_empty() || sample_rate_hz == 0 {
		return Vec::new();
	}

	let mut mismatches = Vec::new();
	for w in words {
		if is_filler_word(&w.word) || w.end_ms.0.saturating_sub(w.start_ms.0) < 280 {
			continue;
		}
		let syllables: Vec<(u8, u32, u32)> = w
			.phonemes
			.iter()
			.filter_map(|p| {
				let last = p.expected_arpabet.as_bytes().last().copied()?;
				if matches!(last, b'0' | b'1' | b'2') {
					Some((last - b'0', p.start_ms.0, p.end_ms.0))
				} else {
					None
				}
			})
			.collect();
		if syllables.len() < 2 {
			continue;
		}
		let primary_indices: Vec<usize> = syllables
			.iter()
			.enumerate()
			.filter_map(|(i, &(st, _, _))| (st == 1).then_some(i))
			.collect();
		if primary_indices.len() != 1 {
			continue;
		}
		let expected_idx = primary_indices[0];

		let mut rms_db = Vec::with_capacity(syllables.len());
		let mut f0_vals = Vec::with_capacity(syllables.len());
		let mut dur_ms = Vec::with_capacity(syllables.len());

		for &(_, s_ms, e_ms) in &syllables {
			let s_idx = ((s_ms as u64 * sample_rate_hz as u64) / 1000) as usize;
			let e_idx = (((e_ms.max(s_ms + 20) as u64 * sample_rate_hz as u64) / 1000) as usize)
				.min(samples_i16.len());
			let db = if s_idx < e_idx {
				let slice = &samples_i16[s_idx..e_idx];
				let mean_sq = slice
					.iter()
					.map(|&v| {
						let f = v as f64 / 32768.0;
						f * f
					})
					.sum::<f64>()
					/ slice.len() as f64;
				10.0 * (mean_sq.max(1e-10)).log10() as f32
			} else {
				-60.0
			};
			rms_db.push(db);

			let mut f0_sum = 0.0f32;
			let mut f0_cnt = 0usize;
			for &(t_ms, st_opt) in pitch_semitones {
				if t_ms.0 >= s_ms && t_ms.0 <= e_ms
					&& let Some(st) = st_opt
				{
					f0_sum += st;
					f0_cnt += 1;
				}
			}
			f0_vals.push(if f0_cnt > 0 {
				Some(f0_sum / f0_cnt as f32)
			} else {
				None
			});
			dur_ms.push(e_ms.saturating_sub(s_ms).max(15) as f32);
		}

		let z_rms = z_normalize(&rms_db);
		let z_dur = z_normalize(&dur_ms);
		let f0_filled = fill_optional_with_mean(&f0_vals);
		let z_f0 = z_normalize(&f0_filled);

		let scores: Vec<f32> = (0..syllables.len())
			.map(|i| 0.45 * z_rms[i] + 0.35 * z_f0[i] + 0.20 * z_dur[i])
			.collect();

		let (best_idx, best_score) = scores
			.iter()
			.enumerate()
			.max_by(|(_, a), (_, b)| a.total_cmp(b))
			.map(|(i, &sc)| (i, sc))
			.unwrap_or((expected_idx, 0.0));

		if best_idx != expected_idx && (best_score - scores[expected_idx]) >= 0.85 {
			mismatches.push(StressMismatch {
				word: w.word.clone(),
				expected_syllable: (expected_idx + 1) as u8,
				observed_syllable: (best_idx + 1) as u8,
			});
		}
	}
	mismatches
}

fn fill_optional_with_mean(vals: &[Option<f32>]) -> Vec<f32> {
	let mut sum = 0.0f32;
	let mut cnt = 0usize;
	for v in vals.iter().flatten() {
		sum += *v;
		cnt += 1;
	}
	let mean = if cnt > 0 { sum / cnt as f32 } else { 0.0 };
	vals.iter().map(|v| v.unwrap_or(mean)).collect()
}

fn z_normalize(vals: &[f32]) -> Vec<f32> {
	if vals.is_empty() {
		return Vec::new();
	}
	let mean = vals.iter().sum::<f32>() / vals.len() as f32;
	let var = vals.iter().map(|&v| (v - mean) * (v - mean)).sum::<f32>() / vals.len() as f32;
	let std = var.sqrt();
	if std < 1e-4 {
		return vec![0.0; vals.len()];
	}
	vals.iter().map(|&v| (v - mean) / std).collect()
}

pub fn build_prosody_summary(
	words: &[WordTiming],
	duration_ms: u32,
	raw_f0_hz: &[(Millis, Option<f32>)],
	stress_mismatches: Vec<StressMismatch>,
) -> ProsodySummary {
	let (median_f0_hz, pitch_semitones) = normalize_f0_to_semitones(raw_f0_hz);
	let ending_contour = classify_ending_contour(&pitch_semitones);
	let pause_events = detect_abnormal_pauses(words, ABNORMAL_PAUSE_THRESHOLD_MS);
	let durations: Vec<u32> = words
		.iter()
		.map(|w| w.end_ms.0.saturating_sub(w.start_ms.0))
		.collect();
	let npvi_rhythm = compute_npvi(&durations);
	let wpm = compute_wpm(words.len(), duration_ms);
	let caf = compute_caf_fluency(words, duration_ms);

	ProsodySummary {
		wpm,
		pause_events,
		pitch_semitones,
		ending_contour,
		median_f0_hz,
		npvi_rhythm,
		stress_mismatches,
		articulation_rate_wpm: caf.articulation_rate_wpm,
		mean_length_of_run: caf.mean_length_of_run,
		phonation_time_ratio: caf.phonation_time_ratio,
		filler_count: caf.filler_count,
		repetition_count: caf.repetition_count,
	}
}

pub fn format_acoustic_summary_for_llm(
	words: &[WordTiming],
	prosody: &ProsodySummary,
) -> String {
	let pace_band = if prosody.wpm < 105.0 {
		"slow/deliberate (normal native range is 110-165 WPM)"
	} else if prosody.wpm <= 165.0 {
		"natural conversational pace (normal native range is 110-165 WPM)"
	} else {
		"fast (above 165 WPM)"
	};
	let rhythm_band = if prosody.npvi_rhythm < 45.0 {
		"flat/syllable-timed (needs stronger stressed-vs-unstressed contrast)"
	} else if prosody.npvi_rhythm <= 75.0 {
		"natural English stress-timed rhythm (healthy range 45-75)"
	} else {
		"uneven/choppy timing (above 75)"
	};

	let mut lines = Vec::new();
	lines.push(format!(
		"WPM: {:.1} [{}]\nArticulationRate: {:.1} WPM (excluding >=250ms pauses)\nMeanLengthOfRun: {:.1} words/run | PhonationRatio: {:.0}%\nEndingIntonation: {:?}\nRhythm_nPVI: {:.1} [{}]",
		prosody.wpm,
		pace_band,
		prosody.articulation_rate_wpm,
		prosody.mean_length_of_run,
		prosody.phonation_time_ratio * 100.0,
		prosody.ending_contour,
		prosody.npvi_rhythm,
		rhythm_band
	));

	if !prosody.stress_mismatches.is_empty() {
		let stresses: Vec<String> = prosody
			.stress_mismatches
			.iter()
			.map(|m| {
				format!(
					"'{}' (expected syllable {}, observed syllable {})",
					m.word, m.expected_syllable, m.observed_syllable
				)
			})
			.collect();
		lines.push(format!("WordStressMismatches: {}", stresses.join(", ")));
	}

	if prosody.repetition_count > 0 {
		lines.push(format!("ImmediateWordRepetitions: {}x", prosody.repetition_count));
	}

	let fillers: Vec<&str> = words
		.iter()
		.filter(|w| is_filler_word(&w.word))
		.map(|w| w.word.as_str())
		.collect();
	if !fillers.is_empty() {
		lines.push(format!("HesitationFillers: {} ({}x)", fillers.join(", "), fillers.len()));
	}

	if !prosody.pause_events.is_empty() {
		let pauses: Vec<String> = prosody
			.pause_events
			.iter()
			.map(|p| {
				format!(
					"after '{}' ({:.2}s)",
					p.after_word,
					p.duration_ms.0 as f32 / 1000.0
				)
			})
			.collect();
		lines.push(format!("AbnormalPauses(>1.0s): {}", pauses.join(", ")));
	}
	let low_words: Vec<String> = words
		.iter()
		.filter(|w| !is_filler_word(&w.word) && w.pronunciation_score < 0.78)
		.map(|w| {
			let bad_phones: Vec<String> = w
				.phonemes
				.iter()
				.filter(|p| p.gop_score < 0.70)
				.map(|p| match p.observed_ipa.as_deref() {
					Some(obs) if !obs.is_empty() => {
						format!("/{}/~/{obs}/({:.2})", p.expected_ipa, p.gop_score)
					}
					_ => format!("/{}/({:.2})", p.expected_ipa, p.gop_score),
				})
				.collect();
			if bad_phones.is_empty() {
				format!("'{}'({:.2})", w.word, w.pronunciation_score)
			} else {
				format!(
					"'{}'({:.2}: {})",
					w.word,
					w.pronunciation_score,
					bad_phones.join(" ")
				)
			}
		})
		.collect();
	if !low_words.is_empty() {
		lines.push(format!("LowScoreWords: {}", low_words.join(", ")));
	}
	lines.join("\n")
}

fn is_filler_word(word: &str) -> bool {
	let clean = word
		.trim_matches(|c: char| !c.is_ascii_alphabetic())
		.to_ascii_lowercase();
	matches!(clean.as_str(), "uh" | "um" | "er" | "ah" | "hmm")
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::models::TrafficLight;

	#[test]
	fn normalizes_f0_to_semitones_independent_of_speaker_pitch() {
		// Male speaker (~120 Hz) and female speaker (~240 Hz) with identical 1-octave rise.
		let male: Vec<_> = (0..8)
			.map(|i| (Millis(i * 50), Some(120.0 * 2.0f32.powf(i as f32 / 12.0))))
			.collect();
		let female: Vec<_> = (0..8)
			.map(|i| (Millis(i * 50), Some(240.0 * 2.0f32.powf(i as f32 / 12.0))))
			.collect();

		let (_, m_st) = normalize_f0_to_semitones(&male);
		let (_, f_st) = normalize_f0_to_semitones(&female);
		for (m, f) in m_st.iter().zip(f_st.iter()) {
			let diff = (m.1.unwrap() - f.1.unwrap()).abs();
			assert!(diff < 1e-4, "semitone curves must match across pitch registers");
		}
		assert_eq!(classify_ending_contour(&m_st), EndingContour::Rising);
	}

	#[test]
	fn detects_falling_contour_and_abnormal_pauses() {
		let falling: Vec<_> = (0..10)
			.map(|i| (Millis(i * 40), Some(200.0 - (i as f32) * 10.0)))
			.collect();
		let (_, st) = normalize_f0_to_semitones(&falling);
		assert_eq!(classify_ending_contour(&st), EndingContour::Falling);

		let words = vec![
			WordTiming {
				word: "Actually".into(),
				start_ms: Millis(0),
				end_ms: Millis(400),
				pronunciation_score: 0.9,
				traffic_light: TrafficLight::Green,
				phonemes: vec![],
			},
			WordTiming {
				word: "I".into(),
				start_ms: Millis(1800),
				end_ms: Millis(1950),
				pronunciation_score: 0.95,
				traffic_light: TrafficLight::Green,
				phonemes: vec![],
			},
		];
		let pauses = detect_abnormal_pauses(&words, 1000);
		assert_eq!(pauses.len(), 1);
		assert_eq!(pauses[0].after_word, "Actually");
		assert_eq!(pauses[0].duration_ms, Millis(1400));
	}

	#[test]
	fn npvi_distinguishes_monotone_syllable_timing_from_stress_timing() {
		let syllable_timed = compute_npvi(&[200, 205, 195, 200, 200]);
		let stress_timed = compute_npvi(&[120, 340, 110, 360, 130]);
		assert!(syllable_timed < 10.0);
		assert!(stress_timed > 90.0);
	}

	#[test]
	fn dtw_aligns_time_warped_contours_with_near_zero_error() {
		let reference = vec![0.0, 1.0, 3.0, 2.0, -1.0];
		let learner = vec![0.0, 1.0, 1.0, 3.0, 3.0, 2.0, -1.0];
		let aligned = dtw_align_semitones(&reference, &learner);
		assert!(!aligned.path.is_empty());
		assert!(aligned.mean_abs_semitone_error < 1e-5);
	}

	#[test]
	fn caf_fluency_measures_mlr_articulation_rate_fillers_and_repetitions() {
		let words = vec![
			WordTiming {
				word: "I".into(),
				start_ms: Millis(0),
				end_ms: Millis(120),
				pronunciation_score: 0.9,
				traffic_light: TrafficLight::Green,
				phonemes: vec![],
			},
			WordTiming {
				word: "I".into(),
				start_ms: Millis(150),
				end_ms: Millis(280),
				pronunciation_score: 0.9,
				traffic_light: TrafficLight::Green,
				phonemes: vec![],
			},
			WordTiming {
				word: "think".into(),
				start_ms: Millis(300),
				end_ms: Millis(550),
				pronunciation_score: 0.9,
				traffic_light: TrafficLight::Green,
				phonemes: vec![],
			},
			WordTiming {
				word: "uh".into(),
				start_ms: Millis(600),
				end_ms: Millis(800),
				pronunciation_score: 0.5,
				traffic_light: TrafficLight::Red,
				phonemes: vec![],
			},
			WordTiming {
				word: "remote".into(),
				start_ms: Millis(1300),
				end_ms: Millis(1650),
				pronunciation_score: 0.9,
				traffic_light: TrafficLight::Green,
				phonemes: vec![],
			},
			WordTiming {
				word: "work".into(),
				start_ms: Millis(1700),
				end_ms: Millis(2000),
				pronunciation_score: 0.9,
				traffic_light: TrafficLight::Green,
				phonemes: vec![],
			},
		];
		let caf = compute_caf_fluency(&words, 2000);
		assert_eq!(caf.filler_count, 1);
		assert_eq!(caf.repetition_count, 1);
		assert!(
			(caf.mean_length_of_run - 2.5).abs() < 1e-4,
			"expected MLR 2.5 (runs 3 and 2), got {}",
			caf.mean_length_of_run
		);
		assert!(
			caf.articulation_rate_wpm > 180.0,
			"trimmed articulation rate should exceed raw WPM, got {}",
			caf.articulation_rate_wpm
		);
		assert!(
			caf.phonation_time_ratio < 0.80 && caf.phonation_time_ratio > 0.70,
			"500ms silent pause in 2000ms -> ~0.75 PTR, got {}",
			caf.phonation_time_ratio
		);
	}

	#[test]
	fn lexical_stress_detector_flags_wrong_syllable_and_accepts_correct_stress() {
		use crate::models::PhonemeScore;

		let sr = 16_000u32;
		let make_word = || WordTiming {
			word: "develop".into(),
			start_ms: Millis(0),
			end_ms: Millis(600),
			pronunciation_score: 0.85,
			traffic_light: TrafficLight::Green,
			phonemes: vec![
				PhonemeScore {
					expected_arpabet: "IH0".into(),
					expected_ipa: "ɪ".into(),
					observed_ipa: None,
					gop_score: 0.9,
					start_ms: Millis(0),
					end_ms: Millis(200),
				},
				PhonemeScore {
					expected_arpabet: "EH1".into(),
					expected_ipa: "ɛ".into(),
					observed_ipa: None,
					gop_score: 0.9,
					start_ms: Millis(200),
					end_ms: Millis(420),
				},
				PhonemeScore {
					expected_arpabet: "AH0".into(),
					expected_ipa: "ə".into(),
					observed_ipa: None,
					gop_score: 0.9,
					start_ms: Millis(420),
					end_ms: Millis(600),
				},
			],
		};

		let mut wrong_pcm = vec![0i16; (sr * 600 / 1000) as usize];
		for (i, s) in wrong_pcm.iter_mut().enumerate() {
			let t_ms = i * 1000 / sr as usize;
			let amp = if t_ms < 200 { 22_000.0 } else { 3_000.0 };
			*s = ((2.0 * std::f32::consts::PI * 200.0 * i as f32 / sr as f32).sin() * amp) as i16;
		}
		let wrong_f0 = vec![
			(Millis(100), Some(4.0)),
			(Millis(300), Some(-1.0)),
			(Millis(500), Some(-2.0)),
		];
		let mismatches = detect_lexical_stress_mismatches(&[make_word()], &wrong_pcm, sr, &wrong_f0);
		assert_eq!(mismatches.len(), 1);
		assert_eq!(mismatches[0].word, "develop");
		assert_eq!(mismatches[0].expected_syllable, 2);
		assert_eq!(mismatches[0].observed_syllable, 1);

		let mut right_pcm = vec![0i16; (sr * 600 / 1000) as usize];
		for (i, s) in right_pcm.iter_mut().enumerate() {
			let t_ms = i * 1000 / sr as usize;
			let amp = if (200..420).contains(&t_ms) { 22_000.0 } else { 3_000.0 };
			*s = ((2.0 * std::f32::consts::PI * 200.0 * i as f32 / sr as f32).sin() * amp) as i16;
		}
		let right_f0 = vec![
			(Millis(100), Some(-1.0)),
			(Millis(300), Some(4.5)),
			(Millis(500), Some(-2.0)),
		];
		let no_mismatch = detect_lexical_stress_mismatches(&[make_word()], &right_pcm, sr, &right_f0);
		assert!(no_mismatch.is_empty(), "correct stress must not trigger mismatch: {no_mismatch:?}");
	}
}
