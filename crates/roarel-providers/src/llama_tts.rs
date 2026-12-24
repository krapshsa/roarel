use crate::ProviderError;
use crate::g2p_en::split_sentences_smart;
use crate::llama_server::encode_base64;
use crate::traits::{TtsAudioChunk, TtsProvider};
use async_trait::async_trait;
use roarel_domain::config::TargetAccent;
use roarel_domain::models::{LearnerProfile, SampleRateHz};
use serde_json::json;
use std::f32::consts::PI;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use tracing::warn;

const DEFAULT_TTS_SAMPLE_RATE_HZ: u32 = 24_000;
const STREAM_CHUNK_SAMPLES: usize = 2_400;
const EDGE_FADE_SAMPLES: usize = 120;

#[derive(Debug, Clone)]
pub struct SpeakerRef {
	pub wav_b64: String,
	pub text: Option<String>,
}

impl SpeakerRef {
	pub fn load_wav(path: &Path, text: Option<String>) -> Result<Self, ProviderError> {
		let bytes = std::fs::read(path)?;
		if bytes.len() < 44 {
			return Err(ProviderError::Runtime(format!(
				"speaker reference WAV {} is too small ({} bytes)",
				path.display(),
				bytes.len()
			)));
		}
		Ok(Self {
			wav_b64: encode_base64(&bytes),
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
}

pub struct LlamaServerTts {
	client: reqwest::Client,
	base_url: String,
	root_dir: std::path::PathBuf,
	speaker_us: Option<SpeakerRef>,
	speaker_uk: Option<SpeakerRef>,
	fallback: Option<Arc<dyn TtsProvider>>,
	bypass_server: AtomicBool,
}

impl LlamaServerTts {
	pub fn new(
		base_url: impl Into<String>,
		root_dir: std::path::PathBuf,
		speaker_us: Option<SpeakerRef>,
		speaker_uk: Option<SpeakerRef>,
		fallback: Option<Arc<dyn TtsProvider>>,
	) -> Self {
		let client = reqwest::Client::builder()
			.connect_timeout(Duration::from_secs(3))
			.read_timeout(Duration::from_secs(15))
			.build()
			.unwrap_or_else(|_| reqwest::Client::new());
		Self {
			client,
			base_url: base_url.into().trim_end_matches('/').to_string(),
			root_dir,
			speaker_us,
			speaker_uk,
			fallback,
			bypass_server: AtomicBool::new(false),
		}
	}

	fn should_delegate_to_fallback(&self, profile: &LearnerProfile) -> bool {
		if self.fallback.is_none() {
			return false;
		}
		if self.bypass_server.load(Ordering::Acquire) {
			return true;
		}
		if (profile.speech_rate - 1.0).abs() > 0.08 {
			return true;
		}
		if let Some(vid) = profile.voice_id.as_deref() {
			let v = vid.trim();
			if !v.is_empty() && !v.starts_with("qwen3_") {
				return true;
			}
		}
		false
	}

	async fn select_speaker_ref(&self, profile: &LearnerProfile) -> Option<SpeakerRef> {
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
					return Some(custom);
				}
			}
		}
		if let Some(vid) = profile.voice_id.as_deref() {
			if vid.trim() == "qwen3_uk" {
				return self.speaker_uk.clone().or_else(|| self.speaker_us.clone());
			}
			if vid.trim() == "qwen3_us" {
				return self.speaker_us.clone().or_else(|| self.speaker_uk.clone());
			}
		}
		match profile.target_accent {
			TargetAccent::BritishRp => self.speaker_uk.clone().or_else(|| self.speaker_us.clone()),
			TargetAccent::GeneralAmerican => {
				self.speaker_us.clone().or_else(|| self.speaker_uk.clone())
			}
		}
	}

	async fn synthesize_sentence_streaming(
		&self,
		sentence: &str,
		speaker: Option<&SpeakerRef>,
		audio_tx: &mpsc::Sender<TtsAudioChunk>,
		cancel: &CancellationToken,
	) -> Result<usize, ProviderError> {
		let url = format!("{}/tts", self.base_url);
		let mut body = json!({
			"input": sentence,
			"lang": "en",
			"response_format": "pcm",
			"stream": true,
			"repeat_penalty": 1.05
		});
		if let Some(spk) = speaker {
			body["speaker_ref_b64"] = json!(spk.wav_b64);
			if let Some(ref txt) = spk.text {
				body["speaker_ref_text"] = json!(txt);
			}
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

	fn disable_primary(&self) {
		self.bypass_server.store(true, Ordering::Release);
	}

	async fn warmup(&self) -> Result<(), ProviderError> {
		if self.bypass_server.load(Ordering::Acquire) {
			return Ok(());
		}
		let client = reqwest::Client::builder()
			.connect_timeout(Duration::from_secs(5))
			.timeout(Duration::from_secs(40))
			.build()
			.unwrap_or_else(|_| reqwest::Client::new());
		let url = format!("{}/tts", self.base_url);
		let mut body = json!({
			"input": "Hi.",
			"lang": "en",
			"response_format": "pcm",
			"stream": false,
			"n_predict": 16,
			"repeat_penalty": 1.05
		});
		if let Some(spk) = self.speaker_us.as_ref().or(self.speaker_uk.as_ref()) {
			body["speaker_ref_b64"] = json!(spk.wav_b64);
			if let Some(ref txt) = spk.text {
				body["speaker_ref_text"] = json!(txt);
			}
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
		if self.should_delegate_to_fallback(profile)
			&& let Some(fb) = &self.fallback
		{
			return fb.synthesize_stream(text, profile, audio_tx, cancel).await;
		}

		let sentences = split_sentences_smart(text);
		if sentences.is_empty() {
			return Err(ProviderError::Runtime(
				"no speakable English text for TTS".into(),
			));
		}
		let speaker = self.select_speaker_ref(profile).await;
		let mut emitted_any = false;

		for (idx, sentence) in sentences.iter().enumerate() {
			if cancel.is_cancelled() {
				return Err(ProviderError::Cancelled);
			}
			match self
				.synthesize_sentence_streaming(sentence, speaker.as_ref(), &audio_tx, &cancel)
				.await
			{
				Ok(n) if n > 0 => {
					emitted_any = true;
				}
				Err(ProviderError::Cancelled) => return Err(ProviderError::Cancelled),
				other => {
					if let Some(fb) = &self.fallback {
						warn!(
							err = ?other,
							sentence = %sentence,
							"llama-server TTS failed; falling back to local ONNX TTS"
						);
						let remaining = sentences[idx..].join(" ");
						return fb
							.synthesize_stream(&remaining, profile, audio_tx, cancel)
							.await;
					}
					warn!(
						err = ?other,
						sentence = %sentence,
						"llama-server TTS failed with no fallback configured"
					);
					return match other {
						Err(e) => Err(e),
						Ok(_) => Err(ProviderError::Runtime(
							"llama-server TTS returned empty audio".into(),
						)),
					};
				}
			}
		}

		if !emitted_any {
			return Err(ProviderError::Runtime(
				"llama-server TTS produced no audio samples".into(),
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
}
