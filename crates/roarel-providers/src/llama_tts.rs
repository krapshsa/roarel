use crate::ProviderError;
use crate::g2p_en::split_sentences_smart;
use crate::llama_server::encode_base64;
use crate::traits::{TtsAudioChunk, TtsProvider};
use async_trait::async_trait;
use roarel_domain::config::TargetAccent;
use roarel_domain::models::{LearnerProfile, SampleRateHz};
use serde_json::json;
use std::f32::consts::PI;
use std::path::{Path, PathBuf};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use tracing::warn;

const DEFAULT_TTS_SAMPLE_RATE_HZ: u32 = 24_000;
const STREAM_CHUNK_SAMPLES: usize = 2_400;
const EDGE_FADE_SAMPLES: usize = 120;

pub const EMBEDDED_WARMUP_WAV: &[u8] = include_bytes!("../assets/voices/us_warm.wav");
const EMBEDDED_US_MALE_WAV: &[u8] = include_bytes!("../assets/voices/us_male.wav");
const EMBEDDED_UK_FEMALE_WAV: &[u8] = include_bytes!("../assets/voices/uk_rp.wav");
const EMBEDDED_UK_MALE_WAV: &[u8] = include_bytes!("../assets/voices/uk_male.wav");

const EMBEDDED_US_FEMALE_TEXT: &str =
	"Hey there! Honestly, I love chatting over a cup of coffee and hearing how your week is going.";
const EMBEDDED_US_MALE_TEXT: &str =
	"Hey there, it's great to talk with you today and hear what you've been working on this week.";
const EMBEDDED_UK_FEMALE_TEXT: &str =
	"Hello there! It's lovely to catch up with you today and hear what you've been working on lately.";
const EMBEDDED_UK_MALE_TEXT: &str =
	"Hello there, it's a pleasure catching up with you today and hearing how your projects are coming along.";

pub const QWEN3_VOICE_PRESETS: &[(&str, &str, TargetAccent)] = &[
	(
		"qwen3_us",
		"Qwen3-TTS · US Female (Warm)",
		TargetAccent::GeneralAmerican,
	),
	(
		"qwen3_us_male",
		"Qwen3-TTS · US Male (Natural)",
		TargetAccent::GeneralAmerican,
	),
	(
		"qwen3_uk",
		"Qwen3-TTS · UK Female (RP)",
		TargetAccent::BritishRp,
	),
	(
		"qwen3_uk_male",
		"Qwen3-TTS · UK Male (RP)",
		TargetAccent::BritishRp,
	),
];

pub fn normalize_qwen3_voice_id(voice_id: Option<&str>, accent: TargetAccent) -> &'static str {
	if let Some(raw) = voice_id {
		let trimmed = raw.trim();
		if trimmed == "qwen3_us" || trimmed.starts_with("af_") {
			return "qwen3_us";
		}
		if trimmed == "qwen3_us_male" || trimmed.starts_with("am_") {
			return "qwen3_us_male";
		}
		if trimmed == "qwen3_uk" || trimmed.starts_with("bf_") {
			return "qwen3_uk";
		}
		if trimmed == "qwen3_uk_male" || trimmed.starts_with("bm_") {
			return "qwen3_uk_male";
		}
	}
	match accent {
		TargetAccent::GeneralAmerican => "qwen3_us",
		TargetAccent::BritishRp => "qwen3_uk",
	}
}

pub fn hvpt_voice_ids_for_accent(accent: TargetAccent) -> &'static [&'static str] {
	match accent {
		TargetAccent::GeneralAmerican => &["qwen3_us", "qwen3_us_male"],
		TargetAccent::BritishRp => &["qwen3_uk", "qwen3_uk_male"],
	}
}

#[derive(Debug, Clone)]
pub struct SpeakerRef {
	pub wav_b64: String,
	pub text: Option<String>,
}

impl SpeakerRef {
	pub fn from_wav_bytes(bytes: &[u8], text: Option<String>) -> Result<Self, ProviderError> {
		if bytes.len() < 44 {
			return Err(ProviderError::Runtime(format!(
				"speaker reference WAV is too small ({} bytes)",
				bytes.len()
			)));
		}
		Ok(Self {
			wav_b64: encode_base64(bytes),
			text: text.and_then(|t| {
				let trimmed = t.trim().to_string();
				if trimmed.is_empty() {
					None
				} else {
					Some(trimmed)
				}
			}),
		})
	}

