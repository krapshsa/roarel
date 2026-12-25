use roarel_audio::engine::AudioEngine;
pub use roarel_audio::level::{
	AudioDeviceInfo, AudioLevelMetrics, AudioLevelStatus, LiveInputLevel, ReplayNormalization,
};
use roarel_audio::level::compute_replay_normalization;
use roarel_audio::resample::resample_mono_sinc;
use roarel_audio::wav::{
	f32_to_i16_pcm, i16_to_f32_pcm, read_pcm_i16_wav, write_pcm_i16_wav_atomic,
};
use roarel_domain::audio_slicing::slice_word_with_default_padding;
use roarel_domain::feedback_parser::{
	build_completed_diagnosis, coach_json_schema, contains_cjk, parse_coach_llm_output,
};
use roarel_domain::fluency_sprint::{
	SprintRoundResult, parse_sprint_ae_output, sprint_ae_json_schema,
};
use roarel_domain::config::{ResolvedConfig, TargetAccent, TurnModeConfig, UiLocale};
use roarel_domain::course::{CourseDrillProgress, evaluate_course_drill, find_course_drill};
use roarel_domain::fsrs::{FsrsRating, schedule_review};
use roarel_domain::interview_rubric::{
	GeneratedCustomScenario, InterviewDebrief, TechnicalInterviewKind, custom_scenario_json_schema,
	evaluate_technical_interview, fallback_custom_scenario, interview_debrief_json_schema,
	parse_custom_scenario_output, parse_interview_debrief_output,
};
use roarel_domain::leetcode::parse_leetcode_scenario_tag;
use roarel_domain::material_parser::{parse_warmup_llm_output, warmup_json_schema};
use roarel_domain::system_design::parse_system_design_scenario_tag;
use roarel_domain::models::{
	ABNORMAL_PAUSE_THRESHOLD_MS, AnalysisStatus, CoachDiagnosis, EndingContour, FsrsState,
	LearnerMemoryItem, LearnerProfile, MaterialCard, MaterialId, MaterialSourceType, Millis,
	ProsodySummary, ReviewItem, ReviewItemId, ReviewItemKind, STANDARD_SAMPLE_RATE_HZ,
	SampleRateHz, SessionId, SessionSummary, TurnId, TurnRecord, TurnRole, UserSettings,
};
use roarel_domain::prosody::{
	ShadowingOverlay, build_prosody_summary, build_shadowing_overlay, compute_caf_fluency,
	compute_wpm, detect_abnormal_pauses, detect_lexical_stress_mismatches,
	format_acoustic_summary_for_llm, normalize_f0_to_semitones,
};
use roarel_domain::turn_fsm::{TurnAction, TurnControlMode, TurnEvent, TurnState, transition};
use roarel_providers::assets::{
	BootstrapInventory, BootstrapOutcome, BootstrapPhase, BootstrapProgress, MirrorPreference,
	download_core_assets, inspect_bootstrap_inventory,
};
use roarel_providers::g2p_en::{find_first_clause_boundary, find_safe_sentence_boundary};
use roarel_providers::llama_server::LlamaServerGuard;
use roarel_providers::llama_tts::EMBEDDED_WARMUP_WAV;
use roarel_providers::registry::{
	InstalledRuntimeInfo, ProviderBundle, inspect_installed_runtime,
};
use roarel_providers::traits::{AsrMode, ChatMessage, LlmRequest, TtsAudioChunk};
use roarel_storage::CoachStore;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use tokio::sync::mpsc as tokio_mpsc;
use tokio_util::sync::CancellationToken;

pub type SwitchedSession = (SessionId, Vec<TurnRecord>, Vec<CoachDiagnosis>);

#[derive(Debug, Clone)]
pub struct RetryDrillOutcome {
	pub source_turn_id: TurnId,
	pub target_text: String,
	pub observed_text: String,
	pub before_score: f32,
	pub after_score: f32,
	pub words: Vec<roarel_domain::models::WordTiming>,
}

#[derive(Debug, Clone)]
pub struct ReviewDrillOutcome {
	pub item_id: ReviewItemId,
	pub target_sentence: String,
	pub observed_text: String,
	pub overall_score: f32,
	pub words: Vec<roarel_domain::models::WordTiming>,
}

#[derive(Debug, Clone)]
pub struct WordDrillOutcome {
	pub target_word: String,
	pub observed_text: String,
	pub score: f32,
	pub word_timing: Option<roarel_domain::models::WordTiming>,
}

