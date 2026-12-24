use crate::ProviderError;
use crate::ort_init::load_session;
use crate::traits::{AsrMode, AsrOutput, AsrProvider};
use async_trait::async_trait;
use roarel_domain::models::SampleRateHz;
use ndarray::{Array2, Array3, Array4, Axis};
use ort::environment::Environment;
use ort::session::{Session, SessionInputValue};
use ort::value::TensorRef;
use realfft::RealToComplex;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::f32::consts::PI;
use std::path::Path;
use std::sync::{Arc, Mutex};

const N_MELS: usize = 128;
const N_FFT: usize = 512;
const HOP_LENGTH: usize = 160;
const WIN_LENGTH: usize = 400;
const PREEMPHASIS: f32 = 0.97;
const SAMPLE_RATE: usize = 16_000;
const MAX_DECODE_TOKENS: usize = 256;

struct CohereTokens {
	decoder_start: i64,
	startofcontext: i64,
	sot: i64,
	eos: i64,
	pnc: i64,
	verbatim: i64,
	clean: i64,
	lang_en: i64,
}

struct CacheLayout {
	layers: usize,
	self_heads: usize,
	cross_heads: usize,
	head_dim: usize,
	has_position_ids: bool,
}

struct CohereEngine {
	encoder: Session,
	decoder: Session,
	tokenizer: CohereVocab,
	tokens: CohereTokens,
	layout: CacheLayout,
	mel_basis: Array2<f32>,
	fft_plan: Arc<dyn RealToComplex<f32>>,
}

#[derive(Deserialize)]
struct RawTokenizerJson {
	#[serde(default)]
	added_tokens: Vec<RawAddedToken>,
	model: RawTokenizerModel,
}

#[derive(Deserialize)]
struct RawAddedToken {
	id: u32,
	content: String,
	#[serde(default)]
	special: bool,
}

#[derive(Deserialize)]
struct RawTokenizerModel {
	vocab: HashMap<String, u32>,
}

struct CohereVocab {
	token_to_id: HashMap<String, u32>,
	id_to_token: HashMap<u32, String>,
	special_ids: HashSet<u32>,
}

impl CohereVocab {
	fn from_file(path: &Path) -> Result<Self, ProviderError> {
		let bytes = std::fs::read(path)?;
		Self::from_json_bytes(&bytes)
	}

	fn from_json_bytes(bytes: &[u8]) -> Result<Self, ProviderError> {
		let raw: RawTokenizerJson = serde_json::from_slice(bytes)
			.map_err(|e| ProviderError::Runtime(format!("failed parsing Cohere tokenizer: {e}")))?;
		let mut token_to_id = raw.model.vocab;
		let mut id_to_token = HashMap::with_capacity(token_to_id.len());
		for (tok, &id) in &token_to_id {
			id_to_token.insert(id, tok.clone());
		}
		let mut special_ids = HashSet::new();
		for added in raw.added_tokens {
			if added.special {
				special_ids.insert(added.id);
			}
			id_to_token.insert(added.id, added.content.clone());
			token_to_id.insert(added.content, added.id);
		}
		Ok(Self {
			token_to_id,
			id_to_token,
			special_ids,
		})
	}

	fn token_to_id(&self, token: &str) -> Option<u32> {
		self.token_to_id.get(token).copied()
	}

	fn decode(&self, ids: &[u32], skip_special_tokens: bool) -> String {
		let mut out = String::new();
		let mut byte_buf = Vec::<u8>::new();
		for &id in ids {
			if skip_special_tokens && self.special_ids.contains(&id) {
				continue;
			}
			let Some(tok) = self.id_to_token.get(&id) else {
				continue;
			};
			if let Some(byte) = parse_byte_fallback_token(tok) {
				byte_buf.push(byte);
				continue;
			}
			if !byte_buf.is_empty() {
				out.push_str(&String::from_utf8_lossy(&byte_buf));
				byte_buf.clear();
			}
			out.push_str(&tok.replace('\u{2581}', " "));
		}
		if !byte_buf.is_empty() {
			out.push_str(&String::from_utf8_lossy(&byte_buf));
		}
		out.strip_prefix(' ').unwrap_or(&out).to_string()
	}
}

