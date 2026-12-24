use crate::ProviderError;
use crate::g2p_en::{EnglishLexicon, kokoro_ipa_to_token_ids, split_sentences_smart};
use crate::ort_init::load_session;
use crate::traits::{TtsAudioChunk, TtsProvider};
use async_trait::async_trait;
use roarel_domain::config::TargetAccent;
use roarel_domain::models::{LearnerProfile, SampleRateHz};
use ndarray::{Array1, Array2};
use ort::environment::Environment;
use ort::session::Session;
use ort::value::Tensor;
use std::collections::HashMap;
use std::f32::consts::PI;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};

const KOKORO_SAMPLE_RATE_HZ: u32 = 24_000;
const STYLE_DIM: usize = 256;
const INTER_SENTENCE_PAUSE_SAMPLES: usize = (KOKORO_SAMPLE_RATE_HZ as usize) * 160 / 1000;
const EDGE_FADE_SAMPLES: usize = (KOKORO_SAMPLE_RATE_HZ as usize) * 5 / 1000;
const TARGET_SPEECH_RMS: f32 = 0.145;
const MAX_GAIN_BOOST: f32 = 2.0;

pub const KOKORO_VOICE_PRESETS: &[(&str, &str, TargetAccent)] = &[
	(
		"qwen3_us",
		"Qwen3-TTS 1.7B (US · Expressive Vulkan)",
		TargetAccent::GeneralAmerican,
	),
	("af_heart", "Heart (US Female · Warm)", TargetAccent::GeneralAmerican),
	(
		"af_heart_bella",
		"Heart + Bella (US Female · Natural Blend)",
		TargetAccent::GeneralAmerican,
	),
	("af_bella", "Bella (US Female · Clear)", TargetAccent::GeneralAmerican),
	("am_michael", "Michael (US Male · Natural)", TargetAccent::GeneralAmerican),
	(
		"am_michael_fenrir",
		"Michael + Fenrir (US Male · Studio Blend)",
		TargetAccent::GeneralAmerican,
	),
	("am_fenrir", "Fenrir (US Male · Calm)", TargetAccent::GeneralAmerican),
	(
		"qwen3_uk",
		"Qwen3-TTS 1.7B (UK · Expressive Vulkan)",
		TargetAccent::BritishRp,
	),
	("bf_emma", "Emma (UK Female · RP)", TargetAccent::BritishRp),
	("bm_george", "George (UK Male · RP)", TargetAccent::BritishRp),
];

pub fn hvpt_voice_ids_for_accent(accent: TargetAccent) -> &'static [&'static str] {
	match accent {
		TargetAccent::GeneralAmerican => &["af_heart", "am_michael", "af_bella", "am_fenrir"],
		TargetAccent::BritishRp => &["bf_emma", "bm_george"],
	}
}

/// Offline CPU neural TTS powered by Kokoro-82M v1.0 ONNX (prefers FP16 for cleaner voice quality,
/// falling back to FP32 or INT8 quantized) with Misaki IPA, weak forms, and multi-voice packs.
pub struct KokoroOnnxTts {
	session: Arc<Mutex<Session>>,
	tokens_input_name: String,
	fallback_onnx_path: Option<PathBuf>,
	fallback_session: Arc<Mutex<Option<(Session, String)>>>,
	ort_env: Environment,
	threads: usize,
	voices: Arc<HashMap<String, Arc<Vec<f32>>>>,
	lexicon: Arc<EnglishLexicon>,
	model_label: &'static str,
}