#[derive(Debug, Clone)]
pub struct CourseDrillOutcome {
	pub drill_id: String,
	pub unit_id: String,
	pub accent: TargetAccent,
	pub target_text: String,
	pub observed_text: String,
	pub overall_score: f32,
	pub pronunciation_score: f32,
	pub contour_matched: Option<bool>,
	pub ending_contour: Option<EndingContour>,
	pub passed: bool,
	pub words: Vec<roarel_domain::models::WordTiming>,
	pub prosody: Option<ProsodySummary>,
	pub progress: CourseDrillProgress,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MicTestReplayMode {
	Raw,
	Normalized,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MicTestClipSummary {
	pub duration_ms: u32,
	pub metrics: AudioLevelMetrics,
	pub recommended_replay_gain_db: f32,
}

#[derive(Debug, Clone)]
struct StoredMicTestClip {
	pcm_i16: Vec<i16>,
	summary: MicTestClipSummary,
}

#[derive(Debug, Clone, Default)]
enum MicTestState {
	#[default]
	Idle,
	IdleWithClip(StoredMicTestClip),
	Recording {
		previous: Option<StoredMicTestClip>,
	},
}

#[derive(Debug, Clone)]
pub enum PipelineEvent {
	SetupRequired(Box<BootstrapInventory>),
	BootstrapProgress(Box<BootstrapProgress>),
	BootstrapPaused(Box<BootstrapProgress>),
	BootstrapFailed {
		error: String,
		progress: Option<Box<BootstrapProgress>>,
	},
	BootstrapCompleted(Box<BootstrapInventory>),
	EnginesLoading(String),
	EnginesReady,
	EnginesFailed(String),
	TurnStateChanged(TurnState),
	UserTurnCommitted(TurnRecord),
	AssistantStreamStart { turn_id: TurnId },
	AssistantTokenDelta { turn_id: TurnId, delta: String },
	AssistantTurnCompleted(TurnRecord),
	CoachCardUpdated(Box<CoachDiagnosis>),
	RetryDrillCompleted(RetryDrillOutcome),
	ReviewListeningChanged(bool),
	ReviewDrillCompleted(ReviewDrillOutcome),
	WordDrillListeningChanged(bool),
	WordDrillCompleted(WordDrillOutcome),
	CourseDrillListeningChanged(bool),
	CourseDrillCompleted(Box<CourseDrillOutcome>),
	SprintListeningChanged(bool),
	SprintRoundCompleted(Box<SprintRoundResult>),
	ShadowingOverlayReady {
		turn_id: TurnId,
		overlay: ShadowingOverlay,
	},
	DueReviewCountChanged(usize),
	MaterialsUpdated(Vec<MaterialCard>),
	ReferencePlaybackChanged(bool),
	CustomScenarioGenerated(Box<GeneratedCustomScenario>),
	InterviewDebriefReady(Box<InterviewDebrief>),
	StatusMessage(String),
}

struct SlowPathJob {
	session_id: SessionId,
	turn_id: TurnId,
	wav_path: Option<PathBuf>,
	fast_transcript: String,
	duration_ms: Millis,
	ui_locale: UiLocale,
	target_accent: TargetAccent,
	technical_interview_kind: Option<TechnicalInterviewKind>,
}

struct PendingRetryDrill {
	source_turn_id: TurnId,
	target_text: String,
	before_score: f32,
}

struct ActiveSprintRound {
	round_index: u8,
	target_seconds: u32,
	topic_prompt: String,
}

struct OrchestratorState {
	session_id: SessionId,
	session_persisted: bool,
	seq: u32,
	settings: UserSettings,
	profile: LearnerProfile,
	mode: TurnControlMode,
	turn_state: TurnState,
	history: Vec<ChatMessage>,
	active_fast_cancel: Option<CancellationToken>,
	active_reference_cancel: Option<CancellationToken>,
	reference_playback_gen: u64,
	reference_tts_running: bool,
	hands_free_silence_ms: u32,
	last_smart_turn_check_ms: u32,
	pending_retry: Option<PendingRetryDrill>,
	active_review_drill: Option<(ReviewItemId, String)>,
	active_word_drill: Option<String>,
	active_course_drill: Option<(String, TargetAccent)>,
	active_sprint_round: Option<ActiveSprintRound>,
	last_word_drill_pcm: Option<Vec<i16>>,
	last_course_drill_pcm: Option<Vec<i16>>,
	mic_test: MicTestState,
	last_replay_normalization: Option<ReplayNormalization>,
	mission_target_turns: u8,
	mission_target_phrases: Vec<String>,
	scenario_directive: Option<String>,
	technical_interview_kind: Option<TechnicalInterviewKind>,
	active_curveball: Option<String>,
}

pub struct CoachOrchestrator {
	config: Arc<ResolvedConfig>,
	audio: Arc<AudioEngine>,
	providers: Arc<RwLock<Option<Arc<ProviderBundle>>>>,
	store: Arc<Mutex<CoachStore>>,
	inner: Arc<Mutex<OrchestratorState>>,
	slow_tx: tokio_mpsc::UnboundedSender<SlowPathJob>,
	ui_tx: std::sync::mpsc::Sender<PipelineEvent>,
	download_cancel: Arc<Mutex<Option<Arc<AtomicBool>>>>,
	engine_loading: Arc<AtomicBool>,
	rt: tokio::runtime::Runtime,
}

struct AtomicFlagResetGuard(Arc<AtomicBool>);

impl Drop for AtomicFlagResetGuard {
	fn drop(&mut self) {
		self.0.store(false, Ordering::Release);
	}
}

struct DownloadCancelGuard(Arc<Mutex<Option<Arc<AtomicBool>>>>);

impl Drop for DownloadCancelGuard {
	fn drop(&mut self) {
		if let Ok(mut guard) = self.0.lock() {
			*guard = None;
		}
	}
}

impl CoachOrchestrator {
	pub fn new(
		config: ResolvedConfig,
		audio: Arc<AudioEngine>,
		providers: Arc<ProviderBundle>,
		store: CoachStore,
	) -> anyhow::Result<(Self, std::sync::mpsc::Receiver<PipelineEvent>)> {
		Self::build_internal(config, audio, Some(providers), store, false)
	}

	pub fn new_async_bootstrap(
		config: ResolvedConfig,
		audio: Arc<AudioEngine>,
		store: CoachStore,
	) -> anyhow::Result<(Self, std::sync::mpsc::Receiver<PipelineEvent>)> {
		Self::build_internal(config, audio, None, store, true)
	}

	fn build_internal(
		config: ResolvedConfig,
		audio: Arc<AudioEngine>,
		initial_providers: Option<Arc<ProviderBundle>>,
		store: CoachStore,
		spawn_bootstrap: bool,
	) -> anyhow::Result<(Self, std::sync::mpsc::Receiver<PipelineEvent>)> {
		let rt = tokio::runtime::Builder::new_multi_thread()
			.worker_threads(4)
			.enable_all()
			.build()?;

		let settings = store
			.load_user_settings()
			.ok()
			.flatten()
			.unwrap_or_else(|| UserSettings::from_learner_config(&config.raw.learner));

		let profile = LearnerProfile {
			ui_locale: settings.ui_locale,
			target_accent: settings.target_accent,
			proficiency_level: settings.proficiency_level.clone(),
			scenario: config.raw.learner.scenario.clone(),
			speech_rate: settings.speech_rate,
			voice_reference_rel_path: if config.raw.learner.voice_reference_path.is_empty() {
				None
			} else {
				Some(config.raw.learner.voice_reference_path.clone())
			},
			voice_id: settings.voice_id.clone(),
		};

		let mode = turn_control_mode_from_settings(&settings);
		let mission_target_turns = settings.mission_target_turns;

		let _ = store.delete_empty_sessions();
		let (session_id, existing_turns, session_persisted) =
			if let Some((sid, _)) = store.latest_session()? {
				let turns = store.list_turns(sid)?;
				if !turns.is_empty() {
					(sid, turns, true)
				} else {
					(SessionId::new_v7(), Vec::new(), false)
				}
			} else {
				(SessionId::new_v7(), Vec::new(), false)
			};

		let seq = existing_turns.last().map(|t| t.seq).unwrap_or(0);
		let history = turns_to_chat_history(&existing_turns);

		let store = Arc::new(Mutex::new(store));
		let config = Arc::new(config);
		let providers_slot = Arc::new(RwLock::new(initial_providers));
		let (ui_tx, ui_rx) = std::sync::mpsc::channel();
		let (slow_tx, slow_rx) = tokio_mpsc::unbounded_channel();

		let inner = Arc::new(Mutex::new(OrchestratorState {
			session_id,
			session_persisted,
			seq,
			settings,
			profile,
			mode,
			turn_state: TurnState::Idle,
			history,
			active_fast_cancel: None,
			active_reference_cancel: None,
			reference_playback_gen: 0,
			reference_tts_running: false,
			hands_free_silence_ms: 0,
			last_smart_turn_check_ms: 0,
			pending_retry: None,
			active_review_drill: None,
			active_word_drill: None,
			active_course_drill: None,
			active_sprint_round: None,
			last_word_drill_pcm: None,
			last_course_drill_pcm: None,
			mic_test: MicTestState::Idle,
			last_replay_normalization: None,
			mission_target_turns,
			mission_target_phrases: Vec::new(),
			scenario_directive: None,
			technical_interview_kind: None,
			active_curveball: None,
		}));

		let download_cancel = Arc::new(Mutex::new(None));
		let engine_loading = Arc::new(AtomicBool::new(false));

		if spawn_bootstrap {
			let inventory = inspect_bootstrap_inventory(&config);
			if inventory.needs_core_setup {
				let _ = ui_tx.send(PipelineEvent::SetupRequired(Box::new(inventory)));
			} else {
				Self::spawn_engine_load(
					rt.handle(),
					Arc::clone(&config),
					Arc::clone(&providers_slot),
					Arc::clone(&engine_loading),
					ui_tx.clone(),
				);
			}
		} else {
			let _ = ui_tx.send(PipelineEvent::EnginesReady);
		}

		Self::spawn_slow_worker(
			rt.handle(),
			slow_rx,
			Arc::clone(&providers_slot),
			Arc::clone(&store),
			Arc::clone(&inner),
			ui_tx.clone(),
		);

		Ok((
			Self {
				config,
				audio,
				providers: providers_slot,
				store,
				inner,
				slow_tx,
				ui_tx,
				download_cancel,
				engine_loading,
				rt,
			},
			ui_rx,
		))
	}

	fn spawn_engine_load(
		rt_handle: &tokio::runtime::Handle,
		cfg_bg: Arc<ResolvedConfig>,
		prov_bg: Arc<RwLock<Option<Arc<ProviderBundle>>>>,
		engine_loading: Arc<AtomicBool>,
		ui_bg: std::sync::mpsc::Sender<PipelineEvent>,
	) {
		if engine_loading
			.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
			.is_err()
		{
			return;
		}
		let load_guard = AtomicFlagResetGuard(engine_loading);
		rt_handle.spawn(async move {
			let _load_guard = load_guard;
			let info = inspect_installed_runtime(&cfg_bg);
			let _ = ui_bg.send(PipelineEvent::EnginesLoading(format!(
				"啟動引擎與載入模型中 ({})...",
				info.active_summary
			)));
			let cfg_for_block = Arc::clone(&cfg_bg);
			let prov_for_drop = Arc::clone(&prov_bg);
			let built = tokio::task::spawn_blocking(move || {
				let previous = prov_for_drop.write().unwrap().take();
				drop(previous);
				let custom_warmup_wav = cfg_for_block
					.active_profile()
					.tts_speaker_us_wav
					.as_deref()
					.map(|rel| cfg_for_block.resolve_rel(rel))
					.filter(|p| p.exists())
					.and_then(|p| std::fs::read(p).ok())
					.filter(|b| b.len() >= 44);
				ProviderBundle::build_from_config(&cfg_for_block)
					.map(|bundle| (bundle, custom_warmup_wav))
			})
			.await;

			match built {
				Ok(Ok((bundle, custom_warmup_wav))) => {
					let bundle = Arc::new(bundle);
					let llama_url = bundle
						.llama_guard
						.as_ref()
						.map(|g| g.base_url().to_string());
					let tts_url = bundle.tts_base_url();
					let bundle_for_tts = Arc::clone(&bundle);
					let native_audio = bundle.llm.supports_native_audio();
					*prov_bg.write().unwrap() = Some(bundle);

					if let Some(url) = llama_url {
						let _ = ui_bg.send(PipelineEvent::EnginesLoading(format!(
							"CPU ONNX 就緒，等待 Vulkan GPU 載入並預熱著色器 ({})...",
							info.active_summary
						)));
						let ui_llm = ui_bg.clone();
						let llm_wait_and_warm = async move {
							LlamaServerGuard::poll_health_url(&url, 120).await?;
							let _ = ui_llm.send(PipelineEvent::EnginesLoading(
								"Vulkan GPU 已載入，正在預熱 Gemma 4 與 Qwen3-TTS 著色器（避免首句卡頓）..."
									.into(),
							));
							let wav_bytes = if native_audio {
								Some(
									custom_warmup_wav
										.as_deref()
										.unwrap_or(EMBEDDED_WARMUP_WAV),
								)
							} else {
								None
							};
							let _ = LlamaServerGuard::warmup_llm_url(&url, wav_bytes).await;
							Ok::<(), roarel_providers::ProviderError>(())
						};
						let bundle_tts_warm = Arc::clone(&bundle_for_tts);
						let tts_wait_and_warm = async move {
							if let Some(t_url) = tts_url {
								LlamaServerGuard::poll_health_url(&t_url, 45).await?;
								bundle_tts_warm.tts.warmup().await?;
							}
							Ok::<(), roarel_providers::ProviderError>(())
						};
						let (llm_res, tts_res) =
							tokio::join!(llm_wait_and_warm, tts_wait_and_warm);
						let mut tts_used_cpu_fallback = false;
						let tts_ready = if tts_res.is_ok() {
							true
						} else {
							let _ = ui_bg.send(PipelineEvent::EnginesLoading(
								"Qwen3-TTS Vulkan 預熱失敗，自動切換為 CPU 模式重啟 Qwen3-TTS..."
									.into(),
							));
							let bundle_cpu = Arc::clone(&bundle_for_tts);
							let cfg_cpu = Arc::clone(&cfg_bg);
							let respawned = tokio::task::spawn_blocking(move || {
								bundle_cpu.respawn_tts_server_cpu(&cfg_cpu)
							})
							.await;
							match respawned {
								Ok(Ok(cpu_url)) => {
									let cpu_ok = async {
										LlamaServerGuard::poll_health_url(&cpu_url, 60).await?;
										bundle_for_tts.tts.warmup().await?;
										Ok::<(), roarel_providers::ProviderError>(())
									}
									.await
									.is_ok();
									if cpu_ok {
										tts_used_cpu_fallback = true;
										true
									} else {
										bundle_for_tts.shutdown_tts_server();
										false
									}
								}
								_ => {
									bundle_for_tts.shutdown_tts_server();
									false
								}
							}
						};
						match llm_res {
							Ok(()) => {
								let _ = ui_bg.send(PipelineEvent::EnginesReady);
								let msg = if tts_ready && !tts_used_cpu_fallback {
									format!(
										"全部離線引擎預熱完成 ({})。按 [Space] 開始說話。",
										info.active_summary
									)
								} else if tts_used_cpu_fallback {
									format!(
										"離線 LLM 已預熱就緒，Qwen3-TTS 改用 CPU 模式運作 ({})。按 [Space] 開始說話。",
										info.active_summary
									)
								} else {
									format!(
										"離線 LLM 已預熱就緒，但 Qwen3-TTS 啟動失敗 ({})。",
										info.active_summary
									)
								};
								let _ = ui_bg.send(PipelineEvent::StatusMessage(msg));
							}
							Err(err) => {
								let _ = ui_bg.send(PipelineEvent::EnginesFailed(err.to_string()));
							}
						}
					} else {
						let _ = ui_bg.send(PipelineEvent::EnginesReady);
						let _ = ui_bg.send(PipelineEvent::StatusMessage(
							"Engines ready (mock_dev). Press [Space] or click Simulate Turn."
								.into(),
						));
					}
				}
				Ok(Err(err)) => {
					let _ = ui_bg.send(PipelineEvent::EnginesFailed(err.to_string()));
				}
				Err(join_err) => {
					let _ = ui_bg.send(PipelineEvent::EnginesFailed(join_err.to_string()));
				}
			}
		});
	}

	pub fn bootstrap_inventory(&self) -> BootstrapInventory {
		inspect_bootstrap_inventory(&self.config)
	}

	pub fn start_asset_download(&self, mirror: MirrorPreference) {
		let cancel = {
			let mut guard = self.download_cancel.lock().unwrap();
			if guard.is_some() {
				return;
			}
			let token = Arc::new(AtomicBool::new(false));
			*guard = Some(Arc::clone(&token));
			token
		};

		let cfg = Arc::clone(&self.config);
		let ui_tx = self.ui_tx.clone();
		let cancel_slot = Arc::clone(&self.download_cancel);
		let providers = Arc::clone(&self.providers);
		let engine_loading = Arc::clone(&self.engine_loading);
		let rt_handle = self.rt.handle().clone();

		std::thread::spawn(move || {
			let _clear_guard = DownloadCancelGuard(cancel_slot);
			let mut last_progress: Option<BootstrapProgress> = None;

			let result = download_core_assets(&cfg, mirror, cancel, |prog| {
				last_progress = Some(prog.clone());
				let _ = ui_tx.send(PipelineEvent::BootstrapProgress(Box::new(prog)));
			});

			match result {
				Ok(BootstrapOutcome::Completed { .. }) => {
					let inventory = inspect_bootstrap_inventory(&cfg);
					let _ = ui_tx.send(PipelineEvent::BootstrapCompleted(Box::new(
						inventory.clone(),
					)));
					if !inventory.needs_core_setup && providers.read().unwrap().is_none() {
						Self::spawn_engine_load(
							&rt_handle,
							cfg,
							providers,
							engine_loading,
							ui_tx,
						);
					}
				}
				Ok(BootstrapOutcome::Paused {
					completed_files,
					total_files,
					..
				}) => {
					let mut progress = last_progress.unwrap_or_else(|| BootstrapProgress {
						phase: BootstrapPhase::Paused,
						overall_downloaded_bytes: 0,
						overall_total_bytes: 0,
						current_group_id: None,
						current_file_label: String::new(),
						current_file_downloaded_bytes: 0,
						current_file_total_bytes: 0,
						resumed_from_bytes: 0,
						speed_bytes_per_sec: 0.0,
						eta_seconds: None,
						active_source_host: String::new(),
						completed_files,
						total_files,
						groups: Vec::new(),
						message: "Download paused.".into(),
					});
					progress.phase = BootstrapPhase::Paused;
					let _ = ui_tx.send(PipelineEvent::BootstrapPaused(Box::new(progress)));
				}
				Err(err) => {
					let _ = ui_tx.send(PipelineEvent::BootstrapFailed {
						error: err.to_string(),
						progress: last_progress.map(Box::new),
					});
				}
			}
		});
	}

	pub fn pause_asset_download(&self) {
		if let Some(token) = self.download_cancel.lock().unwrap().as_ref() {
			token.store(true, Ordering::Release);
		}
	}

	pub fn retry_load_engines(&self) {
		let inventory = inspect_bootstrap_inventory(&self.config);
		if inventory.needs_core_setup {
			let _ = self
				.ui_tx
				.send(PipelineEvent::SetupRequired(Box::new(inventory)));
			return;
		}
		Self::spawn_engine_load(
			self.rt.handle(),
			Arc::clone(&self.config),
			Arc::clone(&self.providers),
			Arc::clone(&self.engine_loading),
			self.ui_tx.clone(),
		);
	}

	fn current_providers(&self) -> Option<Arc<ProviderBundle>> {
		self.providers.read().unwrap().clone()
	}

	pub fn is_ready(&self) -> bool {
		self.providers.read().unwrap().is_some()
	}

	pub fn load_initial_snapshot(
		&self,
	) -> (Vec<TurnRecord>, Vec<CoachDiagnosis>, usize, Vec<MaterialCard>) {
		let sid = self.inner.lock().unwrap().session_id;
		let store = self.store.lock().unwrap();
		let turns = store.list_turns(sid).unwrap_or_default();
		let cards = store.list_turn_analyses(sid).unwrap_or_default();
		let due_count = store
			.count_due_review_items_for_session(sid, now_epoch_ms())
			.unwrap_or(0);
		let materials = store.list_materials().unwrap_or_default();
		(turns, cards, due_count, materials)
	}

	pub fn settings(&self) -> UserSettings {
		self.inner.lock().unwrap().settings.clone()
	}

	pub fn update_settings(&self, next: UserSettings) {
		let to_save = {
			let mut st = self.inner.lock().unwrap();
			st.profile.ui_locale = next.ui_locale;
			st.profile.target_accent = next.target_accent;
			st.profile.voice_id = next.voice_id.clone();
			st.profile.proficiency_level = next.proficiency_level.clone();
			st.profile.speech_rate = next.speech_rate;
			st.mode = turn_control_mode_from_settings(&next);
			st.hands_free_silence_ms = 0;
			st.last_smart_turn_check_ms = 0;
			st.mission_target_turns = next.mission_target_turns;
			st.settings = next;
			st.settings.clone()
		};
		let _ = self
			.store
			.lock()
			.unwrap()
			.save_user_settings(&to_save, now_epoch_ms());
	}

	pub fn set_mission_context(
		&self,
		target_turns: u8,
		target_phrases: Vec<String>,
		scenario_directive: Option<String>,
		technical_interview_kind: Option<TechnicalInterviewKind>,
	) {
		let mut st = self.inner.lock().unwrap();
		st.mission_target_turns = target_turns;
		st.mission_target_phrases = target_phrases;
		st.scenario_directive = scenario_directive;
		st.technical_interview_kind = technical_interview_kind;
	}

	pub fn set_active_curveball(&self, prompt_injection: Option<String>) {
		let cleaned = prompt_injection
			.map(|s| s.trim().to_string())
			.filter(|s| !s.is_empty());
		self.inner.lock().unwrap().active_curveball = cleaned;
	}

	pub fn generate_custom_scenario(&self, user_prompt: String) {
		let locale = self.inner.lock().unwrap().profile.ui_locale;
		let providers = self.current_providers();
		let ui_tx = self.ui_tx.clone();
		self.rt.handle().spawn(async move {
			let trimmed = user_prompt.trim();
			if trimmed.is_empty() {
				let result = fallback_custom_scenario("", locale);
				let _ = ui_tx.send(PipelineEvent::CustomScenarioGenerated(Box::new(result)));
				return;
			}
			let generated = if let Some(prov) = providers {
				let ui_lang = match locale {
					UiLocale::ZhTw => "Traditional Chinese (繁體中文, Taiwan usage)",
					UiLocale::ZhCn => "Simplified Chinese (简体中文, Mainland usage)",
					UiLocale::En => "English",
				};
				let prompt = format!(
					"Learner's desired scenario:\n\"{trimmed}\"\n\n\
					 Generate a focused spoken English roleplay mission in strict JSON:\n\
					 - title: short 3-8 word title in {ui_lang}.\n\
					 - scene_summary: concise 1-2 sentence scene setup and goal in {ui_lang}.\n\
					 - interlocutor_role: ENGLISH ONLY persona and behavioral instructions for the AI partner.\n\
					 - starter_question: ENGLISH ONLY natural in-character spoken opening line (1-2 sentences, no markdown, no Chinese).\n\
					 - target_phrases: 3 natural ENGLISH ONLY phrases tailored to this scene, each with an ENGLISH ONLY spoken example_sentence and a concise meaning in {ui_lang}."
				);
				match prov
					.llm
					.complete_json(
						LlmRequest {
							messages: vec![
								ChatMessage {
									role: "system".into(),
									content: "You design realistic spoken English roleplay missions for adult learners. Output strict JSON only.".into(),
								},
								ChatMessage {
									role: "user".into(),
									content: prompt,
								},
							],
							thinking: false,
							json_schema: Some(custom_scenario_json_schema(locale)),
							max_tokens: 900,
							temperature: 0.5,
							input_audio_wav: None,
						},
						CancellationToken::new(),
					)
					.await
				{
					Ok(raw) => match parse_custom_scenario_output(&raw) {
						Ok(parsed) => parsed,
						Err(err) => {
							tracing::warn!(error = %err, "custom scenario parse failed; using fallback");
							fallback_custom_scenario(&user_prompt, locale)
						}
					},
					Err(err) => {
						tracing::warn!(error = %err, "custom scenario LLM failed; using fallback");
						fallback_custom_scenario(&user_prompt, locale)
					}
				}
			} else {
				fallback_custom_scenario(&user_prompt, locale)
			};
			let _ = ui_tx.send(PipelineEvent::CustomScenarioGenerated(Box::new(generated)));
		});
	}

	pub fn generate_interview_debrief(
		&self,
		kind: TechnicalInterviewKind,
		problem_label: String,
		scratchpad_notes: String,
	) {
		let (locale, accent, history) = {
			let st = self.inner.lock().unwrap();
			(
				st.profile.ui_locale,
				st.profile.target_accent,
				st.history.clone(),
			)
		};
		let providers = self.current_providers();
		let ui_tx = self.ui_tx.clone();
		self.rt.handle().spawn(async move {
			let user_utterances: Vec<&str> = history
				.iter()
				.filter(|m| m.role == "user")
				.map(|m| m.content.as_str())
				.collect();
			let trimmed_notes = scratchpad_notes.trim();
			let debrief = if let Some(prov) = providers
				&& (!user_utterances.is_empty() || !trimmed_notes.is_empty())
			{
				let kind_label = match kind {
					TechnicalInterviewKind::LeetCode => "LeetCode Coding Interview",
					TechnicalInterviewKind::SystemDesign => "System Design Architecture Interview",
				};
				let ui_lang = match locale {
					UiLocale::ZhTw => "Traditional Chinese (繁體中文, Taiwan usage)",
					UiLocale::ZhCn => "Simplified Chinese (简体中文, Mainland usage)",
					UiLocale::En => "concise English",
				};
				let accent_str = match accent {
					TargetAccent::GeneralAmerican => "General American English",
					TargetAccent::BritishRp => "British English (RP)",
				};
				let transcript_lines: Vec<String> = history
					.iter()
					.rev()
					.take(20)
					.collect::<Vec<_>>()
					.into_iter()
					.rev()
					.map(|m| {
						let speaker = if m.role == "user" {
							"Candidate"
						} else {
							"Interviewer"
						};
						format!("{speaker}: {}", m.content.trim())
					})
					.collect();
				let mut user_prompt = format!(
					"Interview type: {kind_label}\n\
					 Problem: {problem_label}\n\n\
					 Transcript:\n{}",
					transcript_lines.join("\n")
				);
				if !trimmed_notes.is_empty() {
					user_prompt.push_str("\n\nCandidate scratchpad notes:\n");
					user_prompt.push_str(trimmed_notes);
				}
				user_prompt.push_str(&format!(
					"\n\nEvaluate the candidate strictly and return JSON matching the schema:\n\
					 - hire_signal: one of \"Strong Hire\", \"Hire\", \"Lean Hire\", or \"No Hire\".\n\
					 - summary_zh: 1-2 concise sentences written in {ui_lang}.\n\
					 - strengths_zh: up to 3 concrete observed strengths written in {ui_lang}.\n\
					 - gaps_zh: up to 3 concrete gaps or next-round improvements written in {ui_lang}.\n\
					 - model_answer_en: ENGLISH ONLY ({accent_str}), 2-4 crisp spoken executive summary sentences suitable for TTS playback and shadowing. No markdown, no Chinese."
				));
				match prov
					.llm
					.complete_json(
						LlmRequest {
							messages: vec![
								ChatMessage {
									role: "system".into(),
									content: "You are a calibrated senior/staff technical hiring committee interviewer producing a structured post-interview debrief. Output strict JSON only.".into(),
								},
								ChatMessage {
									role: "user".into(),
									content: user_prompt,
								},
							],
							thinking: false,
							json_schema: Some(interview_debrief_json_schema()),
							max_tokens: 900,
							temperature: 0.2,
							input_audio_wav: None,
						},
						CancellationToken::new(),
					)
					.await
				{
					Ok(raw) => match parse_interview_debrief_output(&raw) {
						Ok(parsed) => parsed,
						Err(err) => {
							tracing::warn!(error = %err, "interview debrief parse failed; using deterministic fallback");
							build_fallback_interview_debrief(
								kind,
								&problem_label,
								&user_utterances,
								&scratchpad_notes,
								locale,
							)
						}
					},
					Err(err) => {
						tracing::warn!(error = %err, "interview debrief LLM failed; using deterministic fallback");
						build_fallback_interview_debrief(
							kind,
							&problem_label,
							&user_utterances,
							&scratchpad_notes,
							locale,
						)
					}
				}
			} else {
				build_fallback_interview_debrief(
					kind,
					&problem_label,
					&user_utterances,
					&scratchpad_notes,
					locale,
				)
			};
			let _ = ui_tx.send(PipelineEvent::InterviewDebriefReady(Box::new(debrief)));
		});
	}

	pub fn start_mission_opening(&self, opening_text: String) {
		let text = opening_text.trim().to_string();
		if text.is_empty() {
			return;
		}
		let (session_id, seq, profile) = {
			let mut st = self.inner.lock().unwrap();
			st.seq += 1;
			st.history.push(ChatMessage {
				role: "assistant".into(),
				content: text.clone(),
			});
			(st.session_id, st.seq, st.profile.clone())
		};
		let turn = TurnRecord {
			turn_id: TurnId::new_v7(),
			session_id,
			seq,
			role: TurnRole::Assistant,
			fast_transcript: text.clone(),
			audio_rel_path: None,
			duration_ms: Millis(0),
			created_at_epoch_ms: now_epoch_ms(),
		};
		let _ = ensure_session_persisted(&self.store, &self.inner, session_id, &profile);
		let _ = self.store.lock().unwrap().insert_turn(&turn);
		let _ = self.ui_tx.send(PipelineEvent::AssistantTurnCompleted(turn));
		if self.is_ready() {
			self.speak_reference_text(text);
		}
	}

	pub fn profile(&self) -> LearnerProfile {
		self.inner.lock().unwrap().profile.clone()
	}

	pub fn mode(&self) -> TurnControlMode {
		self.inner.lock().unwrap().mode
	}

	pub fn turn_state(&self) -> TurnState {
		self.inner.lock().unwrap().turn_state
	}

	pub fn active_session_id(&self) -> SessionId {
		self.inner.lock().unwrap().session_id
	}

	pub fn runtime_info(&self) -> InstalledRuntimeInfo {
		inspect_installed_runtime(&self.config)
	}

	pub fn list_sessions(&self, limit: usize) -> Vec<SessionSummary> {
		self.store
			.lock()
			.unwrap()
			.list_non_empty_sessions(limit)
			.unwrap_or_default()
	}

	pub fn list_due_review_items(&self, limit: usize) -> Vec<ReviewItem> {
		let sid = self.active_session_id();
		self.store
			.lock()
			.unwrap()
			.list_due_review_items_for_session(sid, now_epoch_ms(), limit)
			.unwrap_or_default()
	}

	pub fn list_all_due_review_items(&self, limit: usize) -> Vec<ReviewItem> {
		self.store
			.lock()
			.unwrap()
			.list_due_review_items(now_epoch_ms(), limit)
			.unwrap_or_default()
	}

	pub fn count_due_review_items_for_active_session(&self) -> usize {
		let sid = self.active_session_id();
		self.store
			.lock()
			.unwrap()
			.count_due_review_items_for_session(sid, now_epoch_ms())
			.unwrap_or(0)
	}

	pub fn count_all_due_review_items(&self) -> usize {
		self.store
			.lock()
			.unwrap()
			.count_due_review_items(now_epoch_ms())
			.unwrap_or(0)
	}

	pub fn switch_to_session(
		&self,
		session_id: SessionId,
	) -> anyhow::Result<(Vec<TurnRecord>, Vec<CoachDiagnosis>)> {
		self.trigger_barge_in_or_cancel();
		let (turns, cards, saved_profile, due_count) = {
			let store = self.store.lock().unwrap();
			let turns = store.list_turns(session_id)?;
			let cards = store.list_turn_analyses(session_id)?;
			let prof = store.get_session_profile(session_id)?;
			let due = store
				.count_due_review_items_for_session(session_id, now_epoch_ms())
				.unwrap_or(0);
			(turns, cards, prof, due)
		};
		let seq = turns.last().map(|t| t.seq).unwrap_or(0);
		let history = turns_to_chat_history(&turns);
		{
			let mut st = self.inner.lock().unwrap();
			st.session_id = session_id;
			st.session_persisted = true;
			st.seq = seq;
			st.history = history;
			st.turn_state = TurnState::Idle;
			if let Some(p) = saved_profile {
				st.profile.scenario = p.scenario;
				st.profile.target_accent = p.target_accent;
				if p.voice_id.is_some() {
					st.profile.voice_id = p.voice_id;
				}
			}
			st.scenario_directive = None;
			st.active_curveball = None;
			st.technical_interview_kind =
				if parse_leetcode_scenario_tag(&st.profile.scenario).is_some() {
					Some(TechnicalInterviewKind::LeetCode)
				} else if parse_system_design_scenario_tag(&st.profile.scenario).is_some() {
					Some(TechnicalInterviewKind::SystemDesign)
				} else {
					None
				};
		}
		let _ = self
			.ui_tx
			.send(PipelineEvent::DueReviewCountChanged(due_count));
		let _ = self.ui_tx.send(PipelineEvent::TurnStateChanged(TurnState::Idle));
		let _ = self.ui_tx.send(PipelineEvent::StatusMessage(format!(
			"Loaded past session ({} turns, {} coach cards).",
			turns.len(),
			cards.len()
		)));
		Ok((turns, cards))
	}

	pub fn set_scenario(&self, scenario: String) {
		let to_persist = {
			let mut st = self.inner.lock().unwrap();
			st.profile.scenario = scenario;
			if st.session_persisted {
				Some((st.session_id, st.profile.clone()))
			} else {
				None
			}
		};
		if let Some((sid, profile)) = to_persist
			&& let Err(err) = self
				.store
				.lock()
				.unwrap()
				.update_session_profile(sid, &profile)
		{
			tracing::warn!(error = %err, session_id = %sid, "failed to persist session profile");
		}
	}

	pub fn start_new_session(&self) -> anyhow::Result<SessionId> {
		self.trigger_barge_in_or_cancel();
		let sid = SessionId::new_v7();
		{
			let mut st = self.inner.lock().unwrap();
			st.session_id = sid;
			st.session_persisted = false;
			st.seq = 0;
			st.history.clear();
			st.turn_state = TurnState::Idle;
			st.active_curveball = None;
		}
		let _ = self.ui_tx.send(PipelineEvent::DueReviewCountChanged(0));
		let _ = self.ui_tx.send(PipelineEvent::TurnStateChanged(TurnState::Idle));
		let _ = self
			.ui_tx
			.send(PipelineEvent::StatusMessage("Started new session.".into()));
		Ok(sid)
	}

	pub fn delete_session(
		&self,
		session_id: SessionId,
	) -> anyhow::Result<Option<SwitchedSession>> {
		let was_active = self.active_session_id() == session_id;
		if was_active {
			self.trigger_barge_in_or_cancel();
		}
		{
			let store = self.store.lock().unwrap();
			store.delete_session(session_id)?;
			let _ = store.delete_empty_sessions();
		}
		let audio_dir = self.config.resolve_rel(&format!("data/audio/{session_id}"));
		if audio_dir.exists() {
			let _ = std::fs::remove_dir_all(&audio_dir);
		}
		if !was_active {
			let due = self.count_due_review_items_for_active_session();
			let _ = self.ui_tx.send(PipelineEvent::DueReviewCountChanged(due));
			return Ok(None);
		}
		let next_existing = self
			.store
			.lock()
			.unwrap()
			.list_non_empty_sessions(1)?
			.into_iter()
			.next()
			.map(|s| s.session_id);
		if let Some(next_sid) = next_existing {
			let (turns, cards) = self.switch_to_session(next_sid)?;
			Ok(Some((next_sid, turns, cards)))
		} else {
			let new_sid = self.start_new_session()?;
			Ok(Some((new_sid, Vec::new(), Vec::new())))
		}
	}

	pub fn clear_inactive_sessions(&self) -> anyhow::Result<usize> {
		let active_id = self.active_session_id();
		let deleted = self
			.store
			.lock()
			.unwrap()
			.delete_other_sessions(active_id)?;
		for sid in &deleted {
			let audio_dir = self.config.resolve_rel(&format!("data/audio/{sid}"));
			if audio_dir.exists() {
				let _ = std::fs::remove_dir_all(&audio_dir);
			}
		}
		let due = self.count_due_review_items_for_active_session();
		let _ = self.ui_tx.send(PipelineEvent::DueReviewCountChanged(due));
		Ok(deleted.len())
	}

	pub fn lookup_word_arpabet(&self, word: &str) -> Vec<String> {
		self.current_providers()
			.map(|p| p.lexicon.lookup_arpabet(word))
			.unwrap_or_else(|| {
				roarel_providers::g2p_en::EnglishLexicon::default().lookup_arpabet(word)
			})
	}

	pub fn on_toggle_talk(&self) {
		if !self.is_ready() {
			let _ = self.ui_tx.send(PipelineEvent::StatusMessage(
				"Still loading offline models, please wait...".into(),
			));
			return;
		}
		let captured_ms = self.audio.captured_duration_ms();
		let action = {
			let mut st = self.inner.lock().unwrap();
			match transition(st.mode, st.turn_state, TurnEvent::ToggleTalk { captured_ms }) {
				Ok((next, action)) => {
					st.turn_state = next;
					Some((next, action))
				}
				Err(_) => None,
			}
		};
		if let Some((next, action)) = action {
			self.apply_action(next, action);
		}
	}

	pub fn on_cancel_listening(&self) {
		let cancelled = {
			let mut st = self.inner.lock().unwrap();
			if st.turn_state != TurnState::Listening {
				false
			} else if let Ok((next, _)) = transition(st.mode, st.turn_state, TurnEvent::Cancel) {
				st.turn_state = next;
				true
			} else {
				false
			}
		};
		if cancelled {
			let _ = self.audio.stop_capture_i16();
			let _ = self
				.ui_tx
				.send(PipelineEvent::TurnStateChanged(TurnState::Idle));
			let _ = self
				.ui_tx
				.send(PipelineEvent::StatusMessage("Recording cancelled.".into()));
		}
	}

	pub fn on_ptt_press(&self) {
		if !self.is_ready() {
			let _ = self
				.ui_tx
				.send(PipelineEvent::StatusMessage("Still loading offline models, please wait...".into()));
			return;
		}
		let action = {
			let mut st = self.inner.lock().unwrap();
			match transition(st.mode, st.turn_state, TurnEvent::PressPtt) {
				Ok((next, action)) => {
					st.turn_state = next;
					Some((next, action))
				}
				Err(_) => None,
			}
		};
		if let Some((next, action)) = action {
			self.apply_action(next, action);
		}
	}

	pub fn on_ptt_release(&self) {
		let captured_ms = self.audio.captured_duration_ms();
		let action = {
			let mut st = self.inner.lock().unwrap();
			match transition(
				st.mode,
				st.turn_state,
				TurnEvent::ReleasePtt { captured_ms },
			) {
				Ok((next, action)) => {
					st.turn_state = next;
					Some((next, action))
				}
				Err(_) => None,
			}
		};
		if let Some((next, action)) = action {
			self.apply_action(next, action);
		}
	}

	pub fn poll_hands_free_tick(&self, tick_ms: u32) {
		{
			let st = self.inner.lock().unwrap();
			if st.active_review_drill.is_some()
				|| st.active_word_drill.is_some()
				|| st.active_course_drill.is_some()
				|| st.active_sprint_round.is_some()
				|| matches!(st.mic_test, MicTestState::Recording { .. })
			{
				return;
			}
		}
		let Some(providers) = self.current_providers() else {
			return;
		};
		let TurnControlMode::HandsFree {
			silence_grace_ms,
			use_smart_turn,
		} = self.mode()
		else {
			return;
		};

		let vad_frame = self.audio.latest_vad_frame_16k(512);
		let is_speech = if !vad_frame.is_empty() {
			providers
				.vad
				.lock()
				.ok()
				.and_then(|mut v| v.speech_probability(&vad_frame).ok())
				.map(|p| p >= 0.50)
				.unwrap_or_else(|| self.audio.latest_rms() > 0.025)
		} else {
			self.audio.latest_rms() > 0.025
		};
		let cur_state = self.turn_state();

		match cur_state {
			TurnState::Idle | TurnState::AssistantThinking | TurnState::AssistantSpeaking => {
				if is_speech {
					let action = {
						let mut st = self.inner.lock().unwrap();
						st.hands_free_silence_ms = 0;
						st.last_smart_turn_check_ms = 0;
						transition(st.mode, st.turn_state, TurnEvent::VadSpeechStart)
							.ok()
							.map(|(n, a)| {
								st.turn_state = n;
								(n, a)
							})
					};
					if let Some((next, action)) = action {
						self.apply_action(next, action);
					}
				}
			}
			TurnState::Listening => {
				if is_speech {
					let mut st = self.inner.lock().unwrap();
					st.hands_free_silence_ms = 0;
					st.last_smart_turn_check_ms = 0;
				} else {
					let (elapsed_ms, should_check_smart) = {
						let mut st = self.inner.lock().unwrap();
						st.hands_free_silence_ms = st.hands_free_silence_ms.saturating_add(tick_ms);
						let should = use_smart_turn
							&& st.hands_free_silence_ms >= silence_grace_ms
							&& st.hands_free_silence_ms.saturating_sub(st.last_smart_turn_check_ms)
								>= 450;
						if should {
							st.last_smart_turn_check_ms = st.hands_free_silence_ms;
						}
						(st.hands_free_silence_ms, should)
					};
					if elapsed_ms < silence_grace_ms {
						return;
					}
					let captured_ms = self.audio.captured_duration_ms();
					let smart_turn_complete = if should_check_smart {
						let tail = self
							.audio
							.captured_tail_f32(STANDARD_SAMPLE_RATE_HZ as usize * 8);
						let prob = providers
							.turn_detector
							.end_of_turn_probability(&tail)
							.unwrap_or(1.0);
						prob >= 0.50
					} else {
						!use_smart_turn
					};

					let action = {
						let mut st = self.inner.lock().unwrap();
						transition(
							st.mode,
							st.turn_state,
							TurnEvent::VadSilenceElapsed {
								elapsed_ms,
								captured_ms,
								smart_turn_complete,
							},
						)
						.ok()
						.map(|(n, a)| {
							st.turn_state = n;
							(n, a)
						})
					};
					if let Some((next, action)) = action
						&& action != TurnAction::None
					{
						self.apply_action(next, action);
					}
				}
			}
			TurnState::FinalizingUserTurn => {}
		}
	}

	pub fn trigger_barge_in(&self) {
		let action = {
			let mut st = self.inner.lock().unwrap();
			transition(st.mode, st.turn_state, TurnEvent::BargeIn)
				.ok()
				.map(|(n, a)| {
					st.turn_state = n;
					(n, a)
				})
		};
		if let Some((next, action)) = action {
			self.apply_action(next, action);
		}
	}

	fn cancel_reference_in_state(st: &mut OrchestratorState) -> bool {
		let was_running = st.reference_tts_running || st.active_reference_cancel.is_some();
		if let Some(cancel) = st.active_reference_cancel.take() {
			cancel.cancel();
		}
		st.reference_tts_running = false;
		st.reference_playback_gen = st.reference_playback_gen.wrapping_add(1);
		was_running
	}

	fn trigger_barge_in_or_cancel(&self) {
		let (
			was_ref_running,
			was_review_drill,
			was_word_drill,
			was_course_drill,
			was_sprint,
			was_mic_test,
		) = {
			let mut st = self.inner.lock().unwrap();
			if let Some(cancel) = st.active_fast_cancel.take() {
				cancel.cancel();
			}
			let ref_running = Self::cancel_reference_in_state(&mut st);
			st.last_replay_normalization = None;
			let review_drill = st.active_review_drill.take().is_some();
			let word_drill = st.active_word_drill.take().is_some();
			let course_drill = st.active_course_drill.take().is_some();
			let sprint = st.active_sprint_round.take().is_some();
			let mic_test = match std::mem::take(&mut st.mic_test) {
				MicTestState::Recording { previous } => {
					st.mic_test = match previous {
						Some(clip) => MicTestState::IdleWithClip(clip),
						None => MicTestState::Idle,
					};
					true
				}
				other => {
					st.mic_test = other;
					false
				}
			};
			st.turn_state = TurnState::Idle;
			(
				ref_running,
				review_drill,
				word_drill,
				course_drill,
				sprint,
				mic_test,
			)
		};
		if was_review_drill || was_word_drill || was_course_drill || was_sprint || was_mic_test {
			let _ = self.audio.stop_capture_i16();
		}
		if was_review_drill {
			let _ = self
				.ui_tx
				.send(PipelineEvent::ReviewListeningChanged(false));
		}
		if was_word_drill {
			let _ = self
				.ui_tx
				.send(PipelineEvent::WordDrillListeningChanged(false));
		}
		if was_course_drill {
			let _ = self
				.ui_tx
				.send(PipelineEvent::CourseDrillListeningChanged(false));
		}
		if was_sprint {
			let _ = self
				.ui_tx
				.send(PipelineEvent::SprintListeningChanged(false));
		}
		self.audio.flush_playback_immediately();
		if was_ref_running {
			let _ = self.ui_tx.send(PipelineEvent::ReferencePlaybackChanged(false));
		}
		let _ = self.ui_tx.send(PipelineEvent::TurnStateChanged(TurnState::Idle));
	}

	pub fn submit_text_turn(&self, raw_text: String) {
		let text = raw_text.trim().to_string();
		if text.is_empty() {
			return;
		}
		if !self.is_ready() {
			let _ = self
				.ui_tx
				.send(PipelineEvent::StatusMessage("Still loading offline models...".into()));
			return;
		}
		self.trigger_barge_in_or_cancel();
		self.spawn_fast_path_turn_from_text(text);
	}

	pub fn simulate_sample_turn(&self) {
		if !self.is_ready() {
			let _ = self
				.ui_tx
				.send(PipelineEvent::StatusMessage("Still loading offline models...".into()));
			return;
		}
		self.trigger_barge_in_or_cancel();
		self.audio.start_capture();
		let sr = STANDARD_SAMPLE_RATE_HZ as usize;
		let len = sr * 3 / 2;
		let synth: Vec<f32> = (0..len)
			.map(|i| {
				let t = i as f32 / sr as f32;
				(2.0 * std::f32::consts::PI * 180.0 * t).sin() * 0.15
			})
			.collect();
		self.audio.push_synthetic_capture_16k(&synth);
		{
			let mut st = self.inner.lock().unwrap();
			st.turn_state = TurnState::FinalizingUserTurn;
		}
		self.apply_action(TurnState::FinalizingUserTurn, TurnAction::CommitCapture);
	}

	pub fn arm_retry_drill(&self, source_turn_id: TurnId, target_text: String, before_score: f32) {
		self.inner.lock().unwrap().pending_retry = Some(PendingRetryDrill {
			source_turn_id,
			target_text: target_text.clone(),
			before_score,
		});
		let _ = self.ui_tx.send(PipelineEvent::StatusMessage(format!(
			"Retry Drill armed: hold [Space] and read \"{target_text}\""
		)));
	}

	pub fn cancel_retry_drill(&self) {
		self.inner.lock().unwrap().pending_retry = None;
		let _ = self
			.ui_tx
			.send(PipelineEvent::StatusMessage("Retry Drill cancelled.".into()));
	}

	pub fn active_retry_target(&self) -> Option<String> {
		self.inner
			.lock()
			.unwrap()
			.pending_retry
			.as_ref()
			.map(|r| r.target_text.clone())
	}

	pub fn speak_reference_text(&self, text: String) {
		self.speak_reference_internal(text, None, None, None);
	}

	pub fn speak_reference_text_with_rate(&self, text: String, rate_override: Option<f32>) {
		self.speak_reference_internal(text, rate_override, None, None);
	}

	pub fn speak_reference_text_with_voice(
		&self,
		text: String,
		rate_override: Option<f32>,
		voice_id_override: Option<String>,
	) {
		self.speak_reference_internal(text, rate_override, voice_id_override, None);
	}

	pub fn speak_course_text(
		&self,
		text: String,
		accent: TargetAccent,
		rate_override: Option<f32>,
	) {
		self.speak_reference_internal(text, rate_override, None, Some(accent));
	}

	fn speak_reference_internal(
		&self,
		text: String,
		rate_override: Option<f32>,
		voice_id_override: Option<String>,
		accent_override: Option<TargetAccent>,
	) {
		let text = text.trim().to_string();
		if text.is_empty() {
			let _ = self
				.ui_tx
				.send(PipelineEvent::StatusMessage("No speakable English text to play.".into()));
			return;
		}
		let Some(providers) = self.current_providers() else {
			let _ = self
				.ui_tx
				.send(PipelineEvent::StatusMessage("Still loading offline models, please wait...".into()));
			return;
		};
		self.audio.flush_playback_immediately();
		let (playback_gen, cancel, mut profile) = {
			let mut st = self.inner.lock().unwrap();
			if let Some(prev) = st.active_reference_cancel.take() {
				prev.cancel();
			}
			st.reference_playback_gen = st.reference_playback_gen.wrapping_add(1);
			let playback_gen = st.reference_playback_gen;
			let cancel = CancellationToken::new();
			st.active_reference_cancel = Some(cancel.clone());
			st.reference_tts_running = true;
			(playback_gen, cancel, st.profile.clone())
		};
		if let Some(rate) = rate_override {
			profile.speech_rate = rate.clamp(0.55, 1.5);
		}
		if let Some(accent) = accent_override {
			if accent != profile.target_accent {
				profile.voice_id = None;
			}
			profile.target_accent = accent;
		}
		if let Some(vid) = voice_id_override {
			profile.voice_id = Some(vid);
		}
		let _ = self.ui_tx.send(PipelineEvent::ReferencePlaybackChanged(true));

		let audio = Arc::clone(&self.audio);
		let inner = Arc::clone(&self.inner);
		let ui_tx = self.ui_tx.clone();

		self.rt.spawn(async move {
			let (tx, mut rx) = tokio_mpsc::channel::<TtsAudioChunk>(16);
			let audio_play = Arc::clone(&audio);
			let cancel_play = cancel.clone();
			let player = tokio::spawn(async move {
				while let Some(chunk) = rx.recv().await {
					if cancel_play.is_cancelled() {
						audio_play.flush_playback_immediately();
						break;
					}
					audio_play.enqueue_playback(&chunk.samples_f32, chunk.sample_rate.0);
				}
			});
			let res = providers
				.tts
				.synthesize_stream(&text, &profile, tx, cancel.clone())
				.await;
			let _ = player.await;

			let still_current = {
				let mut st = inner.lock().unwrap();
				if st.reference_playback_gen == playback_gen {
					st.reference_tts_running = false;
					st.active_reference_cancel = None;
					true
				} else {
					false
				}
			};
			if let Err(err) = res
				&& !matches!(err, roarel_providers::ProviderError::Cancelled)
			{
				let _ = ui_tx.send(PipelineEvent::StatusMessage(format!(
					"Reference TTS error: {err}"
				)));
			}
			if still_current && (cancel.is_cancelled() || !audio.is_playing()) {
				let _ = ui_tx.send(PipelineEvent::ReferencePlaybackChanged(false));
			}
		});
	}

	pub fn stop_reference_playback(&self) {
		{
			let mut st = self.inner.lock().unwrap();
			Self::cancel_reference_in_state(&mut st);
			st.last_replay_normalization = None;
		}
		self.audio.flush_playback_immediately();
		let _ = self.ui_tx.send(PipelineEvent::ReferencePlaybackChanged(false));
	}

	pub fn is_audio_playing(&self) -> bool {
		self.audio.is_playing() || self.inner.lock().unwrap().reference_tts_running
	}

	pub fn audio_device_info(&self) -> AudioDeviceInfo {
		self.audio.device_info()
	}

	pub fn live_input_level(&self) -> LiveInputLevel {
		self.audio.live_input_level()
	}

	pub fn last_replay_normalization(&self) -> Option<ReplayNormalization> {
		self.inner.lock().unwrap().last_replay_normalization
	}

	pub fn start_mic_test_capture(&self) -> bool {
		let can_start = {
			let mut st = self.inner.lock().unwrap();
			if st.turn_state == TurnState::Listening
				|| st.active_review_drill.is_some()
				|| st.active_word_drill.is_some()
				|| st.active_course_drill.is_some()
				|| st.active_sprint_round.is_some()
				|| matches!(st.mic_test, MicTestState::Recording { .. })
			{
				false
			} else {
				let previous = match std::mem::take(&mut st.mic_test) {
					MicTestState::Idle => None,
					MicTestState::IdleWithClip(clip) => Some(clip),
					MicTestState::Recording { previous } => previous,
				};
				st.mic_test = MicTestState::Recording { previous };
				true
			}
		};
		if !can_start {
			return false;
		}
		self.stop_reference_playback();
		self.audio.start_capture();
		true
	}

	pub fn stop_mic_test_capture(&self) -> Option<MicTestClipSummary> {
		let previous = {
			let mut st = self.inner.lock().unwrap();
			match std::mem::take(&mut st.mic_test) {
				MicTestState::Recording { previous } => previous,
				other => {
					st.mic_test = other;
					return None;
				}
			}
		};
		let (pcm_i16, duration_ms) = self.audio.stop_capture_i16();
		if pcm_i16.is_empty() || duration_ms < 150 {
			let mut st = self.inner.lock().unwrap();
			st.mic_test = match previous {
				Some(clip) => MicTestState::IdleWithClip(clip),
				None => MicTestState::Idle,
			};
			return None;
		}
		let f32s = i16_to_f32_pcm(&pcm_i16);
		let norm = compute_replay_normalization(&f32s, STANDARD_SAMPLE_RATE_HZ);
		let summary = MicTestClipSummary {
			duration_ms,
			metrics: norm.input_metrics,
			recommended_replay_gain_db: norm.gain_db,
		};
		self.inner.lock().unwrap().mic_test =
			MicTestState::IdleWithClip(StoredMicTestClip { pcm_i16, summary });
		Some(summary)
	}

	pub fn cancel_mic_test_capture(&self) {
		let was_recording = {
			let mut st = self.inner.lock().unwrap();
			match std::mem::take(&mut st.mic_test) {
				MicTestState::Recording { previous } => {
					st.mic_test = match previous {
						Some(clip) => MicTestState::IdleWithClip(clip),
						None => MicTestState::Idle,
					};
					true
				}
				other => {
					st.mic_test = other;
					false
				}
			}
		};
		if was_recording {
			let _ = self.audio.stop_capture_i16();
		}
	}

	pub fn replay_mic_test(&self, mode: MicTestReplayMode) -> Option<MicTestClipSummary> {
		let clip = {
			let st = self.inner.lock().unwrap();
			match &st.mic_test {
				MicTestState::IdleWithClip(clip) => clip.clone(),
				MicTestState::Idle | MicTestState::Recording { .. } => return None,
			}
		};
		self.stop_reference_playback();
		match mode {
			MicTestReplayMode::Raw => {
				self.audio
					.enqueue_playback_i16(&clip.pcm_i16, STANDARD_SAMPLE_RATE_HZ);
				self.inner.lock().unwrap().last_replay_normalization = None;
			}
			MicTestReplayMode::Normalized => {
				let norm = self
					.audio
					.enqueue_replay_i16(&clip.pcm_i16, STANDARD_SAMPLE_RATE_HZ);
				self.inner.lock().unwrap().last_replay_normalization = Some(norm);
			}
		}
		let _ = self
			.ui_tx
			.send(PipelineEvent::ReferencePlaybackChanged(true));
		Some(clip.summary)
	}

	pub fn generate_shadowing_overlay(
		&self,
		turn_id: TurnId,
		reference_text: String,
		learner_prosody: ProsodySummary,
	) {
		let Some(providers) = self.current_providers() else {
			return;
		};
		let profile = self.profile();
		let ui_tx = self.ui_tx.clone();
		let _ = ui_tx.send(PipelineEvent::StatusMessage(
			"Computing DTW Shadowing F0 pitch overlay...".into(),
		));

		self.rt.spawn(async move {
			match compute_shadowing_overlay(
				&providers,
				&profile,
				&reference_text,
				&learner_prosody.pitch_semitones,
			)
			.await
			{
				Ok(Some(overlay)) => {
					let msg = format!(
						"Shadowing F0 aligned: similarity {:.0}% (mean error {:.2} semitones).",
						overlay.similarity_pct, overlay.mean_abs_semitone_error
					);
					let _ = ui_tx.send(PipelineEvent::ShadowingOverlayReady { turn_id, overlay });
					let _ = ui_tx.send(PipelineEvent::StatusMessage(msg));
				}
				Ok(None) => {
					let _ = ui_tx.send(PipelineEvent::StatusMessage(
						"Shadowing overlay skipped: empty reference synthesis.".into(),
					));
				}
				Err(err) => {
					let _ = ui_tx.send(PipelineEvent::StatusMessage(format!(
						"Shadowing F0 extraction error: {err}"
					)));
				}
			}
		});
	}

	pub fn rate_card_review_items(&self, card: &CoachDiagnosis, rating: FsrsRating) {
		let now = now_epoch_ms();
		let sid = self.active_session_id();
		let keys = review_keys_for_card(card);
		let mut updated = 0usize;
		let due_total = {
			let store = self.store.lock().unwrap();
			for key in keys {
				if let Ok(Some(item)) = store.get_review_item_by_key(&key) {
					let next = schedule_review(&item, rating, now);
					if store.upsert_review_item(&next).is_ok() {
						updated += 1;
					}
				}
			}
			store
				.count_due_review_items_for_session(sid, now)
				.unwrap_or(0)
		};
		let _ = self.ui_tx.send(PipelineEvent::DueReviewCountChanged(due_total));
		let _ = self.ui_tx.send(PipelineEvent::StatusMessage(format!(
			"FSRS updated {updated} review item(s) as {rating:?}. Due now: {due_total}."
		)));
	}

	pub fn rate_review_item(&self, item_id: ReviewItemId, rating: FsrsRating) -> Option<ReviewItem> {
		let now = now_epoch_ms();
		let sid = self.active_session_id();
		let (next, due_total) = {
			let store = self.store.lock().unwrap();
			let item = store.get_review_item_by_id(item_id).ok().flatten()?;
			let next = schedule_review(&item, rating, now);
			store.upsert_review_item(&next).ok()?;
			let due = store
				.count_due_review_items_for_session(sid, now)
				.unwrap_or(0);
			(next, due)
		};
		let _ = self.ui_tx.send(PipelineEvent::DueReviewCountChanged(due_total));
		let _ = self.ui_tx.send(PipelineEvent::StatusMessage(format!(
			"FSRS rated review item as {rating:?}. Due now: {due_total}."
		)));
		Some(next)
	}

	pub fn delete_review_item(&self, item_id: ReviewItemId) -> anyhow::Result<bool> {
		let sid = self.active_session_id();
		let (deleted, due_total) = {
			let store = self.store.lock().unwrap();
			let deleted = store.delete_review_item(item_id)?;
			let due = store
				.count_due_review_items_for_session(sid, now_epoch_ms())
				.unwrap_or(0);
			(deleted, due)
		};
		let _ = self.ui_tx.send(PipelineEvent::DueReviewCountChanged(due_total));
		Ok(deleted)
	}

	pub fn clear_review_items(&self, active_session_only: bool) -> anyhow::Result<usize> {
		let sid = self.active_session_id();
		let (removed, due_total) = {
			let store = self.store.lock().unwrap();
			let removed = if active_session_only {
				store.clear_review_items_for_session(sid)?
			} else {
				store.clear_all_review_items()?
			};
			let due = store
				.count_due_review_items_for_session(sid, now_epoch_ms())
				.unwrap_or(0);
			(removed, due)
		};
		let _ = self.ui_tx.send(PipelineEvent::DueReviewCountChanged(due_total));
		Ok(removed)
	}

	pub fn start_review_drill_capture(&self, item_id: ReviewItemId, target_sentence: String) {
		if !self.is_ready() {
			let _ = self.ui_tx.send(PipelineEvent::StatusMessage(
				"Still loading offline models, please wait...".into(),
			));
			return;
		}
		let target = target_sentence.trim().to_string();
		if target.is_empty() {
			let _ = self.ui_tx.send(PipelineEvent::StatusMessage(
				"No target sentence to practice.".into(),
			));
			return;
		}
		self.stop_reference_playback();
		self.inner.lock().unwrap().active_review_drill = Some((item_id, target));
		self.audio.start_capture();
		let _ = self.ui_tx.send(PipelineEvent::ReviewListeningChanged(true));
	}

	pub fn finish_review_drill_capture(&self) {
		let Some((item_id, target_sentence)) =
			self.inner.lock().unwrap().active_review_drill.take()
		else {
			return;
		};
		let (pcm_i16, duration_ms) = self.audio.stop_capture_i16();
		let _ = self
			.ui_tx
			.send(PipelineEvent::ReviewListeningChanged(false));
		if duration_ms < 250 {
			let _ = self.ui_tx.send(PipelineEvent::StatusMessage(
				"Utterance too short (<250ms), hold longer and say the full sentence.".into(),
			));
			return;
		}
		let Some(providers) = self.current_providers() else {
			return;
		};
		let target_accent = self.profile().target_accent;
		let ui_tx = self.ui_tx.clone();
		self.rt.spawn(async move {
			let sr = SampleRateHz(STANDARD_SAMPLE_RATE_HZ);
			let observed_text = providers
				.asr
				.transcribe(&pcm_i16, sr, AsrMode::Verbatim)
				.await
				.map(|r| r.text)
				.unwrap_or_default();
			let words = providers
				.pronunciation
				.score_words(&pcm_i16, sr, &target_sentence, target_accent)
				.await
				.unwrap_or_default();
			let overall_score = if words.is_empty() {
				0.0
			} else {
				words.iter().map(|w| w.pronunciation_score).sum::<f32>() / words.len() as f32
			};
			let _ = ui_tx.send(PipelineEvent::ReviewDrillCompleted(ReviewDrillOutcome {
				item_id,
				target_sentence,
				observed_text,
				overall_score,
				words,
			}));
		});
	}

	pub fn cancel_review_drill_capture(&self) {
		if self
			.inner
			.lock()
			.unwrap()
			.active_review_drill
			.take()
			.is_some()
		{
			let _ = self.audio.stop_capture_i16();
			let _ = self
				.ui_tx
				.send(PipelineEvent::ReviewListeningChanged(false));
		}
	}

	pub fn start_word_drill_capture(&self, target_word: String) {
		if !self.is_ready() {
			let _ = self.ui_tx.send(PipelineEvent::StatusMessage(
				"Still loading offline models, please wait...".into(),
			));
			return;
		}
		let target = target_word.trim().to_string();
		if target.is_empty() {
			return;
		}
		self.stop_reference_playback();
		self.inner.lock().unwrap().active_word_drill = Some(target);
		self.audio.start_capture();
		let _ = self
			.ui_tx
			.send(PipelineEvent::WordDrillListeningChanged(true));
	}

	pub fn finish_word_drill_capture(&self) {
		let Some(target_word) = self.inner.lock().unwrap().active_word_drill.take() else {
			return;
		};
		let (pcm_i16, duration_ms) = self.audio.stop_capture_i16();
		let _ = self
			.ui_tx
			.send(PipelineEvent::WordDrillListeningChanged(false));
		if duration_ms < 150 {
			let _ = self.ui_tx.send(PipelineEvent::StatusMessage(
				"Word recording too short (<150ms), try speaking clearly.".into(),
			));
			return;
		}
		self.inner.lock().unwrap().last_word_drill_pcm = Some(pcm_i16.clone());
		let Some(providers) = self.current_providers() else {
			return;
		};
		let target_accent = self.profile().target_accent;
		let ui_tx = self.ui_tx.clone();
		self.rt.spawn(async move {
			let sr = SampleRateHz(STANDARD_SAMPLE_RATE_HZ);
			let observed_text = providers
				.asr
				.transcribe(&pcm_i16, sr, AsrMode::Verbatim)
				.await
				.map(|r| r.text)
				.unwrap_or_default();
			let words = providers
				.pronunciation
				.score_words(&pcm_i16, sr, &target_word, target_accent)
				.await
				.unwrap_or_default();
			let word_timing = words.into_iter().next();
			let score = word_timing
				.as_ref()
				.map(|w| w.pronunciation_score)
				.unwrap_or(0.0);
			let _ = ui_tx.send(PipelineEvent::WordDrillCompleted(WordDrillOutcome {
				target_word,
				observed_text,
				score,
				word_timing,
			}));
		});
	}

	pub fn cancel_word_drill_capture(&self) {
		if self
			.inner
			.lock()
			.unwrap()
			.active_word_drill
			.take()
			.is_some()
		{
			let _ = self.audio.stop_capture_i16();
			let _ = self
				.ui_tx
				.send(PipelineEvent::WordDrillListeningChanged(false));
		}
	}

	pub fn replay_last_word_drill(&self) -> bool {
		let pcm = self.inner.lock().unwrap().last_word_drill_pcm.clone();
		if let Some(pcm) = pcm {
			self.stop_reference_playback();
			let norm = self
				.audio
				.enqueue_replay_i16(&pcm, STANDARD_SAMPLE_RATE_HZ);
			self.inner.lock().unwrap().last_replay_normalization = Some(norm);
			let _ = self
				.ui_tx
				.send(PipelineEvent::ReferencePlaybackChanged(true));
			true
		} else {
			false
		}
	}

	pub fn start_course_drill_capture(&self, drill_id: String, accent: TargetAccent) {
		if !self.is_ready() {
			let _ = self.ui_tx.send(PipelineEvent::StatusMessage(
				"Still loading offline models, please wait...".into(),
			));
			return;
		}
		if find_course_drill(&drill_id).is_none() {
			let _ = self.ui_tx.send(PipelineEvent::StatusMessage(format!(
				"Unknown course drill: {drill_id}"
			)));
			return;
		}
		self.stop_reference_playback();
		self.inner.lock().unwrap().active_course_drill = Some((drill_id, accent));
		self.audio.start_capture();
		let _ = self
			.ui_tx
			.send(PipelineEvent::CourseDrillListeningChanged(true));
	}

	pub fn finish_course_drill_capture(&self) {
		let Some((drill_id, accent)) = self.inner.lock().unwrap().active_course_drill.take() else {
			return;
		};
		let (pcm_i16, duration_ms) = self.audio.stop_capture_i16();
		let _ = self
			.ui_tx
			.send(PipelineEvent::CourseDrillListeningChanged(false));
		if duration_ms < 200 {
			let _ = self.ui_tx.send(PipelineEvent::StatusMessage(
				"Course drill recording too short (<200ms), speak the prompt clearly.".into(),
			));
			return;
		}
		self.inner.lock().unwrap().last_course_drill_pcm = Some(pcm_i16.clone());
		let Some(providers) = self.current_providers() else {
			return;
		};
		let store = Arc::clone(&self.store);
		let ui_tx = self.ui_tx.clone();
		self.rt.spawn(async move {
			let Some((unit, drill)) = find_course_drill(&drill_id) else {
				return;
			};
			let sr = SampleRateHz(STANDARD_SAMPLE_RATE_HZ);
			let observed_text = providers
				.asr
				.transcribe(&pcm_i16, sr, AsrMode::Verbatim)
				.await
				.map(|r| r.text)
				.unwrap_or_default();
			let words = providers
				.pronunciation
				.score_words(&pcm_i16, sr, drill.prompt_text, accent)
				.await
				.unwrap_or_default();
			let prosody = match providers.pitch.extract_f0_hz(&pcm_i16, sr).await {
				Ok(f0_hz) => {
					let (_, pitch_semitones) = normalize_f0_to_semitones(&f0_hz);
					let stress_mismatches =
						detect_lexical_stress_mismatches(&words, &pcm_i16, sr.0, &pitch_semitones);
					Some(build_prosody_summary(
						&words,
						duration_ms,
						&f0_hz,
						stress_mismatches,
					))
				}
				Err(_) => None,
			};
			let eval = evaluate_course_drill(&words, prosody.as_ref(), drill);
			let now = now_epoch_ms();
			let progress = match store.lock().unwrap().upsert_course_drill_progress(
				drill.id,
				accent,
				unit.id,
				eval.overall_score,
				eval.passed,
				now,
			) {
				Ok(saved) => saved,
				Err(err) => {
					tracing::warn!(
						error = %err,
						drill_id = %drill.id,
						"failed to persist course drill progress"
					);
					CourseDrillProgress {
						drill_id: drill.id.to_string(),
						accent,
						unit_id: unit.id.to_string(),
						best_score: eval.overall_score,
						attempts: 1,
						passed: eval.passed,
						last_practiced_at_ms: now,
					}
				}
			};
			let _ = ui_tx.send(PipelineEvent::CourseDrillCompleted(Box::new(
				CourseDrillOutcome {
					drill_id: drill.id.to_string(),
					unit_id: unit.id.to_string(),
					accent,
					target_text: drill.prompt_text.to_string(),
					observed_text,
					overall_score: eval.overall_score,
					pronunciation_score: eval.pronunciation_score,
					contour_matched: eval.contour_matched,
					ending_contour: eval.ending_contour,
					passed: eval.passed,
					words,
					prosody,
					progress,
				},
			)));
		});
	}

	pub fn cancel_course_drill_capture(&self) {
		if self
			.inner
			.lock()
			.unwrap()
			.active_course_drill
			.take()
			.is_some()
		{
			let _ = self.audio.stop_capture_i16();
			let _ = self
				.ui_tx
				.send(PipelineEvent::CourseDrillListeningChanged(false));
		}
	}

	pub fn replay_last_course_drill(&self) -> bool {
		let pcm = self.inner.lock().unwrap().last_course_drill_pcm.clone();
		if let Some(pcm) = pcm {
			self.stop_reference_playback();
			let norm = self
				.audio
				.enqueue_replay_i16(&pcm, STANDARD_SAMPLE_RATE_HZ);
			self.inner.lock().unwrap().last_replay_normalization = Some(norm);
			let _ = self
				.ui_tx
				.send(PipelineEvent::ReferencePlaybackChanged(true));
			true
		} else {
			false
		}
	}

	pub fn list_course_progress(&self) -> Vec<CourseDrillProgress> {
		self.store
			.lock()
			.unwrap()
			.list_course_progress()
			.unwrap_or_default()
	}

	pub fn reset_course_progress(&self, accent: TargetAccent) -> usize {
		self.store
			.lock()
			.unwrap()
			.reset_course_progress_for_accent(accent)
			.unwrap_or(0)
	}

	pub fn start_sprint_round_capture(
		&self,
		round_index: u8,
		target_seconds: u32,
		topic_prompt: String,
	) {
		if !self.is_ready() {
			let _ = self.ui_tx.send(PipelineEvent::StatusMessage(
				"Still loading offline models, please wait...".into(),
			));
			return;
		}
		self.stop_reference_playback();
		self.inner.lock().unwrap().active_sprint_round = Some(ActiveSprintRound {
			round_index,
			target_seconds,
			topic_prompt,
		});
		self.audio.start_capture();
		let _ = self
			.ui_tx
			.send(PipelineEvent::SprintListeningChanged(true));
	}

	pub fn cancel_sprint_round_capture(&self) {
		if self
			.inner
			.lock()
			.unwrap()
			.active_sprint_round
			.take()
			.is_some()
		{
			let _ = self.audio.stop_capture_i16();
			let _ = self
				.ui_tx
				.send(PipelineEvent::SprintListeningChanged(false));
		}
	}

	pub fn finish_sprint_round_capture(&self) {
		let Some(active) = self.inner.lock().unwrap().active_sprint_round.take() else {
			return;
		};
		let (pcm_i16, duration_ms) = self.audio.stop_capture_i16();
		let _ = self
			.ui_tx
			.send(PipelineEvent::SprintListeningChanged(false));
		if duration_ms < 500 {
			let _ = self.ui_tx.send(PipelineEvent::StatusMessage(
				"Sprint recording too short (<0.5s), try speaking a full thought.".into(),
			));
			return;
		}
		let Some(providers) = self.current_providers() else {
			return;
		};
		let profile = self.profile();
		let ui_tx = self.ui_tx.clone();

		self.rt.spawn(async move {
			let sr = SampleRateHz(STANDARD_SAMPLE_RATE_HZ);
			let transcript = providers
				.asr
				.transcribe(&pcm_i16, sr, AsrMode::Verbatim)
				.await
				.map(|r| r.text)
				.unwrap_or_default();
			if transcript.trim().is_empty() {
				let _ = ui_tx.send(PipelineEvent::StatusMessage(
					"No English speech detected in sprint round. Try speaking clearly.".into(),
				));
				return;
			}
			let words = providers
				.pronunciation
				.score_words(&pcm_i16, sr, &transcript, profile.target_accent)
				.await
				.unwrap_or_default();
			let wpm = compute_wpm(words.len(), duration_ms);
			let pause_count = detect_abnormal_pauses(&words, ABNORMAL_PAUSE_THRESHOLD_MS).len();
			let caf = compute_caf_fluency(&words, duration_ms);
			let pronunciation_pct = if words.is_empty() {
				0.0
			} else {
				(words.iter().map(|w| w.pronunciation_score).sum::<f32>() / words.len() as f32)
					* 100.0
			};

			let (ae_upgraded_text, ae_tips_zh, ae_key_phrases) = run_sprint_ae_coach(
				&providers,
				&profile,
				SprintRoundTelemetry {
					topic_prompt: &active.topic_prompt,
					round_index: active.round_index,
					transcript: &transcript,
					wpm,
					mlr: caf.mean_length_of_run,
					filler_count: caf.filler_count,
				},
			)
			.await;

			let _ = ui_tx.send(PipelineEvent::SprintRoundCompleted(Box::new(
				SprintRoundResult {
					round_index: active.round_index,
					target_seconds: active.target_seconds,
					actual_duration_ms: duration_ms,
					transcript,
					wpm,
					articulation_rate_wpm: caf.articulation_rate_wpm,
					mean_length_of_run: caf.mean_length_of_run,
					phonation_time_ratio: caf.phonation_time_ratio,
					pause_count,
					filler_count: caf.filler_count,
					repetition_count: caf.repetition_count,
					pronunciation_pct,
					ae_upgraded_text,
					ae_tips_zh,
					ae_key_phrases,
				},
			)));
		});
	}

	pub fn save_speaking_island(
		&self,
		topic_id: String,
		topic_title: String,
		island_text: String,
		key_phrases: Vec<String>,
	) -> anyhow::Result<bool> {
		let text = island_text.trim().to_string();
		if text.is_empty() || contains_cjk(&text) {
			return Ok(false);
		}
		let slug: String = topic_id
			.trim()
			.chars()
			.take(40)
			.collect::<String>()
			.to_lowercase();
		let key = format!("island:{slug}");
		let now = now_epoch_ms();
		let (sid, profile) = {
			let st = self.inner.lock().unwrap();
			(st.session_id, st.profile.clone())
		};
		let item = ReviewItem {
			id: ReviewItemId::new_v7(),
			session_id: Some(sid),
			kind: ReviewItemKind::Collocation,
			key,
			prompt_hint: format!("Speaking Island · {}", topic_title.trim()),
			examples: vec![text],
			focus_words: key_phrases,
			stability: 0.6,
			difficulty: 4.8,
			reps: 0,
			lapses: 0,
			state: FsrsState::New,
			due_at_ms: now,
			last_reviewed_at_ms: None,
		};
		ensure_session_persisted(&self.store, &self.inner, sid, &profile)?;
		let due_total = {
			let store = self.store.lock().unwrap();
			store.upsert_review_item(&item)?;
			let memory_summary = if item.focus_words.is_empty() {
				format!(
					"Speaking Island ({}): {}",
					topic_title.trim(),
					item.examples
						.first()
						.map(|s| s.chars().take(90).collect::<String>())
						.unwrap_or_default()
				)
			} else {
				format!(
					"Speaking Island ({}): {}",
					topic_title.trim(),
					item.focus_words.join(", ")
				)
			};
			let _ = store.upsert_learner_memory(&LearnerMemoryItem {
				key: item.key,
				kind: "island".into(),
				summary: memory_summary,
				updated_at_ms: now,
			});
			store
				.count_due_review_items_for_session(sid, now)
				.unwrap_or(0)
		};
		let _ = self.ui_tx.send(PipelineEvent::DueReviewCountChanged(due_total));
		Ok(true)
	}

	pub fn ingest_local_material(&self, raw_path: String) {
		let Some(providers) = self.current_providers() else {
			let _ = self
				.ui_tx
				.send(PipelineEvent::StatusMessage("Wait for offline models to load first.".into()));
			return;
		};
		let cleaned = raw_path.trim().trim_matches('"').to_string();
		let path = PathBuf::from(&cleaned);
		if !path.exists() {
			let _ = self.ui_tx.send(PipelineEvent::StatusMessage(format!(
				"Material file not found: {cleaned}"
			)));
			return;
		}
		let config = Arc::clone(&self.config);
		let store = Arc::clone(&self.store);
		let ui_tx = self.ui_tx.clone();
		let profile = self.profile();
		let _ = ui_tx.send(PipelineEvent::StatusMessage(format!(
			"Building 3-minute warmup card from {}...",
			path.file_name()
				.map(|n| n.to_string_lossy().into_owned())
				.unwrap_or_else(|| cleaned.clone())
		)));

		self.rt.spawn(async move {
			match build_material_card_from_path(&config, &providers, &profile, &path).await {
				Ok(card) => {
					let list = {
						let db = store.lock().unwrap();
						let _ = db.insert_material(&card);
						db.list_materials().unwrap_or_default()
					};
					let title = card.title;
					let _ = ui_tx.send(PipelineEvent::MaterialsUpdated(list));
					let _ = ui_tx.send(PipelineEvent::StatusMessage(format!(
						"Warmup card ready: \"{title}\""
					)));
				}
				Err(err) => {
					let _ = ui_tx.send(PipelineEvent::StatusMessage(format!(
						"Material ingest failed: {err}"
					)));
				}
			}
		});
	}

	pub fn generate_sample_warmup_card(&self) {
		let Some(providers) = self.current_providers() else {
			let _ = self
				.ui_tx
				.send(PipelineEvent::StatusMessage("Wait for offline models to load first.".into()));
			return;
		};
		let config = Arc::clone(&self.config);
		let store = Arc::clone(&self.store);
		let ui_tx = self.ui_tx.clone();
		let profile = self.profile();
		let _ = ui_tx.send(PipelineEvent::StatusMessage(
			"Generating offline 3-minute warmup card + 8s shadowing clip...".into(),
		));

		self.rt.spawn(async move {
			let sample_excerpt = "Many tech teams debate whether remote work hurts spontaneous mentorship. While commuting wastes hours every week, junior engineers often struggle to speak up and ask quick questions over chat.";
			let material_id = MaterialId::new_v7();
			let clip_rel = format!("data/materials/{material_id}.wav");
			let clip_full = config.resolve_rel(&clip_rel);

			let (pcm_i16, sr) = synthesize_pcm_i16(&providers, &profile, sample_excerpt).await;
			let clip_saved = if !pcm_i16.is_empty() {
				write_pcm_i16_wav_atomic(&clip_full, &pcm_i16, sr).is_ok()
			} else {
				false
			};

			let card = generate_warmup_card_from_text(
				&providers,
				&profile,
				material_id,
				"offline://sample-remote-mentorship".into(),
				MaterialSourceType::LocalText,
				sample_excerpt,
				if clip_saved { Some(clip_rel) } else { None },
			)
			.await;

			match card {
				Ok(card) => {
					let list = {
						let db = store.lock().unwrap();
						let _ = db.insert_material(&card);
						db.list_materials().unwrap_or_default()
					};
					let title = card.title;
					let _ = ui_tx.send(PipelineEvent::MaterialsUpdated(list));
					let _ = ui_tx.send(PipelineEvent::StatusMessage(format!(
						"Sample 3-minute warmup ready: \"{title}\""
					)));
				}
				Err(err) => {
					let _ = ui_tx.send(PipelineEvent::StatusMessage(format!(
						"Warmup generation error: {err}"
					)));
				}
			}
		});
	}

	pub fn retry_failed_analysis(&self, turn: &TurnRecord) {
		let wav_path = match turn.audio_rel_path.as_deref() {
			Some(rel) => {
				let full = self.config.resolve_rel(rel);
				if !full.exists() {
					let _ = self.ui_tx.send(PipelineEvent::StatusMessage(
						"Saved WAV file no longer exists.".into(),
					));
					return;
				}
				Some(full)
			}
			None => None,
		};
		let (ui_locale, target_accent, technical_interview_kind) = {
			let st = self.inner.lock().unwrap();
			(
				st.profile.ui_locale,
				st.profile.target_accent,
				st.technical_interview_kind,
			)
		};
		let _ = self.slow_tx.send(SlowPathJob {
			session_id: turn.session_id,
			turn_id: turn.turn_id,
			wav_path,
			fast_transcript: turn.fast_transcript.clone(),
			duration_ms: turn.duration_ms,
			ui_locale,
			target_accent,
			technical_interview_kind,
		});
		let _ = self
			.ui_tx
			.send(PipelineEvent::StatusMessage("Re-running Slow Path coach analysis...".into()));
	}

	pub fn play_turn_audio_slice(
		&self,
		audio_rel_path: &str,
		word_span: Option<(Millis, Millis)>,
	) -> anyhow::Result<()> {
		let full_path = self.config.resolve_rel(audio_rel_path);
		let (samples, sr) = read_pcm_i16_wav(&full_path)?;
		self.stop_reference_playback();
		let norm = if let Some((start_ms, end_ms)) = word_span {
			let sliced = slice_word_with_default_padding(&samples, sr, start_ms, end_ms)?;
			self.audio.enqueue_replay_i16(&sliced.samples, sr.0)
		} else {
			self.audio.enqueue_replay_i16(&samples, sr.0)
		};
		self.inner.lock().unwrap().last_replay_normalization = Some(norm);
		let _ = self.ui_tx.send(PipelineEvent::ReferencePlaybackChanged(true));
		Ok(())
	}

	pub fn waveform_snapshot(&self) -> Vec<f32> {
		self.audio.waveform_snapshot()
	}

	fn apply_action(&self, next_state: TurnState, action: TurnAction) {
		let _ = self.ui_tx.send(PipelineEvent::TurnStateChanged(next_state));
		match action {
			TurnAction::StartCapture => {
				let was_ref_running = {
					let mut st = self.inner.lock().unwrap();
					Self::cancel_reference_in_state(&mut st)
				};
				if was_ref_running {
					self.audio.flush_playback_immediately();
					let _ = self.ui_tx.send(PipelineEvent::ReferencePlaybackChanged(false));
				}
				self.audio.start_capture();
			}
			TurnAction::DiscardCapture => {
				let _ = self.audio.stop_capture_i16();
				let _ = self.ui_tx.send(PipelineEvent::StatusMessage(
					"Utterance too short (<250ms), ignored.".into(),
				));
			}
			TurnAction::InterruptAssistantAndCapture => {
				let was_ref_running = {
					let mut st = self.inner.lock().unwrap();
					if let Some(cancel) = st.active_fast_cancel.take() {
						cancel.cancel();
					}
					Self::cancel_reference_in_state(&mut st)
				};
				self.audio.flush_playback_immediately();
				if was_ref_running {
					let _ = self.ui_tx.send(PipelineEvent::ReferencePlaybackChanged(false));
				}
				self.audio.start_capture();
				let _ = self.ui_tx.send(PipelineEvent::StatusMessage(
					"Barge-in: interrupted AI playback.".into(),
				));
			}
			TurnAction::CommitCapture => {
				let (pcm_i16, duration_ms) = self.audio.stop_capture_i16();
				let retry = self.inner.lock().unwrap().pending_retry.take();
				if let Some(drill) = retry {
					self.spawn_retry_drill_scoring(drill, pcm_i16);
				} else {
					self.spawn_fast_path_turn(pcm_i16, Millis(duration_ms));
				}
			}
			TurnAction::StartAssistantResponse
			| TurnAction::FinishAssistantTurn
			| TurnAction::None => {}
		}
	}

	fn prepare_fast_turn(&self) -> Option<(FastReplyContext, u32)> {
		let providers = self.current_providers()?;
		let cancel = CancellationToken::new();
		let (session_id, user_seq, profile, history_snapshot) = {
			let mut st = self.inner.lock().unwrap();
			if let Some(prev) = st.active_fast_cancel.replace(cancel.clone()) {
				prev.cancel();
			}
			st.seq += 1;
			(
				st.session_id,
				st.seq,
				st.profile.clone(),
				st.history.clone(),
			)
		};
		Some((
			FastReplyContext {
				providers,
				audio: Arc::clone(&self.audio),
				store: Arc::clone(&self.store),
				inner: Arc::clone(&self.inner),
				ui_tx: self.ui_tx.clone(),
				cancel,
				session_id,
				profile,
				history_snapshot,
			},
			user_seq,
		))
	}

	fn spawn_fast_path_turn_from_text(&self, text: String) {
		let Some((ctx, user_seq)) = self.prepare_fast_turn() else {
			return;
		};
		let slow_tx = self.slow_tx.clone();
		self.rt.spawn(async move {
			commit_user_turn_and_reply(
				ctx,
				&slow_tx,
				UserTurnPayload {
					turn_id: TurnId::new_v7(),
					seq: user_seq,
					transcript: text,
					audio_rel_path: None,
					wav_path: None,
					duration_ms: Millis(0),
				},
			)
			.await;
		});
	}

	fn spawn_fast_path_turn(&self, pcm_i16: Vec<i16>, duration_ms: Millis) {
		let Some((ctx, user_seq)) = self.prepare_fast_turn() else {
			return;
		};
		let config = Arc::clone(&self.config);
		let slow_tx = self.slow_tx.clone();

		self.rt.spawn(async move {
			let user_turn_id = TurnId::new_v7();
			let audio_rel = format!("data/audio/{}/{}.wav", ctx.session_id, user_turn_id);
			let wav_path = config.resolve_rel(&audio_rel);
			if let Err(err) =
				write_pcm_i16_wav_atomic(&wav_path, &pcm_i16, SampleRateHz(STANDARD_SAMPLE_RATE_HZ))
			{
				let _ = ctx.ui_tx.send(PipelineEvent::StatusMessage(format!(
					"Failed to save turn WAV: {err}"
				)));
				return;
			}

			let asr_out = match ctx
				.providers
				.asr
				.transcribe(&pcm_i16, SampleRateHz(STANDARD_SAMPLE_RATE_HZ), AsrMode::Clean)
				.await
			{
				Ok(out) => out,
				Err(err) => {
					let _ = ctx
						.ui_tx
						.send(PipelineEvent::StatusMessage(format!("Fast ASR error: {err}")));
					ctx.inner.lock().unwrap().turn_state = TurnState::Idle;
					let _ = ctx
						.ui_tx
						.send(PipelineEvent::TurnStateChanged(TurnState::Idle));
					return;
				}
			};

			if ctx.cancel.is_cancelled() {
				return;
			}
			if asr_out.text.trim().is_empty() {
				let _ = ctx.ui_tx.send(PipelineEvent::StatusMessage(
					"No English speech detected. Hold [Space] clearly while speaking.".into(),
				));
				ctx.inner.lock().unwrap().turn_state = TurnState::Idle;
				let _ = ctx
					.ui_tx
					.send(PipelineEvent::TurnStateChanged(TurnState::Idle));
				return;
			}

			commit_user_turn_and_reply(
				ctx,
				&slow_tx,
				UserTurnPayload {
					turn_id: user_turn_id,
					seq: user_seq,
					transcript: asr_out.text,
					audio_rel_path: Some(audio_rel),
					wav_path: Some(wav_path),
					duration_ms,
				},
			)
			.await;
		});
	}

	fn spawn_retry_drill_scoring(&self, drill: PendingRetryDrill, pcm_i16: Vec<i16>) {
		let Some(providers) = self.current_providers() else {
			return;
		};
		let profile = self.profile();
		let inner = Arc::clone(&self.inner);
		let ui_tx = self.ui_tx.clone();
		self.rt.spawn(async move {
			let sr = SampleRateHz(STANDARD_SAMPLE_RATE_HZ);
			let observed_text = providers
				.asr
				.transcribe(&pcm_i16, sr, AsrMode::Verbatim)
				.await
				.map(|r| r.text)
				.unwrap_or_default();
			let words = providers
				.pronunciation
				.score_words(&pcm_i16, sr, &drill.target_text, profile.target_accent)
				.await
				.unwrap_or_default();
			let after_score = if words.is_empty() {
				0.0
			} else {
				words.iter().map(|w| w.pronunciation_score).sum::<f32>() / words.len() as f32
			};
			let _ = ui_tx.send(PipelineEvent::RetryDrillCompleted(RetryDrillOutcome {
				source_turn_id: drill.source_turn_id,
				target_text: drill.target_text.clone(),
				observed_text,
				before_score: drill.before_score,
				after_score,
				words,
			}));

			if let Ok(lrn_f0) = providers.pitch.extract_f0_hz(&pcm_i16, sr).await {
				let (_, lrn_st) = normalize_f0_to_semitones(&lrn_f0);
				if let Ok(Some(overlay)) =
					compute_shadowing_overlay(&providers, &profile, &drill.target_text, &lrn_st)
						.await
				{
					let _ = ui_tx.send(PipelineEvent::ShadowingOverlayReady {
						turn_id: drill.source_turn_id,
						overlay,
					});
				}
			}

			let _ = ui_tx.send(PipelineEvent::StatusMessage(format!(
				"Retry Drill scored: {:.0}% -> {:.0}% (F0 Shadowing overlay updated!)",
				drill.before_score * 100.0,
				after_score * 100.0
			)));
			inner.lock().unwrap().turn_state = TurnState::Idle;
			let _ = ui_tx.send(PipelineEvent::TurnStateChanged(TurnState::Idle));
		});
	}

	fn spawn_slow_worker(
		handle: &tokio::runtime::Handle,
		mut rx: tokio_mpsc::UnboundedReceiver<SlowPathJob>,
		providers_slot: Arc<RwLock<Option<Arc<ProviderBundle>>>>,
		store: Arc<Mutex<CoachStore>>,
		inner: Arc<Mutex<OrchestratorState>>,
		ui_tx: std::sync::mpsc::Sender<PipelineEvent>,
	) {
		handle.spawn(async move {
			while let Some(job) = rx.recv().await {
				let Some(providers) = providers_slot.read().unwrap().clone() else {
					continue;
				};
				let mut running = CoachDiagnosis::pending(job.turn_id, job.fast_transcript.clone());
				running.status = AnalysisStatus::Running;
				let _ = store
					.lock()
					.unwrap()
					.upsert_turn_analysis(&running, now_epoch_ms());
				let _ = ui_tx.send(PipelineEvent::CoachCardUpdated(Box::new(running)));

				let card = run_slow_analysis(&providers, &job).await;

				let now = now_epoch_ms();
				{
					let db = store.lock().unwrap();
					let _ = db.upsert_turn_analysis(&card, now);
					if card.status == AnalysisStatus::Completed {
						ingest_diagnosis_into_fsrs(&db, job.session_id, &card, now);
					}
				}
				let active_sid = inner.lock().unwrap().session_id;
				let due_count = store
					.lock()
					.unwrap()
					.count_due_review_items_for_session(active_sid, now)
					.unwrap_or(0);
				let _ = ui_tx.send(PipelineEvent::CoachCardUpdated(Box::new(card)));
				let _ = ui_tx.send(PipelineEvent::DueReviewCountChanged(due_count));
			}
		});
	}
}

struct FastReplyContext {
	providers: Arc<ProviderBundle>,
	audio: Arc<AudioEngine>,
	store: Arc<Mutex<CoachStore>>,
	inner: Arc<Mutex<OrchestratorState>>,
	ui_tx: std::sync::mpsc::Sender<PipelineEvent>,
	cancel: CancellationToken,
	session_id: SessionId,
	profile: LearnerProfile,
	history_snapshot: Vec<ChatMessage>,
}

fn ensure_session_persisted(
	store: &Mutex<CoachStore>,
	inner: &Mutex<OrchestratorState>,
	session_id: SessionId,
	profile: &LearnerProfile,
) -> Result<(), roarel_storage::StorageError> {
	store
		.lock()
		.unwrap()
		.ensure_session_exists(session_id, profile, now_epoch_ms())?;
	let mut st = inner.lock().unwrap();
	if st.session_id == session_id {
		st.session_persisted = true;
	}
	Ok(())
}

fn turns_to_chat_history(turns: &[TurnRecord]) -> Vec<ChatMessage> {
	turns
		.iter()
		.map(|t| ChatMessage {
			role: match t.role {
				TurnRole::User => "user".into(),
				TurnRole::Assistant => "assistant".into(),
			},
			content: t.fast_transcript.clone(),
		})
		.collect()
}

async fn synthesize_pcm_i16(
	providers: &ProviderBundle,
	profile: &LearnerProfile,
	text: &str,
) -> (Vec<i16>, SampleRateHz) {
	let (tx, mut rx) = tokio_mpsc::channel::<TtsAudioChunk>(16);
	let collector = tokio::spawn(async move {
		let mut samples_f32 = Vec::new();
		let mut sr = SampleRateHz(24_000);
		while let Some(chunk) = rx.recv().await {
			sr = chunk.sample_rate;
			samples_f32.extend_from_slice(&chunk.samples_f32);
		}
		(samples_f32, sr)
	});
	let _ = providers
		.tts
		.synthesize_stream(text, profile, tx, CancellationToken::new())
		.await;
	let (samples_f32, sr) = collector.await.unwrap_or_default();
	let samples_i16 = samples_f32
		.iter()
		.map(|&s| (s.clamp(-1.0, 1.0) * 32767.0).round() as i16)
		.collect();
	(samples_i16, sr)
}

async fn compute_shadowing_overlay(
	providers: &ProviderBundle,
	profile: &LearnerProfile,
	reference_text: &str,
	learner_semitones: &[(Millis, Option<f32>)],
) -> Result<Option<ShadowingOverlay>, roarel_providers::ProviderError> {
	let (ref_i16, ref_sr) = synthesize_pcm_i16(providers, profile, reference_text).await;
	if ref_i16.is_empty() {
		return Ok(None);
	}
	let ref_f0_hz = providers.pitch.extract_f0_hz(&ref_i16, ref_sr).await?;
	let (_, ref_st) = normalize_f0_to_semitones(&ref_f0_hz);
	Ok(Some(build_shadowing_overlay(&ref_st, learner_semitones, 72)))
}

struct UserTurnPayload {
	turn_id: TurnId,
	seq: u32,
	transcript: String,
	audio_rel_path: Option<String>,
	wav_path: Option<PathBuf>,
	duration_ms: Millis,
}

async fn commit_user_turn_and_reply(
	ctx: FastReplyContext,
	slow_tx: &tokio_mpsc::UnboundedSender<SlowPathJob>,
	payload: UserTurnPayload,
) {
	let user_turn = TurnRecord {
		turn_id: payload.turn_id,
		session_id: ctx.session_id,
		seq: payload.seq,
		role: TurnRole::User,
		fast_transcript: payload.transcript.clone(),
		audio_rel_path: payload.audio_rel_path,
		duration_ms: payload.duration_ms,
		created_at_epoch_ms: now_epoch_ms(),
	};

	let pending_card = CoachDiagnosis::pending(payload.turn_id, payload.transcript.clone());
	let _ = ensure_session_persisted(&ctx.store, &ctx.inner, ctx.session_id, &ctx.profile);
	{
		let db = ctx.store.lock().unwrap();
		let _ = db.insert_turn(&user_turn);
		let _ = db.upsert_turn_analysis(&pending_card, now_epoch_ms());
	}
	let _ = ctx.ui_tx.send(PipelineEvent::UserTurnCommitted(user_turn));
	let _ = ctx
		.ui_tx
		.send(PipelineEvent::CoachCardUpdated(Box::new(pending_card)));

	let input_audio_wav = if ctx.providers.llm.supports_native_audio()
		&& payload.duration_ms.0 <= 25_000
	{
		payload
			.wav_path
			.as_ref()
			.and_then(|p| std::fs::read(p).ok())
	} else {
		None
	};

	let technical_interview_kind = ctx.inner.lock().unwrap().technical_interview_kind;
	let _ = slow_tx.send(SlowPathJob {
		session_id: ctx.session_id,
		turn_id: payload.turn_id,
		wav_path: payload.wav_path,
		fast_transcript: payload.transcript.clone(),
		duration_ms: payload.duration_ms,
		ui_locale: ctx.profile.ui_locale,
		target_accent: ctx.profile.target_accent,
		technical_interview_kind,
	});

	run_fast_tutor_reply(ctx, payload.transcript, payload.duration_ms, input_audio_wav).await;
}

async fn run_fast_tutor_reply(
	ctx: FastReplyContext,
	user_text: String,
	user_duration_ms: Millis,
	input_audio_wav: Option<Vec<u8>>,
) {
	let FastReplyContext {
		providers,
		audio,
		store,
		inner,
		ui_tx,
		cancel,
		session_id,
		profile,
		history_snapshot,
	} = ctx;
	let (
		mission_phrases,
		target_turns,
		completed_user_turns,
		scenario_directive,
		technical_interview_kind,
		active_curveball,
	) = {
		let mut st = inner.lock().unwrap();
		st.turn_state = TurnState::AssistantThinking;
		let user_turns = st.history.iter().filter(|m| m.role == "user").count() + 1;
		(
			st.mission_target_phrases.clone(),
			st.mission_target_turns,
			user_turns,
			st.scenario_directive.clone(),
			st.technical_interview_kind,
			st.active_curveball.take(),
		)
	};
	let _ = ui_tx.send(PipelineEvent::TurnStateChanged(TurnState::AssistantThinking));

	let (due_cues, learner_memories): (Vec<String>, Vec<String>) = {
		let db = store.lock().unwrap();
		let now = now_epoch_ms();
		if let Some((mem_key, mem_summary)) = extract_learner_fact_from_turn(&user_text) {
			let _ = db.upsert_learner_memory(&LearnerMemoryItem {
				key: mem_key,
				kind: "fact".into(),
				summary: mem_summary,
				updated_at_ms: now,
			});
		}
		let cues = db
			.list_due_review_items_for_session(session_id, now, 3)
			.unwrap_or_default()
			.into_iter()
			.map(|r| format!("{} ({})", r.key, r.prompt_hint))
			.collect();
		let memories = db
			.list_recent_learner_memories(4)
			.unwrap_or_default()
			.into_iter()
			.map(|m| m.summary)
			.collect();
		(cues, memories)
	};
	let acoustic_cue = compute_turn_acoustic_cue(&user_text, user_duration_ms);
	let system_prompt = build_fast_tutor_system_prompt(&FastTutorPromptContext {
		profile: &profile,
		due_cues: &due_cues,
		mission_phrases: &mission_phrases,
		learner_memories: &learner_memories,
		acoustic_cue: acoustic_cue.as_deref(),
		completed_user_turns,
		target_turns,
		scenario_directive: scenario_directive.as_deref(),
		technical_interview_kind,
		active_curveball: active_curveball.as_deref(),
	});
	let mut messages = vec![ChatMessage {
		role: "system".into(),
		content: system_prompt,
	}];
	const MAX_FAST_HISTORY_MESSAGES: usize = 10;
	let hist_start = history_snapshot
		.len()
		.saturating_sub(MAX_FAST_HISTORY_MESSAGES);
	messages.extend_from_slice(&history_snapshot[hist_start..]);
	messages.push(ChatMessage {
		role: "user".into(),
		content: user_text.clone(),
	});

	let assistant_turn_id = TurnId::new_v7();
	let _ = ui_tx.send(PipelineEvent::AssistantStreamStart {
		turn_id: assistant_turn_id,
	});

	let (tok_tx, mut tok_rx) = tokio_mpsc::channel::<String>(64);
	let (sent_tx, mut sent_rx) = tokio_mpsc::channel::<String>(16);

	let use_clause_split = providers.tts.name() != "llama_server_tts";
	let ui_tx_tok = ui_tx.clone();
	let token_and_sentence_splitter = tokio::spawn(async move {
		let mut buf = String::new();
		let mut sent_first_chunk = false;
		while let Some(delta) = tok_rx.recv().await {
			let _ = ui_tx_tok.send(PipelineEvent::AssistantTokenDelta {
				turn_id: assistant_turn_id,
				delta: delta.clone(),
			});
			buf.push_str(&delta);
			loop {
				let cut_idx = if use_clause_split && !sent_first_chunk {
					find_first_clause_boundary(&buf)
				} else {
					find_safe_sentence_boundary(&buf)
				};
				let Some(cut_idx) = cut_idx else {
					break;
				};
				let sentence = buf[..=cut_idx].trim().to_string();
				buf.drain(..=cut_idx);
				if !sentence.is_empty() {
					sent_first_chunk = true;
					let _ = sent_tx.send(sentence).await;
				}
			}
		}
		let tail = buf.trim().to_string();
		if !tail.is_empty() {
			let _ = sent_tx.send(tail).await;
		}
	});

	let providers_tts = Arc::clone(&providers);
	let profile_tts = profile.clone();
	let audio_tts = Arc::clone(&audio);
	let inner_tts = Arc::clone(&inner);
	let ui_tx_tts = ui_tx.clone();
	let cancel_tts = cancel.clone();

	let tts_pipeline = tokio::spawn(async move {
		let mut announced_speaking = false;
		while let Some(sentence) = sent_rx.recv().await {
			if cancel_tts.is_cancelled() {
				audio_tts.flush_playback_immediately();
				return;
			}
			let (chunk_tx, mut chunk_rx) = tokio_mpsc::channel::<TtsAudioChunk>(16);
			let audio_play = Arc::clone(&audio_tts);
			let inner_play = Arc::clone(&inner_tts);
			let ui_play = ui_tx_tts.clone();
			let cancel_play = cancel_tts.clone();
			let already = announced_speaking;

			let drain = tokio::spawn(async move {
				let mut spoke = already;
				while let Some(chunk) = chunk_rx.recv().await {
					if cancel_play.is_cancelled() {
						audio_play.flush_playback_immediately();
						return spoke;
					}
					if !spoke {
						spoke = true;
						inner_play.lock().unwrap().turn_state = TurnState::AssistantSpeaking;
						let _ = ui_play
							.send(PipelineEvent::TurnStateChanged(TurnState::AssistantSpeaking));
					}
					audio_play.enqueue_playback(&chunk.samples_f32, chunk.sample_rate.0);
				}
				spoke
			});

			let _ = providers_tts
				.tts
				.synthesize_stream(&sentence, &profile_tts, chunk_tx, cancel_tts.clone())
				.await;
			announced_speaking = drain.await.unwrap_or(announced_speaking);
		}
	});

	let llm_res = providers
		.llm
		.stream_chat(
			LlmRequest {
				messages,
				thinking: false,
				json_schema: None,
				max_tokens: 140,
				temperature: 0.7,
				input_audio_wav,
			},
			tok_tx,
			cancel.clone(),
		)
		.await;
	let _ = token_and_sentence_splitter.await;
	let _ = tts_pipeline.await;

	let reply_text = match llm_res {
		Ok(text) => text,
		Err(roarel_providers::ProviderError::Cancelled) => return,
		Err(err) => {
			let _ = ui_tx.send(PipelineEvent::StatusMessage(format!("Fast LLM error: {err}")));
			inner.lock().unwrap().turn_state = TurnState::Idle;
			let _ = ui_tx.send(PipelineEvent::TurnStateChanged(TurnState::Idle));
			return;
		}
	};

	if cancel.is_cancelled() {
		return;
	}

	let assistant_seq = {
		let mut st = inner.lock().unwrap();
		st.seq += 1;
		st.history.push(ChatMessage {
			role: "user".into(),
			content: user_text,
		});
		st.history.push(ChatMessage {
			role: "assistant".into(),
			content: reply_text.clone(),
		});
		st.turn_state = TurnState::Idle;
		st.seq
	};
	let assistant_turn = TurnRecord {
		turn_id: assistant_turn_id,
		session_id,
		seq: assistant_seq,
		role: TurnRole::Assistant,
		fast_transcript: reply_text,
		audio_rel_path: None,
		duration_ms: Millis(0),
		created_at_epoch_ms: now_epoch_ms(),
	};
	let _ = ensure_session_persisted(&store, &inner, session_id, &profile);
	let _ = store.lock().unwrap().insert_turn(&assistant_turn);
	let _ = ui_tx.send(PipelineEvent::AssistantTurnCompleted(assistant_turn));
	let _ = ui_tx.send(PipelineEvent::TurnStateChanged(TurnState::Idle));
}

fn is_filler_word(w: &str) -> bool {
	matches!(w, "uh" | "um" | "ah" | "er" | "hmm" | "hm" | "mm" | "oh")
}

fn is_valid_english_sentence(s: &str) -> bool {
	let trimmed = s.trim();
	if trimmed.is_empty() || contains_cjk(trimmed) {
		return false;
	}
	trimmed
		.split_whitespace()
		.filter(|tok| tok.chars().any(|c| c.is_ascii_alphabetic()))
		.count()
		>= 2
}

fn collect_clean_collocations(card: &CoachDiagnosis) -> Vec<String> {
	card.collocations_to_save
		.iter()
		.map(|c| c.trim())
		.filter(|c| !c.is_empty() && !contains_cjk(c) && c.chars().any(|ch| ch.is_ascii_alphabetic()))
		.take(3)
		.map(|c| c.to_string())
		.collect()
}

fn primary_sentence_for_card(card: &CoachDiagnosis) -> Option<&str> {
	let grammar = card.grammar_corrected.trim();
	if is_valid_english_sentence(grammar) {
		return Some(grammar);
	}
	let casual = card.native_casual.trim();
	if is_valid_english_sentence(casual) {
		return Some(casual);
	}
	None
}

fn review_keys_for_card(card: &CoachDiagnosis) -> Vec<String> {
	let mut keys = Vec::new();
	if let Some(sentence) = primary_sentence_for_card(card) {
		let short: String = sentence.chars().take(64).collect::<String>().to_lowercase();
		keys.push(format!("sentence:{short}"));
	}
	let clean_collocations = collect_clean_collocations(card);
	if let Some(first_col) = clean_collocations.first() {
		keys.push(format!("expr:{}", first_col.to_lowercase()));
	}
	for w in &card.words {
		if w.pronunciation_score < 0.72 {
			let clean = w
				.word
				.trim_matches(|c: char| !c.is_alphanumeric())
				.to_lowercase();
			if !clean.is_empty() {
				keys.push(format!("word:{clean}"));
			}
		}
	}
	for col in &card.collocations_to_save {
		let clean = col.trim().to_lowercase();
		if !clean.is_empty() {
			keys.push(format!("collocation:{clean}"));
		}
	}
	if !card.grammar_corrected.trim().is_empty()
		&& !card
			.grammar_corrected
			.eq_ignore_ascii_case(card.verbatim_text.trim())
	{
		let short: String = card
			.grammar_corrected
			.chars()
			.take(48)
			.collect::<String>()
			.to_lowercase();
		keys.push(format!("grammar:{short}"));
	}
	keys
}

fn ingest_diagnosis_into_fsrs(
	store: &CoachStore,
	session_id: SessionId,
	card: &CoachDiagnosis,
	now_ms: i64,
) {
	let mut seen_weak = std::collections::HashSet::new();
	let mut weak_words = Vec::new();
	for w in &card.words {
		if w.pronunciation_score >= 0.75 {
			continue;
		}
		let clean = w.word.trim_matches(|c: char| !c.is_alphanumeric());
		let lower = clean.to_ascii_lowercase();
		if clean.len() < 2
			|| !clean
				.chars()
				.all(|c| c.is_ascii_alphabetic() || c == '\'' || c == '-')
			|| clean.chars().filter(|c| c.is_ascii_alphabetic()).count() < 2
			|| is_filler_word(&lower)
		{
			continue;
		}
		if seen_weak.insert(lower) {
			weak_words.push(clean.to_string());
		}
	}

	let clean_collocations = collect_clean_collocations(card);
	let primary_sentence = primary_sentence_for_card(card);
	let grammar_trimmed = card.grammar_corrected.trim();
	let grammar_changed = !grammar_trimmed.is_empty()
		&& !grammar_trimmed.eq_ignore_ascii_case(card.verbatim_text.trim());

	if let Some(sentence) = primary_sentence
		&& (grammar_changed || !weak_words.is_empty())
	{
		let kind = if grammar_changed {
			ReviewItemKind::Grammar
		} else {
			ReviewItemKind::Phoneme
		};
		let key = format!(
			"sentence:{}",
			sentence.chars().take(64).collect::<String>().to_lowercase()
		);
		let should_upsert = match store.get_review_item_by_key(&key).ok().flatten() {
			None => true,
			Some(existing) => existing.session_id != Some(session_id),
		};
		if should_upsert {
			let prompt_hint = if grammar_changed && !card.grammar_explanation_zh.trim().is_empty() {
				card.grammar_explanation_zh.trim().to_string()
			} else if !weak_words.is_empty() {
				format!("Focus pronunciation: {}", weak_words.join(", "))
			} else {
				"Repeat this upgraded sentence smoothly".to_string()
			};
			let item = ReviewItem {
				id: ReviewItemId::new_v7(),
				session_id: Some(session_id),
				kind,
				key,
				prompt_hint,
				examples: vec![sentence.to_string()],
				focus_words: weak_words.clone(),
				stability: 0.4,
				difficulty: 5.5,
				reps: 0,
				lapses: 0,
				state: FsrsState::New,
				due_at_ms: now_ms,
				last_reviewed_at_ms: None,
			};
			let _ = store.upsert_review_item(&item);
		}
	}

	let casual_trimmed = card.native_casual.trim();
	if is_valid_english_sentence(casual_trimmed)
		&& !clean_collocations.is_empty()
		&& primary_sentence.is_none_or(|p| !p.eq_ignore_ascii_case(casual_trimmed))
	{
		let key = format!("expr:{}", clean_collocations[0].to_lowercase());
		let should_upsert = match store.get_review_item_by_key(&key).ok().flatten() {
			None => true,
			Some(existing) => existing.session_id != Some(session_id),
		};
		if should_upsert {
			let item = ReviewItem {
				id: ReviewItemId::new_v7(),
				session_id: Some(session_id),
				kind: ReviewItemKind::Collocation,
				key,
				prompt_hint: format!("Natural phrasing: {}", clean_collocations.join(" · ")),
				examples: vec![casual_trimmed.to_string()],
				focus_words: clean_collocations,
				stability: 0.5,
				difficulty: 5.0,
				reps: 0,
				lapses: 0,
				state: FsrsState::New,
				due_at_ms: now_ms,
				last_reviewed_at_ms: None,
			};
			let _ = store.upsert_review_item(&item);
		}
	}
}

async fn build_material_card_from_path(
	config: &ResolvedConfig,
	providers: &ProviderBundle,
	profile: &LearnerProfile,
	path: &Path,
) -> Result<MaterialCard, String> {
	let ext = path
		.extension()
		.and_then(|e| e.to_str())
		.unwrap_or("")
		.to_ascii_lowercase();
	let material_id = MaterialId::new_v7();

	match ext.as_str() {
		"txt" | "md" | "srt" => {
			let raw = std::fs::read_to_string(path).map_err(|e| format!("read text failed: {e}"))?;
			let excerpt: String = raw.chars().take(1800).collect();
			generate_warmup_card_from_text(
				providers,
				profile,
				material_id,
				path.display().to_string(),
				MaterialSourceType::LocalText,
				&excerpt,
				None,
			)
			.await
		}
		"wav" => {
			const MAX_WARMUP_CLIP_SECONDS: usize = 8;
			const MAX_WARMUP_CLIP_SAMPLES_16K: usize =
				STANDARD_SAMPLE_RATE_HZ as usize * MAX_WARMUP_CLIP_SECONDS;

			let clip_rel = format!("data/materials/{material_id}.wav");
			let clip_full = config.resolve_rel(&clip_rel);
			let path_in = path.to_path_buf();
			let clip_out = clip_full.clone();

			let samples_16k = tokio::task::spawn_blocking(move || -> Result<Vec<i16>, String> {
				let (raw_samples, sr) =
					read_pcm_i16_wav(&path_in).map_err(|e| format!("read wav failed: {e}"))?;
				if sr.0 == 0 {
					return Err("invalid WAV sample rate (0 Hz)".into());
				}
				let mut samples_16k = if sr.0 == STANDARD_SAMPLE_RATE_HZ {
					raw_samples
				} else {
					let max_input = (sr.0 as usize)
						.saturating_mul(MAX_WARMUP_CLIP_SECONDS)
						.min(raw_samples.len());
					let f32_in = i16_to_f32_pcm(&raw_samples[..max_input]);
					let resampled = resample_mono_sinc(&f32_in, sr.0, STANDARD_SAMPLE_RATE_HZ);
					f32_to_i16_pcm(&resampled)
				};
				samples_16k.truncate(MAX_WARMUP_CLIP_SAMPLES_16K);
				write_pcm_i16_wav_atomic(
					&clip_out,
					&samples_16k,
					SampleRateHz(STANDARD_SAMPLE_RATE_HZ),
				)
				.map_err(|e| format!("write clip wav failed: {e}"))?;
				Ok(samples_16k)
			})
			.await
			.map_err(|e| format!("wav ingest join error: {e}"))??;

			let asr = providers
				.asr
				.transcribe(&samples_16k, SampleRateHz(STANDARD_SAMPLE_RATE_HZ), AsrMode::Clean)
				.await
				.map_err(|e| format!("clip ASR failed: {e}"))?;
			generate_warmup_card_from_text(
				providers,
				profile,
				material_id,
				path.display().to_string(),
				MaterialSourceType::LocalMedia,
				&asr.text,
				Some(clip_rel),
			)
			.await
		}
		"mp4" | "mkv" | "mov" | "mp3" | "m4a" | "flac" => {
			let ffmpeg = config.ffmpeg_path();
			if !ffmpeg.exists() {
				return Err(format!(
					"FFmpeg is not installed at {}. Download missing assets in Settings to import .{ext} files, or convert to .wav first.",
					ffmpeg.display()
				));
			}
			let clip_rel = format!("data/materials/{material_id}.wav");
			let clip_full = config.resolve_rel(&clip_rel);
			if let Some(parent) = clip_full.parent() {
				let _ = std::fs::create_dir_all(parent);
			}
			let path_in = path.to_path_buf();
			let clip_out = clip_full.clone();
			let status = tokio::task::spawn_blocking(move || {
				let mut cmd = Command::new(ffmpeg);
				cmd.args(["-y", "-i"])
					.arg(&path_in)
					.args(["-t", "8", "-ac", "1", "-ar", "16000", "-c:a", "pcm_s16le"])
					.arg(&clip_out)
					.stdin(std::process::Stdio::null())
					.stdout(std::process::Stdio::null())
					.stderr(std::process::Stdio::null());
				#[cfg(windows)]
				{
					use std::os::windows::process::CommandExt;
					cmd.creation_flags(0x0800_0000);
				}
				cmd.status()
			})
			.await
			.map_err(|e| format!("ffmpeg join error: {e}"))?
			.map_err(|e| format!("ffmpeg launch error: {e}"))?;

			if !status.success() {
				return Err(format!("ffmpeg exited with status {status}"));
			}
			let (samples, sr) =
				read_pcm_i16_wav(&clip_full).map_err(|e| format!("read clip wav failed: {e}"))?;
			let asr = providers
				.asr
				.transcribe(&samples, sr, AsrMode::Clean)
				.await
				.map_err(|e| format!("clip ASR failed: {e}"))?;
			generate_warmup_card_from_text(
				providers,
				profile,
				material_id,
				path.display().to_string(),
				MaterialSourceType::LocalMedia,
				&asr.text,
				Some(clip_rel),
			)
			.await
		}
		_ => Err(format!(
			"unsupported file extension '.{ext}' (supported: mp4, mp3, wav, m4a, txt, md, srt)"
		)),
	}
}

async fn generate_warmup_card_from_text(
	providers: &ProviderBundle,
	profile: &LearnerProfile,
	material_id: MaterialId,
	source_ref: String,
	source_type: MaterialSourceType,
	excerpt: &str,
	clip_audio_rel_path: Option<String>,
) -> Result<MaterialCard, String> {
	let (learner_desc, summary_spec, fallback_summary) = match profile.ui_locale {
		UiLocale::ZhTw => (
			"Traditional Chinese learner",
			"summary_zh (Traditional Chinese, Taiwan usage, 2 sentences)",
			"根據匯入素材產生的三分鐘口說熱身主題。",
		),
		UiLocale::ZhCn => (
			"Simplified Chinese learner",
			"summary_zh (Simplified Chinese, Mainland usage, 2 sentences)",
			"根据导入素材生成的三分钟口语热身主题。",
		),
		UiLocale::En => (
			"English learner",
			"summary_zh (clear, concise English, 2 sentences)",
			"A three-minute speaking warmup topic generated from the imported material.",
		),
	};
	let prompt = format!(
		"Create a 3-minute English speaking warmup card for a {learner_desc} at {} level.\n\
		 Source excerpt:\n\"{}\"\n\
		 Output strict JSON with: title (English), {summary_spec}, \
		 collocations (3 to 5 useful English collocations), and discussion_prompt (1 slightly controversial English question).",
		profile.proficiency_level, excerpt
	);

	let raw = providers
		.llm
		.complete_json(
			LlmRequest {
				messages: vec![
					ChatMessage {
						role: "system".into(),
						content: "You create concise English speaking warmup cards. Output strict JSON only.".into(),
					},
					ChatMessage {
						role: "user".into(),
						content: prompt,
					},
				],
				thinking: false,
				json_schema: Some(warmup_json_schema()),
				max_tokens: 320,
				temperature: 0.3,
				input_audio_wav: None,
			},
			CancellationToken::new(),
		)
		.await
		.map_err(|e| format!("warmup LLM failed: {e}"))?;

	let parsed = parse_warmup_llm_output(&raw).unwrap_or_else(|_| {
		roarel_domain::material_parser::WarmupLlmPayload {
			title: "Offline Warmup Topic".into(),
			summary_zh: fallback_summary.into(),
			collocations: vec![
				"strike a balance".into(),
				"speak up in meetings".into(),
				"cut down on commute".into(),
			],
			discussion_prompt: format!(
				"What is your strongest opinion about this topic: {}",
				excerpt.chars().take(120).collect::<String>()
			),
		}
	});

	Ok(MaterialCard {
		id: material_id,
		source_ref,
		source_type,
		title: parsed.title,
		summary_zh: parsed.summary_zh,
		collocations: parsed.collocations,
		discussion_prompt: parsed.discussion_prompt,
		clip_audio_rel_path,
		clip_transcript: Some(excerpt.to_string()),
		created_at_ms: now_epoch_ms(),
	})
}

fn build_fallback_interview_debrief(
	kind: TechnicalInterviewKind,
	problem_label: &str,
	user_utterances: &[&str],
	scratchpad_notes: &str,
	locale: UiLocale,
) -> InterviewDebrief {
	let scorecard = evaluate_technical_interview(kind, user_utterances, scratchpad_notes, None);
	let hire_signal = if scorecard.overall_pct >= 85 {
		"Strong Hire"
	} else if scorecard.overall_pct >= 70 {
		"Hire"
	} else if scorecard.overall_pct >= 50 {
		"Lean Hire"
	} else {
		"No Hire"
	}
	.to_string();

	let clean_label = problem_label.trim();
	let topic = if clean_label.is_empty() {
		match (kind, locale) {
			(TechnicalInterviewKind::LeetCode, UiLocale::ZhTw) => "演算法",
			(TechnicalInterviewKind::LeetCode, UiLocale::ZhCn) => "算法",
			(TechnicalInterviewKind::LeetCode, UiLocale::En) => "algorithm",
			(TechnicalInterviewKind::SystemDesign, UiLocale::ZhTw) => "系統設計",
			(TechnicalInterviewKind::SystemDesign, UiLocale::ZhCn) => "系统设计",
			(TechnicalInterviewKind::SystemDesign, UiLocale::En) => "system design",
		}
	} else {
		clean_label
	};
	let verdict = scorecard.verdict.get(locale);
	let pct = scorecard.overall_pct;
	let summary_zh = match locale {
		UiLocale::ZhTw => {
			format!("本輪 {topic} 面試綜合評分 {pct}%（{verdict}），建議針對下方弱項維度強化口說結構與技術細節。")
		}
		UiLocale::ZhCn => {
			format!("本轮 {topic} 面试综合评分 {pct}%（{verdict}），建议针对下方弱项维度强化口语结构与技术细节。")
		}
		UiLocale::En => {
			format!("Rubric score for {topic}: {pct}% ({verdict}). Focus next round on tightening spoken structure in the lower-scoring areas below.")
		}
	};

	let mut by_high: Vec<_> = scorecard.dimensions.iter().collect();
	by_high.sort_by_key(|a| std::cmp::Reverse(a.score_pct));
	let mut strengths_zh: Vec<String> = by_high
		.into_iter()
		.filter(|d| !d.matched_signals.is_empty())
		.take(3)
		.map(|d| match locale {
			UiLocale::ZhTw => format!(
				"{}（{}%）：已涵蓋 {}",
				d.label.get(locale),
				d.score_pct,
				d.matched_signals.join("、")
			),
			UiLocale::ZhCn => format!(
				"{}（{}%）：已涵盖 {}",
				d.label.get(locale),
				d.score_pct,
				d.matched_signals.join("、")
			),
			UiLocale::En => format!(
				"{} ({}%): covered {}",
				d.label.get(locale),
				d.score_pct,
				d.matched_signals.join(", ")
			),
		})
		.collect();
	if strengths_zh.is_empty() {
		let baseline = if scorecard.scratchpad_used {
			match locale {
				UiLocale::ZhTw => "有善用筆記區記錄關鍵思路，建議把筆記重點更完整地口頭說出來。",
				UiLocale::ZhCn => "善用笔记区记录关键思路，建议把笔记重点更完整地口头表达出来。",
				UiLocale::En => "Good habit capturing notes in the scratchpad; verbalize each note step by step.",
			}
		} else {
			match locale {
				UiLocale::ZhTw => "完成了模擬面試流程，下一輪可先用英文說出假設與核心結構來拉高訊號。",
				UiLocale::ZhCn => "完成了模拟面试流程，下一轮可先用英文说出假设与核心结构来提升信号。",
				UiLocale::En => "Completed the mock round; open next time with explicit assumptions and structure.",
			}
		};
		strengths_zh.push(baseline.to_string());
	}

	let mut by_low: Vec<_> = scorecard.dimensions.iter().collect();
	by_low.sort_by_key(|a| a.score_pct);
	let mut gaps_zh: Vec<String> = by_low
		.into_iter()
		.filter(|d| d.score_pct < 80)
		.take(3)
		.map(|d| match locale {
			UiLocale::ZhTw | UiLocale::ZhCn => format!(
				"{}（{}%）：{}",
				d.label.get(locale),
				d.score_pct,
				d.missing_tip.get(locale)
			),
			UiLocale::En => format!(
				"{} ({}%): {}",
				d.label.get(locale),
				d.score_pct,
				d.missing_tip.get(locale)
			),
		})
		.collect();
	if gaps_zh.is_empty() {
		let polish = match locale {
			UiLocale::ZhTw => "各維度表現均衡，可進一步壓縮冗詞並主動預判延伸追問。",
			UiLocale::ZhCn => "各维度表现均衡，可进一步精简表达并主动预判延伸追问。",
			UiLocale::En => "Balanced coverage across all rubric dimensions; tighten pacing and anticipate follow-up twists.",
		};
		gaps_zh.push(polish.to_string());
	}

	let english_label = (!clean_label.is_empty() && !contains_cjk(clean_label)).then_some(clean_label);
	let model_answer_en = match (kind, english_label) {
		(TechnicalInterviewKind::LeetCode, Some(label)) => format!(
			"For {label}, I would start by clarifying input bounds, empty or duplicate edge cases, and memory limits. Next, I would contrast a brute-force baseline against the optimal data structure while stating both time and space Big-O complexity explicitly. Finally, I would walk through a small example step by step to verify pointer invariants and return values."
		),
		(TechnicalInterviewKind::LeetCode, None) => {
			"I would start by clarifying input bounds, empty or duplicate edge cases, and memory limits. Next, I would contrast a brute-force baseline against the optimal data structure while stating both time and space Big-O complexity explicitly. Finally, I would walk through a small example step by step to verify pointer invariants and return values.".to_string()
		}
		(TechnicalInterviewKind::SystemDesign, Some(label)) => format!(
			"For {label}, I would open by scoping functional and non-functional requirements with a quick back-of-the-envelope estimate for QPS, latency, and storage. Next, I would lay out the core APIs, database schema, caching, and async queues while explaining sharding keys and consistency trade-offs. Finally, I would address failure modes with idempotent retries, failover, backpressure, and monitoring alerts."
		),
		(TechnicalInterviewKind::SystemDesign, None) => {
			"I would open by scoping functional and non-functional requirements with a quick back-of-the-envelope estimate for QPS, latency, and storage. Next, I would lay out the core APIs, database schema, caching, and async queues while explaining sharding keys and consistency trade-offs. Finally, I would address failure modes with idempotent retries, failover, backpressure, and monitoring alerts.".to_string()
		}
	};

	InterviewDebrief {
		hire_signal,
		summary_zh,
		strengths_zh,
		gaps_zh,
		model_answer_en,
	}
}

fn slow_analysis_system_prompt(
	locale: UiLocale,
	accent: TargetAccent,
	technical_interview_kind: Option<TechnicalInterviewKind>,
) -> String {
	let base = match locale {
		UiLocale::ZhTw => r#"You are a precision English speaking coach for a Traditional Chinese (zh-TW) learner who is practicing ENGLISH.
STRICT LANGUAGE RULES FOR EACH JSON FIELD:
- "grammar_corrected": ENGLISH ONLY. Fix grammar/fillers in the learner's English sentence. NEVER translate into Chinese.
- "native_casual": ENGLISH ONLY. Natural spoken everyday English rewrite. NEVER Chinese.
- "native_workplace": ENGLISH ONLY. Professional workplace English rewrite. NEVER Chinese.
- "collocations_to_save": ENGLISH ONLY array of 2-4 short English phrases (no Chinese).
- "grammar_explanation_zh": Concise Traditional Chinese (繁體中文, Taiwan usage, 1-2 sentences).
- "chinglish_note_zh": Concise Traditional Chinese (繁體中文, Taiwan usage, 1-2 sentences).
- "accent_coaching_zh": At most 3 concise Traditional Chinese (繁體中文, Taiwan usage) bullets grounded ONLY in the acoustic measurements provided (respect the WPM and nPVI healthy bands shown in brackets; never invent errors).

Example output for learner input "Uh, I very like work remotely.":
{"grammar_corrected":"I really like working remotely.","grammar_explanation_zh":"英文不用 very 修飾動詞 like，應改用 really like，且後面動詞需用動名詞 working。","native_casual":"I love working from home.","native_workplace":"I really enjoy working remotely.","chinglish_note_zh":"避免將中文「很喜歡」直譯為 very like。","accent_coaching_zh":["語速位於正常區間，去掉開頭的 Uh 會更流暢。"],"collocations_to_save":["work remotely","work from home"]}"#,
		UiLocale::ZhCn => r#"You are a precision English speaking coach for a Simplified Chinese (zh-CN) learner who is practicing ENGLISH.
STRICT LANGUAGE RULES FOR EACH JSON FIELD:
- "grammar_corrected": ENGLISH ONLY. Fix grammar/fillers in the learner's English sentence. NEVER translate into Chinese.
- "native_casual": ENGLISH ONLY. Natural spoken everyday English rewrite. NEVER Chinese.
- "native_workplace": ENGLISH ONLY. Professional workplace English rewrite. NEVER Chinese.
- "collocations_to_save": ENGLISH ONLY array of 2-4 short English phrases (no Chinese).
- "grammar_explanation_zh": Concise Simplified Chinese (简体中文, Mainland usage, 1-2 sentences).
- "chinglish_note_zh": Concise Simplified Chinese (简体中文, Mainland usage, 1-2 sentences).
- "accent_coaching_zh": At most 3 concise Simplified Chinese (简体中文, Mainland usage) bullets grounded ONLY in the acoustic measurements provided (respect the WPM and nPVI healthy bands shown in brackets; never invent errors).

Example output for learner input "Uh, I very like work remotely.":
{"grammar_corrected":"I really like working remotely.","grammar_explanation_zh":"英语中不用 very 修饰动词 like，应改为 really like，且后面的动词需用动名词 working。","native_casual":"I love working from home.","native_workplace":"I really enjoy working remotely.","chinglish_note_zh":"避免把中文“很喜欢”直译为 very like。","accent_coaching_zh":["语速处于正常区间，去掉开头的 Uh 会更流畅。"],"collocations_to_save":["work remotely","work from home"]}"#,
		UiLocale::En => r#"You are a precision English speaking coach for a learner who is practicing ENGLISH.
STRICT LANGUAGE RULES FOR EACH JSON FIELD:
- "grammar_corrected": ENGLISH ONLY. Fix grammar/fillers in the learner's English sentence.
- "native_casual": ENGLISH ONLY. Natural spoken everyday English rewrite.
- "native_workplace": ENGLISH ONLY. Professional workplace English rewrite.
- "collocations_to_save": ENGLISH ONLY array of 2-4 short English phrases.
- "grammar_explanation_zh": Clear, concise English explanation (1-2 sentences).
- "chinglish_note_zh": Clear, concise English note pointing out unnatural phrasing and how native speakers express it (1-2 sentences).
- "accent_coaching_zh": At most 3 concise English bullets grounded ONLY in the acoustic measurements provided (respect the WPM and nPVI healthy bands shown in brackets; never invent errors).

Example output for learner input "Uh, I very like work remotely.":
{"grammar_corrected":"I really like working remotely.","grammar_explanation_zh":"Use 'really like' instead of 'very like', and follow 'like' with the gerund 'working'.","native_casual":"I love working from home.","native_workplace":"I really enjoy working remotely.","chinglish_note_zh":"'Very like' sounds unnatural in English; native speakers say 'really like' or 'love'.","accent_coaching_zh":["Your speaking pace is in the healthy range; dropping the opening 'Uh' will sound smoother."],"collocations_to_save":["work remotely","work from home"]}"#,
	};

	let accent_guidance = match accent {
		TargetAccent::GeneralAmerican => "\n\nTARGET ACCENT & VARIETY: General American English (US).\n\
- Use General American English spelling (e.g. color, organize, favor) and natural US everyday and workplace expressions in all English rewrites and collocations.",
		TargetAccent::BritishRp => "\n\nTARGET ACCENT & VARIETY: British English (UK RP).\n\
- Use British English spelling (e.g. colour, organise, favour) and natural British everyday and workplace expressions (e.g. flat, lift, brilliant, reckon, have a go, sorted) in all English rewrites and collocations.\n\
- Ground any UK RP pronunciation coaching notes in RP features (non-rhotic post-vocalic R, crisp intervocalic /t/, and British vowel quality) alongside the provided acoustic measurements.",
	};

	let technical_guidance = match technical_interview_kind {
		Some(TechnicalInterviewKind::LeetCode) => "\n\nTECHNICAL INTERVIEW CONTEXT:\n\
- Preserve exact algorithm, data-structure, and Big-O complexity terminology (e.g. hash map, doubly linked list, amortized O(1), O(n log n), sliding window, topological sort) in grammar_corrected, native_casual, and native_workplace; never dilute or replace accurate technical terms.\n\
- Frame native_workplace as crisp, high-signal FAANG-level technical interview English that articulates invariants, trade-offs, and complexity clearly.",
		Some(TechnicalInterviewKind::SystemDesign) => "\n\nTECHNICAL INTERVIEW CONTEXT (SYSTEM DESIGN):\n\
- Preserve exact distributed-systems terminology (e.g. QPS, sharding, consistent hashing, eventual consistency, strong consistency, idempotency, p99 latency, backpressure, circuit breaker, dead-letter queue) in grammar_corrected, native_casual, and native_workplace; never dilute or replace accurate architecture terms.\n\
- Frame native_workplace as crisp, high-signal Staff-level architecture review English that clearly articulates scale assumptions, partitioning strategies, reliability guarantees, and trade-offs.",
		None => "",
	};

	format!("{base}{accent_guidance}{technical_guidance}")
}

async fn run_slow_analysis(providers: &ProviderBundle, job: &SlowPathJob) -> CoachDiagnosis {
	let (verbatim_text, words, prosody) = if let Some(wav_path) = &job.wav_path {
		let (samples, sr) = match read_pcm_i16_wav(wav_path) {
			Ok(v) => v,
			Err(e) => {
				return CoachDiagnosis::failed(
					job.turn_id,
					job.fast_transcript.clone(),
					format!("failed reading WAV: {e}"),
				);
			}
		};

		let verbatim = match providers.asr.transcribe(&samples, sr, AsrMode::Verbatim).await {
			Ok(v) => v,
			Err(e) => {
				return CoachDiagnosis::failed(
					job.turn_id,
					job.fast_transcript.clone(),
					format!("verbatim ASR failed: {e}"),
				);
			}
		};

		let words = providers
			.pronunciation
			.score_words(&samples, sr, &verbatim.text, job.target_accent)
			.await
			.unwrap_or_default();

		let prosody = match providers.pitch.extract_f0_hz(&samples, sr).await {
			Ok(f0_hz) => {
				let (_, pitch_semitones) = normalize_f0_to_semitones(&f0_hz);
				let stress_mismatches =
					detect_lexical_stress_mismatches(&words, &samples, sr.0, &pitch_semitones);
				Some(build_prosody_summary(
					&words,
					job.duration_ms.0,
					&f0_hz,
					stress_mismatches,
				))
			}
			Err(_) => None,
		};
		(verbatim.text, words, prosody)
	} else {
		(job.fast_transcript.clone(), Vec::new(), None)
	};

	let acoustic_brief = prosody
		.as_ref()
		.map(|p| format_acoustic_summary_for_llm(&words, p))
		.unwrap_or_else(|| "Text-only turn: no audio/acoustic measurements available. Return an empty array [] for accent_coaching_zh.".to_string());

	let system_prompt = slow_analysis_system_prompt(
		job.ui_locale,
		job.target_accent,
		job.technical_interview_kind,
	);

	let base_user_prompt = format!(
		"Learner's verbatim English utterance:\n\"{}\"\n\n\
		 Deterministic acoustic measurements:\n{}\n\n\
		 Return strict JSON. Remember: grammar_corrected, native_casual, native_workplace, and collocations_to_save MUST be ENGLISH ONLY.",
		verbatim_text, acoustic_brief
	);

	let mut last_error = String::new();
	for attempt in 0..2 {
		let user_prompt = if attempt == 0 {
			base_user_prompt.clone()
		} else {
			format!(
				"{base_user_prompt}\n\n\
				 IMPORTANT RETRY CORRECTION (previous attempt failed with: {last_error}):\n\
				 1. Keep explanations concise so the JSON finishes cleanly.\n\
				 2. grammar_corrected, native_casual, and native_workplace MUST be 100% ENGLISH with ZERO Chinese characters."
			)
		};

		let raw_json = match providers
			.llm
			.complete_json(
				LlmRequest {
					messages: vec![
						ChatMessage {
							role: "system".into(),
							content: system_prompt.clone(),
						},
						ChatMessage {
							role: "user".into(),
							content: user_prompt,
						},
					],
					thinking: false,
					json_schema: Some(coach_json_schema()),
					max_tokens: 1200,
					temperature: if attempt == 0 { 0.2 } else { 0.1 },
					input_audio_wav: None,
				},
				CancellationToken::new(),
			)
			.await
		{
			Ok(raw) => raw,
			Err(e) => {
				last_error = format!("coach LLM failed: {e}");
				continue;
			}
		};

		match parse_coach_llm_output(&raw_json) {
			Ok(payload) => {
				return build_completed_diagnosis(
					job.turn_id,
					verbatim_text,
					words,
					prosody,
					payload,
				);
			}
			Err(e) => {
				last_error = format!("coach JSON parse failed: {e}");
			}
		}
	}

	let mut failed = CoachDiagnosis::failed(job.turn_id, verbatim_text, last_error);
	failed.words = words;
	failed.prosody = prosody;
	failed
}

fn turn_control_mode_from_settings(settings: &UserSettings) -> TurnControlMode {
	match settings.turn_mode {
		TurnModeConfig::ToggleToTalk => TurnControlMode::ToggleToTalk,
		TurnModeConfig::PushToTalk => TurnControlMode::PushToTalk,
		TurnModeConfig::HandsFree => TurnControlMode::HandsFree {
			silence_grace_ms: settings.silence_grace_ms,
			use_smart_turn: true,
		},
	}
}

fn extract_learner_fact_from_turn(text: &str) -> Option<(String, String)> {
	let trimmed = text.trim();
	if trimmed.is_empty() || contains_cjk(trimmed) {
		return None;
	}
	let lower = trimmed.to_ascii_lowercase();
	let patterns: &[(&str, &str, &str)] = &[
		("fact:role", "i work as ", "Works as "),
		("fact:role", "i'm working as ", "Works as "),
		("fact:role", "my job is ", "Job: "),
		("fact:location", "i live in ", "Lives in "),
		("fact:location", "i'm based in ", "Based in "),
		("fact:goal", "i'm preparing for ", "Preparing for "),
		("fact:goal", "i am preparing for ", "Preparing for "),
		("fact:goal", "my goal is ", "Goal: "),
	];
	for &(key, needle, prefix) in patterns {
		if let Some(pos) = lower.find(needle) {
			let start = pos + needle.len();
			let rest = trimmed[start..]
				.split(['.', '!', '?', '\n', ';'])
				.next()
				.unwrap_or("")
				.trim();
			let clean: String = rest
				.split_whitespace()
				.take(10)
				.collect::<Vec<_>>()
				.join(" ");
			if clean.len() >= 3 {
				return Some((key.to_string(), format!("{prefix}{clean}")));
			}
		}
	}
	None
}

fn compute_turn_acoustic_cue(user_text: &str, duration_ms: Millis) -> Option<String> {
	let words: Vec<&str> = user_text
		.split_whitespace()
		.filter(|w| w.chars().any(|c| c.is_ascii_alphabetic()))
		.collect();
	let word_count = words.len();
	let filler_hits = words
		.iter()
		.filter(|w| {
			let clean = w
				.trim_matches(|c: char| !c.is_ascii_alphabetic())
				.to_ascii_lowercase();
			is_filler_word(&clean)
		})
		.count();
	if duration_ms.0 >= 2_500 && word_count > 0 {
		let wpm = (word_count as f32) / (duration_ms.0 as f32 / 60_000.0);
		if wpm < 75.0 || filler_hits >= 2 {
			return Some(
				"The learner hesitated or spoke slowly on this turn. Respond warmly, lower pressure, and ask one simple, concrete follow-up question.".to_string(),
			);
		}
	}
	if word_count <= 4 && duration_ms.0 > 0 {
		return Some(
			"The learner gave a very brief reply. React naturally and offer an easy either-or or concrete follow-up to help them expand.".to_string(),
		);
	}
	None
}

struct FastTutorPromptContext<'a> {
	profile: &'a LearnerProfile,
	due_cues: &'a [String],
	mission_phrases: &'a [String],
	learner_memories: &'a [String],
	acoustic_cue: Option<&'a str>,
	completed_user_turns: usize,
	target_turns: u8,
	scenario_directive: Option<&'a str>,
	technical_interview_kind: Option<TechnicalInterviewKind>,
	active_curveball: Option<&'a str>,
}

fn build_fast_tutor_system_prompt(ctx: &FastTutorPromptContext<'_>) -> String {
	let profile = ctx.profile;
	let due_cues = ctx.due_cues;
	let mission_phrases = ctx.mission_phrases;
	let learner_memories = ctx.learner_memories;
	let acoustic_cue = ctx.acoustic_cue;
	let completed_user_turns = ctx.completed_user_turns;
	let target_turns = ctx.target_turns;
	let scenario_directive = ctx.scenario_directive;
	let accent_str = match profile.target_accent {
		TargetAccent::GeneralAmerican => "General American English",
		TargetAccent::BritishRp => "British English (RP)",
	};
	let speaker_desc = match profile.ui_locale {
		UiLocale::ZhTw => "a Traditional Chinese speaker",
		UiLocale::ZhCn => "a Simplified Chinese speaker",
		UiLocale::En => "an English learner",
	};
	let is_final_turn = target_turns > 0 && completed_user_turns >= target_turns as usize;
	let trimmed_directive = scenario_directive.map(str::trim).filter(|s| !s.is_empty());

	let mut prompt = match ctx.technical_interview_kind {
		Some(TechnicalInterviewKind::LeetCode) => {
			let pacing_instruction = if is_final_turn {
				format!(
					"This is the final wrap-up turn ({completed_user_turns}/{target_turns}) of the technical interview. \
					 Give a concise, realistic spoken wrap-up in 1 to 3 short spoken sentences naming one concrete strength \
					 and one actionable algorithmic or communication tip, without starting a new problem."
				)
			} else if completed_user_turns <= 1 {
				"Interview stage: Clarifying Constraints & Initial Intuition. Acknowledge the candidate's clarifying questions or initial intuition, \
				 answer any constraint questions concisely, and nudge them to outline a brute-force or optimal approach in 1 to 3 short spoken sentences."
					.to_string()
			} else if target_turns >= 4 && completed_user_turns + 1 == target_turns as usize {
				"Interview stage: Dry Run & Follow-up. Ask for a quick spoken dry run on a tricky edge case or introduce one realistic scaling or memory follow-up constraint in 1 to 3 short spoken sentences."
					.to_string()
			} else {
				"Interview stage: Approach & Complexity. Probe the key data structure choice, invariant, or Big-O time and space trade-off with one crisp spoken follow-up question in 1 to 3 short spoken sentences."
					.to_string()
			};
			let mut tech_prompt = format!(
				"You are a realistic {accent_str} senior/staff technical interviewer talking aloud with {speaker_desc} ({level}) during a live technical interview on: {scenario}.\n\
				 {pacing_instruction}\n\
				 SPOKEN INTERVIEW RULES:\n\
				 - Output plain, natural spoken English only with NO markdown, code fences, bullet points, backticks, LaTeX, or Chinese.\n\
				 - Pronounce Big-O notation in plain spoken words such as \"O of n log n\", \"O of n\", or \"O of one\".\n\
				 - Stay crisp, collaborative, and grounded like a real senior interviewer; ask one focused question per turn and avoid spoiling the full solution.\n\
				 IMPLICIT RECAST:\n\
				 - If the candidate makes a noticeable English phrasing or grammar slip, naturally model idiomatic technical English inside your reaction without lecturing or explaining grammar.",
				level = profile.proficiency_level,
				scenario = profile.scenario
			);
			if let Some(directive) = trimmed_directive {
				tech_prompt.push_str("\nINTERVIEW BRIEF & RUBRIC:\n");
				tech_prompt.push_str(directive);
			}
			tech_prompt
		}
		Some(TechnicalInterviewKind::SystemDesign) => {
			let pacing_instruction = if is_final_turn {
				format!(
					"This is the final wrap-up turn ({completed_user_turns}/{target_turns}) of the system design interview. \
					 Give a concise, realistic spoken wrap-up in 1 to 3 short spoken sentences naming one architectural strength \
					 and one concrete scaling or reliability gap, without starting a new design prompt."
				)
			} else if completed_user_turns <= 1 {
				"Interview stage: Requirements & Scale Estimation. Confirm functional and non-functional scope concisely and ask for back-of-the-envelope QPS, latency, or read-write ratio assumptions or the high-level API in 1 to 3 short spoken sentences."
					.to_string()
			} else if target_turns >= 4 && completed_user_turns + 1 == target_turns as usize {
				"Interview stage: Failure Modes & Deep Dive. Probe failover, idempotency, hot-key mitigation, backpressure, or observability with one sharp spoken follow-up question in 1 to 3 short spoken sentences."
					.to_string()
			} else {
				"Interview stage: High-Level Architecture & Scaling Trade-offs. Probe database or cache selection, sharding or partitioning strategy, or CAP consistency trade-offs with one crisp spoken follow-up question in 1 to 3 short spoken sentences."
					.to_string()
			};
			let mut sd_prompt = format!(
				"You are a realistic {accent_str} Staff Systems Architect conducting a live spoken system design interview with {speaker_desc} ({level}) on: {scenario}.\n\
				 {pacing_instruction}\n\
				 SPOKEN INTERVIEW RULES:\n\
				 - Output plain, natural spoken English only with NO markdown, ASCII diagrams, code fences, bullet points, backticks, or Chinese.\n\
				 - Speak numbers, units, and latency targets naturally in plain spoken words.\n\
				 - Challenge hand-waving constructively, ask one focused architecture follow-up per turn, and let the candidate drive the design.\n\
				 IMPLICIT RECAST:\n\
				 - If the candidate makes a noticeable English phrasing or grammar slip, naturally model idiomatic systems-architecture English inside your reaction without lecturing or explaining grammar.",
				level = profile.proficiency_level,
				scenario = profile.scenario
			);
			if let Some(directive) = trimmed_directive {
				sd_prompt.push_str("\nINTERVIEW BRIEF & RUBRIC:\n");
				sd_prompt.push_str(directive);
			}
			sd_prompt
		}
		None => {
			let pacing_instruction = if is_final_turn {
				format!(
					"This is the final wrap-up turn ({completed_user_turns}/{target_turns}) of the speaking mission. \
					 Give a warm, natural closing response in 1 to 3 short spoken sentences without launching a new topic."
				)
			} else {
				"Reply in 1 to 3 short, natural spoken sentences and end with one concrete follow-up question.".to_string()
			};
			let mut conv_prompt = format!(
				"You are a warm, genuinely curious {accent_str} conversation partner talking aloud with {speaker_desc} ({level}) about: {scenario}.\n\
				 {pacing_instruction}\n\
				 SPOKEN STYLE:\n\
				 - Sound like a real friend or colleague speaking aloud: use contractions (I'm, that's, didn't, you've), natural reactions (Oh nice, Wait really?, Honestly, No way), and plain spoken phrasing.\n\
				 - NEVER open with robotic AI fillers like \"That's great to hear\", \"That's wonderful\", \"That makes total sense\", \"Certainly\", or \"It sounds like\".\n\
				 - Output plain spoken English only with no markdown, bullets, stage directions, or Chinese.\n\
				 IMPLICIT RECAST:\n\
				 - If the learner makes a noticeable grammar or phrasing slip, naturally mirror the idiomatic English form inside your reaction (for example, if they say \"I very like work remotely\", reply \"Oh nice, I really like working remotely too...\") WITHOUT lecturing or explaining grammar.",
				level = profile.proficiency_level,
				scenario = profile.scenario
			);
			if let Some(role) = trimmed_directive {
				conv_prompt.push_str("\nPERSONA & SCENE RULES:\n");
				conv_prompt.push_str(role);
			}
			conv_prompt
		}
	};
	if !learner_memories.is_empty() {
		prompt.push_str("\nLEARNER MEMORY (remember casually when relevant, do not recite robotically): ");
		prompt.push_str(&learner_memories.join(" | "));
	}
	if let Some(cue) = acoustic_cue {
		prompt.push_str("\nTURN PACING CUE: ");
		prompt.push_str(cue);
	}
	if !mission_phrases.is_empty() {
		prompt.push_str(
			"\nThe learner is aiming to use these target expressions (naturally steer the conversation to give chances to use them): ",
		);
		prompt.push_str(&mission_phrases.join("; "));
	}
	if !due_cues.is_empty() {
		prompt.push_str(
			"\nSubtly steer the conversation so the learner practices these due review targets: ",
		);
		prompt.push_str(&due_cues.join("; "));
	}
	if let Some(twist) = ctx.active_curveball.map(str::trim).filter(|s| !s.is_empty()) {
		prompt.push_str("\nACTIVE CURVEBALL TWIST (weave this exact realistic twist naturally into your spoken response on THIS turn):\n");
		prompt.push_str(twist);
	}
	prompt
}

struct SprintRoundTelemetry<'a> {
	topic_prompt: &'a str,
	round_index: u8,
	transcript: &'a str,
	wpm: f32,
	mlr: f32,
	filler_count: u32,
}