fn parse_byte_fallback_token(token: &str) -> Option<u8> {
	let hex = token.strip_prefix("<0x")?.strip_suffix('>')?;
	if hex.len() != 2 {
		return None;
	}
	u8::from_str_radix(hex, 16).ok()
}

/// Offline Cohere Transcribe 2.0 Nano (450M) ONNX ASR on CPU.
/// Compatible with `onnx-community/cohere-transcribe-2.0-nano-ONNX` (and position_ids exports),
/// natively supporting Clean (Fast Path) and Verbatim (Slow Path) English transcription.
pub struct CohereTranscribeAsr {
	engine: Arc<Mutex<CohereEngine>>,
}

impl CohereTranscribeAsr {
	pub fn load(model_dir: &Path, env: Environment, threads: usize) -> Result<Self, ProviderError> {
		let tok_path = model_dir.join("tokenizer.json");
		let enc_path = model_dir.join("encoder_model.onnx");
		let dec_path = model_dir.join("decoder_model_merged.onnx");

		for p in [&tok_path, &enc_path, &dec_path] {
			if !p.exists() {
				return Err(ProviderError::MissingAsset {
					path: p.display().to_string(),
					hint: "Run scripts/fetch-models.ps1 to download Cohere Transcribe 2.0 Nano ONNX files."
						.into(),
				});
			}
		}

		let tokenizer = CohereVocab::from_file(&tok_path)?;

		let req_tok = |lit: &str| -> Result<i64, ProviderError> {
			tokenizer
				.token_to_id(lit)
				.map(|id| id as i64)
				.ok_or_else(|| ProviderError::Runtime(format!("missing Cohere token '{lit}'")))
		};
		let tokens = CohereTokens {
			decoder_start: req_tok("\u{2581}")?,
			startofcontext: req_tok("<|startofcontext|>")?,
			sot: req_tok("<|startoftranscript|>")?,
			eos: req_tok("<|endoftext|>")?,
			pnc: req_tok("<|pnc|>")?,
			verbatim: req_tok("<|verbatim|>")?,
			clean: req_tok("<|clean|>")?,
			lang_en: req_tok("<|en|>")?,
		};

		let encoder = load_session(&env, &enc_path, threads, "Cohere encoder")?;
		let decoder = load_session(&env, &dec_path, threads, "Cohere decoder")?;

		let layout = inspect_cache_layout(&decoder)?;
		let mel_basis = create_slaney_mel_filterbank(N_FFT, N_MELS, SAMPLE_RATE);
		let mut planner = realfft::RealFftPlanner::<f32>::new();
		let fft_plan = planner.plan_fft_forward(N_FFT);

		Ok(Self {
			engine: Arc::new(Mutex::new(CohereEngine {
				encoder,
				decoder,
				tokenizer,
				tokens,
				layout,
				mel_basis,
				fft_plan,
			})),
		})
	}
}

fn inspect_cache_layout(decoder: &Session) -> Result<CacheLayout, ProviderError> {
	let mut layers = 0usize;
	let mut self_heads = 4usize;
	let mut cross_heads = 8usize;
	let mut head_dim = 128usize;
	let mut has_position_ids = false;

	for inp in decoder.inputs() {
		let name = inp.name();
		if name == "position_ids" {
			has_position_ids = true;
		}
		if let Some(rest) = name.strip_prefix("past_key_values.") {
			let mut parts = rest.split('.');
			if let (Some(idx_s), Some(kind), Some(kv)) = (parts.next(), parts.next(), parts.next()) {
				if let Ok(idx) = idx_s.parse::<usize>() {
					layers = layers.max(idx + 1);
				}
				if kv == "key"
					&& let Some(shape) = inp.dtype().tensor_shape()
				{
					let dims = shape.as_ref();
					if dims.len() == 4 {
						if kind == "decoder" && dims[1] > 0 {
							self_heads = dims[1] as usize;
						} else if kind == "encoder" && dims[1] > 0 {
							cross_heads = dims[1] as usize;
						}
						if dims[3] > 0 {
							head_dim = dims[3] as usize;
						}
					}
				}
			}
		}
	}
	if layers == 0 {
		return Err(ProviderError::Runtime(
			"could not determine Cohere decoder KV cache layers".into(),
		));
	}
	Ok(CacheLayout {
		layers,
		self_heads,
		cross_heads,
		head_dim,
		has_position_ids,
	})
}

