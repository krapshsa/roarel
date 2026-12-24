use crate::ProviderError;
use ort::environment::Environment;
use ort::session::Session;
use ort::session::builder::GraphOptimizationLevel;
use std::path::Path;
use std::sync::OnceLock;

static ORT_ENV: OnceLock<Environment> = OnceLock::new();

/// Loads `./runtime/bin/onnxruntime.dll` once and returns the shared ORT Environment.
pub fn init_ort_from_dll(dll_path: &Path) -> Result<Environment, ProviderError> {
	if let Some(env) = ORT_ENV.get() {
		return Ok(env.clone());
	}
	if !dll_path.exists() {
		return Err(ProviderError::MissingAsset {
			path: dll_path.display().to_string(),
			hint: "Run scripts/fetch-runtime.ps1 to download onnxruntime.dll into ./runtime/bin/"
				.into(),
		});
	}
	let builder = ort::init_from(dll_path)
		.map_err(|e| ProviderError::Runtime(format!("failed loading onnxruntime.dll: {e}")))?;
	let env = builder
		.with_name("roarel")
		.build()
		.map_err(|e| ProviderError::Runtime(format!("failed building ORT environment: {e}")))?;
	let _ = ORT_ENV.set(env.clone());
	Ok(env)
}

pub(crate) fn load_session(
	env: &Environment,
	model_path: &Path,
	threads: usize,
	label: &str,
) -> Result<Session, ProviderError> {
	Session::builder(env)
		.map_err(|e| ProviderError::Runtime(format!("{label} builder failed: {e}")))?
		.with_optimization_level(GraphOptimizationLevel::Level3)
		.map_err(|e| ProviderError::Runtime(format!("{label} opt failed: {e}")))?
		.with_intra_threads(threads)
		.map_err(|e| ProviderError::Runtime(format!("{label} threads failed: {e}")))?
		.commit_from_file(model_path)
		.map_err(|e| ProviderError::Runtime(format!("failed loading {label}: {e}")))
}