impl KokoroOnnxTts {
	pub fn load(
		model_dir: &Path,
		lexicon: Arc<EnglishLexicon>,
		env: Environment,
		threads: usize,
	) -> Result<Self, ProviderError> {
		let fp16_path = model_dir.join("model_fp16.onnx");
		let fp32_path = model_dir.join("model.onnx");
		let int8_path = model_dir.join("model_quantized.onnx");

		let (onnx_path, model_label, fallback_onnx_path) = if fp16_path.exists() {
			let fallback = if fp32_path.exists() {
				Some(fp32_path)
			} else if int8_path.exists() {
				Some(int8_path)
			} else {
				None
			};
			(fp16_path, "kokoro_82m_fp16_onnx_cpu", fallback)
		} else if fp32_path.exists() {
			let fallback = if int8_path.exists() {
				Some(int8_path)
			} else {
				None
			};
			(fp32_path, "kokoro_82m_fp32_onnx_cpu", fallback)
		} else if int8_path.exists() {
			(int8_path, "kokoro_82m_int8_onnx_cpu", None)
		} else {
			return Err(ProviderError::MissingAsset {
				path: fp16_path.display().to_string(),
				hint: "Run scripts/fetch-models.ps1 to download Kokoro-82M ONNX and voice packs."
					.into(),
			});
		};

		let voices_dir = model_dir.join("voices");
		let mut voices = HashMap::new();
		if voices_dir.exists()
			&& let Ok(entries) = std::fs::read_dir(&voices_dir)
		{
			for entry in entries.flatten() {
				let p = entry.path();
				if p.extension().and_then(|e| e.to_str()) == Some("bin")
					&& let Some(stem) = p.file_stem().and_then(|s| s.to_str())
					&& let Ok(vec) = load_f32_bin(&p)
				{
					voices.insert(stem.to_string(), Arc::new(vec));
				}
			}
		}

		if !voices.contains_key("af_heart") && voices.is_empty() {
			return Err(ProviderError::MissingAsset {
				path: voices_dir.join("af_heart.bin").display().to_string(),
				hint: "Run scripts/fetch-models.ps1 to download Kokoro voice packs.".into(),
			});
		}

		let session = load_session(&env, &onnx_path, threads, "Kokoro ONNX")?;

		let tokens_input_name = session
			.inputs()
			.first()
			.map(|i| i.name().to_string())
			.unwrap_or_else(|| "input_ids".to_string());

		info!(
			model = model_label,
			has_fallback = fallback_onnx_path.is_some(),
			voices_loaded = voices.len(),
			"Kokoro TTS loaded"
		);

		Ok(Self {
			session: Arc::new(Mutex::new(session)),
			tokens_input_name,
			fallback_onnx_path,
			fallback_session: Arc::new(Mutex::new(None)),
			ort_env: env,
			threads,
			voices: Arc::new(voices),
			lexicon,
			model_label,
		})
	}

	fn blend_voices(&self, primary: &str, secondary: &str, weight_a: f32) -> Option<Arc<Vec<f32>>> {
		let a = self.voices.get(primary)?;
		let b = self.voices.get(secondary)?;
		let len = a.len().min(b.len());
		let wb = 1.0 - weight_a;
		let blended: Vec<f32> = a[..len]
			.iter()
			.zip(&b[..len])
			.map(|(&va, &vb)| va * weight_a + vb * wb)
			.collect();
		Some(Arc::new(blended))
	}

	fn select_voice(&self, profile: &LearnerProfile) -> Option<Arc<Vec<f32>>> {
		if let Some(id) = profile.voice_id.as_deref() {
			if let Some(v) = self.voices.get(id) {
				return Some(Arc::clone(v));
			}
			match id {
				"af_heart_bella" => {
					if let Some(b) = self.blend_voices("af_heart", "af_bella", 0.60) {
						return Some(b);
					}
					if let Some(v) = self.voices.get("af_heart") {
						return Some(Arc::clone(v));
					}
				}
				"am_michael_fenrir" => {
					if let Some(b) = self.blend_voices("am_michael", "am_fenrir", 0.65) {
						return Some(b);
					}
					if let Some(v) = self.voices.get("am_michael") {
						return Some(Arc::clone(v));
					}
				}
				other if other.contains('+') => {
					if let Some((a, b)) = other.split_once('+')
						&& let Some(blended) = self.blend_voices(a.trim(), b.trim(), 0.50)
					{
						return Some(blended);
					}
				}
				_ => {}
			}
		}
		let default_id = match profile.target_accent {
			TargetAccent::GeneralAmerican => "af_heart",
			TargetAccent::BritishRp => "bf_emma",
		};
		self.voices
			.get(default_id)
			.or_else(|| self.voices.values().next())
			.cloned()
	}