const MIN_SPEECH_PEAK: f32 = 5e-4;
const MIN_SPEECH_RMS: f32 = 1e-4;

fn trim_repetition_loop(generated: &mut Vec<u32>) -> bool {
	let len = generated.len();
	if len >= 6 {
		let last = generated[len - 1];
		if generated[len - 6..].iter().all(|&t| t == last) {
			generated.truncate(len - 5);
			return true;
		}
	}
	for ngram in 2..=8 {
		let needed = ngram * 4;
		if len >= needed {
			let base = &generated[len - ngram..];
			let repeated = (1..4).all(|k| {
				let start = len - (k + 1) * ngram;
				&generated[start..start + ngram] == base
			});
			if repeated {
				generated.truncate(len - ngram * 3);
				return true;
			}
		}
	}
	false
}

fn audio_is_effectively_silent(audio_16k: &[f32]) -> bool {
	if audio_16k.len() < WIN_LENGTH {
		return true;
	}
	let mut peak = 0.0f32;
	let mut sum_sq = 0.0f64;
	let mut count = 0usize;
	for &s in audio_16k {
		if !s.is_finite() {
			continue;
		}
		let a = s.abs();
		if a > peak {
			peak = a;
		}
		sum_sq += (s as f64) * (s as f64);
		count += 1;
	}
	if count == 0 {
		return true;
	}
	let rms = (sum_sq / count as f64).sqrt() as f32;
	peak < MIN_SPEECH_PEAK && rms < MIN_SPEECH_RMS
}

