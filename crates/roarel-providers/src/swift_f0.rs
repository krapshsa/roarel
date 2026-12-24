use crate::ProviderError;
use crate::ort_init::load_session;
use crate::traits::PitchProvider;
use async_trait::async_trait;
use roarel_domain::models::{Millis, SampleRateHz};
use ndarray::Array2;
use ort::environment::Environment;
use ort::session::Session;
use ort::value::Tensor;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// Offline neural monophonic F0 extractor powered by SwiftF0 ONNX (< 0.5 MB, CPU).
pub struct SwiftF0Pitch {
	session: Arc<Mutex<Session>>,
}

impl SwiftF0Pitch {
	pub fn load(model_path: &Path, env: Environment) -> Result<Self, ProviderError> {
		if !model_path.exists() {
			return Err(ProviderError::MissingAsset {
				path: model_path.display().to_string(),
				hint: "Run scripts/fetch-models.ps1 to download swiftf0.onnx into ./models/prosody/"
					.into(),
			});
		}
		let session = load_session(&env, model_path, 2, "SwiftF0 ONNX")?;
		Ok(Self {
			session: Arc::new(Mutex::new(session)),
		})
	}
}

#[async_trait]
impl PitchProvider for SwiftF0Pitch {
	async fn extract_f0_hz(
		&self,
		samples_i16: &[i16],
		sample_rate: SampleRateHz,
	) -> Result<Vec<(Millis, Option<f32>)>, ProviderError> {
		if samples_i16.is_empty() {
			return Ok(Vec::new());
		}
		let mut audio_f32: Vec<f32> = samples_i16.iter().map(|&s| s as f32 / 32768.0).collect();
		if sample_rate.0 != 16_000 && sample_rate.0 > 0 {
			let ratio = sample_rate.0 as f64 / 16_000.0;
			let out_len = ((audio_f32.len() as f64) / ratio).round().max(1.0) as usize;
			let mut resampled = Vec::with_capacity(out_len);
			for i in 0..out_len {
				let idx = (i as f64 * ratio).floor() as usize;
				resampled.push(audio_f32[idx.min(audio_f32.len() - 1)]);
			}
			audio_f32 = resampled;
		}
		let duration_ms = ((audio_f32.len() as u64) * 1000 / 16_000).max(1) as u32;
		let session = Arc::clone(&self.session);

		tokio::task::spawn_blocking(move || -> Result<Vec<(Millis, Option<f32>)>, ProviderError> {
			let arr = Array2::from_shape_vec((1, audio_f32.len()), audio_f32)
				.map_err(|e| ProviderError::Runtime(e.to_string()))?;
			let tensor = Tensor::from_array(arr)
				.map_err(|e| ProviderError::Runtime(e.to_string()))?;
			let mut guard = session
				.lock()
				.map_err(|_| ProviderError::Runtime("SwiftF0 session poisoned".into()))?;
			let input_name = guard
				.inputs()
				.first()
				.map(|i| i.name().to_string())
				.unwrap_or_else(|| "input_audio".to_string());
			let outputs = guard
				.run(ort::inputs![input_name.as_str() => tensor])
				.map_err(|e| ProviderError::Runtime(format!("SwiftF0 inference failed: {e}")))?;

			let (_, pitch_hz) = outputs[0]
				.try_extract_tensor::<f32>()
				.map_err(|e| ProviderError::Runtime(format!("SwiftF0 pitch extract failed: {e}")))?;
			let conf_opt: Option<Vec<f32>> = if outputs.len() >= 2 {
				outputs[1]
					.try_extract_tensor::<f32>()
					.ok()
					.map(|(_, d)| d.to_vec())
			} else {
				None
			};

			let n = pitch_hz.len().max(1);
			let step_ms = duration_ms as f32 / n as f32;
			let mut contour = Vec::with_capacity(n);
			for (i, &hz) in pitch_hz.iter().enumerate() {
				let conf = conf_opt
					.as_ref()
					.and_then(|c| c.get(i).copied())
					.unwrap_or(1.0);
				let voiced = if conf >= 0.5 && hz.is_finite() && (55.0..=650.0).contains(&hz) {
					Some(hz)
				} else {
					None
				};
				contour.push((Millis((i as f32 * step_ms).round() as u32), voiced));
			}
			Ok(contour)
		})
		.await
		.map_err(|e| ProviderError::Runtime(format!("SwiftF0 task error: {e}")))?
	}
}
