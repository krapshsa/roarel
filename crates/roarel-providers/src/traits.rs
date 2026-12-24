use crate::ProviderError;
use async_trait::async_trait;
use roarel_domain::config::TargetAccent;
use roarel_domain::models::{LearnerProfile, Millis, SampleRateHz, WordTiming};
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsrMode {
	Clean,
	Verbatim,
}

#[derive(Debug, Clone)]
pub struct AsrOutput {
	pub text: String,
	pub words: Vec<WordTiming>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
	pub role: String,
	pub content: String,
}

#[derive(Debug, Clone)]
pub struct LlmRequest {
	pub messages: Vec<ChatMessage>,
	pub thinking: bool,
	pub json_schema: Option<serde_json::Value>,
	pub max_tokens: u32,
	pub temperature: f32,
	pub input_audio_wav: Option<Vec<u8>>,
}

#[derive(Debug, Clone)]
pub struct TtsAudioChunk {
	pub samples_f32: Vec<f32>,
	pub sample_rate: SampleRateHz,
}

pub trait VadProvider: Send + Sync {
	fn speech_probability(&mut self, frame_16k: &[f32]) -> Result<f32, ProviderError>;
	fn reset(&mut self);
}

pub trait TurnDetectorProvider: Send + Sync {
	/// Returns probability in 0.0..=1.0 that the user's utterance is semantically complete.
	fn end_of_turn_probability(&self, audio_16k: &[f32]) -> Result<f32, ProviderError>;
}

#[async_trait]
pub trait AsrProvider: Send + Sync {
	fn name(&self) -> &'static str;
	async fn transcribe(
		&self,
		samples_i16: &[i16],
		sample_rate: SampleRateHz,
		mode: AsrMode,
	) -> Result<AsrOutput, ProviderError>;
}

#[async_trait]
pub trait LlmProvider: Send + Sync {
	fn name(&self) -> &'static str;
	fn supports_native_audio(&self) -> bool {
		false
	}
	async fn stream_chat(
		&self,
		request: LlmRequest,
		token_tx: mpsc::Sender<String>,
		cancel: CancellationToken,
	) -> Result<String, ProviderError>;

	async fn complete_json(
		&self,
		request: LlmRequest,
		cancel: CancellationToken,
	) -> Result<String, ProviderError>;
}

#[async_trait]
pub trait TtsProvider: Send + Sync {
	fn name(&self) -> &'static str;
	fn disable_primary(&self) {}
	async fn warmup(&self) -> Result<(), ProviderError> {
		Ok(())
	}
	async fn synthesize_stream(
		&self,
		text: &str,
		profile: &LearnerProfile,
		audio_tx: mpsc::Sender<TtsAudioChunk>,
		cancel: CancellationToken,
	) -> Result<(), ProviderError>;
}

#[async_trait]
pub trait PitchProvider: Send + Sync {
	async fn extract_f0_hz(
		&self,
		samples_i16: &[i16],
		sample_rate: SampleRateHz,
	) -> Result<Vec<(Millis, Option<f32>)>, ProviderError>;
}

#[async_trait]
pub trait PronunciationProvider: Send + Sync {
	async fn score_words(
		&self,
		samples_i16: &[i16],
		sample_rate: SampleRateHz,
		transcript: &str,
		accent: TargetAccent,
	) -> Result<Vec<WordTiming>, ProviderError>;
}