	pub fn synthesize_to_wav_file_sync(
		&self,
		text: &str,
		profile: &LearnerProfile,
		path: &Path,
	) -> Result<(), ProviderError> {
		let sentences = split_sentences_smart(text);
		let total = sentences.len();
		let Some(voice) = self.select_voice(profile) else {
			return Err(ProviderError::Runtime("no Kokoro voice loaded".into()));
		};
		let style_rows = voice.len() / STYLE_DIM;
		let speed_val = profile.speech_rate.clamp(0.6, 1.6);
		let mut all_samples = Vec::new();
		for (idx, sentence) in sentences.into_iter().enumerate() {
			let ipa = self
				.lexicon
				.text_to_kokoro_ipa(&sentence, profile.target_accent);
			let token_ids = kokoro_ipa_to_token_ids(&ipa);
			if token_ids.len() <= 2 {
				continue;
			}
			let style_idx = (token_ids.len().saturating_sub(2)).min(style_rows - 1);
			let style_slice = &voice[style_idx * STYLE_DIM..(style_idx + 1) * STYLE_DIM];
			let mut out = {
				let mut guard = self
					.session
					.lock()
					.map_err(|_| ProviderError::Runtime("Kokoro session poisoned".into()))?;
				run_kokoro_session(&mut guard, &self.tokens_input_name, &token_ids, style_slice, speed_val)?
			};
			if !waveform_is_valid(&out) {
				return Err(ProviderError::Runtime(
					"Kokoro reference WAV synthesis returned silent output".into(),
				));
			}
			polish_tts_waveform(&mut out, idx + 1 < total);
			all_samples.extend_from_slice(&out);
		}
		if all_samples.is_empty() {
			return Err(ProviderError::Runtime("empty Kokoro reference WAV".into()));
		}
		if let Some(parent) = path.parent() {
			std::fs::create_dir_all(parent)?;
		}
		let data_bytes = (all_samples.len() * 2) as u32;
		let mut wav = Vec::with_capacity(44 + data_bytes as usize);
		wav.extend_from_slice(b"RIFF");
		wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
		wav.extend_from_slice(b"WAVE");
		wav.extend_from_slice(b"fmt ");
		wav.extend_from_slice(&16u32.to_le_bytes());
		wav.extend_from_slice(&1u16.to_le_bytes());
		wav.extend_from_slice(&1u16.to_le_bytes());
		wav.extend_from_slice(&KOKORO_SAMPLE_RATE_HZ.to_le_bytes());
		wav.extend_from_slice(&(KOKORO_SAMPLE_RATE_HZ * 2).to_le_bytes());
		wav.extend_from_slice(&2u16.to_le_bytes());
		wav.extend_from_slice(&16u16.to_le_bytes());
		wav.extend_from_slice(b"data");
		wav.extend_from_slice(&data_bytes.to_le_bytes());
		for &s in &all_samples {
			let q = (s.clamp(-1.0, 1.0) * 32767.0).round() as i16;
			wav.extend_from_slice(&q.to_le_bytes());
		}
		let tmp = path.with_extension("wav.tmp");
		std::fs::write(&tmp, &wav)?;
		std::fs::rename(&tmp, path)?;
		Ok(())
	}
}

fn load_f32_bin(path: &Path) -> Result<Vec<f32>, ProviderError> {
	let bytes = std::fs::read(path)?;
	let (chunks, _) = bytes.as_chunks::<4>();
	let floats: Vec<f32> = chunks.iter().map(|&c| f32::from_le_bytes(c)).collect();
	if floats.len() < STYLE_DIM {
		return Err(ProviderError::Runtime(format!(
			"invalid Kokoro voice file {} (too short)",
			path.display()
		)));
	}
	Ok(floats)
}

fn waveform_is_valid(samples: &[f32]) -> bool {
	if samples.is_empty() {
		return false;
	}
	let mut peak = 0.0f32;
	for &s in samples {
		if !s.is_finite() {
			return false;
		}
		let a = s.abs();
		if a > peak {
			peak = a;
		}
	}
	peak >= 1e-4
}

fn run_kokoro_session(
	session: &mut Session,
	input_name: &str,
	token_ids: &[i64],
	style_slice: &[f32],
	speed_val: f32,
) -> Result<Vec<f32>, ProviderError> {
	let tokens_arr = Array2::from_shape_vec((1, token_ids.len()), token_ids.to_vec())
		.map_err(|e| ProviderError::Runtime(e.to_string()))?;
	let style_arr = Array2::from_shape_vec((1, STYLE_DIM), style_slice.to_vec())
		.map_err(|e| ProviderError::Runtime(e.to_string()))?;
	let speed_arr = Array1::from_vec(vec![speed_val]);

	let t_tokens = Tensor::from_array(tokens_arr)
		.map_err(|e| ProviderError::Runtime(e.to_string()))?;
	let t_style = Tensor::from_array(style_arr)
		.map_err(|e| ProviderError::Runtime(e.to_string()))?;
	let t_speed = Tensor::from_array(speed_arr)
		.map_err(|e| ProviderError::Runtime(e.to_string()))?;

	let outputs = session
		.run(ort::inputs![
			input_name => t_tokens,
			"style" => t_style,
			"speed" => t_speed,
		])
		.map_err(|e| ProviderError::Runtime(format!("Kokoro inference failed: {e}")))?;
	let (_, data) = outputs[0]
		.try_extract_tensor::<f32>()
		.map_err(|e| ProviderError::Runtime(format!("Kokoro output extract failed: {e}")))?;
	Ok(data.to_vec())
}

