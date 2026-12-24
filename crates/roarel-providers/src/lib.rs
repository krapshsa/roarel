pub mod assets;
pub mod cohere_asr;
pub mod g2p_en;
pub mod kokoro_tts;
pub mod llama_server;
pub mod llama_tts;
pub mod mms_pronunciation;
pub mod mock;
pub mod ort_init;
pub mod registry;
pub mod silero_vad;
pub mod smart_turn;
pub mod swift_f0;
pub mod traits;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ProviderError {
	#[error("provider not configured or missing offline asset at {path}: {hint}")]
	MissingAsset { path: String, hint: String },
	#[error("HTTP/local server error: {0}")]
	Http(#[from] reqwest::Error),
	#[error("IO error: {0}")]
	Io(#[from] std::io::Error),
	#[error("provider failed: {0}")]
	Runtime(String),
	#[error("operation cancelled (barge-in)")]
	Cancelled,
}
