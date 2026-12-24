use crate::ProviderError;
use crate::traits::{
	AsrMode, AsrOutput, AsrProvider, LlmProvider, LlmRequest, PitchProvider,
	PronunciationProvider, TtsAudioChunk, TtsProvider, TurnDetectorProvider, VadProvider,
};
use async_trait::async_trait;
use roarel_domain::config::TargetAccent;
use roarel_domain::models::{
	LearnerProfile, Millis, PhonemeScore, SampleRateHz, TrafficLight, WordTiming,
};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

pub struct MockVad {
	threshold: f32,
}

impl Default for MockVad {
	fn default() -> Self {
		Self { threshold: 0.015 }
	}
}

impl VadProvider for MockVad {
	fn speech_probability(&mut self, frame_16k: &[f32]) -> Result<f32, ProviderError> {
		if frame_16k.is_empty() {
			return Ok(0.0);
		}
		let rms = (frame_16k.iter().map(|&s| s * s).sum::<f32>() / frame_16k.len() as f32).sqrt();
		Ok((rms / (self.threshold * 2.0)).clamp(0.0, 1.0))
	}

	fn reset(&mut self) {}
}

pub struct SilenceGraceTurnDetector;

impl TurnDetectorProvider for SilenceGraceTurnDetector {
	fn end_of_turn_probability(&self, _audio_16k: &[f32]) -> Result<f32, ProviderError> {
		Ok(0.92)
	}
}

/// Deterministic offline mock ASR for zero-download smoke testing.
/// Indexes strictly by audio content hash so Clean and Verbatim calls for the same WAV always match.
#[derive(Default)]
pub struct MockAsr;

const SAMPLE_UTTERANCES_CLEAN: &[&str] = &[
	"[MOCK] I think I very like working remotely because it saves time.",
	"[MOCK] Actually I want to improve my English speaking for team meetings.",
	"[MOCK] Yesterday I have went to a coffee shop near my office.",
];

const SAMPLE_UTTERANCES_VERBATIM: &[&str] = &[
	"[MOCK] I think... uh... I very like working remotely because it saves time.",
	"[MOCK] Actually, um, I want to improve my English speaking for team meetings.",
	"[MOCK] Yesterday I have went to a coffee shop near my office.",
];

fn audio_sample_index(samples_i16: &[i16]) -> usize {
	let mut h = DefaultHasher::new();
	samples_i16.len().hash(&mut h);
	for &s in samples_i16.iter().step_by(64).take(128) {
		s.hash(&mut h);
	}
	(h.finish() as usize) % SAMPLE_UTTERANCES_CLEAN.len()
}

#[async_trait]
impl AsrProvider for MockAsr {
	fn name(&self) -> &'static str {
		"mock_asr"
	}

	async fn transcribe(
		&self,
		samples_i16: &[i16],
		sample_rate: SampleRateHz,
		mode: AsrMode,
	) -> Result<AsrOutput, ProviderError> {
		let idx = audio_sample_index(samples_i16);
		let text = match mode {
			AsrMode::Clean => SAMPLE_UTTERANCES_CLEAN[idx],
			AsrMode::Verbatim => SAMPLE_UTTERANCES_VERBATIM[idx],
		}
		.to_string();

		let total_ms = ((samples_i16.len() as u64) * 1000 / sample_rate.0.max(1) as u64).max(1200)
			as u32;
		let words = synthesize_word_timings(&text, total_ms);
		Ok(AsrOutput { text, words })
	}
}

pub struct MockLlm;