	pub fn load_wav(path: &Path, text: Option<String>) -> Result<Self, ProviderError> {
		let bytes = std::fs::read(path)?;
		if bytes.len() < 44 {
			return Err(ProviderError::Runtime(format!(
				"speaker reference WAV {} is too small ({} bytes)",
				path.display(),
				bytes.len()
			)));
		}
		Self::from_wav_bytes(&bytes, text)
	}
}

pub struct LlamaServerTts {
	client: reqwest::Client,
	base_url: String,
	root_dir: PathBuf,
	us_female: SpeakerRef,
	us_male: SpeakerRef,
	uk_female: SpeakerRef,
	uk_male: SpeakerRef,
}

impl LlamaServerTts {
	pub fn new(
		base_url: impl Into<String>,
		root_dir: PathBuf,
		speaker_us_override: Option<SpeakerRef>,
		speaker_uk_override: Option<SpeakerRef>,
	) -> Self {
		let client = reqwest::Client::builder()
			.connect_timeout(Duration::from_secs(3))
			.read_timeout(Duration::from_secs(20))
			.build()
			.unwrap_or_else(|_| reqwest::Client::new());
		let us_female = speaker_us_override.unwrap_or_else(|| {
			SpeakerRef::from_wav_bytes(
				EMBEDDED_WARMUP_WAV,
				Some(EMBEDDED_US_FEMALE_TEXT.to_string()),
			)
			.expect("embedded us_warm.wav is valid")
		});
		let us_male = SpeakerRef::from_wav_bytes(
			EMBEDDED_US_MALE_WAV,
			Some(EMBEDDED_US_MALE_TEXT.to_string()),
		)
		.expect("embedded us_male.wav is valid");
		let uk_female = speaker_uk_override.unwrap_or_else(|| {
			SpeakerRef::from_wav_bytes(
				EMBEDDED_UK_FEMALE_WAV,
				Some(EMBEDDED_UK_FEMALE_TEXT.to_string()),
			)
			.expect("embedded uk_rp.wav is valid")
		});
		let uk_male = SpeakerRef::from_wav_bytes(
			EMBEDDED_UK_MALE_WAV,
			Some(EMBEDDED_UK_MALE_TEXT.to_string()),
		)
		.expect("embedded uk_male.wav is valid");

		Self {
			client,
			base_url: base_url.into().trim_end_matches('/').to_string(),
			root_dir,
			us_female,
			us_male,
			uk_female,
			uk_male,
		}
	}

	async fn select_speaker_ref(&self, profile: &LearnerProfile) -> SpeakerRef {
		if let Some(ref_path) = profile.voice_reference_rel_path.as_deref() {
			let trimmed = ref_path.trim();
			if !trimmed.is_empty() {
				let raw = Path::new(trimmed);
				let resolved = if raw.is_absolute() {
					raw.to_path_buf()
				} else {
					self.root_dir.join(raw)
				};
				if let Ok(Ok(custom)) =
					tokio::task::spawn_blocking(move || SpeakerRef::load_wav(&resolved, None)).await
				{
					return custom;
				}
			}
		}
		match normalize_qwen3_voice_id(profile.voice_id.as_deref(), profile.target_accent) {
			"qwen3_us_male" => self.us_male.clone(),
			"qwen3_uk" => self.uk_female.clone(),
			"qwen3_uk_male" => self.uk_male.clone(),
			_ => self.us_female.clone(),
		}
	}