impl CohereEngine {
	fn transcribe_16k(&mut self, audio_16k: &[f32], mode: AsrMode) -> Result<String, ProviderError> {
		if audio_is_effectively_silent(audio_16k) {
			return Ok(String::new());
		}

		let features = extract_log_mel_features(audio_16k, &self.mel_basis, &self.fft_plan)?;
		let feat_ref = TensorRef::<f32>::from_array_view(features.view())
			.map_err(|e| ProviderError::Runtime(e.to_string()))?;
		let enc_outputs = self
			.encoder
			.run(ort::inputs!["input_features" => feat_ref])
			.map_err(|e| ProviderError::Runtime(format!("Cohere encoder run failed: {e}")))?;

		let (enc_shape, enc_data) = enc_outputs["last_hidden_state"]
			.try_extract_tensor::<f32>()
			.map_err(|e| ProviderError::Runtime(e.to_string()))?;
		let ed = enc_shape.as_ref();
		let encoder_hidden = Array3::from_shape_vec(
			(ed[0] as usize, ed[1] as usize, ed[2] as usize),
			enc_data.to_vec(),
		)
		.map_err(|e| ProviderError::Runtime(e.to_string()))?;

		let mode_tok = match mode {
			AsrMode::Clean => self.tokens.clean,
			AsrMode::Verbatim => self.tokens.verbatim,
		};
		let prompt = vec![
			self.tokens.decoder_start,
			self.tokens.startofcontext,
			self.tokens.sot,
			self.tokens.pnc,
			mode_tok,
			self.tokens.lang_en,
		];

		let layers = self.layout.layers;
		let mut dec_k: Vec<Array4<f32>> = (0..layers)
			.map(|_| Array4::zeros((1, self.layout.self_heads, 0, self.layout.head_dim)))
			.collect();
		let mut dec_v: Vec<Array4<f32>> = (0..layers)
			.map(|_| Array4::zeros((1, self.layout.self_heads, 0, self.layout.head_dim)))
			.collect();
		let mut enc_k: Vec<Array4<f32>> = (0..layers)
			.map(|_| Array4::zeros((1, self.layout.cross_heads, 0, self.layout.head_dim)))
			.collect();
		let mut enc_v: Vec<Array4<f32>> = (0..layers)
			.map(|_| Array4::zeros((1, self.layout.cross_heads, 0, self.layout.head_dim)))
			.collect();

		let empty_hidden = Array3::<f32>::zeros((1, 0, encoder_hidden.shape()[2]));
		let mut generated: Vec<u32> = Vec::new();
		let mut step_tokens = prompt;

		for step in 0..MAX_DECODE_TOKENS {
			let seq_len = step_tokens.len();
			let past_len = dec_k[0].shape()[2];
			let token_arr = Array2::from_shape_vec((1, seq_len), step_tokens.clone())
				.map_err(|e| ProviderError::Runtime(e.to_string()))?;
			let pos_arr = Array2::from_shape_vec(
				(1, seq_len),
				(past_len..past_len + seq_len).map(|i| i as i64).collect(),
			)
			.map_err(|e| ProviderError::Runtime(e.to_string()))?;

			let hidden_view = if step == 0 {
				encoder_hidden.view()
			} else {
				empty_hidden.view()
			};

			let mut inputs: Vec<(String, SessionInputValue)> = Vec::with_capacity(3 + layers * 4);
			inputs.push((
				"input_ids".into(),
				TensorRef::from_array_view(token_arr.view())
					.map_err(|e| ProviderError::Runtime(e.to_string()))?
					.into(),
			));
			if self.layout.has_position_ids {
				inputs.push((
					"position_ids".into(),
					TensorRef::from_array_view(pos_arr.view())
						.map_err(|e| ProviderError::Runtime(e.to_string()))?
						.into(),
				));
			}
			inputs.push((
				"encoder_hidden_states".into(),
				TensorRef::from_array_view(hidden_view)
					.map_err(|e| ProviderError::Runtime(e.to_string()))?
					.into(),
			));

			for l in 0..layers {
				inputs.push((
					format!("past_key_values.{l}.decoder.key"),
					TensorRef::from_array_view(dec_k[l].view())
						.map_err(|e| ProviderError::Runtime(e.to_string()))?
						.into(),
				));
				inputs.push((
					format!("past_key_values.{l}.decoder.value"),
					TensorRef::from_array_view(dec_v[l].view())
						.map_err(|e| ProviderError::Runtime(e.to_string()))?
						.into(),
				));
				inputs.push((
					format!("past_key_values.{l}.encoder.key"),
					TensorRef::from_array_view(enc_k[l].view())
						.map_err(|e| ProviderError::Runtime(e.to_string()))?
						.into(),
				));
				inputs.push((
					format!("past_key_values.{l}.encoder.value"),
					TensorRef::from_array_view(enc_v[l].view())
						.map_err(|e| ProviderError::Runtime(e.to_string()))?
						.into(),
				));
			}

			let outputs = self
				.decoder
				.run(inputs)
				.map_err(|e| ProviderError::Runtime(format!("Cohere decoder step {step} failed: {e}")))?;

			let (l_shape, l_data) = outputs["logits"]
				.try_extract_tensor::<f32>()
				.map_err(|e| ProviderError::Runtime(e.to_string()))?;
			let ld = l_shape.as_ref();
			let vocab = ld[2] as usize;
			let last_pos = (ld[1] as usize).saturating_sub(1);
			let last_logits = &l_data[last_pos * vocab..(last_pos + 1) * vocab];

			let mut best_id = 0usize;
			let mut best_val = f32::NEG_INFINITY;
			for (id, &v) in last_logits.iter().enumerate() {
				if v > best_val {
					best_val = v;
					best_id = id;
				}
			}

			if best_id as i64 == self.tokens.eos {
				break;
			}
			generated.push(best_id as u32);
			if trim_repetition_loop(&mut generated) {
				break;
			}
			step_tokens = vec![best_id as i64];

			for l in 0..layers {
				dec_k[l] = extract_4d(&outputs[format!("present.{l}.decoder.key").as_str()])?;
				dec_v[l] = extract_4d(&outputs[format!("present.{l}.decoder.value").as_str()])?;
				if step == 0 {
					let ek = extract_4d(&outputs[format!("present.{l}.encoder.key").as_str()])?;
					let ev = extract_4d(&outputs[format!("present.{l}.encoder.value").as_str()])?;
					if ek.shape()[2] > 0 {
						enc_k[l] = ek;
						enc_v[l] = ev;
					}
				}
			}
		}

		let text = self.tokenizer.decode(&generated, true);
		Ok(text.trim().to_string())
	}
}

