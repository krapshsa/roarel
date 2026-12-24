use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TurnControlMode {
	ToggleToTalk,
	PushToTalk,
	HandsFree {
		silence_grace_ms: u32,
		use_smart_turn: bool,
	},
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TurnState {
	Idle,
	Listening,
	FinalizingUserTurn,
	AssistantThinking,
	AssistantSpeaking,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnEvent {
	ToggleTalk { captured_ms: u32 },
	PressPtt,
	ReleasePtt { captured_ms: u32 },
	VadSpeechStart,
	VadSilenceElapsed {
		elapsed_ms: u32,
		captured_ms: u32,
		smart_turn_complete: bool,
	},
	AsrCompleted,
	FirstTtsAudioReady,
	TtsPlaybackFinished,
	BargeIn,
	Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnAction {
	None,
	StartCapture,
	CommitCapture,
	DiscardCapture,
	StartAssistantResponse,
	InterruptAssistantAndCapture,
	FinishAssistantTurn,
}

#[derive(Debug, Error, PartialEq, Eq)]
#[error("invalid turn transition from {state:?} on event {event:?}")]
pub struct InvalidTransition {
	pub state: TurnState,
	pub event: TurnEvent,
}

pub const MIN_UTTERANCE_MS: u32 = 250;

pub fn transition(
	mode: TurnControlMode,
	state: TurnState,
	event: TurnEvent,
) -> Result<(TurnState, TurnAction), InvalidTransition> {
	use TurnAction as A;
	use TurnEvent as E;
	use TurnState as S;

	match (state, event) {
		(S::Idle, E::ToggleTalk { .. }) if matches!(mode, TurnControlMode::ToggleToTalk) => {
			Ok((S::Listening, A::StartCapture))
		}
		(S::Idle, E::PressPtt) if matches!(mode, TurnControlMode::PushToTalk) => {
			Ok((S::Listening, A::StartCapture))
		}
		(S::Idle, E::VadSpeechStart) if matches!(mode, TurnControlMode::HandsFree { .. }) => {
			Ok((S::Listening, A::StartCapture))
		}
		(S::Listening, E::ToggleTalk { captured_ms })
			if matches!(mode, TurnControlMode::ToggleToTalk) =>
		{
			if captured_ms < MIN_UTTERANCE_MS {
				Ok((S::Idle, A::DiscardCapture))
			} else {
				Ok((S::FinalizingUserTurn, A::CommitCapture))
			}
		}
		(S::Listening, E::ReleasePtt { captured_ms })
			if matches!(mode, TurnControlMode::PushToTalk) =>
		{
			if captured_ms < MIN_UTTERANCE_MS {
				Ok((S::Idle, A::DiscardCapture))
			} else {
				Ok((S::FinalizingUserTurn, A::CommitCapture))
			}
		}
		(
			S::Listening,
			E::VadSilenceElapsed {
				elapsed_ms,
				captured_ms,
				smart_turn_complete,
			},
		) => {
			let TurnControlMode::HandsFree {
				silence_grace_ms,
				use_smart_turn,
			} = mode
			else {
				return Err(InvalidTransition { state, event });
			};
			if elapsed_ms < silence_grace_ms {
				return Ok((S::Listening, A::None));
			}
			if use_smart_turn && !smart_turn_complete && elapsed_ms < silence_grace_ms * 2 {
				// Allow extra thinking grace when semantic turn detector says sentence is unfinished.
				return Ok((S::Listening, A::None));
			}
			if captured_ms < MIN_UTTERANCE_MS {
				Ok((S::Idle, A::DiscardCapture))
			} else {
				Ok((S::FinalizingUserTurn, A::CommitCapture))
			}
		}
		(S::FinalizingUserTurn, E::AsrCompleted) => {
			Ok((S::AssistantThinking, A::StartAssistantResponse))
		}
		(S::AssistantThinking, E::FirstTtsAudioReady) => Ok((S::AssistantSpeaking, A::None)),
		(S::AssistantSpeaking, E::TtsPlaybackFinished) => {
			Ok((S::Idle, A::FinishAssistantTurn))
		}
		(S::AssistantThinking | S::AssistantSpeaking, E::BargeIn) => {
			Ok((S::Listening, A::InterruptAssistantAndCapture))
		}
		(S::AssistantThinking | S::AssistantSpeaking, E::ToggleTalk { .. })
			if matches!(mode, TurnControlMode::ToggleToTalk) =>
		{
			Ok((S::Listening, A::InterruptAssistantAndCapture))
		}
		(S::AssistantThinking | S::AssistantSpeaking, E::PressPtt)
			if matches!(mode, TurnControlMode::PushToTalk) =>
		{
			Ok((S::Listening, A::InterruptAssistantAndCapture))
		}
		(S::AssistantThinking | S::AssistantSpeaking, E::VadSpeechStart)
			if matches!(mode, TurnControlMode::HandsFree { .. }) =>
		{
			Ok((S::Listening, A::InterruptAssistantAndCapture))
		}
		(_, E::Cancel) => Ok((S::Idle, A::DiscardCapture)),
		_ => Err(InvalidTransition { state, event }),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn ptt_happy_path_completes_full_turn() {
		let mode = TurnControlMode::PushToTalk;
		let (s, a) = transition(mode, TurnState::Idle, TurnEvent::PressPtt).unwrap();
		assert_eq!((s, a), (TurnState::Listening, TurnAction::StartCapture));

		let (s, a) = transition(mode, s, TurnEvent::ReleasePtt { captured_ms: 1500 }).unwrap();
		assert_eq!(
			(s, a),
			(TurnState::FinalizingUserTurn, TurnAction::CommitCapture)
		);

		let (s, a) = transition(mode, s, TurnEvent::AsrCompleted).unwrap();
		assert_eq!(
			(s, a),
			(TurnState::AssistantThinking, TurnAction::StartAssistantResponse)
		);

		let (s, a) = transition(mode, s, TurnEvent::FirstTtsAudioReady).unwrap();
		assert_eq!((s, a), (TurnState::AssistantSpeaking, TurnAction::None));

		let (s, a) = transition(mode, s, TurnEvent::TtsPlaybackFinished).unwrap();
		assert_eq!((s, a), (TurnState::Idle, TurnAction::FinishAssistantTurn));
	}

	#[test]
	fn ptt_discards_accidental_short_tap() {
		let mode = TurnControlMode::PushToTalk;
		let (s, a) = transition(
			mode,
			TurnState::Listening,
			TurnEvent::ReleasePtt { captured_ms: 120 },
		)
		.unwrap();
		assert_eq!((s, a), (TurnState::Idle, TurnAction::DiscardCapture));
	}

	#[test]
	fn hands_free_waits_for_smart_turn_during_thinking_pause() {
		let mode = TurnControlMode::HandsFree {
			silence_grace_ms: 1800,
			use_smart_turn: true,
		};
		// 1800ms elapsed, learner paused mid-sentence ("I think... uh..."), smart turn says incomplete.
		let (s, a) = transition(
			mode,
			TurnState::Listening,
			TurnEvent::VadSilenceElapsed {
				elapsed_ms: 1800,
				captured_ms: 2400,
				smart_turn_complete: false,
			},
		)
		.unwrap();
		assert_eq!((s, a), (TurnState::Listening, TurnAction::None));

		// Once smart turn confirms completion at grace threshold, commit immediately.
		let (s, a) = transition(
			mode,
			TurnState::Listening,
			TurnEvent::VadSilenceElapsed {
				elapsed_ms: 1800,
				captured_ms: 2400,
				smart_turn_complete: true,
			},
		)
		.unwrap();
		assert_eq!(
			(s, a),
			(TurnState::FinalizingUserTurn, TurnAction::CommitCapture)
		);
	}

	#[test]
	fn barge_in_interrupts_assistant_speaking_and_starts_capture() {
		let (s, a) = transition(
			TurnControlMode::PushToTalk,
			TurnState::AssistantSpeaking,
			TurnEvent::BargeIn,
		)
		.unwrap();
		assert_eq!(
			(s, a),
			(
				TurnState::Listening,
				TurnAction::InterruptAssistantAndCapture
			)
		);
	}

	#[test]
	fn rejects_vad_event_in_ptt_mode() {
		let err = transition(
			TurnControlMode::PushToTalk,
			TurnState::Idle,
			TurnEvent::VadSpeechStart,
		)
		.expect_err("VAD start must be rejected in PTT mode");
		assert_eq!(err.state, TurnState::Idle);
	}

	#[test]
	fn toggle_to_talk_starts_commits_discards_short_and_cancels() {
		let mode = TurnControlMode::ToggleToTalk;

		let (s, a) =
			transition(mode, TurnState::Idle, TurnEvent::ToggleTalk { captured_ms: 0 }).unwrap();
		assert_eq!((s, a), (TurnState::Listening, TurnAction::StartCapture));

		let (s, a) =
			transition(mode, s, TurnEvent::ToggleTalk { captured_ms: 1500 }).unwrap();
		assert_eq!(
			(s, a),
			(TurnState::FinalizingUserTurn, TurnAction::CommitCapture)
		);

		let (s, a) = transition(mode, s, TurnEvent::AsrCompleted).unwrap();
		assert_eq!(
			(s, a),
			(TurnState::AssistantThinking, TurnAction::StartAssistantResponse)
		);

		let (s, a) = transition(mode, s, TurnEvent::FirstTtsAudioReady).unwrap();
		assert_eq!((s, a), (TurnState::AssistantSpeaking, TurnAction::None));

		let (s, a) = transition(mode, s, TurnEvent::TtsPlaybackFinished).unwrap();
		assert_eq!((s, a), (TurnState::Idle, TurnAction::FinishAssistantTurn));

		let (s, a) =
			transition(mode, TurnState::Idle, TurnEvent::ToggleTalk { captured_ms: 0 }).unwrap();
		assert_eq!((s, a), (TurnState::Listening, TurnAction::StartCapture));

		let (s, a) =
			transition(mode, s, TurnEvent::ToggleTalk { captured_ms: 120 }).unwrap();
		assert_eq!((s, a), (TurnState::Idle, TurnAction::DiscardCapture));

		let (s, a) =
			transition(mode, TurnState::Idle, TurnEvent::ToggleTalk { captured_ms: 0 }).unwrap();
		assert_eq!((s, a), (TurnState::Listening, TurnAction::StartCapture));

		let (s, a) = transition(mode, s, TurnEvent::Cancel).unwrap();
		assert_eq!((s, a), (TurnState::Idle, TurnAction::DiscardCapture));
	}

	#[test]
	fn toggle_to_talk_barges_in_during_assistant_speaking() {
		let mode = TurnControlMode::ToggleToTalk;

		let (s, a) = transition(
			mode,
			TurnState::AssistantThinking,
			TurnEvent::ToggleTalk { captured_ms: 0 },
		)
		.unwrap();
		assert_eq!(
			(s, a),
			(
				TurnState::Listening,
				TurnAction::InterruptAssistantAndCapture
			)
		);

		let (s, a) = transition(
			mode,
			TurnState::AssistantSpeaking,
			TurnEvent::ToggleTalk { captured_ms: 0 },
		)
		.unwrap();
		assert_eq!(
			(s, a),
			(
				TurnState::Listening,
				TurnAction::InterruptAssistantAndCapture
			)
		);

		let err = transition(
			TurnControlMode::PushToTalk,
			TurnState::AssistantSpeaking,
			TurnEvent::ToggleTalk { captured_ms: 0 },
		)
		.expect_err("ToggleTalk must be rejected in PTT mode");
		assert_eq!(err.state, TurnState::AssistantSpeaking);

		let err = transition(
			mode,
			TurnState::AssistantSpeaking,
			TurnEvent::PressPtt,
		)
		.expect_err("PressPtt must be rejected in ToggleToTalk mode");
		assert_eq!(err.state, TurnState::AssistantSpeaking);
	}
}