	async fn synthesize_sentence(
		&self,
		sentence: &str,
		speaker: &SpeakerRef,
		speech_rate: f32,
		audio_tx: &mpsc::Sender<TtsAudioChunk>,
		cancel: &CancellationToken,
	) -> Result<usize, ProviderError> {
		let clamped_rate = speech_rate.clamp(0.6, 1.6);
		let needs_stretch = (clamped_rate - 1.0).abs() > 0.03;

		let url = format!("{}/tts", self.base_url);
		let mut body = json!({
			"input": sentence,
			"lang": "en",
			"response_format": "pcm",
			"stream": !needs_stretch,
			"repeat_penalty": 1.05,
			"speaker_ref_b64": speaker.wav_b64
		});
		if let Some(ref txt) = speaker.text {
			body["speaker_ref_text"] = json!(txt);
		}

		let resp = tokio::select! {
			_ = cancel.cancelled() => return Err(ProviderError::Cancelled),
			res = self.client.post(&url).json(&body).send() => res?,
		};
		let mut resp = resp.error_for_status()?;
		let ct = resp
			.headers()
			.get(reqwest::header::CONTENT_TYPE)
			.and_then(|v| v.to_str().ok())
			.unwrap_or("");
		let (sample_rate, is_i16) = parse_pcm_content_type(ct);
		let bytes_per_sample = if is_i16 { 2 } else { 4 };

		let mut leftover: Vec<u8> = Vec::with_capacity(8);
		let mut pending_samples: Vec<f32> = Vec::with_capacity(STREAM_CHUNK_SAMPLES * 2);
		let mut total_emitted = 0usize;
		let mut first_chunk = true;

		loop {
			let next = tokio::select! {
				_ = cancel.cancelled() => return Err(ProviderError::Cancelled),
				item = resp.chunk() => item?,
			};
			let Some(chunk) = next else {
				break;
			};
			leftover.extend_from_slice(&chunk);
			let usable = (leftover.len() / bytes_per_sample) * bytes_per_sample;
			if usable > 0 {
				decode_pcm_bytes(&leftover[..usable], is_i16, &mut pending_samples);
				leftover.drain(..usable);
			}
			if !needs_stretch {
				while pending_samples.len() > STREAM_CHUNK_SAMPLES {
					let mut out: Vec<f32> = pending_samples.drain(..STREAM_CHUNK_SAMPLES).collect();
					if first_chunk {
						apply_fade_in(&mut out);
						first_chunk = false;
					}
					total_emitted += out.len();
					if audio_tx
						.send(TtsAudioChunk {
							samples_f32: out,
							sample_rate: SampleRateHz(sample_rate),
						})
						.await
						.is_err()
					{
						return Ok(total_emitted);
					}
				}
			}
		}

		if needs_stretch {
			if pending_samples.is_empty() {
				return Ok(0);
			}
			let mut stretched = tokio::task::spawn_blocking(move || {
				wsola_time_stretch(&pending_samples, sample_rate, clamped_rate)
			})
			.await
			.map_err(|e| ProviderError::Runtime(format!("WSOLA task join failed: {e}")))?;
			apply_fade_in(&mut stretched);
			apply_fade_out(&mut stretched);
			for chunk in stretched.chunks(STREAM_CHUNK_SAMPLES) {
				if cancel.is_cancelled() {
					return Err(ProviderError::Cancelled);
				}
				total_emitted += chunk.len();
				if audio_tx
					.send(TtsAudioChunk {
						samples_f32: chunk.to_vec(),
						sample_rate: SampleRateHz(sample_rate),
					})
					.await
					.is_err()
				{
					return Ok(total_emitted);
				}
			}
			return Ok(total_emitted);
		}

		if !pending_samples.is_empty() {
			if first_chunk {
				apply_fade_in(&mut pending_samples);
			}
			apply_fade_out(&mut pending_samples);
			total_emitted += pending_samples.len();
			let _ = audio_tx
				.send(TtsAudioChunk {
					samples_f32: pending_samples,
					sample_rate: SampleRateHz(sample_rate),
				})
				.await;
		}
		Ok(total_emitted)
	}
}

pub fn wsola_time_stretch(samples: &[f32], sample_rate: u32, rate: f32) -> Vec<f32> {
	let rate = rate.clamp(0.6, 1.6);
	if samples.is_empty() || sample_rate == 0 || (rate - 1.0).abs() <= 1e-4 {
		return samples.to_vec();
	}
	let win_len = ((sample_rate as usize).saturating_mul(25) / 1000).max(64) & !1;
	if samples.len() <= win_len {
		return samples.to_vec();
	}
	let syn_hop = win_len / 2;
	let delta_max = ((sample_rate as usize).saturating_mul(8) / 1000).max(8);
	let target_len = ((samples.len() as f64) / (rate as f64)).round().max(1.0) as usize;

	let win: Vec<f32> = (0..win_len)
		.map(|i| 0.5 - 0.5 * (2.0 * PI * i as f32 / win_len as f32).cos())
		.collect();

	let buf_len = target_len + win_len;
	let mut out = vec![0.0f32; buf_len];
	let mut norm = vec![0.0f32; buf_len];

	for i in 0..win_len {
		let w = win[i];
		out[i] += samples[i] * w;
		norm[i] += w;
	}

	let max_src = samples.len() - win_len;
	let mut prev_src_pos = 0usize;
	let mut out_pos = syn_hop;

	while out_pos < target_len {
		let ideal_pos = ((out_pos as f64) * (rate as f64)).round() as usize;
		let ideal_clamped = ideal_pos.min(max_src);
		let nat_pos = prev_src_pos.saturating_add(syn_hop);

		let best_pos = if nat_pos + syn_hop <= samples.len() {
			let search_lo = ideal_clamped.saturating_sub(delta_max);
			let search_hi = ideal_clamped.saturating_add(delta_max).min(max_src);
			find_best_wsola_offset(
				samples,
				nat_pos,
				search_lo,
				search_hi,
				syn_hop,
				ideal_clamped,
			)
		} else {
			ideal_clamped
		};

		for i in 0..win_len {
			let w = win[i];
			out[out_pos + i] += samples[best_pos + i] * w;
			norm[out_pos + i] += w;
		}
		prev_src_pos = best_pos;
		out_pos += syn_hop;
	}

	out.truncate(target_len);
	for (s, &n) in out.iter_mut().zip(norm.iter()) {
		let v = if n > 1e-4 { *s / n } else { 0.0 };
		*s = if v.is_finite() {
			v.clamp(-0.98, 0.98)
		} else {
			0.0
		};
	}
	out
}

