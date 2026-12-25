pub mod aec;
pub mod engine;
pub mod level;
pub mod resample;
pub mod wav;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AudioError {
	#[error("WAV IO error: {0}")]
	Wav(#[from] hound::Error),
	#[error("filesystem error: {0}")]
	Io(#[from] std::io::Error),
}
