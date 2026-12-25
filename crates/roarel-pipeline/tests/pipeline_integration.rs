use roarel_pipeline::pipeline::{
	AudioLevelStatus, CoachOrchestrator, MicTestReplayMode, PipelineEvent,
};
use roarel_audio::engine::AudioEngine;
use roarel_audio::level::REPLAY_PEAK_CEILING;
use roarel_audio::wav::{f32_to_i16_pcm, write_pcm_i16_wav_atomic};
use roarel_domain::config::{AppConfig, ResolvedConfig, TargetAccent, UiLocale};
use roarel_domain::fsrs::FsrsRating;
use roarel_domain::models::{AnalysisStatus, Millis, SampleRateHz, STANDARD_SAMPLE_RATE_HZ, TurnRole};
use roarel_domain::turn_fsm::{TurnControlMode, TurnState};
use roarel_providers::registry::ProviderBundle;
use roarel_storage::CoachStore;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

fn test_config(temp_root: PathBuf) -> ResolvedConfig {
	let mut raw = AppConfig::parse_str(include_str!("../../../config.toml")).unwrap();
	raw.active_profile = "mock_dev".to_string();
	ResolvedConfig {
		root_dir: temp_root,
		raw,
	}
}

fn spawn_test_orchestrator(
	prefix: &str,
) -> (
	PathBuf,
	ResolvedConfig,
	Arc<AudioEngine>,
	CoachOrchestrator,
	std::sync::mpsc::Receiver<PipelineEvent>,
) {
	let root = std::env::temp_dir().join(format!("{prefix}_{}", uuid::Uuid::now_v7()));
	std::fs::create_dir_all(&root).unwrap();
	let cfg = test_config(root.clone());
	let store = CoachStore::open(&cfg.sqlite_db_path()).unwrap();
	let providers = Arc::new(ProviderBundle::build_from_config(&cfg).unwrap());
	let audio = Arc::new(AudioEngine::new_headless());
	let (orch, rx) = CoachOrchestrator::new(cfg.clone(), Arc::clone(&audio), providers, store).unwrap();
	(root, cfg, audio, orch, rx)
}

