use crate::ProviderError;
use crate::ort_init::load_session;
use crate::traits::VadProvider;
use ndarray::{Array1, Array2, Array3, ArrayD, IxDyn};
use ort::environment::Environment;
use ort::session::Session;
use ort::value::Tensor;
use std::path::Path;

const SILERO_CHUNK_SAMPLES: usize = 512;
const SILERO_CONTEXT_SAMPLES: usize = 64;
const SILERO_SAMPLE_RATE: i64 = 16_000;

/// Real offline neural Voice Activity Detector powered by Silero VAD v5 ONNX (2.1 MB, <0.3ms/frame).
/// Replaces naive RMS energy thresholds in Hands-Free mode to reject keyboard clicks and fan noise.
pub struct SileroVadOnnx {
	session: Session,
	state: Vec<f32>,
	context: Vec<f32>,
	sr_is_scalar: bool,
}

impl SileroVadOnnx {
	pub fn load(model_path: &Path, env: Environment) -> Result<Self, ProviderError> {
		if !model_path.exists() {
			return Err(ProviderError::MissingAsset {
				path: model_path.display().to_string(),
				hint: "Run scripts/fetch-models.ps1 to download Silero VAD v5 ONNX.".into(),
			});
		}

		let session = load_session(&env, model_path, 1, "Silero VAD ONNX")?;

		// Inspect `sr` rank (Silero v5 accepts scalar i64 or 1-element [1] i64 depending on export).
		let sr_is_scalar = session
			.inputs()
			.iter()
			.find(|i| i.name() == "sr")
			.and_then(|i| i.dtype().tensor_shape())
			.map(|shape| shape.is_empty())
			.unwrap_or(true);

		Ok(Self {
			session,
			state: vec![0.0f32; 2 * 128],
			context: vec![0.0f32; SILERO_CONTEXT_SAMPLES],
			sr_is_scalar,
		})
	}
}

impl VadProvider for SileroVadOnnx {
	fn speech_probability(&mut self, frame_16k: &[f32]) -> Result<f32, ProviderError> {
		if frame_16k.is_empty() {
			return Ok(0.0);
		}
		let mut chunk = [0.0f32; SILERO_CHUNK_SAMPLES];
		if frame_16k.len() >= SILERO_CHUNK_SAMPLES {
			let start = frame_16k.len() - SILERO_CHUNK_SAMPLES;
			chunk.copy_from_slice(&frame_16k[start..]);
		} else {
			let offset = SILERO_CHUNK_SAMPLES - frame_16k.len();
			chunk[offset..].copy_from_slice(frame_16k);
		}

		let mut input_buf = Vec::with_capacity(SILERO_CONTEXT_SAMPLES + SILERO_CHUNK_SAMPLES);
		input_buf.extend_from_slice(&self.context);
		input_buf.extend_from_slice(&chunk);
		self.context
			.copy_from_slice(&chunk[SILERO_CHUNK_SAMPLES - SILERO_CONTEXT_SAMPLES..]);

		let input_arr = Array2::from_shape_vec((1, input_buf.len()), input_buf)
			.map_err(|e| ProviderError::Runtime(e.to_string()))?;
		let state_arr = Array3::from_shape_vec((2, 1, 128), self.state.clone())
			.map_err(|e| ProviderError::Runtime(e.to_string()))?;

		let t_input =
			Tensor::from_array(input_arr).map_err(|e| ProviderError::Runtime(e.to_string()))?;
		let t_state =
			Tensor::from_array(state_arr).map_err(|e| ProviderError::Runtime(e.to_string()))?;

		let outputs = if self.sr_is_scalar {
			let sr_arr = ArrayD::from_shape_vec(IxDyn(&[]), vec![SILERO_SAMPLE_RATE])
				.map_err(|e| ProviderError::Runtime(e.to_string()))?;
			let t_sr =
				Tensor::from_array(sr_arr).map_err(|e| ProviderError::Runtime(e.to_string()))?;
			self.session.run(ort::inputs![
				"input" => t_input,
				"state" => t_state,
				"sr" => t_sr,
			])
		} else {
			let sr_arr = Array1::from_vec(vec![SILERO_SAMPLE_RATE]);
			let t_sr =
				Tensor::from_array(sr_arr).map_err(|e| ProviderError::Runtime(e.to_string()))?;
			self.session.run(ort::inputs![
				"input" => t_input,
				"state" => t_state,
				"sr" => t_sr,
			])
		}
		.map_err(|e| ProviderError::Runtime(format!("Silero VAD inference failed: {e}")))?;

		let (_, prob_data) = outputs[0]
			.try_extract_tensor::<f32>()
			.map_err(|e| ProviderError::Runtime(format!("Silero VAD output extract failed: {e}")))?;
		let prob = prob_data.first().copied().unwrap_or(0.0).clamp(0.0, 1.0);

		if outputs.len() >= 2
			&& let Ok((_, next_state)) = outputs[1].try_extract_tensor::<f32>()
			&& next_state.len() == self.state.len()
		{
			self.state.copy_from_slice(next_state);
		}

		Ok(prob)
	}

	fn reset(&mut self) {
		self.state.fill(0.0);
		self.context.fill(0.0);
	}
}
