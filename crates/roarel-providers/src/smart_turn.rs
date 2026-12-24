use crate::ProviderError;
use crate::cohere_asr::create_slaney_mel_filterbank;
use crate::ort_init::load_session;
use crate::traits::TurnDetectorProvider;
use ndarray::{Array2, Array3};
use ort::environment::Environment;
use ort::session::Session;
use ort::value::TensorRef;
use realfft::RealToComplex;
use std::f32::consts::PI;
use std::path::Path;
use std::sync::{Arc, Mutex};

const SMART_TURN_SAMPLE_RATE: usize = 16_000;
const SMART_TURN_MAX_SAMPLES: usize = 8 * SMART_TURN_SAMPLE_RATE;
const WHISPER_N_FFT: usize = 400;
const WHISPER_HOP: usize = 160;
const WHISPER_N_MELS: usize = 80;
const WHISPER_FRAMES: usize = 800;

/// Audio-native semantic End-of-Turn detector powered by Pipecat Smart Turn v3.2 CPU ONNX (8.3 MB).
/// Analyzes the last 8 seconds of 16 kHz audio via an 80-bin Whisper log-mel spectrogram.
pub struct SmartTurnV3Detector {
	session: Arc<Mutex<Session>>,
	mel_basis: Array2<f32>,
	fft_plan: Arc<dyn RealToComplex<f32>>,
}

impl SmartTurnV3Detector {
	pub fn load(model_path: &Path, env: Environment) -> Result<Self, ProviderError> {
		if !model_path.exists() {
			return Err(ProviderError::MissingAsset {
				path: model_path.display().to_string(),
				hint: "Run scripts/fetch-models.ps1 to download smart-turn-v3.2-cpu.onnx.".into(),
			});
		}
		let session = load_session(&env, model_path, 2, "Smart Turn v3.2")?;

		let mel_basis =
			create_slaney_mel_filterbank(WHISPER_N_FFT, WHISPER_N_MELS, SMART_TURN_SAMPLE_RATE);
		let mut planner = realfft::RealFftPlanner::<f32>::new();
		let fft_plan = planner.plan_fft_forward(WHISPER_N_FFT);

		Ok(Self {
			session: Arc::new(Mutex::new(session)),
			mel_basis,
			fft_plan,
		})
	}

	fn compute_whisper_log_mel(&self, audio_16k: &[f32]) -> Result<Array3<f32>, ProviderError> {
		// Left-pad with zeros at the start so the latest speech is right-aligned at the 8s window end,
		// matching Pipecat Smart Turn v3's WhisperFeatureExtractor truncation convention.
		let mut buf = vec![0.0f32; SMART_TURN_MAX_SAMPLES];
		let take = audio_16k.len().min(SMART_TURN_MAX_SAMPLES);
		let src_start = audio_16k.len() - take;
		let dst_start = SMART_TURN_MAX_SAMPLES - take;
		buf[dst_start..].copy_from_slice(&audio_16k[src_start..]);

		let pad = WHISPER_N_FFT / 2;
		let mut padded = vec![0.0f32; pad + SMART_TURN_MAX_SAMPLES + pad];
		padded[pad..pad + SMART_TURN_MAX_SAMPLES].copy_from_slice(&buf);

		let window: Vec<f32> = (0..WHISPER_N_FFT)
			.map(|i| 0.5 - 0.5 * ((2.0 * PI * i as f32) / WHISPER_N_FFT as f32).cos())
			.collect();
		let freq_bins = WHISPER_N_FFT / 2 + 1;
		let mut spec = Array2::<f32>::zeros((freq_bins, WHISPER_FRAMES));
		let mut input = vec![0.0f32; WHISPER_N_FFT];
		let mut output = self.fft_plan.make_output_vec();
		let mut scratch = self.fft_plan.make_scratch_vec();

		for f in 0..WHISPER_FRAMES {
			let start = f * WHISPER_HOP;
			for i in 0..WHISPER_N_FFT {
				input[i] = padded[start + i] * window[i];
			}
			self.fft_plan
				.process_with_scratch(&mut input, &mut output, &mut scratch)
				.map_err(|e| ProviderError::Runtime(format!("Smart Turn FFT error: {e}")))?;
			for k in 0..freq_bins {
				spec[[k, f]] = output[k].norm_sqr();
			}
		}

		let mel = self.mel_basis.dot(&spec);
		let mut log_mel = Array3::<f32>::zeros((1, WHISPER_N_MELS, WHISPER_FRAMES));
		let mut max_val = f32::NEG_INFINITY;
		for m in 0..WHISPER_N_MELS {
			for t in 0..WHISPER_FRAMES {
				let v = mel[[m, t]].max(1e-10).log10();
				log_mel[[0, m, t]] = v;
				if v > max_val {
					max_val = v;
				}
			}
		}
		let floor_val = max_val - 8.0;
		for v in log_mel.iter_mut() {
			*v = (v.max(floor_val) + 4.0) / 4.0;
		}
		Ok(log_mel)
	}
}

impl TurnDetectorProvider for SmartTurnV3Detector {
	fn end_of_turn_probability(&self, audio_16k: &[f32]) -> Result<f32, ProviderError> {
		if audio_16k.len() < 1600 {
			return Ok(0.0);
		}
		let features = self.compute_whisper_log_mel(audio_16k)?;
		let feat_ref = TensorRef::<f32>::from_array_view(features.view())
			.map_err(|e| ProviderError::Runtime(e.to_string()))?;
		let mut guard = self
			.session
			.lock()
			.map_err(|_| ProviderError::Runtime("Smart Turn session poisoned".into()))?;
		let outputs = guard
			.run(ort::inputs!["input_features" => feat_ref])
			.map_err(|e| ProviderError::Runtime(format!("Smart Turn inference failed: {e}")))?;
		let (_, data) = outputs[0]
			.try_extract_tensor::<f32>()
			.map_err(|e| ProviderError::Runtime(e.to_string()))?;
		let raw = data.first().copied().unwrap_or(0.0);
		// Smart Turn v3 ONNX outputs a probability in [0, 1] (or logit outside [0, 1]); handle both safely.
		let prob = if (0.0..=1.0).contains(&raw) {
			raw
		} else {
			1.0 / (1.0 + (-raw).exp())
		};
		Ok(prob)
	}
}