fn extract_4d(val: &ort::value::DynValue) -> Result<Array4<f32>, ProviderError> {
	let (shape, data) = val
		.try_extract_tensor::<f32>()
		.map_err(|e| ProviderError::Runtime(e.to_string()))?;
	let d = shape.as_ref();
	Array4::from_shape_vec(
		(d[0] as usize, d[1] as usize, d[2] as usize, d[3] as usize),
		data.to_vec(),
	)
	.map_err(|e| ProviderError::Runtime(e.to_string()))
}

fn extract_log_mel_features(
	audio: &[f32],
	mel_basis: &Array2<f32>,
	fft_plan: &Arc<dyn RealToComplex<f32>>,
) -> Result<Array3<f32>, ProviderError> {
	let mut pre = Vec::with_capacity(audio.len());
	pre.push(audio[0]);
	for i in 1..audio.len() {
		pre.push(audio[i] - PREEMPHASIS * audio[i - 1]);
	}

	let pad = N_FFT / 2;
	let mut padded = vec![0.0f32; pad];
	padded.extend_from_slice(&pre);
	padded.resize(padded.len() + pad, 0.0);

	let window: Vec<f32> = (0..WIN_LENGTH)
		.map(|i| 0.5 - 0.5 * ((2.0 * PI * i as f32) / (WIN_LENGTH as f32 - 1.0)).cos())
		.collect();
	let num_frames = (pre.len() / HOP_LENGTH).max(1);
	let freq_bins = N_FFT / 2 + 1;
	let window_offset = (N_FFT - WIN_LENGTH) / 2;

	let mut spec = Array2::<f32>::zeros((freq_bins, num_frames));
	let mut input = vec![0.0f32; N_FFT];
	let mut output = fft_plan.make_output_vec();
	let mut scratch = fft_plan.make_scratch_vec();

	for f in 0..num_frames {
		let start = f * HOP_LENGTH;
		input.fill(0.0);
		for i in 0..WIN_LENGTH {
			if let Some(&s) = padded.get(start + window_offset + i) {
				input[window_offset + i] = s * window[i];
			}
		}
		fft_plan
			.process_with_scratch(&mut input, &mut output, &mut scratch)
			.map_err(|e| ProviderError::Runtime(format!("FFT error: {e}")))?;
		for k in 0..freq_bins {
			spec[[k, f]] = output[k].norm_sqr();
		}
	}

	let log_guard = 2.0f32.powi(-24);
	let mut mel = mel_basis.dot(&spec).mapv(|x| (x + log_guard).ln()).t().to_owned();

	// Per-feature normalization (mean=0, std=1 with Bessel N-1 correction, matching NeMo/Cohere).
	let frames = mel.shape()[0];
	let feats = mel.shape()[1];
	if frames > 1 {
		for feat in 0..feats {
			let mut sum = 0.0f64;
			for t in 0..frames {
				sum += mel[[t, feat]] as f64;
			}
			let mean = sum / frames as f64;
			let mut var_sum = 0.0f64;
			for t in 0..frames {
				let d = mel[[t, feat]] as f64 - mean;
				var_sum += d * d;
			}
			let std = (var_sum / (frames - 1) as f64).sqrt() + 1e-5;
			for t in 0..frames {
				mel[[t, feat]] = ((mel[[t, feat]] as f64 - mean) / std) as f32;
			}
		}
	}

	Ok(mel.insert_axis(Axis(0)).as_standard_layout().to_owned())
}