#[test]
fn fast_path_slow_path_fsrs_shadowing_and_warmup_end_to_end() {
	let (root, cfg, _audio, orch, rx) = spawn_test_orchestrator("coach_e2e");

	let t0 = Instant::now();
	orch.simulate_sample_turn();

	let mut saw_user_turn = false;
	let mut saw_assistant_done = false;
	let mut completed_card = None;
	let mut first_audio_ms = None;

	let deadline = Instant::now() + Duration::from_secs(5);
	while Instant::now() < deadline && !(saw_user_turn && saw_assistant_done && completed_card.is_some())
	{
		if let Ok(ev) = rx.recv_timeout(Duration::from_millis(50)) {
			match ev {
				PipelineEvent::UserTurnCommitted(turn) => {
					saw_user_turn = true;
					let rel = turn.audio_rel_path.expect("user turn must save WAV");
					assert!(cfg.resolve_rel(&rel).exists(), "immutable WAV must exist");
				}
				PipelineEvent::TurnStateChanged(TurnState::AssistantSpeaking) => {
					if first_audio_ms.is_none() {
						first_audio_ms = Some(t0.elapsed().as_millis());
					}
				}
				PipelineEvent::AssistantTurnCompleted(turn) => {
					assert!(!turn.fast_transcript.is_empty());
					saw_assistant_done = true;
				}
				PipelineEvent::CoachCardUpdated(card) if card.status == AnalysisStatus::Completed => {
					assert!(!card.grammar_corrected.is_empty());
					assert!(!card.words.is_empty());
					assert!(card.prosody.is_some());
					completed_card = Some(*card);
				}
				_ => {}
			}
		}
	}

	assert!(saw_user_turn, "must emit UserTurnCommitted");
	assert!(saw_assistant_done, "must complete Fast Path assistant turn");
	let card = completed_card.expect("must complete Slow Path CoachDiagnosis");
	assert!(first_audio_ms.is_some(), "must reach AssistantSpeaking");

	let reopened = CoachStore::open(&cfg.sqlite_db_path()).unwrap();
	let sid = orch.active_session_id();
	let now_ms = chrono::Utc::now().timestamp_millis();
	let due_before = reopened
		.count_due_review_items_for_session(sid, now_ms)
		.unwrap();
	assert!(
		due_before > 0,
		"Slow Path must auto-ingest sentence reviews into FSRS review_items for the active session"
	);
	orch.rate_card_review_items(&card, FsrsRating::Good);
	let due_after = reopened
		.count_due_review_items_for_session(sid, now_ms)
		.unwrap();
	assert!(
		due_after < due_before,
		"FSRS Good rating must push items into the future (before={due_before}, after={due_after})"
	);

	orch.generate_shadowing_overlay(
		card.turn_id,
		card.grammar_corrected.clone(),
		card.prosody.clone().unwrap(),
	);
	let mut saw_overlay = false;
	let overlay_deadline = Instant::now() + Duration::from_secs(3);
	while Instant::now() < overlay_deadline && !saw_overlay {
		if let Ok(PipelineEvent::ShadowingOverlayReady { overlay, .. }) =
			rx.recv_timeout(Duration::from_millis(50))
		{
			assert!(!overlay.aligned_points.is_empty());
			assert!(overlay.similarity_pct > 0.0);
			saw_overlay = true;
		}
	}
	assert!(saw_overlay, "must emit ShadowingOverlayReady");

	orch.generate_sample_warmup_card();
	let mut saw_materials = false;
	let mat_deadline = Instant::now() + Duration::from_secs(3);
	while Instant::now() < mat_deadline && !saw_materials {
		if let Ok(PipelineEvent::MaterialsUpdated(list)) =
			rx.recv_timeout(Duration::from_millis(50))
		{
			assert!(!list.is_empty());
			assert!(list[0].clip_audio_rel_path.is_some());
			saw_materials = true;
		}
	}
	assert!(saw_materials, "must emit MaterialsUpdated with audio clip");

	let (sid, _) = reopened.latest_session().unwrap().expect("session saved");
	let turns = reopened.list_turns(sid).unwrap();
	let rel = turns[0].audio_rel_path.as_deref().unwrap();
	let first_word = &card.words[0];
	orch.play_turn_audio_slice(rel, Some((first_word.start_ms, first_word.end_ms)))
		.expect("word slice replay must succeed");

	let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn barge_in_cancels_active_assistant_and_flushes_playback() {
	let (root, _cfg, audio, orch, rx) = spawn_test_orchestrator("coach_barge");

	orch.simulate_sample_turn();

	let deadline = Instant::now() + Duration::from_secs(3);
	while Instant::now() < deadline {
		if let Ok(PipelineEvent::TurnStateChanged(
			TurnState::AssistantThinking | TurnState::AssistantSpeaking,
		)) = rx.recv_timeout(Duration::from_millis(20))
		{
			let t_barge = Instant::now();
			orch.trigger_barge_in();
			assert!(
				t_barge.elapsed() < Duration::from_millis(50),
				"barge-in must flush within 50ms"
			);
			assert_eq!(orch.turn_state(), TurnState::Listening);
			assert!(
				!audio.is_playing(),
				"playback queue must be empty after barge-in"
			);
			let _ = std::fs::remove_dir_all(&root);
			return;
		}
	}
	panic!("never entered AssistantThinking/AssistantSpeaking for barge-in test");
}

#[test]
fn text_composer_turn_completes_fast_and_slow_paths() {
	let (root, _cfg, _audio, orch, rx) = spawn_test_orchestrator("coach_text");

	orch.submit_text_turn("I very like working remotely.".to_string());

	let mut saw_user = false;
	let mut saw_assistant = false;
	let mut saw_completed_card = false;
	let deadline = Instant::now() + Duration::from_secs(5);
	while Instant::now() < deadline && !(saw_user && saw_assistant && saw_completed_card) {
		if let Ok(ev) = rx.recv_timeout(Duration::from_millis(50)) {
			match ev {
				PipelineEvent::UserTurnCommitted(turn) => {
					assert_eq!(turn.fast_transcript, "I very like working remotely.");
					assert!(turn.audio_rel_path.is_none());
					saw_user = true;
				}
				PipelineEvent::AssistantTurnCompleted(turn) => {
					assert!(!turn.fast_transcript.is_empty());
					saw_assistant = true;
				}
				PipelineEvent::CoachCardUpdated(card) if card.status == AnalysisStatus::Completed => {
					assert!(!card.grammar_corrected.is_empty());
					assert!(card.prosody.is_none());
					saw_completed_card = true;
				}
				_ => {}
			}
		}
	}

	assert!(saw_user, "text composer must commit user turn");
	assert!(saw_assistant, "text composer must trigger Fast Path tutor reply");
	assert!(
		saw_completed_card,
		"text composer must complete Slow Path grammar/native coaching without WAV"
	);
	let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn user_settings_persist_across_orchestrator_restarts() {
	let (root, cfg, _audio, orch, _rx) = spawn_test_orchestrator("coach_settings");
	{
		let mut next = orch.settings();
		next.ui_locale = UiLocale::ZhCn;
		next.mission_target_turns = 3;
		next.guided_uptake = false;
		next.proficiency_level = "C1".to_string();
		orch.update_settings(next);
		drop(orch);
	}

	let reopened_store = CoachStore::open(&cfg.sqlite_db_path()).unwrap();
	let providers = Arc::new(ProviderBundle::build_from_config(&cfg).unwrap());
	let audio = Arc::new(AudioEngine::new_headless());
	let (restarted, _rx) =
		CoachOrchestrator::new(cfg, audio, providers, reopened_store).unwrap();

	let loaded = restarted.settings();
	assert_eq!(loaded.ui_locale, UiLocale::ZhCn);
	assert_eq!(loaded.mission_target_turns, 3);
	assert!(!loaded.guided_uptake);
	assert_eq!(loaded.proficiency_level, "C1");
	assert_eq!(restarted.profile().ui_locale, UiLocale::ZhCn);
	assert_eq!(restarted.profile().proficiency_level, "C1");

	drop(restarted);
	let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn start_mission_opening_persists_assistant_turn_and_emits_event() {
	let (root, cfg, _audio, orch, rx) = spawn_test_orchestrator("coach_opening");

	let opening = "Welcome! What is one remote-work trade-off you noticed this week?";
	orch.start_mission_opening(format!("  {opening}  "));

	let mut emitted_turn = None;
	let deadline = Instant::now() + Duration::from_secs(3);
	while Instant::now() < deadline && emitted_turn.is_none() {
		if let Ok(PipelineEvent::AssistantTurnCompleted(turn)) =
			rx.recv_timeout(Duration::from_millis(50))
		{
			emitted_turn = Some(turn);
		}
	}

	let turn = emitted_turn.expect("start_mission_opening must emit AssistantTurnCompleted");
	assert_eq!(turn.role, TurnRole::Assistant);
	assert_eq!(turn.fast_transcript, opening);
	assert_eq!(turn.seq, 1);

	let reopened = CoachStore::open(&cfg.sqlite_db_path()).unwrap();
	let stored = reopened.list_turns(orch.active_session_id()).unwrap();
	assert_eq!(stored.len(), 1);
	assert_eq!(stored[0].turn_id, turn.turn_id);
	assert_eq!(stored[0].role, TurnRole::Assistant);
	assert_eq!(stored[0].fast_transcript, opening);

	drop(orch);
	drop(reopened);
	let _ = std::fs::remove_dir_all(&root);
}

fn wait_for_user_turn_committed(rx: &std::sync::mpsc::Receiver<PipelineEvent>) {
	let deadline = Instant::now() + Duration::from_secs(5);
	while Instant::now() < deadline {
		if let Ok(PipelineEvent::UserTurnCommitted(_)) = rx.recv_timeout(Duration::from_millis(50))
		{
			return;
		}
	}
	panic!("timed out waiting for UserTurnCommitted");
}

#[test]
fn delete_session_and_clear_inactive_sessions_remove_db_and_wav_dirs() {
	let (root, cfg, _audio, orch, rx) = spawn_test_orchestrator("coach_session_cleanup");

	let s1 = orch.active_session_id();
	orch.simulate_sample_turn();
	wait_for_user_turn_committed(&rx);

	let s2 = orch.start_new_session().unwrap();
	orch.simulate_sample_turn();
	wait_for_user_turn_committed(&rx);

	let s3 = orch.start_new_session().unwrap();
	orch.simulate_sample_turn();
	wait_for_user_turn_committed(&rx);

	let dir_s1 = cfg.resolve_rel(&format!("data/audio/{s1}"));
	let dir_s2 = cfg.resolve_rel(&format!("data/audio/{s2}"));
	let dir_s3 = cfg.resolve_rel(&format!("data/audio/{s3}"));
	assert!(dir_s1.exists(), "s1 audio dir must exist before deletion");
	assert!(dir_s2.exists(), "s2 audio dir must exist before deletion");
	assert!(dir_s3.exists(), "s3 audio dir must exist before deletion");
	assert_eq!(orch.list_sessions(10).len(), 3);

	let inactive_res = orch.delete_session(s1).unwrap();
	assert!(
		inactive_res.is_none(),
		"deleting inactive session must return None"
	);
	assert_eq!(orch.active_session_id(), s3);
	assert!(!dir_s1.exists(), "s1 audio dir must be removed");
	assert_eq!(orch.list_sessions(10).len(), 2);

	let active_res = orch
		.delete_session(s3)
		.unwrap()
		.expect("deleting active session must switch to another session");
	assert_eq!(active_res.0, s2);
	assert_eq!(orch.active_session_id(), s2);
	assert!(
		!active_res.1.is_empty(),
		"switched session s2 must return its persisted turns"
	);
	assert!(!dir_s3.exists(), "s3 audio dir must be removed");

	let s4 = orch.start_new_session().unwrap();
	orch.simulate_sample_turn();
	wait_for_user_turn_committed(&rx);
	assert_eq!(orch.list_sessions(10).len(), 2);

	let cleared = orch.clear_inactive_sessions().unwrap();
	assert_eq!(cleared, 1, "must clear only the inactive session s2");
	assert!(!dir_s2.exists(), "s2 audio dir must be removed");
	let remaining = orch.list_sessions(10);
	assert_eq!(remaining.len(), 1);
	assert_eq!(remaining[0].session_id, s4);

	let last_res = orch
		.delete_session(s4)
		.unwrap()
		.expect("deleting the only remaining session must start a fresh one");
	assert_ne!(last_res.0, s4);
	assert!(last_res.1.is_empty());
	assert!(last_res.2.is_empty());
	assert_eq!(orch.active_session_id(), last_res.0);
	assert!(
		orch.list_sessions(10).is_empty(),
		"deleting the last session must leave list_sessions empty"
	);

	drop(orch);
	let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn stop_reference_playback_cancels_tts_and_flushes_audio() {
	let (root, _cfg, audio, orch, rx) = spawn_test_orchestrator("coach_ref_stop");

	orch.speak_reference_text("   ".into());
	let mut saw_empty_status = false;
	let deadline = Instant::now() + Duration::from_secs(1);
	while Instant::now() < deadline && !saw_empty_status {
		if let Ok(PipelineEvent::StatusMessage(msg)) = rx.recv_timeout(Duration::from_millis(20))
			&& msg.contains("No speakable English text")
		{
			saw_empty_status = true;
		}
	}
	assert!(saw_empty_status, "empty text must report status message");
	assert!(!orch.is_audio_playing());

	orch.speak_reference_text_with_rate(
		"This is a longer English reference sentence to verify cancellation and audio flush."
			.into(),
		Some(0.85),
	);

	let mut saw_playing_true = false;
	let start_deadline = Instant::now() + Duration::from_secs(2);
	while Instant::now() < start_deadline && (!saw_playing_true || !audio.is_playing()) {
		if let Ok(PipelineEvent::ReferencePlaybackChanged(true)) =
			rx.recv_timeout(Duration::from_millis(10))
		{
			saw_playing_true = true;
		}
	}
	assert!(
		saw_playing_true,
		"speak_reference_text_with_rate must emit ReferencePlaybackChanged(true)"
	);
	assert!(orch.is_audio_playing());

	orch.stop_reference_playback();
	assert!(
		!audio.is_playing(),
		"stop_reference_playback must flush playback queue immediately"
	);
	assert!(
		!orch.is_audio_playing(),
		"is_audio_playing must be false immediately after stop"
	);

	let mut saw_playing_false = false;
	let stop_deadline = Instant::now() + Duration::from_secs(1);
	while Instant::now() < stop_deadline && !saw_playing_false {
		if let Ok(PipelineEvent::ReferencePlaybackChanged(false)) =
			rx.recv_timeout(Duration::from_millis(20))
		{
			saw_playing_false = true;
		}
	}
	assert!(
		saw_playing_false,
		"stop_reference_playback must emit ReferencePlaybackChanged(false)"
	);

	std::thread::sleep(Duration::from_millis(120));
	assert!(
		!audio.is_playing(),
		"cancelled reference TTS task must not enqueue more audio after stop"
	);
	assert!(!orch.is_audio_playing());

	drop(orch);
	let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn lookup_word_arpabet_returns_phonemes_for_articulation_guide() {
	let root = std::env::temp_dir().join(format!("coach_lexicon_{}", uuid::Uuid::now_v7()));
	std::fs::create_dir_all(&root).unwrap();
	let dict_rel = "cmudict.dict";
	std::fs::write(
		root.join(dict_rel),
		";;; mini dict\nthink TH IH1 NG K\nvery V EH1 R IY0\n",
	)
	.unwrap();

	let mut cfg = test_config(root.clone());
	cfg.raw
		.profiles
		.get_mut("mock_dev")
		.unwrap()
		.cmudict_path = Some(dict_rel.to_string());

	let store = CoachStore::open(&cfg.sqlite_db_path()).unwrap();
	let providers = Arc::new(ProviderBundle::build_from_config(&cfg).unwrap());
	let audio = Arc::new(AudioEngine::new_headless());
	let (orch, _rx) = CoachOrchestrator::new(cfg, audio, providers, store).unwrap();

	assert_eq!(
		orch.lookup_word_arpabet("Think!"),
		vec!["TH", "IH1", "NG", "K"]
	);
	assert_eq!(
		orch.lookup_word_arpabet("very"),
		vec!["V", "EH1", "R", "IY0"]
	);
	assert!(
		!orch.lookup_word_arpabet("shadowing").is_empty(),
		"out-of-vocabulary English words must fall back to G2P ARPAbet"
	);
	assert!(orch.lookup_word_arpabet("!!!").is_empty());

	drop(orch);
	let _ = std::fs::remove_dir_all(&root);
}

fn wait_for_turn_and_card_completed(rx: &std::sync::mpsc::Receiver<PipelineEvent>) {
	let mut saw_assistant = false;
	let mut saw_card = false;
	let deadline = Instant::now() + Duration::from_secs(5);
	while Instant::now() < deadline && !(saw_assistant && saw_card) {
		if let Ok(ev) = rx.recv_timeout(Duration::from_millis(50)) {
			match ev {
				PipelineEvent::AssistantTurnCompleted(_) => saw_assistant = true,
				PipelineEvent::CoachCardUpdated(card)
					if card.status == AnalysisStatus::Completed =>
				{
					saw_card = true;
				}
				_ => {}
			}
		}
	}
	assert!(saw_assistant, "timed out waiting for AssistantTurnCompleted");
	assert!(
		saw_card,
		"timed out waiting for completed CoachCardUpdated"
	);
}

#[test]
fn session_scoped_reviews_follow_session_and_clear_on_delete() {
	let (root, cfg, _audio, orch, rx) = spawn_test_orchestrator("coach_scoped_reviews");

	let session_a = orch.active_session_id();
	orch.simulate_sample_turn();
	wait_for_turn_and_card_completed(&rx);

	let items_a = orch.list_due_review_items(20);
	assert!(
		!items_a.is_empty(),
		"session A must have sentence-based due reviews after completed turn"
	);
	assert!(
		items_a.iter().all(|i| i.session_id == Some(session_a)),
		"all session A review items must belong to session A"
	);
	assert!(
		items_a
			.iter()
			.all(|i| i.key.starts_with("sentence:") || i.key.starts_with("expr:")),
		"review items must be sentence/expression scoped, not single words"
	);
	assert_eq!(orch.count_due_review_items_for_active_session(), items_a.len());

	let session_b = orch.start_new_session().unwrap();
	assert_ne!(session_b, session_a);
	assert_eq!(
		orch.count_due_review_items_for_active_session(),
		0,
		"fresh session B must have 0 due reviews"
	);
	assert!(orch.list_due_review_items(20).is_empty());
	assert_eq!(
		orch.count_all_due_review_items(),
		items_a.len(),
		"global due count must still include session A items"
	);

	let _ = orch.switch_to_session(session_a).unwrap();
	assert_eq!(orch.list_due_review_items(20).len(), items_a.len());
	assert_eq!(orch.count_due_review_items_for_active_session(), items_a.len());

	let _ = orch.delete_session(session_a).unwrap();
	let reopened = CoachStore::open(&cfg.sqlite_db_path()).unwrap();
	let now_ms = chrono::Utc::now().timestamp_millis();
	assert_eq!(
		reopened
			.count_due_review_items_for_session(session_a, now_ms)
			.unwrap(),
		0,
		"deleting session A must remove its review items"
	);
	assert_eq!(orch.count_all_due_review_items(), 0);

	drop(orch);
	drop(reopened);
	let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn review_drill_capture_scores_sentence_and_rate_delete_clear_work() {
	let (root, cfg, audio, orch, rx) = spawn_test_orchestrator("coach_review_drill");

	orch.simulate_sample_turn();
	wait_for_turn_and_card_completed(&rx);

	let session_id = orch.active_session_id();
	let turns_before = CoachStore::open(&cfg.sqlite_db_path())
		.unwrap()
		.list_turns(session_id)
		.unwrap()
		.len();

	let items = orch.list_due_review_items(20);
	assert!(
		items.len() >= 2,
		"expected at least 2 sentence/expression review items from sample turn"
	);
	let first = items[0].clone();
	let second = items[1].clone();
	let target_sentence = first
		.examples
		.first()
		.cloned()
		.expect("review item must contain a full English sentence");

	while rx.try_recv().is_ok() {}

	orch.start_review_drill_capture(first.id, target_sentence.clone());
	let sr = 16_000usize;
	let synth: Vec<f32> = (0..sr)
		.map(|i| {
			let t = i as f32 / sr as f32;
			(2.0 * std::f32::consts::PI * 200.0 * t).sin() * 0.15
		})
		.collect();
	audio.push_synthetic_capture_16k(&synth);
	orch.finish_review_drill_capture();

	let mut saw_listening_true = false;
	let mut saw_listening_false = false;
	let mut drill_outcome = None;
	let mut saw_user_turn = false;

	let deadline = Instant::now() + Duration::from_secs(5);
	while Instant::now() < deadline
		&& !(saw_listening_true && saw_listening_false && drill_outcome.is_some())
	{
		if let Ok(ev) = rx.recv_timeout(Duration::from_millis(50)) {
			match ev {
				PipelineEvent::ReviewListeningChanged(true) => saw_listening_true = true,
				PipelineEvent::ReviewListeningChanged(false) => saw_listening_false = true,
				PipelineEvent::ReviewDrillCompleted(outcome) => drill_outcome = Some(outcome),
				PipelineEvent::UserTurnCommitted(_) => saw_user_turn = true,
				_ => {}
			}
		}
	}

	assert!(saw_listening_true, "must emit ReviewListeningChanged(true)");
	assert!(saw_listening_false, "must emit ReviewListeningChanged(false)");
	assert!(
		!saw_user_turn,
		"review drill capture must not emit UserTurnCommitted"
	);
	let outcome = drill_outcome.expect("must emit ReviewDrillCompleted");
	assert_eq!(outcome.item_id, first.id);
	assert_eq!(outcome.target_sentence, target_sentence);
	assert!(!outcome.observed_text.is_empty());
	assert!(!outcome.words.is_empty());
	assert!(outcome.overall_score > 0.0);

	let turns_after = CoachStore::open(&cfg.sqlite_db_path())
		.unwrap()
		.list_turns(session_id)
		.unwrap()
		.len();
	assert_eq!(
		turns_after, turns_before,
		"review drill must not pollute chat history"
	);

	let before_count = orch.count_due_review_items_for_active_session();
	let rated = orch
		.rate_review_item(first.id, FsrsRating::Good)
		.expect("rate_review_item must return updated item");
	assert_eq!(rated.reps, first.reps + 1);
	assert_eq!(
		orch.count_due_review_items_for_active_session(),
		before_count - 1
	);

	let deleted = orch.delete_review_item(second.id).unwrap();
	assert!(deleted, "delete_review_item must remove existing item");
	assert!(!orch.delete_review_item(second.id).unwrap());

	let removed = orch.clear_review_items(true).unwrap();
	assert!(removed >= 1, "clear_review_items must delete remaining session items");
	assert_eq!(orch.count_due_review_items_for_active_session(), 0);
	assert_eq!(orch.count_all_due_review_items(), 0);

	drop(orch);
	let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn toggle_to_talk_starts_commits_and_cancels_cleanly() {
	let (root, cfg, audio, orch, rx) = spawn_test_orchestrator("coach_toggle_talk");

	assert_eq!(orch.mode(), TurnControlMode::ToggleToTalk);
	assert_eq!(orch.turn_state(), TurnState::Idle);

	while rx.try_recv().is_ok() {}

	orch.on_toggle_talk();
	assert_eq!(orch.turn_state(), TurnState::Listening);

	orch.on_cancel_listening();
	assert_eq!(orch.turn_state(), TurnState::Idle);

	let turns_after_cancel = CoachStore::open(&cfg.sqlite_db_path())
		.unwrap()
		.list_turns(orch.active_session_id())
		.unwrap();
	assert!(
		turns_after_cancel.is_empty(),
		"cancelled recording must not commit any turns"
	);

	while let Ok(ev) = rx.try_recv() {
		assert!(
			!matches!(ev, PipelineEvent::UserTurnCommitted(_)),
			"cancelled recording must not emit UserTurnCommitted"
		);
	}

	orch.on_toggle_talk();
	assert_eq!(orch.turn_state(), TurnState::Listening);

	let sr = 16_000usize;
	let synth: Vec<f32> = (0..sr)
		.map(|i| {
			let t = i as f32 / sr as f32;
			(2.0 * std::f32::consts::PI * 200.0 * t).sin() * 0.15
		})
		.collect();
	audio.push_synthetic_capture_16k(&synth);

	orch.on_toggle_talk();

	let mut saw_user_turn = false;
	let mut saw_assistant_done = false;
	let deadline = Instant::now() + Duration::from_secs(5);
	while Instant::now() < deadline && !(saw_user_turn && saw_assistant_done) {
		if let Ok(ev) = rx.recv_timeout(Duration::from_millis(50)) {
			match ev {
				PipelineEvent::UserTurnCommitted(turn) => {
					assert!(!turn.fast_transcript.is_empty());
					saw_user_turn = true;
				}
				PipelineEvent::AssistantTurnCompleted(turn) => {
					assert!(!turn.fast_transcript.is_empty());
					saw_assistant_done = true;
				}
				_ => {}
			}
		}
	}

	assert!(saw_user_turn, "second toggle must commit user turn");
	assert!(saw_assistant_done, "committed user turn must emit assistant reply");

	drop(orch);
	let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn word_drill_capture_scores_word_and_replays_attempt() {
	let (root, cfg, audio, orch, rx) = spawn_test_orchestrator("coach_word_drill");

	while rx.try_recv().is_ok() {}

	orch.start_word_drill_capture("think".into());
	audio.push_synthetic_capture_16k(&vec![0.15; 6_400]);
	orch.finish_word_drill_capture();

	let mut saw_listening_true = false;
	let mut saw_listening_false = false;
	let mut completed = None;
	let mut saw_user_turn = false;

	let deadline = Instant::now() + Duration::from_secs(5);
	while Instant::now() < deadline
		&& !(saw_listening_true && saw_listening_false && completed.is_some())
	{
		if let Ok(ev) = rx.recv_timeout(Duration::from_millis(50)) {
			match ev {
				PipelineEvent::WordDrillListeningChanged(true) => saw_listening_true = true,
				PipelineEvent::WordDrillListeningChanged(false) => saw_listening_false = true,
				PipelineEvent::WordDrillCompleted(outcome) => completed = Some(outcome),
				PipelineEvent::UserTurnCommitted(_) => saw_user_turn = true,
				_ => {}
			}
		}
	}

	assert!(saw_listening_true, "must emit WordDrillListeningChanged(true)");
	assert!(
		saw_listening_false,
		"must emit WordDrillListeningChanged(false)"
	);
	assert!(
		!saw_user_turn,
		"word drill capture must not emit UserTurnCommitted"
	);
	let outcome = completed.expect("must emit WordDrillCompleted");
	assert_eq!(outcome.target_word, "think");
	assert!(
		outcome.word_timing.is_some(),
		"word drill outcome must contain scored WordTiming"
	);

	let turns = CoachStore::open(&cfg.sqlite_db_path())
		.unwrap()
		.list_turns(orch.active_session_id())
		.unwrap();
	assert!(
		turns.is_empty(),
		"word drill must not add any chat turns to storage"
	);

	assert!(
		orch.replay_last_word_drill(),
		"replay_last_word_drill must return true after a scored attempt"
	);
	assert!(
		audio.is_playing(),
		"replay_last_word_drill must enqueue attempt audio for playback"
	);

	drop(orch);
	let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn fluency_sprint_scores_round_and_saves_speaking_island_to_fsrs() {
	let (root, cfg, audio, orch, rx) = spawn_test_orchestrator("coach_sprint");

	while rx.try_recv().is_ok() {}

	orch.start_sprint_round_capture(
		0,
		60,
		"Explain what you do and one project you are proud of.".into(),
	);
	audio.push_synthetic_capture_16k(&vec![0.12; 16_000]);
	orch.finish_sprint_round_capture();

	let mut saw_listening_true = false;
	let mut saw_listening_false = false;
	let mut round_result = None;
	let mut saw_user_turn = false;

	let deadline = Instant::now() + Duration::from_secs(5);
	while Instant::now() < deadline
		&& !(saw_listening_true && saw_listening_false && round_result.is_some())
	{
		if let Ok(ev) = rx.recv_timeout(Duration::from_millis(50)) {
			match ev {
				PipelineEvent::SprintListeningChanged(true) => saw_listening_true = true,
				PipelineEvent::SprintListeningChanged(false) => saw_listening_false = true,
				PipelineEvent::SprintRoundCompleted(res) => round_result = Some(*res),
				PipelineEvent::UserTurnCommitted(_) => saw_user_turn = true,
				_ => {}
			}
		}
	}

	assert!(saw_listening_true);
	assert!(saw_listening_false);
	assert!(!saw_user_turn, "sprint capture must not pollute chat history");
	let res = round_result.expect("must emit SprintRoundCompleted");
	assert_eq!(res.round_index, 0);
	assert!(!res.transcript.is_empty());
	assert!(res.wpm > 0.0);
	assert!(res.mean_length_of_run > 0.0);
	assert!(!res.ae_upgraded_text.is_empty());

	let saved = orch
		.save_speaking_island(
			"island_intro".into(),
			"Personal Island".into(),
			res.ae_upgraded_text,
			vec!["offline voice tools".into()],
		)
		.unwrap();
	assert!(saved, "valid English speaking island must save to FSRS");
	let reviews = orch.list_due_review_items(10);
	assert!(
		reviews.iter().any(|r| r.key == "island:island_intro"),
		"saved speaking island must use stable topic_id key in FSRS"
	);

	let turns = CoachStore::open(&cfg.sqlite_db_path())
		.unwrap()
		.list_turns(orch.active_session_id())
		.unwrap();
	assert!(turns.is_empty());

	drop(orch);
	let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn fresh_launch_and_new_session_do_not_auto_create_empty_session_cards() {
	let (root, cfg, _audio, orch, rx) = spawn_test_orchestrator("coach_lazy_sessions");

	assert!(
		orch.list_sessions(20).is_empty(),
		"fresh launch must not auto-create an empty session card"
	);

	let draft_before_turn = orch.active_session_id();
	let reopened = CoachStore::open(&cfg.sqlite_db_path()).unwrap();
	assert!(
		reopened.list_sessions(20).unwrap().is_empty(),
		"fresh launch must not insert an empty row into sessions table"
	);

	orch.set_scenario("Job interview and behavioral storytelling".into());
	assert!(
		orch.list_sessions(20).is_empty(),
		"changing scenario on an empty draft must not persist an empty session card"
	);

	orch.simulate_sample_turn();
	wait_for_user_turn_committed(&rx);

	let after_first = orch.list_sessions(20);
	assert_eq!(after_first.len(), 1);
	assert_eq!(after_first[0].session_id, draft_before_turn);
	assert_eq!(
		after_first[0].scenario,
		"Job interview and behavioral storytelling"
	);

	let draft_next = orch.start_new_session().unwrap();
	assert_ne!(draft_next, draft_before_turn);
	assert_eq!(
		orch.list_sessions(20).len(),
		1,
		"clicking New Chat must not auto-create an empty session card before any turn is sent"
	);

	let _ = orch.switch_to_session(draft_before_turn).unwrap();
	assert_eq!(
		orch.list_sessions(20).len(),
		1,
		"switching away from an unused draft must leave no orphan empty session"
	);

	let deleted_last = orch
		.delete_session(draft_before_turn)
		.unwrap()
		.expect("deleting the only persisted session must return a fresh draft");
	assert_ne!(deleted_last.0, draft_before_turn);
	assert!(deleted_last.1.is_empty());
	assert!(
		orch.list_sessions(20).is_empty(),
		"deleting the last session must not auto-spawn a new empty session card"
	);

	drop(orch);
	let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn reopening_db_with_legacy_empty_sessions_prunes_them_on_startup() {
	let root = std::env::temp_dir().join(format!("coach_prune_legacy_{}", uuid::Uuid::now_v7()));
	std::fs::create_dir_all(&root).unwrap();
	let cfg = test_config(root.clone());
	{
		let store = CoachStore::open(&cfg.sqlite_db_path()).unwrap();
		let stale1 = roarel_domain::models::SessionId::new_v7();
		let stale2 = roarel_domain::models::SessionId::new_v7();
		let profile = roarel_domain::models::LearnerProfile::default();
		store.create_session(stale1, &profile, &[], 1_000).unwrap();
		store.create_session(stale2, &profile, &[], 2_000).unwrap();
		assert_eq!(store.list_sessions(10).unwrap().len(), 2);
	}

	let store = CoachStore::open(&cfg.sqlite_db_path()).unwrap();
	let providers = Arc::new(ProviderBundle::build_from_config(&cfg).unwrap());
	let audio = Arc::new(AudioEngine::new_headless());
	let (orch, _rx) = CoachOrchestrator::new(cfg.clone(), audio, providers, store).unwrap();

	assert!(
		orch.list_sessions(20).is_empty(),
		"startup must prune legacy 0-turn empty sessions"
	);
	let reopened = CoachStore::open(&cfg.sqlite_db_path()).unwrap();
	assert!(
		reopened.list_sessions(20).unwrap().is_empty(),
		"legacy empty rows must be removed from SQLite sessions table on startup"
	);

	drop(orch);
	drop(reopened);
	let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn course_drill_capture_scores_persists_replays_and_resets_by_accent() {
	let (root, cfg, audio, orch, rx) = spawn_test_orchestrator("coach_course_drill");

	while rx.try_recv().is_ok() {}

	orch.start_course_drill_capture("us_u0_d1".into(), TargetAccent::GeneralAmerican);
	orch.cancel_course_drill_capture();
	let mut saw_cancel_true = false;
	let mut saw_cancel_false = false;
	let cancel_deadline = Instant::now() + Duration::from_secs(1);
	while Instant::now() < cancel_deadline && !(saw_cancel_true && saw_cancel_false) {
		if let Ok(ev) = rx.recv_timeout(Duration::from_millis(20)) {
			match ev {
				PipelineEvent::CourseDrillListeningChanged(true) => saw_cancel_true = true,
				PipelineEvent::CourseDrillListeningChanged(false) => saw_cancel_false = true,
				_ => {}
			}
		}
	}
	assert!(saw_cancel_true && saw_cancel_false);
	assert!(orch.list_course_progress().is_empty());

	orch.start_course_drill_capture("us_u0_d1".into(), TargetAccent::GeneralAmerican);
	let sr = 16_000usize;
	let synth: Vec<f32> = (0..sr)
		.map(|i| {
			let t = i as f32 / sr as f32;
			(2.0 * std::f32::consts::PI * 200.0 * t).sin() * 0.15
		})
		.collect();
	audio.push_synthetic_capture_16k(&synth);
	orch.finish_course_drill_capture();

	let mut saw_listening_true = false;
	let mut saw_listening_false = false;
	let mut completed = None;
	let mut saw_user_turn = false;

	let deadline = Instant::now() + Duration::from_secs(5);
	while Instant::now() < deadline
		&& !(saw_listening_true && saw_listening_false && completed.is_some())
	{
		if let Ok(ev) = rx.recv_timeout(Duration::from_millis(50)) {
			match ev {
				PipelineEvent::CourseDrillListeningChanged(true) => saw_listening_true = true,
				PipelineEvent::CourseDrillListeningChanged(false) => saw_listening_false = true,
				PipelineEvent::CourseDrillCompleted(outcome) => completed = Some(*outcome),
				PipelineEvent::UserTurnCommitted(_) => saw_user_turn = true,
				_ => {}
			}
		}
	}

	assert!(
		saw_listening_true,
		"must emit CourseDrillListeningChanged(true)"
	);
	assert!(
		saw_listening_false,
		"must emit CourseDrillListeningChanged(false)"
	);
	assert!(
		!saw_user_turn,
		"course drill capture must not emit UserTurnCommitted"
	);

	let outcome = completed.expect("must emit CourseDrillCompleted");
	assert_eq!(outcome.drill_id, "us_u0_d1");
	assert_eq!(outcome.unit_id, "us_u0_diagnostic");
	assert_eq!(outcome.accent, TargetAccent::GeneralAmerican);
	assert!(!outcome.target_text.is_empty());
	assert!(!outcome.observed_text.is_empty());
	assert!(!outcome.words.is_empty(), "must include scored word timings");
	assert!(outcome.prosody.is_some(), "must include extracted prosody");
	assert_eq!(outcome.progress.drill_id, "us_u0_d1");
	assert_eq!(outcome.progress.accent, TargetAccent::GeneralAmerican);
	assert_eq!(outcome.progress.unit_id, "us_u0_diagnostic");
	assert_eq!(outcome.progress.attempts, 1);

	let persisted = orch.list_course_progress();
	assert_eq!(persisted.len(), 1);
	assert_eq!(persisted[0].drill_id, "us_u0_d1");
	assert_eq!(persisted[0].accent, TargetAccent::GeneralAmerican);
	assert_eq!(persisted[0].attempts, 1);

	assert!(
		orch.replay_last_course_drill(),
		"replay_last_course_drill must return true after a scored attempt"
	);
	assert!(
		audio.is_playing(),
		"replay_last_course_drill must enqueue attempt audio for playback"
	);

	assert_eq!(
		orch.reset_course_progress(TargetAccent::BritishRp),
		0,
		"resetting BritishRp must not remove GeneralAmerican progress"
	);
	assert_eq!(
		orch.list_course_progress().len(),
		1,
		"GeneralAmerican progress must remain after resetting BritishRp"
	);

	assert_eq!(
		orch.reset_course_progress(TargetAccent::GeneralAmerican),
		1,
		"resetting GeneralAmerican must delete persisted US course progress"
	);
	assert!(
		orch.list_course_progress().is_empty(),
		"course progress must be empty after resetting GeneralAmerican"
	);

	let turns = CoachStore::open(&cfg.sqlite_db_path())
		.unwrap()
		.list_turns(orch.active_session_id())
		.unwrap();
	assert!(
		turns.is_empty(),
		"course drill must not add any chat turns to storage"
	);

	drop(orch);
	let _ = std::fs::remove_dir_all(&root);
}

fn synth_sine_16k(duration_ms: usize, freq_hz: f32, peak: f32) -> Vec<f32> {
	let len = (STANDARD_SAMPLE_RATE_HZ as usize * duration_ms) / 1000;
	(0..len)
		.map(|i| {
			let t = i as f32 / STANDARD_SAMPLE_RATE_HZ as f32;
			(2.0 * std::f32::consts::PI * freq_hz * t).sin() * peak
		})
		.collect()
}

fn drain_until_ref_playback_true(rx: &std::sync::mpsc::Receiver<PipelineEvent>) -> bool {
	let deadline = Instant::now() + Duration::from_secs(1);
	while Instant::now() < deadline {
		if let Ok(PipelineEvent::ReferencePlaybackChanged(true)) =
			rx.recv_timeout(Duration::from_millis(20))
		{
			return true;
		}
	}
	false
}

#[test]
fn mic_test_capture_analyzes_quiet_clip_and_replays_raw_vs_normalized() {
	let (root, _cfg, audio, orch, rx) = spawn_test_orchestrator("coach_mic_test");
	while rx.try_recv().is_ok() {}

	assert_eq!(orch.audio_device_info().input_device_name, None);
	assert_eq!(orch.live_input_level().status, AudioLevelStatus::Silent);
	assert!(
		orch.replay_mic_test(MicTestReplayMode::Raw).is_none(),
		"replaying before any clip is captured must return None"
	);

	orch.on_toggle_talk();
	assert_eq!(orch.turn_state(), TurnState::Listening);
	assert!(
		!orch.start_mic_test_capture(),
		"mic test capture must refuse to start while a conversation turn is listening"
	);
	orch.on_cancel_listening();

	assert!(orch.start_mic_test_capture());
	let quiet_sine = synth_sine_16k(500, 300.0, 0.01414);
	audio.push_synthetic_capture_16k(&quiet_sine);

	let live = orch.live_input_level();
	assert_eq!(live.status, AudioLevelStatus::TooQuiet);

	let summary = orch
		.stop_mic_test_capture()
		.expect("500ms mic test capture must produce summary");
	assert_eq!(summary.duration_ms, 500);
	assert_eq!(summary.metrics.status, AudioLevelStatus::TooQuiet);
	assert!(
		summary.recommended_replay_gain_db > 10.0,
		"expected >10 dB recommended replay gain for -40 dBFS input, got {:.2} dB",
		summary.recommended_replay_gain_db
	);

	while rx.try_recv().is_ok() {}
	let raw_summary = orch
		.replay_mic_test(MicTestReplayMode::Raw)
		.expect("raw replay must return stored clip summary");
	assert_eq!(raw_summary, summary);
	assert!(audio.is_playing(), "raw replay must enqueue playback");
	assert!(
		drain_until_ref_playback_true(&rx),
		"raw replay must emit ReferencePlaybackChanged(true)"
	);
	assert!(
		orch.last_replay_normalization().is_none(),
		"raw replay must play at 1.0x without applying replay normalization"
	);

	while rx.try_recv().is_ok() {}
	let norm_summary = orch
		.replay_mic_test(MicTestReplayMode::Normalized)
		.expect("normalized replay must return stored clip summary");
	assert_eq!(norm_summary, summary);
	assert!(audio.is_playing(), "normalized replay must enqueue playback");
	assert!(
		drain_until_ref_playback_true(&rx),
		"normalized replay must emit ReferencePlaybackChanged(true)"
	);
	let applied = orch
		.last_replay_normalization()
		.expect("normalized replay must record applied ReplayNormalization");
	assert!(
		applied.gain_db > 10.0 && applied.gain_linear > 5.0,
		"normalized replay must significantly boost quiet speech, got {:.2}x ({:.2} dB)",
		applied.gain_linear,
		applied.gain_db
	);
	let boosted_peak = applied.input_metrics.linear_peak * applied.gain_linear;
	assert!(
		boosted_peak <= REPLAY_PEAK_CEILING + 1e-4,
		"boosted peak {boosted_peak:.4} must stay within REPLAY_PEAK_CEILING ({REPLAY_PEAK_CEILING})"
	);

	let unready_root =
		std::env::temp_dir().join(format!("coach_mic_test_unready_{}", uuid::Uuid::now_v7()));
	std::fs::create_dir_all(&unready_root).unwrap();
	let unready_cfg = ResolvedConfig {
		root_dir: unready_root.clone(),
		raw: AppConfig::parse_str(include_str!("../../../config.toml")).unwrap(),
	};
	let unready_store = CoachStore::open(&unready_cfg.sqlite_db_path()).unwrap();
	let unready_audio = Arc::new(AudioEngine::new_headless());
	let (unready_orch, _unready_rx) =
		CoachOrchestrator::new_async_bootstrap(unready_cfg, Arc::clone(&unready_audio), unready_store)
			.unwrap();
	assert!(!unready_orch.is_ready());
	assert!(
		unready_orch.start_mic_test_capture(),
		"mic test must work even before AI models finish loading"
	);
	unready_audio.push_synthetic_capture_16k(&quiet_sine);
	let unready_summary = unready_orch
		.stop_mic_test_capture()
		.expect("mic test stop must succeed when models are not ready");
	assert_eq!(unready_summary.metrics.status, AudioLevelStatus::TooQuiet);

	drop(unready_orch);
	drop(orch);
	let _ = std::fs::remove_dir_all(&unready_root);
	let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn play_turn_audio_slice_normalizes_quiet_wav_on_replay() {
	let (root, cfg, audio, orch, rx) = spawn_test_orchestrator("coach_replay_norm");
	while rx.try_recv().is_ok() {}

	let quiet_f32 = synth_sine_16k(800, 280.0, 0.01414);
	let quiet_i16 = f32_to_i16_pcm(&quiet_f32);
	let rel = "data/audio/quiet_turn.wav";
	write_pcm_i16_wav_atomic(
		&cfg.resolve_rel(rel),
		&quiet_i16,
		SampleRateHz(STANDARD_SAMPLE_RATE_HZ),
	)
	.unwrap();

	orch.play_turn_audio_slice(rel, None)
		.expect("full turn replay must succeed");
	assert!(audio.is_playing(), "full turn replay must enqueue playback");
	assert!(
		drain_until_ref_playback_true(&rx),
		"full turn replay must emit ReferencePlaybackChanged(true)"
	);
	let full_norm = orch
		.last_replay_normalization()
		.expect("full turn replay must apply replay normalization");
	assert_eq!(full_norm.input_metrics.status, AudioLevelStatus::TooQuiet);
	assert!(
		full_norm.gain_db > 10.0 && full_norm.gain_linear > 5.0,
		"quiet WAV replay must boost significantly, got {:.2}x ({:.2} dB)",
		full_norm.gain_linear,
		full_norm.gain_db
	);
	let full_peak = full_norm.input_metrics.linear_peak * full_norm.gain_linear;
	assert!(
		full_peak <= REPLAY_PEAK_CEILING + 1e-4,
		"boosted full turn peak {full_peak:.4} must not clip"
	);

	while rx.try_recv().is_ok() {}
	orch.play_turn_audio_slice(rel, Some((Millis(150), Millis(500))))
		.expect("sliced word replay must succeed");
	assert!(audio.is_playing(), "sliced word replay must enqueue playback");
	assert!(drain_until_ref_playback_true(&rx));
	let slice_norm = orch
		.last_replay_normalization()
		.expect("sliced word replay must apply replay normalization");
	assert!(
		slice_norm.gain_db > 10.0,
		"sliced quiet WAV must also boost cleanly, got {:.2} dB",
		slice_norm.gain_db
	);
	let slice_peak = slice_norm.input_metrics.linear_peak * slice_norm.gain_linear;
	assert!(
		slice_peak <= REPLAY_PEAK_CEILING + 1e-4,
		"boosted slice peak {slice_peak:.4} must not clip"
	);

	drop(orch);
	let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn cancel_mic_test_capture_restores_previous_clip() {
	let (root, _cfg, audio, orch, rx) = spawn_test_orchestrator("coach_mic_test_cancel");
	while rx.try_recv().is_ok() {}

	assert!(orch.start_mic_test_capture());
	audio.push_synthetic_capture_16k(&synth_sine_16k(500, 300.0, 0.1414));
	let first = orch
		.stop_mic_test_capture()
		.expect("first valid clip must be stored");
	assert_eq!(first.metrics.status, AudioLevelStatus::Good);

	assert!(orch.start_mic_test_capture());
	audio.push_synthetic_capture_16k(&synth_sine_16k(400, 300.0, 0.92));
	assert!(
		orch.replay_mic_test(MicTestReplayMode::Raw).is_none(),
		"replay must return None while actively recording"
	);
	orch.cancel_mic_test_capture();

	let after_cancel = orch
		.replay_mic_test(MicTestReplayMode::Raw)
		.expect("canceling second capture must restore prior clip");
	assert_eq!(after_cancel, first);

	assert!(orch.start_mic_test_capture());
	audio.push_synthetic_capture_16k(&synth_sine_16k(50, 300.0, 0.5));
	assert!(
		orch.stop_mic_test_capture().is_none(),
		"capture shorter than 150ms must return None"
	);
	let after_short = orch
		.replay_mic_test(MicTestReplayMode::Raw)
		.expect("too-short capture must also restore prior clip");
	assert_eq!(after_short, first);

	drop(orch);
	let _ = std::fs::remove_dir_all(&root);
}