fn polish_tts_waveform(samples: &mut Vec<f32>, append_breath_pause: bool) {
	if samples.is_empty() {
		return;
	}
	for s in samples.iter_mut() {
		if !s.is_finite() {
			*s = 0.0;
		} else {
			*s = s.clamp(-1.0, 1.0);
		}
	}
	let thresh = 0.0025f32;
	if let Some(last_loud) = samples.iter().rposition(|&s| s.abs() > thresh) {
		let keep = (last_loud + (KOKORO_SAMPLE_RATE_HZ as usize * 60 / 1000)).min(samples.len());
		samples.truncate(keep);
	}
	let mut active_sq = 0.0f64;
	let mut active_cnt = 0usize;
	let mut peak = 0.0f32;
	for &s in samples.iter() {
		let a = s.abs();
		if a > peak {
			peak = a;
		}
		if a > 0.01 {
			active_sq += (s as f64) * (s as f64);
			active_cnt += 1;
		}
	}
	if active_cnt > 128 && peak > 1e-4 {
		let rms = (active_sq / active_cnt as f64).sqrt() as f32;
		if rms > 1e-4 {
			let desired = (TARGET_SPEECH_RMS / rms).clamp(0.65, MAX_GAIN_BOOST);
			let headroom = 0.94 / peak;
			let gain = desired.min(headroom);
			if (gain - 1.0).abs() > 0.04 {
				for s in samples.iter_mut() {
					*s = (*s * gain).clamp(-0.96, 0.96);
				}
			}
		}
	}
	let n = samples.len();
	let fade = EDGE_FADE_SAMPLES.min(n / 2);
	for i in 0..fade {
		let gain = 0.5 - 0.5 * (PI * i as f32 / fade as f32).cos();
		samples[i] *= gain;
		samples[n - 1 - i] *= gain;
	}
	if append_breath_pause {
		samples.resize(samples.len() + INTER_SENTENCE_PAUSE_SAMPLES, 0.0);
	}
}