pub(crate) fn create_slaney_mel_filterbank(
	n_fft: usize,
	n_mels: usize,
	sample_rate: usize,
) -> Array2<f32> {
	const F_SP: f64 = 200.0 / 3.0;
	const MIN_LOG_HZ: f64 = 1000.0;
	const MIN_LOG_MEL: f64 = MIN_LOG_HZ / F_SP;
	const LOG_STEP: f64 = 0.06875177742094912;

	let hz_to_mel = |hz: f64| {
		if hz < MIN_LOG_HZ {
			hz / F_SP
		} else {
			MIN_LOG_MEL + (hz / MIN_LOG_HZ).ln() / LOG_STEP
		}
	};
	let mel_to_hz = |mel: f64| {
		if mel < MIN_LOG_MEL {
			mel * F_SP
		} else {
			MIN_LOG_HZ * ((mel - MIN_LOG_MEL) * LOG_STEP).exp()
		}
	};

	let freq_bins = n_fft / 2 + 1;
	let mut fb = Array2::<f32>::zeros((n_mels, freq_bins));
	let mel_min = hz_to_mel(0.0);
	let mel_max = hz_to_mel(sample_rate as f64 / 2.0);
	let mel_points: Vec<f64> = (0..=n_mels + 1)
		.map(|i| mel_to_hz(mel_min + (mel_max - mel_min) * i as f64 / (n_mels + 1) as f64))
		.collect();
	let fft_freqs: Vec<f64> = (0..freq_bins)
		.map(|i| i as f64 * sample_rate as f64 / n_fft as f64)
		.collect();
	let fdiff: Vec<f64> = mel_points.windows(2).map(|w| w[1] - w[0]).collect();

	for i in 0..n_mels {
		let enorm = 2.0 / (mel_points[i + 2] - mel_points[i]);
		for (k, &freq) in fft_freqs.iter().enumerate() {
			let lower = (freq - mel_points[i]) / fdiff[i];
			let upper = (mel_points[i + 2] - freq) / fdiff[i + 1];
			fb[[i, k]] = (0.0f64.max(lower.min(upper)) * enorm) as f32;
		}
	}
	fb
}