#[async_trait]
impl LlmProvider for MockLlm {
	fn name(&self) -> &'static str {
		"mock_llm"
	}

	async fn stream_chat(
		&self,
		request: LlmRequest,
		token_tx: mpsc::Sender<String>,
		cancel: CancellationToken,
	) -> Result<String, ProviderError> {
		let last_user = request
			.messages
			.iter()
			.rev()
			.find(|m| m.role == "user")
			.map(|m| m.content.as_str())
			.unwrap_or("");

		let reply = if last_user.to_lowercase().contains("remote") {
			"[MOCK] Working remotely really does cut down on commute stress. What is your favorite part of your home setup?"
		} else if last_user.to_lowercase().contains("meeting") {
			"[MOCK] Team meetings can feel fast at first, especially when people jump in quickly. What part feels trickiest for you right now?"
		} else {
			"[MOCK] That sounds like a solid routine. How did the rest of your afternoon go?"
		};

		let mut accumulated = String::new();
		for word in reply.split_inclusive(' ') {
			if cancel.is_cancelled() {
				return Err(ProviderError::Cancelled);
			}
			accumulated.push_str(word);
			let _ = token_tx.send(word.to_string()).await;
			tokio::time::sleep(std::time::Duration::from_millis(12)).await;
		}
		Ok(accumulated)
	}

	async fn complete_json(
		&self,
		request: LlmRequest,
		cancel: CancellationToken,
	) -> Result<String, ProviderError> {
		if cancel.is_cancelled() {
			return Err(ProviderError::Cancelled);
		}
		tokio::time::sleep(std::time::Duration::from_millis(40)).await;
		let prompt = request
			.messages
			.last()
			.map(|m| m.content.as_str())
			.unwrap_or("");
		let payload = if prompt.contains("very like") {
			serde_json::json!({
				"grammar_corrected": "I really enjoy working remotely because it saves time.",
				"grammar_explanation_zh": "英文不用 very 修飾動詞 like，應改用 really like 或 enjoy。",
				"native_casual": "I love working from home since it saves me so much time.",
				"native_workplace": "Working remotely has been great for my productivity because it eliminates the commute.",
				"chinglish_note_zh": "「很喜歡」直譯為 very like 是典型中式英語，動詞前請用 really 或改用 enjoy。",
				"accent_coaching_zh": ["依聲學數據，think 的 /θ/ 評分偏低（0.48），請讓舌尖輕觸上齒背送氣，不要發成 /s/。"],
				"collocations_to_save": ["work remotely", "cut down on commute time"]
			})
		} else if prompt.contains("have went") {
			serde_json::json!({
				"grammar_corrected": "Yesterday I went to a coffee shop near my office.",
				"grammar_explanation_zh": "有明確過去時間詞 yesterday 時應使用過去簡單式 went，不可混用現在完成式 have went。",
				"native_casual": "I swung by a coffee shop near work yesterday.",
				"native_workplace": "I stopped by a cafe near the office yesterday.",
				"chinglish_note_zh": "「昨天有去」容易誤加 have 變成 have went，英文直接用過去式即可。",
				"accent_coaching_zh": ["句尾音高平穩下降，符合陳述句自然語調。"],
				"collocations_to_save": ["swing by a coffee shop", "stop by"]
			})
		} else {
			serde_json::json!({
				"grammar_corrected": "Actually, I want to improve my spoken English for team meetings.",
				"grammar_explanation_zh": "搭配詞用 spoken English 或 speaking skills 比 English speaking 更自然。",
				"native_casual": "I'm trying to get more comfortable speaking up in meetings.",
				"native_workplace": "I'm working on communicating more clearly and concisely in team meetings.",
				"chinglish_note_zh": "「練英文口說」建議說 spoken English 或 speaking skills。",
				"accent_coaching_zh": ["依聲學數據，Actually 後停頓略長，可改用自然連讀維持節奏。"],
				"collocations_to_save": ["speak up in meetings", "spoken English"]
			})
		};
		Ok(payload.to_string())
	}
}

pub struct MockTts;

#[async_trait]
impl TtsProvider for MockTts {
	fn name(&self) -> &'static str {
		"mock_tts"
	}

	async fn synthesize_stream(
		&self,
		text: &str,
		_profile: &LearnerProfile,
		audio_tx: mpsc::Sender<TtsAudioChunk>,
		cancel: CancellationToken,
	) -> Result<(), ProviderError> {
		let sr = 16_000u32;
		let chunks = text.split_whitespace().count().clamp(2, 8);
		for c in 0..chunks {
			if cancel.is_cancelled() {
				return Err(ProviderError::Cancelled);
			}
			let freq = 220.0 + (c as f32) * 28.0;
			let len = 1600usize;
			let mut samples = Vec::with_capacity(len);
			for i in 0..len {
				let env = ((i as f32 / len as f32) * std::f32::consts::PI).sin();
				let t = i as f32 / sr as f32;
				samples.push((2.0 * std::f32::consts::PI * freq * t).sin() * 0.08 * env);
			}
			if audio_tx
				.send(TtsAudioChunk {
					samples_f32: samples,
					sample_rate: SampleRateHz(sr),
				})
				.await
				.is_err()
			{
				break;
			}
			tokio::time::sleep(std::time::Duration::from_millis(25)).await;
		}
		Ok(())
	}
}