#[async_trait]
impl TtsProvider for KokoroOnnxTts {
	fn name(&self) -> &'static str {
		self.model_label
	}

	async fn synthesize_stream(
		&self,
		text: &str,
		profile: &LearnerProfile,
		audio_tx: mpsc::Sender<TtsAudioChunk>,
		cancel: CancellationToken,
	) -> Result<(), ProviderError> {
		let sentences = split_sentences_smart(text);
		let total = sentences.len();
		let mut emitted_chunks = 0usize;
		for (idx, sentence) in sentences.into_iter().enumerate() {
			if cancel.is_cancelled() {
				return Err(ProviderError::Cancelled);
			}
			let ipa = self
				.lexicon
				.text_to_kokoro_ipa(&sentence, profile.target_accent);
			let token_ids = kokoro_ipa_to_token_ids(&ipa);
			if token_ids.len() <= 2 {
				continue;
			}
			let Some(voice) = self.select_voice(profile) else {
				return Err(ProviderError::Runtime("no Kokoro voice loaded".into()));
			};
			let session = Arc::clone(&self.session);
			let input_name = self.tokens_input_name.clone();
			let fallback_path = self.fallback_onnx_path.clone();
			let fallback_session = Arc::clone(&self.fallback_session);
			let ort_env = self.ort_env.clone();
			let threads = self.threads;
			let speed_val = profile.speech_rate.clamp(0.6, 1.6);
			let ends_sentence = sentence
				.trim_end()
				.ends_with(['.', '!', '?', '…']);
			let append_pause = idx + 1 < total || (ends_sentence && sentence.split_whitespace().count() >= 3);

			let samples = tokio::task::spawn_blocking(move || -> Result<Vec<f32>, ProviderError> {
				let style_rows = voice.len() / STYLE_DIM;
				let style_idx = (token_ids.len().saturating_sub(2)).min(style_rows - 1);
				let style_slice = &voice[style_idx * STYLE_DIM..(style_idx + 1) * STYLE_DIM];

				let mut out = {
					let mut guard = session
						.lock()
						.map_err(|_| ProviderError::Runtime("Kokoro session poisoned".into()))?;
					run_kokoro_session(&mut guard, &input_name, &token_ids, style_slice, speed_val)?
				};

				if !waveform_is_valid(&out) {
					warn!(
						tokens = token_ids.len(),
						samples = out.len(),
						has_fallback = fallback_path.is_some(),
						"Kokoro primary inference produced non-finite or silent output, recovering"
					);
					if let Some(fb_path) = fallback_path.as_ref() {
						let mut fb_guard = fallback_session.lock().map_err(|_| {
							ProviderError::Runtime("Kokoro fallback session poisoned".into())
						})?;
						if fb_guard.is_none() {
							let loaded =
								load_session(&ort_env, fb_path, threads, "Kokoro fallback ONNX")?;
							let fb_input = loaded
								.inputs()
								.first()
								.map(|i| i.name().to_string())
								.unwrap_or_else(|| "input_ids".to_string());
							*fb_guard = Some((loaded, fb_input));
						}
						if let Some((fb_sess, fb_input)) = fb_guard.as_mut() {
							out = run_kokoro_session(
								fb_sess,
								fb_input,
								&token_ids,
								style_slice,
								speed_val,
							)?;
						}
					} else {
						for _ in 0..2 {
							let retry = {
								let mut guard = session.lock().map_err(|_| {
									ProviderError::Runtime("Kokoro session poisoned".into())
								})?;
								run_kokoro_session(
									&mut guard,
									&input_name,
									&token_ids,
									style_slice,
									speed_val,
								)?
							};
							if waveform_is_valid(&retry) {
								out = retry;
								break;
							}
						}
					}
				}

				polish_tts_waveform(&mut out, append_pause);
				Ok(out)
			})
			.await
			.map_err(|e| ProviderError::Runtime(format!("Kokoro task error: {e}")))??;

			if cancel.is_cancelled() {
				return Err(ProviderError::Cancelled);
			}
			if audio_tx
				.send(TtsAudioChunk {
					samples_f32: samples,
					sample_rate: SampleRateHz(KOKORO_SAMPLE_RATE_HZ),
				})
				.await
				.is_err()
			{
				return Ok(());
			}
			emitted_chunks += 1;
		}
		if emitted_chunks == 0 {
			return Err(ProviderError::Runtime(
				"no speakable English text for TTS".into(),
			));
		}
		Ok(())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn waveform_validation_rejects_nan_inf_and_silence() {
		assert!(!waveform_is_valid(&[]));
		assert!(!waveform_is_valid(&[0.0; 128]));
		assert!(!waveform_is_valid(&[0.1, f32::NAN, 0.2]));
		assert!(!waveform_is_valid(&[0.1, f32::INFINITY, 0.2]));
		assert!(waveform_is_valid(&[0.0, 0.05, -0.05]));
	}

	#[test]
	fn polish_tts_waveform_sanitizes_non_finite_samples() {
		let mut samples = vec![0.1, f32::NAN, f32::INFINITY, -2.5, 0.2];
		polish_tts_waveform(&mut samples, false);
		assert!(samples.iter().all(|s| s.is_finite() && (-1.0..=1.0).contains(s)));
	}

	#[test]
	fn polish_tts_waveform_levels_quiet_voice_without_clipping() {
		let mut samples: Vec<f32> = (0..4000)
			.map(|i| (2.0 * PI * 220.0 * i as f32 / 24_000.0).sin() * 0.08)
			.collect();
		polish_tts_waveform(&mut samples, true);
		let active_rms = (samples[200..3000].iter().map(|s| s * s).sum::<f32>() / 2800.0).sqrt();
		assert!(
			active_rms > 0.09,
			"quiet voice must be gently lifted toward target RMS, got {active_rms:.4}"
		);
		assert!(samples.iter().all(|s| s.abs() <= 0.961));
		assert!(
			samples.len() > 4000,
			"append_breath_pause must append trailing silence"
		);
	}
}