#[async_trait]
impl AsrProvider for CohereTranscribeAsr {
	fn name(&self) -> &'static str {
		"cohere_transcribe_2_nano_onnx"
	}

	async fn transcribe(
		&self,
		samples_i16: &[i16],
		sample_rate: SampleRateHz,
		mode: AsrMode,
	) -> Result<AsrOutput, ProviderError> {
		let mut audio_f32: Vec<f32> = samples_i16.iter().map(|&s| s as f32 / 32768.0).collect();
		if sample_rate.0 != 16_000 && sample_rate.0 > 0 {
			let ratio = sample_rate.0 as f64 / 16_000.0;
			let out_len = ((audio_f32.len() as f64) / ratio).round().max(1.0) as usize;
			let mut resampled = Vec::with_capacity(out_len);
			for i in 0..out_len {
				let pos = i as f64 * ratio;
				let idx = pos.floor() as usize;
				let frac = (pos - idx as f64) as f32;
				let s0 = audio_f32[idx.min(audio_f32.len() - 1)];
				let s1 = audio_f32[(idx + 1).min(audio_f32.len() - 1)];
				resampled.push(s0 + (s1 - s0) * frac);
			}
			audio_f32 = resampled;
		}

		let engine = Arc::clone(&self.engine);
		let text = tokio::task::spawn_blocking(move || {
			let mut guard = engine
				.lock()
				.map_err(|_| ProviderError::Runtime("Cohere ASR mutex poisoned".into()))?;
			guard.transcribe_16k(&audio_f32, mode)
		})
		.await
		.map_err(|e| ProviderError::Runtime(format!("Cohere ASR task error: {e}")))??;

		Ok(AsrOutput {
			text,
			words: Vec::new(),
		})
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn decodes_sentencepiece_byte_fallback_and_skips_special_tokens() {
		let json = br#"{
			"added_tokens": [
				{ "id": 1, "content": "<|startoftranscript|>", "special": true },
				{ "id": 2, "content": "<|endoftext|>", "special": true }
			],
			"model": {
				"vocab": {
					"<|startoftranscript|>": 1,
					"<|endoftext|>": 2,
					"\u2581Hello": 10,
					"\u2581caf": 11,
					"<0xC3>": 12,
					"<0xA9>": 13,
					"!": 14
				}
			}
		}"#;
		let vocab = CohereVocab::from_json_bytes(json).expect("parse tokenizer json");
		assert_eq!(vocab.token_to_id("<|startoftranscript|>"), Some(1));
		assert_eq!(vocab.decode(&[1, 10, 11, 12, 13, 14, 2], true), "Hello caf\u{00E9}!");
	}

	#[test]
	fn loads_local_cohere_tokenizer_if_present() {
		let path = Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("..")
			.join("..")
			.join("models/asr/cohere-transcribe-2.0-nano/tokenizer.json");
		if !path.exists() {
			return;
		}
		let vocab = CohereVocab::from_file(&path).expect("load real Cohere tokenizer");
		for lit in [
			"\u{2581}",
			"<|startofcontext|>",
			"<|startoftranscript|>",
			"<|endoftext|>",
			"<|pnc|>",
			"<|verbatim|>",
			"<|clean|>",
			"<|en|>",
		] {
			assert!(vocab.token_to_id(lit).is_some(), "missing token {lit}");
		}
		let hello = vocab.token_to_id("\u{2581}Hello").expect("Hello token");
		let world = vocab.token_to_id("\u{2581}world").expect("world token");
		let sot = vocab.token_to_id("<|startoftranscript|>").unwrap();
		assert_eq!(vocab.decode(&[sot, hello, world], true), "Hello world");
	}

	#[test]
	fn silence_gate_rejects_digital_silence_and_keeps_quiet_speech() {
		assert!(audio_is_effectively_silent(&[]));
		assert!(audio_is_effectively_silent(&vec![0.0; 16_000]));
		assert!(audio_is_effectively_silent(&vec![f32::NAN; 16_000]));
		assert!(audio_is_effectively_silent(&vec![1e-5; 16_000]));

		let quiet_speech: Vec<f32> = (0..16_000)
			.map(|i| (2.0 * PI * 200.0 * i as f32 / 16_000.0).sin() * 0.005)
			.collect();
		assert!(!audio_is_effectively_silent(&quiet_speech));
	}

	#[test]
	fn repetition_loop_guard_trims_hallucinations_and_keeps_normal_repeats() {
		let mut normal = vec![10, 20, 20, 30];
		assert!(!trim_repetition_loop(&mut normal));
		assert_eq!(normal, vec![10, 20, 20, 30]);

		let mut single = vec![10, 42, 42, 42, 42, 42, 42];
		assert!(trim_repetition_loop(&mut single));
		assert_eq!(single, vec![10, 42]);

		let mut phrase = vec![1, 7, 8, 9, 7, 8, 9, 7, 8, 9, 7, 8, 9];
		assert!(trim_repetition_loop(&mut phrase));
		assert_eq!(phrase, vec![1, 7, 8, 9]);
	}
}