fn find_best_wsola_offset(
	samples: &[f32],
	nat_pos: usize,
	search_lo: usize,
	search_hi: usize,
	overlap_len: usize,
	ideal_pos: usize,
) -> usize {
	if search_lo >= search_hi {
		return ideal_pos;
	}
	let template = &samples[nat_pos..nat_pos + overlap_len];
	let mut template_energy = 0.0f64;
	for &v in template {
		let d = v as f64;
		template_energy += d * d;
	}
	if template_energy < 1e-9 {
		return ideal_pos;
	}

	let ncc_at = |cand: usize| -> f64 {
		let seg = &samples[cand..cand + overlap_len];
		let mut dot = 0.0f64;
		let mut cand_energy = 0.0f64;
		for (&a, &b) in template.iter().zip(seg.iter()) {
			let da = a as f64;
			let db = b as f64;
			dot += da * db;
			cand_energy += db * db;
		}
		let denom = (template_energy * cand_energy).sqrt();
		if denom > 1e-12 { dot / denom } else { -1.0 }
	};

	let mut best_pos = ideal_pos;
	let mut best_score = ncc_at(ideal_pos);

	let mut cand = search_lo;
	while cand <= search_hi {
		let score = ncc_at(cand);
		if score > best_score {
			best_score = score;
			best_pos = cand;
		}
		cand += 2;
	}

	let fine_lo = best_pos.saturating_sub(2).max(search_lo);
	let fine_hi = best_pos.saturating_add(2).min(search_hi);
	for pos in fine_lo..=fine_hi {
		let score = ncc_at(pos);
		if score > best_score {
			best_score = score;
			best_pos = pos;
		}
	}
	best_pos
}

pub fn parse_pcm_content_type(content_type: &str) -> (u32, bool) {
	let mut sample_rate = DEFAULT_TTS_SAMPLE_RATE_HZ;
	let mut is_i16 = false;
	for part in content_type.split(';') {
		let part = part.trim();
		if let Some((k, v)) = part.split_once('=') {
			let key = k.trim().to_ascii_lowercase();
			let val = v.trim().to_ascii_lowercase();
			if key == "rate"
				&& let Ok(r) = val.parse::<u32>()
				&& (8_000..=96_000).contains(&r)
			{
				sample_rate = r;
			} else if (key == "bits" && val == "16")
				|| (key == "encoding" && val.contains("int"))
			{
				is_i16 = true;
			}
		}
	}
	(sample_rate, is_i16)
}

fn decode_pcm_bytes(bytes: &[u8], is_i16: bool, out: &mut Vec<f32>) {
	if is_i16 {
		let (chunks, _) = bytes.as_chunks::<2>();
		out.reserve(chunks.len());
		for &c in chunks {
			let s = i16::from_le_bytes(c) as f32 / 32768.0;
			out.push(s.clamp(-0.98, 0.98));
		}
	} else {
		let (chunks, _) = bytes.as_chunks::<4>();
		out.reserve(chunks.len());
		for &c in chunks {
			let s = f32::from_le_bytes(c);
			out.push(if s.is_finite() {
				s.clamp(-0.98, 0.98)
			} else {
				0.0
			});
		}
	}
}