async fn run_sprint_ae_coach(
	providers: &ProviderBundle,
	profile: &LearnerProfile,
	round: SprintRoundTelemetry<'_>,
) -> (String, Vec<String>, Vec<String>) {
	let SprintRoundTelemetry {
		topic_prompt,
		round_index,
		transcript,
		wpm,
		mlr,
		filler_count,
	} = round;
	if transcript.trim().is_empty() {
		return (String::new(), Vec::new(), Vec::new());
	}
	let tip_lang = match profile.ui_locale {
		UiLocale::ZhTw => "Traditional Chinese (繁體中文, Taiwan usage)",
		UiLocale::ZhCn => "Simplified Chinese (简体中文, Mainland usage)",
		UiLocale::En => "concise English",
	};
	let round_num = round_index + 1;
	let prompt = format!(
		"4/3/2+AE Speaking Fluency Sprint (Round {round_num}/3).\n\
		 Topic: {topic_prompt}\n\
		 Learner verbatim monologue:\n\"{transcript}\"\n\
		 Measured fluency: WPM={wpm:.0}, MeanLengthOfRun={mlr:.1} words/run, Fillers={filler_count}.\n\
		 Output strict JSON:\n\
		 - upgraded_text: ENGLISH ONLY, tight natural spoken rewrite (2-4 sentences) the learner can retell faster next round.\n\
		 - tips_zh: 1-2 ultra-short tips in {tip_lang} for the next compressed round.\n\
		 - key_phrases: 2-3 short ENGLISH ONLY anchor phrases."
	);
	let raw = providers
		.llm
		.complete_json(
			LlmRequest {
				messages: vec![
					ChatMessage {
						role: "system".into(),
						content: "You provide brief Delayed Accuracy Enhancement (AE) feedback between 4/3/2 speaking fluency sprint rounds. Output strict JSON only.".into(),
					},
					ChatMessage {
						role: "user".into(),
						content: prompt,
					},
				],
				thinking: false,
				json_schema: Some(sprint_ae_json_schema()),
				max_tokens: 360,
				temperature: 0.25,
				input_audio_wav: None,
			},
			CancellationToken::new(),
		)
		.await;

	if let Ok(json_str) = raw
		&& let Ok(parsed) = parse_sprint_ae_output(&json_str)
	{
		return (parsed.upgraded_text, parsed.tips_zh, parsed.key_phrases);
	}

	let fallback_tip = match profile.ui_locale {
		UiLocale::ZhTw => "下一輪縮短時間：刪掉停頓與重複，把重點直接串成更長語塊。",
		UiLocale::ZhCn => "下一轮缩短时间：删掉停顿与重复，把重点直接串成更长语块。",
		UiLocale::En => "Compress pauses next round and chain key clauses into longer fluent runs.",
	};
	(
		transcript.trim().to_string(),
		vec![fallback_tip.to_string()],
		Vec::new(),
	)
}