pub struct StubPitchProvider;

#[async_trait]
impl PitchProvider for StubPitchProvider {
	async fn extract_f0_hz(
		&self,
		samples_i16: &[i16],
		sample_rate: SampleRateHz,
	) -> Result<Vec<(Millis, Option<f32>)>, ProviderError> {
		let duration_ms =
			((samples_i16.len() as u64) * 1000 / sample_rate.0.max(1) as u64).max(400) as u32;
		let steps = (duration_ms / 40).clamp(8, 120);
		let mut out = Vec::with_capacity(steps as usize);
		for i in 0..steps {
			let t = i * 40;
			let f0 = 165.0 + 20.0 * (i as f32 * 0.35).sin() - (i as f32 * 0.5);
			out.push((Millis(t), Some(f0.max(95.0))));
		}
		Ok(out)
	}
}

pub struct StubPronunciationProvider;

#[async_trait]
impl PronunciationProvider for StubPronunciationProvider {
	async fn score_words(
		&self,
		samples_i16: &[i16],
		sample_rate: SampleRateHz,
		transcript: &str,
		_accent: TargetAccent,
	) -> Result<Vec<WordTiming>, ProviderError> {
		let total_ms =
			((samples_i16.len() as u64) * 1000 / sample_rate.0.max(1) as u64).max(1000) as u32;
		Ok(synthesize_word_timings(transcript, total_ms))
	}
}

fn synthesize_word_timings(transcript: &str, total_ms: u32) -> Vec<WordTiming> {
	let tokens: Vec<&str> = transcript.split_whitespace().collect();
	if tokens.is_empty() {
		return Vec::new();
	}
	let step = (total_ms / tokens.len() as u32).max(120);
	tokens
		.into_iter()
		.enumerate()
		.map(|(i, raw)| {
			let start = (i as u32) * step;
			let end = ((i as u32 + 1) * step).saturating_sub(25).max(start + 80);
			let lower = raw
				.trim_matches(|c: char| !c.is_alphanumeric())
				.to_lowercase();
			let (score, phonemes) = if lower == "think" {
				(
					0.48,
					vec![PhonemeScore {
						expected_arpabet: "TH".into(),
						expected_ipa: "θ".into(),
						observed_ipa: Some("s".into()),
						gop_score: 0.42,
						start_ms: Millis(start),
						end_ms: Millis(start + 70),
					}],
				)
			} else if lower == "remotely" || lower == "actually" {
				(0.68, Vec::new())
			} else {
				(0.92, Vec::new())
			};
			WordTiming {
				word: raw.to_string(),
				start_ms: Millis(start),
				end_ms: Millis(end),
				pronunciation_score: score,
				traffic_light: TrafficLight::from_score(score),
				phonemes,
			}
		})
		.collect()
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::traits::ChatMessage;

	#[tokio::test]
	async fn mock_llm_stream_respects_barge_in_cancellation() {
		let llm = MockLlm;
		let (tx, mut rx) = mpsc::channel(16);
		let cancel = CancellationToken::new();
		let cancel_child = cancel.clone();

		let handle = tokio::spawn(async move {
			llm.stream_chat(
				LlmRequest {
					messages: vec![ChatMessage {
						role: "user".into(),
						content: "I like remote work".into(),
					}],
					thinking: false,
					json_schema: None,
					max_tokens: 128,
					temperature: 0.7,
					input_audio_wav: None,
				},
				tx,
				cancel_child,
			)
			.await
		});

		let first = rx.recv().await;
		assert!(first.is_some());
		cancel.cancel();

		let result = handle.await.unwrap();
		assert!(matches!(result, Err(ProviderError::Cancelled)));
	}
}