fn apply_fade_in(samples: &mut [f32]) {
	let n = EDGE_FADE_SAMPLES.min(samples.len());
	for (i, s) in samples[..n].iter_mut().enumerate() {
		let gain = 0.5 - 0.5 * (PI * i as f32 / n as f32).cos();
		*s *= gain;
	}
}

fn apply_fade_out(samples: &mut [f32]) {
	let len = samples.len();
	let n = EDGE_FADE_SAMPLES.min(len);
	for i in 0..n {
		let gain = 0.5 - 0.5 * (PI * i as f32 / n as f32).cos();
		samples[len - 1 - i] *= gain;
	}
}

#[async_trait]
impl TtsProvider for LlamaServerTts {
	fn name(&self) -> &'static str {
		"llama_server_tts"
	}

	async fn warmup(&self) -> Result<(), ProviderError> {
		let client = reqwest::Client::builder()
			.connect_timeout(Duration::from_secs(5))
			.timeout(Duration::from_secs(45))
			.build()
			.unwrap_or_else(|_| reqwest::Client::new());
		let url = format!("{}/tts", self.base_url);
		let mut body = json!({
			"input": "Hi.",
			"lang": "en",
			"response_format": "pcm",
			"stream": false,
			"n_predict": 16,
			"repeat_penalty": 1.05,
			"speaker_ref_b64": self.us_female.wav_b64
		});
		if let Some(ref txt) = self.us_female.text {
			body["speaker_ref_text"] = json!(txt);
		}
		let resp = client.post(&url).json(&body).send().await?;
		let resp = resp.error_for_status()?;
		let _ = resp.bytes().await?;
		Ok(())
	}

	async fn synthesize_stream(
		&self,
		text: &str,
		profile: &LearnerProfile,
		audio_tx: mpsc::Sender<TtsAudioChunk>,
		cancel: CancellationToken,
	) -> Result<(), ProviderError> {
		let sentences = split_sentences_smart(text);
		if sentences.is_empty() {
			return Err(ProviderError::Runtime(
				"no speakable English text for TTS".into(),
			));
		}
		let speaker = self.select_speaker_ref(profile).await;
		let mut emitted_any = false;

		for sentence in &sentences {
			if cancel.is_cancelled() {
				return Err(ProviderError::Cancelled);
			}
			match self
				.synthesize_sentence(sentence, &speaker, profile.speech_rate, &audio_tx, &cancel)
				.await
			{
				Ok(n) if n > 0 => {
					emitted_any = true;
				}
				Err(ProviderError::Cancelled) => return Err(ProviderError::Cancelled),
				other => {
					warn!(
						err = ?other,
						sentence = %sentence,
						"llama-server Qwen3-TTS synthesis failed"
					);
					return match other {
						Err(e) => Err(e),
						Ok(_) => Err(ProviderError::Runtime(
							"llama-server Qwen3-TTS returned empty audio".into(),
						)),
					};
				}
			}
		}

		if !emitted_any {
			return Err(ProviderError::Runtime(
				"llama-server Qwen3-TTS produced no audio samples".into(),
			));
		}
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn parses_pcm_content_type_headers() {
		assert_eq!(
			parse_pcm_content_type("audio/pcm; rate=24000; encoding=float; bits=32"),
			(24_000, false)
		);
		assert_eq!(
			parse_pcm_content_type("audio/pcm;rate=44100;encoding=signed-int;bits=16"),
			(44_100, true)
		);
		assert_eq!(parse_pcm_content_type("audio/wav"), (24_000, false));
	}

	#[test]
	fn decodes_f32_and_i16_pcm_and_sanitizes_non_finite() {
		let mut bytes = Vec::new();
		bytes.extend_from_slice(&0.5f32.to_le_bytes());
		bytes.extend_from_slice(&f32::NAN.to_le_bytes());
		bytes.extend_from_slice(&(-2.0f32).to_le_bytes());
		let mut out = Vec::new();
		decode_pcm_bytes(&bytes, false, &mut out);
		assert_eq!(out, vec![0.5, 0.0, -0.98]);

		let mut bytes16 = Vec::new();
		bytes16.extend_from_slice(&16384i16.to_le_bytes());
		bytes16.extend_from_slice(&(-16384i16).to_le_bytes());
		let mut out16 = Vec::new();
		decode_pcm_bytes(&bytes16, true, &mut out16);
		assert!((out16[0] - 0.5).abs() < 1e-4);
		assert!((out16[1] + 0.5).abs() < 1e-4);
	}

	#[test]
	fn normalizes_qwen3_and_legacy_kokoro_voice_ids() {
		assert_eq!(
			normalize_qwen3_voice_id(Some("qwen3_us"), TargetAccent::BritishRp),
			"qwen3_us"
		);
		assert_eq!(
			normalize_qwen3_voice_id(Some("af_heart"), TargetAccent::GeneralAmerican),
			"qwen3_us"
		);
		assert_eq!(
			normalize_qwen3_voice_id(Some("af_bella"), TargetAccent::BritishRp),
			"qwen3_us"
		);
		assert_eq!(
			normalize_qwen3_voice_id(Some("am_michael"), TargetAccent::GeneralAmerican),
			"qwen3_us_male"
		);
		assert_eq!(
			normalize_qwen3_voice_id(Some("am_fenrir"), TargetAccent::BritishRp),
			"qwen3_us_male"
		);
		assert_eq!(
			normalize_qwen3_voice_id(Some("bf_emma"), TargetAccent::GeneralAmerican),
			"qwen3_uk"
		);
		assert_eq!(
			normalize_qwen3_voice_id(Some("bm_george"), TargetAccent::GeneralAmerican),
			"qwen3_uk_male"
		);
		assert_eq!(
			normalize_qwen3_voice_id(None, TargetAccent::GeneralAmerican),
			"qwen3_us"
		);
		assert_eq!(
			normalize_qwen3_voice_id(None, TargetAccent::BritishRp),
			"qwen3_uk"
		);
		assert_eq!(
			normalize_qwen3_voice_id(Some("unknown_voice"), TargetAccent::BritishRp),
			"qwen3_uk"
		);
		assert_eq!(
			hvpt_voice_ids_for_accent(TargetAccent::GeneralAmerican),
			&["qwen3_us", "qwen3_us_male"]
		);
		assert_eq!(
			hvpt_voice_ids_for_accent(TargetAccent::BritishRp),
			&["qwen3_uk", "qwen3_uk_male"]
		);
	}

	#[test]
	fn wsola_time_stretch_scales_duration_and_preserves_clean_signal() {
		let sr = 24_000u32;
		let len = sr as usize;
		let freq = 220.0f32;
		let input: Vec<f32> = (0..len)
			.map(|i| 0.35 * (2.0 * PI * freq * i as f32 / sr as f32).sin())
			.collect();
		let rms = |buf: &[f32]| -> f32 {
			(buf.iter().map(|s| s * s).sum::<f32>() / buf.len().max(1) as f32).sqrt()
		};
		let in_rms = rms(&input);

		let slow = wsola_time_stretch(&input, sr, 0.85);
		let expected_slow = (len as f64 / 0.85).round() as usize;
		assert!(
			(slow.len() as isize - expected_slow as isize).abs() <= 2,
			"0.85x length {} must be close to {}",
			slow.len(),
			expected_slow
		);
		assert!(slow.iter().all(|s| s.is_finite() && s.abs() <= 0.98));
		let slow_rms = rms(&slow);
		assert!(
			(slow_rms - in_rms).abs() < 0.08,
			"0.85x RMS {slow_rms:.4} drifted too far from input RMS {in_rms:.4}"
		);

		let fast = wsola_time_stretch(&input, sr, 1.25);
		let expected_fast = (len as f64 / 1.25).round() as usize;
		assert!(
			(fast.len() as isize - expected_fast as isize).abs() <= 2,
			"1.25x length {} must be close to {}",
			fast.len(),
			expected_fast
		);
		assert!(fast.iter().all(|s| s.is_finite() && s.abs() <= 0.98));
		let fast_rms = rms(&fast);
		assert!(
			(fast_rms - in_rms).abs() < 0.08,
			"1.25x RMS {fast_rms:.4} drifted too far from input RMS {in_rms:.4}"
		);
	}

	#[test]
	fn embedded_voice_references_decode_cleanly() {
		assert!(EMBEDDED_WARMUP_WAV.len() > 44);
		assert_eq!(&EMBEDDED_WARMUP_WAV[0..4], b"RIFF");
		let tts = LlamaServerTts::new("http://127.0.0.1:18081", PathBuf::from("."), None, None);
		assert!(!tts.us_female.wav_b64.is_empty());
		assert!(!tts.us_male.wav_b64.is_empty());
		assert!(!tts.uk_female.wav_b64.is_empty());
		assert!(!tts.uk_male.wav_b64.is_empty());
	}
}