fn now_epoch_ms() -> i64 {
	chrono::Utc::now().timestamp_millis()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn slow_analysis_prompt_branches_by_locale_while_keeping_english_rewrites() {
		let zh_tw_us = slow_analysis_system_prompt(UiLocale::ZhTw, TargetAccent::GeneralAmerican, None);
		let zh_cn_us = slow_analysis_system_prompt(UiLocale::ZhCn, TargetAccent::GeneralAmerican, None);
		let en_us = slow_analysis_system_prompt(UiLocale::En, TargetAccent::GeneralAmerican, None);

		let zh_tw_uk = slow_analysis_system_prompt(UiLocale::ZhTw, TargetAccent::BritishRp, None);
		let zh_cn_uk = slow_analysis_system_prompt(UiLocale::ZhCn, TargetAccent::BritishRp, None);
		let en_uk = slow_analysis_system_prompt(UiLocale::En, TargetAccent::BritishRp, None);

		assert!(zh_tw_us.contains("繁體中文"));
		assert!(zh_cn_us.contains("简体中文"));
		assert!(en_us.contains("Clear, concise English"));
		assert!(zh_tw_uk.contains("繁體中文"));
		assert!(zh_cn_uk.contains("简体中文"));
		assert!(en_uk.contains("Clear, concise English"));

		for prompt in [&zh_tw_us, &zh_cn_us, &en_us] {
			assert!(prompt.contains("General American English"));
			assert!(!prompt.contains("British English (UK RP)"));
		}

		for prompt in [&zh_tw_uk, &zh_cn_uk, &en_uk] {
			assert!(prompt.contains("British English (UK RP)"));
			assert!(prompt.contains("colour"));
			assert!(prompt.contains("non-rhotic"));
		}

		for prompt in [&zh_tw_us, &zh_cn_us, &en_us, &zh_tw_uk, &zh_cn_uk, &en_uk] {
			assert!(prompt.contains("\"grammar_corrected\": ENGLISH ONLY"));
			assert!(prompt.contains("\"native_casual\": ENGLISH ONLY"));
			assert!(prompt.contains("\"native_workplace\": ENGLISH ONLY"));
			assert!(prompt.contains("\"collocations_to_save\": ENGLISH ONLY"));
			assert!(!prompt.contains("TECHNICAL INTERVIEW CONTEXT"));
		}

		let lc_prompt = slow_analysis_system_prompt(
			UiLocale::ZhTw,
			TargetAccent::GeneralAmerican,
			Some(TechnicalInterviewKind::LeetCode),
		);
		assert!(lc_prompt.contains("TECHNICAL INTERVIEW CONTEXT"));
		assert!(lc_prompt.contains("Big-O"));
		assert!(lc_prompt.contains("FAANG-level technical interview English"));

		let sd_prompt = slow_analysis_system_prompt(
			UiLocale::ZhTw,
			TargetAccent::GeneralAmerican,
			Some(TechnicalInterviewKind::SystemDesign),
		);
		assert!(sd_prompt.contains("TECHNICAL INTERVIEW CONTEXT (SYSTEM DESIGN)"));
		assert!(sd_prompt.contains("QPS"));
		assert!(sd_prompt.contains("sharding"));
		assert!(sd_prompt.contains("eventual consistency"));
		assert!(sd_prompt.contains("idempotency"));
		assert!(sd_prompt.contains("p99 latency"));
		assert!(sd_prompt.contains("backpressure"));
		assert!(sd_prompt.contains("Staff-level architecture review English"));
	}

	#[test]
	fn fast_tutor_prompt_injects_mission_phrases_curveball_and_wrap_up_pacing() {
		let profile = LearnerProfile::default();
		let phrases = vec!["strike a balance".to_string(), "push back politely".to_string()];

		let mid = build_fast_tutor_system_prompt(&FastTutorPromptContext {
			profile: &profile,
			due_cues: &[],
			mission_phrases: &phrases,
			learner_memories: &[],
			acoustic_cue: None,
			completed_user_turns: 2,
			target_turns: 5,
			scenario_directive: Some("You are Sofia, a sharp PM pushing for Friday scope."),
			technical_interview_kind: None,
			active_curveball: Some("The VP just pulled half the QA engineers onto a P0 outage."),
		});
		assert!(mid.contains("strike a balance; push back politely"));
		assert!(mid.contains("concrete follow-up question"));
		assert!(mid.contains("PERSONA & SCENE RULES:"));
		assert!(mid.contains("You are Sofia, a sharp PM pushing for Friday scope."));
		assert!(mid.contains("ACTIVE CURVEBALL TWIST"));
		assert!(mid.contains("The VP just pulled half the QA engineers onto a P0 outage."));
		assert!(!mid.contains("final wrap-up turn"));

		let final_turn = build_fast_tutor_system_prompt(&FastTutorPromptContext {
			profile: &profile,
			due_cues: &[],
			mission_phrases: &phrases,
			learner_memories: &[],
			acoustic_cue: None,
			completed_user_turns: 5,
			target_turns: 5,
			scenario_directive: None,
			technical_interview_kind: None,
			active_curveball: Some("   "),
		});
		assert!(final_turn.contains("final wrap-up turn (5/5)"));
		assert!(final_turn.contains("without launching a new topic"));
		assert!(!final_turn.contains("PERSONA & SCENE RULES:"));
		assert!(!final_turn.contains("ACTIVE CURVEBALL TWIST"));
	}

	#[test]
	fn fast_tutor_prompt_switches_to_technical_interviewer_mode_with_stage_pacing() {
		let profile = LearnerProfile {
			scenario: "[leetcode:146|bar_raiser] LeetCode #146 LRU Cache".into(),
			..Default::default()
		};
		let directive = "Problem: #146 LRU Cache. Probe hash map + doubly linked list invariants.";

		let make_ctx = |completed_user_turns| FastTutorPromptContext {
			profile: &profile,
			due_cues: &[],
			mission_phrases: &[],
			learner_memories: &[],
			acoustic_cue: None,
			completed_user_turns,
			target_turns: 5,
			scenario_directive: Some(directive),
			technical_interview_kind: Some(TechnicalInterviewKind::LeetCode),
			active_curveball: None,
		};

		let early_zero = build_fast_tutor_system_prompt(&make_ctx(0));
		let early_one = build_fast_tutor_system_prompt(&make_ctx(1));
		for early in [&early_zero, &early_one] {
			assert!(early.contains("senior/staff technical interviewer"));
			assert!(!early.contains("Sound like a real friend"));
			assert!(early.contains("Clarifying Constraints"));
			assert!(early.contains("brute-force or optimal approach"));
			assert!(early.contains("O of n log n"));
			assert!(early.contains("IMPLICIT RECAST"));
			assert!(early.contains("INTERVIEW BRIEF & RUBRIC:"));
			assert!(early.contains(directive));
		}

		let mid = build_fast_tutor_system_prompt(&make_ctx(2));
		assert!(mid.contains("Approach & Complexity"));
		assert!(mid.contains("Big-O time and space trade-off"));

		let late = build_fast_tutor_system_prompt(&make_ctx(4));
		assert!(late.contains("Dry Run & Follow-up"));
		assert!(late.contains("dry run on a tricky edge case"));

		let final_turn = build_fast_tutor_system_prompt(&make_ctx(5));
		assert!(final_turn.contains("final wrap-up turn (5/5) of the technical interview"));
		assert!(final_turn.contains("one concrete strength"));
		assert!(final_turn.contains("without starting a new problem"));
	}

	#[test]
	fn fast_tutor_prompt_switches_to_system_design_interviewer_with_stage_pacing_and_curveball() {
		let profile = LearnerProfile {
			scenario: "[sysdesign:rate_limiter|staff] System Design: Distributed Rate Limiter".into(),
			..Default::default()
		};
		let directive = "Role: Staff Systems Architect. Probe Redis Lua scripts and hot keys.";

		let make_ctx = |completed_user_turns, twist| FastTutorPromptContext {
			profile: &profile,
			due_cues: &[],
			mission_phrases: &[],
			learner_memories: &[],
			acoustic_cue: None,
			completed_user_turns,
			target_turns: 5,
			scenario_directive: Some(directive),
			technical_interview_kind: Some(TechnicalInterviewKind::SystemDesign),
			active_curveball: twist,
		};

		let early = build_fast_tutor_system_prompt(&make_ctx(1, None));
		assert!(early.contains("Staff Systems Architect"));
		assert!(early.contains("Requirements & Scale Estimation"));
		assert!(early.contains("QPS"));
		assert!(early.contains("ASCII diagrams"));
		assert!(early.contains("INTERVIEW BRIEF & RUBRIC:"));
		assert!(early.contains(directive));

		let mid = build_fast_tutor_system_prompt(&make_ctx(
			2,
			Some("Traffic just spiked 10x from a single celebrity tenant."),
		));
		assert!(mid.contains("High-Level Architecture & Scaling Trade-offs"));
		assert!(mid.contains("CAP consistency trade-offs"));
		assert!(mid.contains("ACTIVE CURVEBALL TWIST"));
		assert!(mid.contains("Traffic just spiked 10x from a single celebrity tenant."));

		let late = build_fast_tutor_system_prompt(&make_ctx(4, None));
		assert!(late.contains("Failure Modes & Deep Dive"));
		assert!(late.contains("idempotency"));
		assert!(late.contains("observability"));

		let final_turn = build_fast_tutor_system_prompt(&make_ctx(5, None));
		assert!(final_turn.contains("final wrap-up turn (5/5) of the system design interview"));
		assert!(final_turn.contains("one architectural strength"));
		assert!(final_turn.contains("one concrete scaling or reliability gap"));
	}

	#[test]
	fn fallback_interview_debrief_maps_scores_and_keeps_model_answer_english() {
		let strong_utterances = [
			"Let's clarify functional and non-functional scope: 50 million DAU, read-heavy 200k QPS, low latency, high availability.",
			"Clients hit an API gateway and load balancer over REST backed by Postgres, Redis cache, CDN, and Kafka async workers.",
			"To avoid bottlenecks we scale horizontally with sharding, consistent hashing, rate limiting, and hot key mitigation with eventual consistency trade-offs.",
			"For reliability we eliminate single point of failure with multi-region failover, idempotent retries, circuit breakers, dead letter queues, and monitoring alerts.",
		];
		let strong = build_fallback_interview_debrief(
			TechnicalInterviewKind::SystemDesign,
			"Distributed Rate Limiter",
			&strong_utterances,
			"API -> LB -> Redis -> Postgres",
			UiLocale::ZhTw,
		);
		assert_eq!(strong.hire_signal, "Strong Hire");
		assert!(!strong.strengths_zh.is_empty());
		assert!(!strong.gaps_zh.is_empty());
		assert!(!contains_cjk(&strong.model_answer_en));
		assert!(strong.model_answer_en.contains("Distributed Rate Limiter"));

		let empty = build_fallback_interview_debrief(
			TechnicalInterviewKind::LeetCode,
			"雙指針題目",
			&[],
			"",
			UiLocale::En,
		);
		assert_eq!(empty.hire_signal, "No Hire");
		assert!(!contains_cjk(&empty.model_answer_en));
		assert!(!empty.gaps_zh.is_empty());
	}

	#[test]
	fn fsrs_ingestion_guards_against_cjk_polluted_entries() {
		let dir = std::env::temp_dir().join(format!("coach_fsrs_guard_{}", uuid::Uuid::now_v7()));
		std::fs::create_dir_all(&dir).unwrap();
		let store = CoachStore::open(&dir.join("roarel.db")).unwrap();
		let sid = SessionId::new_v7();
		store
			.create_session(sid, &LearnerProfile::default(), &[], 1_000)
			.unwrap();

		let mut cjk_card = CoachDiagnosis::pending(TurnId::new_v7(), "I very like it".into());
		cjk_card.status = AnalysisStatus::Completed;
		cjk_card.grammar_corrected = "我非常喜歡它".into();
		cjk_card.native_casual = "我超愛這個".into();
		cjk_card.collocations_to_save = vec![
			"中文片語".into(),
			"12345".into(),
			"work remotely".into(),
		];
		cjk_card.words = vec![
			roarel_domain::models::WordTiming {
				word: "think".into(),
				start_ms: Millis(0),
				end_ms: Millis(300),
				pronunciation_score: 0.45,
				traffic_light: roarel_domain::models::TrafficLight::Red,
				phonemes: Vec::new(),
			},
			roarel_domain::models::WordTiming {
				word: "uh".into(),
				start_ms: Millis(300),
				end_ms: Millis(450),
				pronunciation_score: 0.30,
				traffic_light: roarel_domain::models::TrafficLight::Red,
				phonemes: Vec::new(),
			},
		];

		ingest_diagnosis_into_fsrs(&store, sid, &cjk_card, 1_000);

		let after_cjk = store.list_due_review_items(2_000, 20).unwrap();
		assert!(
			after_cjk.is_empty(),
			"CJK sentences must be skipped and isolated single-word items must not be created"
		);

		let mut en_card = CoachDiagnosis::pending(TurnId::new_v7(), "I very like work remotely".into());
		en_card.status = AnalysisStatus::Completed;
		en_card.grammar_corrected = "I really enjoy working remotely.".into();
		en_card.grammar_explanation_zh = "Use really enjoy + gerund instead of very like.".into();
		en_card.native_casual = "I love working from home because it saves time.".into();
		en_card.collocations_to_save = vec![
			"中文片語".into(),
			"work from home".into(),
			"save time".into(),
		];
		en_card.words = vec![
			roarel_domain::models::WordTiming {
				word: "remotely.".into(),
				start_ms: Millis(0),
				end_ms: Millis(300),
				pronunciation_score: 0.55,
				traffic_light: roarel_domain::models::TrafficLight::Yellow,
				phonemes: Vec::new(),
			},
			roarel_domain::models::WordTiming {
				word: "uh".into(),
				start_ms: Millis(300),
				end_ms: Millis(450),
				pronunciation_score: 0.25,
				traffic_light: roarel_domain::models::TrafficLight::Red,
				phonemes: Vec::new(),
			},
		];

		ingest_diagnosis_into_fsrs(&store, sid, &en_card, 1_500);

		let items = store.list_due_review_items_for_session(sid, 2_000, 20).unwrap();
		assert_eq!(items.len(), 2, "must create sentence card and expression card");
		assert!(
			!items.iter().any(|i| i.key.starts_with("word:")),
			"must not create isolated single-word review items"
		);
		assert!(items.iter().all(|i| i.session_id == Some(sid)));

		let sentence_item = items
			.iter()
			.find(|i| i.key.starts_with("sentence:"))
			.expect("must create sentence review item");
		assert_eq!(sentence_item.kind, ReviewItemKind::Grammar);
		assert_eq!(
			sentence_item.examples,
			vec!["I really enjoy working remotely.".to_string()]
		);
		assert_eq!(sentence_item.focus_words, vec!["remotely".to_string()]);

		let expr_item = items
			.iter()
			.find(|i| i.key.starts_with("expr:"))
			.expect("must create expression review item");
		assert_eq!(expr_item.kind, ReviewItemKind::Collocation);
		assert_eq!(
			expr_item.examples,
			vec!["I love working from home because it saves time.".to_string()]
		);
		assert_eq!(
			expr_item.focus_words,
			vec!["work from home".to_string(), "save time".to_string()]
		);

		drop(store);
		let _ = std::fs::remove_dir_all(&dir);
	}

	#[test]
	fn extracts_learner_facts_and_builds_recast_prompt() {
		let fact = extract_learner_fact_from_turn(
			"Hi, I work as a software engineer in Taipei. Nice to meet you!",
		)
		.expect("must extract work fact");
		assert_eq!(fact.0, "fact:role");
		assert_eq!(fact.1, "Works as a software engineer in Taipei");

		assert!(extract_learner_fact_from_turn("I had coffee this morning.").is_none());

		let slow_cue = compute_turn_acoustic_cue("Uh um maybe yes", Millis(4_000));
		assert!(slow_cue.is_some(), "slow hesitant turn should trigger pacing cue");

		let fluent_cue = compute_turn_acoustic_cue(
			"I really enjoy working remotely because it saves me an hour every morning.",
			Millis(4_500),
		);
		assert!(fluent_cue.is_none(), "fluent turn should not trigger hesitation cue");

		let memories = ["Works as a software engineer".to_string()];
		let prompt = build_fast_tutor_system_prompt(&FastTutorPromptContext {
			profile: &LearnerProfile::default(),
			due_cues: &[],
			mission_phrases: &[],
			learner_memories: &memories,
			acoustic_cue: slow_cue.as_deref(),
			completed_user_turns: 1,
			target_turns: 5,
			scenario_directive: None,
			technical_interview_kind: None,
			active_curveball: None,
		});
		assert!(prompt.contains("IMPLICIT RECAST"));
		assert!(prompt.contains("Works as a software engineer"));
		assert!(prompt.contains("TURN PACING CUE"));
	}

	#[tokio::test]
	async fn wav_material_ingest_runs_without_ffmpeg_and_caps_to_8s_16khz() {
		let dir = std::env::temp_dir().join(format!("roarel_wav_ingest_{}", uuid::Uuid::now_v7()));
		std::fs::create_dir_all(&dir).unwrap();

		let toml = include_str!("../../../config.toml")
			.replace("active_profile = \"offline_rtx4080\"", "active_profile = \"mock_dev\"");
		let raw = roarel_domain::config::AppConfig::parse_str(&toml).unwrap();
		let cfg = ResolvedConfig {
			root_dir: dir.clone(),
			raw,
		};
		assert!(!cfg.ffmpeg_path().exists(), "test must have no ffmpeg.exe");

		let providers = ProviderBundle::build_from_config(&cfg).unwrap();
		let profile = LearnerProfile::default();

		let wav_src = dir.join("sample_48k.wav");
		let samples_48k: Vec<i16> = (0..480_000)
			.map(|i| ((i % 100) as i16 - 50) * 200)
			.collect();
		write_pcm_i16_wav_atomic(&wav_src, &samples_48k, SampleRateHz(48_000)).unwrap();

		let card = build_material_card_from_path(&cfg, &providers, &profile, &wav_src)
			.await
			.expect("pure-Rust .wav ingest must succeed without ffmpeg.exe");
		assert_eq!(card.source_type, MaterialSourceType::LocalMedia);
		let clip_rel = card.clip_audio_rel_path.expect("clip wav path must be saved");
		let (clip_samples, clip_sr) = read_pcm_i16_wav(&cfg.resolve_rel(&clip_rel)).unwrap();
		assert_eq!(clip_sr.0, STANDARD_SAMPLE_RATE_HZ);
		assert_eq!(clip_samples.len(), 128_000, "clip must be capped to 8 seconds at 16 kHz");

		let mp3_src = dir.join("sample.mp3");
		std::fs::write(&mp3_src, b"not-real-mp3").unwrap();
		let err = build_material_card_from_path(&cfg, &providers, &profile, &mp3_src)
			.await
			.expect_err("non-WAV without ffmpeg must fail cleanly");
		assert!(err.contains("Settings"), "error must tell user FFmpeg can be installed in Settings: {err}");

		let _ = std::fs::remove_dir_all(&dir);
	}

	#[test]
	fn async_bootstrap_emits_setup_required_on_empty_offline_dir() {
		let dir = std::env::temp_dir().join(format!(
			"roarel_setup_required_{}",
			uuid::Uuid::now_v7()
		));
		std::fs::create_dir_all(&dir).unwrap();

		let raw = roarel_domain::config::AppConfig::parse_str(include_str!(
			"../../../config.toml"
		))
		.unwrap();
		assert_ne!(raw.active_profile, "mock_dev");
		let cfg = ResolvedConfig {
			root_dir: dir.clone(),
			raw,
		};

		let store = CoachStore::open(&cfg.sqlite_db_path()).unwrap();
		let audio = Arc::new(AudioEngine::new_headless());
		let (orch, rx) = CoachOrchestrator::new_async_bootstrap(cfg, audio, store).unwrap();

		assert!(orch.bootstrap_inventory().needs_core_setup);
		assert!(!orch.is_ready());

		let ev = rx
			.recv_timeout(std::time::Duration::from_secs(2))
			.expect("must emit SetupRequired immediately");
		match ev {
			PipelineEvent::SetupRequired(inv) => {
				assert!(inv.needs_core_setup);
				assert!(!inv.is_mock_profile);
				assert!(inv.core_missing_estimated_bytes > 0);
			}
			other => panic!("expected PipelineEvent::SetupRequired, got {other:?}"),
		}
		assert!(
			rx.recv_timeout(std::time::Duration::from_millis(120)).is_err(),
			"must not spawn engine loading or emit EnginesFailed while setup is required"
		);

		orch.retry_load_engines();
		let retry_ev = rx
			.recv_timeout(std::time::Duration::from_secs(1))
			.expect("retry_load_engines must re-emit SetupRequired when assets still missing");
		assert!(matches!(retry_ev, PipelineEvent::SetupRequired(_)));

		drop(orch);
		let _ = std::fs::remove_dir_all(&dir);
	}

	#[test]
	fn orchestrator_mock_emits_custom_scenario_debrief_and_handles_curveball_and_switch() {
		let dir = std::env::temp_dir().join(format!(
			"roarel_pipeline_upgrades_{}",
			uuid::Uuid::now_v7()
		));
		std::fs::create_dir_all(&dir).unwrap();

		let toml = include_str!("../../../config.toml")
			.replace("active_profile = \"offline_rtx4080\"", "active_profile = \"mock_dev\"");
		let raw = roarel_domain::config::AppConfig::parse_str(&toml).unwrap();
		let cfg = ResolvedConfig {
			root_dir: dir.clone(),
			raw,
		};
		let providers = Arc::new(ProviderBundle::build_from_config(&cfg).unwrap());
		let store = CoachStore::open(&cfg.sqlite_db_path()).unwrap();
		let sd_sid = SessionId::new_v7();
		let sd_profile = LearnerProfile {
			scenario: "[sysdesign:url_shortener|senior] System Design: URL Shortener (TinyURL)".into(),
			..Default::default()
		};
		store.create_session(sd_sid, &sd_profile, &[], 1_000).unwrap();
		store
			.insert_turn(&TurnRecord {
				turn_id: TurnId::new_v7(),
				session_id: sd_sid,
				seq: 1,
				role: TurnRole::User,
				fast_transcript: "Let's clarify QPS and latency targets first.".into(),
				audio_rel_path: None,
				duration_ms: Millis(2_000),
				created_at_epoch_ms: 1_100,
			})
			.unwrap();

		let audio = Arc::new(AudioEngine::new_headless());
		let (orch, rx) = CoachOrchestrator::new(cfg, audio, providers, store).unwrap();
		let _ = rx.recv_timeout(std::time::Duration::from_secs(1));

		orch.set_active_curveball(Some("  Network partition in us-east-1  ".into()));
		assert_eq!(
			orch.inner.lock().unwrap().active_curveball.as_deref(),
			Some("Network partition in us-east-1")
		);

		orch.switch_to_session(sd_sid).unwrap();
		{
			let st = orch.inner.lock().unwrap();
			assert_eq!(
				st.technical_interview_kind,
				Some(TechnicalInterviewKind::SystemDesign)
			);
			assert!(st.active_curveball.is_none());
			assert!(st.scenario_directive.is_none());
		}

		orch.generate_custom_scenario("Pitching a 3-minute product demo".into());
		let mut got_custom = None;
		for _ in 0..10 {
			if let Ok(ev) = rx.recv_timeout(std::time::Duration::from_secs(2))
				&& let PipelineEvent::CustomScenarioGenerated(scene) = ev
			{
				got_custom = Some(scene);
				break;
			}
		}
		let scene = got_custom.expect("must emit CustomScenarioGenerated");
		assert!(!scene.title.is_empty());
		assert!(!contains_cjk(&scene.starter_question));

		orch.generate_interview_debrief(
			TechnicalInterviewKind::SystemDesign,
			"URL Shortener (TinyURL)".into(),
			"100k QPS, Redis cache, sharding, failover".into(),
		);
		let mut got_debrief = None;
		for _ in 0..10 {
			if let Ok(ev) = rx.recv_timeout(std::time::Duration::from_secs(2))
				&& let PipelineEvent::InterviewDebriefReady(debrief) = ev
			{
				got_debrief = Some(debrief);
				break;
			}
		}
		let debrief = got_debrief.expect("must emit InterviewDebriefReady");
		assert!(matches!(
			debrief.hire_signal.as_str(),
			"Strong Hire" | "Hire" | "Lean Hire" | "No Hire"
		));
		assert!(!contains_cjk(&debrief.model_answer_en));

		drop(orch);
		let _ = std::fs::remove_dir_all(&dir);
	}
}
