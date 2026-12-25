use crate::articulation_view;
use crate::avatars::{
	AudioPlaybackOwner, AvatarAnimator, AvatarPose, AvatarRole, SpeakingTarget, avatar_image,
	resolve_speaking_target,
};
use crate::components::{
	ButtonVariant, ModalHeader, action_button, modal_shell, option_pill, section_label,
	segmented_tab, sidebar_nav_item, status_pill,
};
use crate::course_view::{self, CoursePageState, CourseRecordingState};
use crate::theme::{self, StatusTone};
use crate::update::{self, CheckOutcome, ReleaseInfo, StagedUpdate, UpdateFailure, UpdateProgress};
use roarel_pipeline::composer::TextInputState;
use roarel_pipeline::i18n::{self, Strings};
use roarel_pipeline::pipeline::{
	AudioDeviceInfo, AudioLevelStatus, CoachOrchestrator, CourseDrillOutcome, LiveInputLevel,
	MicTestClipSummary, MicTestReplayMode, PipelineEvent, RetryDrillOutcome, ReviewDrillOutcome,
	WordDrillOutcome,
};
use roarel_pipeline::sidebar::{self, TimeBucket};
use roarel_domain::articulation::{WordArticulationPlan, lookup_articulation_for_accent};
use roarel_domain::config::{TargetAccent, TurnModeConfig, UiLocale};
use roarel_domain::course::{
	COURSE_LICENSE_NOTICES, CourseDrillItem, CourseUnit, ExpectedContour, course_units_for_accent,
	next_drill_in_track, track_completion_stats, unit_completion_stats,
};
use roarel_domain::curveballs::{CurveballSpec, pick_curveball, should_auto_trigger_curveball};
use roarel_domain::diff::{DiffOp, diff_words};
use roarel_domain::drills::{build_backchain_steps, lookup_minimal_pairs_for_arpabet};
use roarel_domain::fluency_sprint::{
	SPRINT_TOPICS, SprintPreset, SprintRoundResult, compute_sprint_progression,
};
use roarel_domain::fsrs::{FsrsRating, review_item_focus_words, review_item_speakable_text};
use roarel_domain::interview_rubric::{
	CUSTOM_ROLEPLAY_PRESETS, GeneratedCustomScenario, InterviewDebrief, TechnicalInterviewKind,
	build_custom_scenario_tag, evaluate_technical_interview, fallback_custom_scenario,
};
use roarel_domain::learning::{
	LearningStageEvent, ScenarioId, SessionMission, TurnLearningStage, advance_stage,
	build_session_summary, scenario_spec,
};
use roarel_domain::leetcode::{
	CURATED_LEETCODE_PROBLEMS, LEETCODE_INTERVIEW_STAGES, LeetCodeDifficulty,
	LeetCodeInterviewStyle, ResolvedLeetCodeProblem, build_leetcode_scenario_tag,
	default_leetcode_problem, pick_random_curated, problem_from_spec, resolve_leetcode_input,
};
use roarel_domain::models::{
	AnalysisStatus, CoachDiagnosis, MaterialCard, Millis, ReviewItem, ReviewItemId, SessionId,
	SessionSummary, TrafficLight, TurnId, TurnRecord, TurnRole, UserSettings, WordTiming,
};
use roarel_domain::prosody::ShadowingOverlay;
use roarel_domain::scenarios::{
	SubScenarioSpec, build_sub_scenario_tag, default_sub_scenario, find_sub_scenario,
	next_random_sub_scenario, sub_scenarios_for,
};
use roarel_domain::system_design::{
	CURATED_SYSTEM_DESIGN_PROBLEMS, ResolvedSystemDesignProblem, SYSTEM_DESIGN_INTERVIEW_STAGES,
	SystemDesignLevel, build_system_design_scenario_tag, default_system_design_problem,
	pick_random_system_design, resolve_system_design_input, system_design_from_spec,
};
use roarel_domain::turn_fsm::TurnState;
use roarel_providers::assets::{
	AssetGroupStatus, AssetInstallState, BootstrapInventory, BootstrapPhase, BootstrapProgress,
	GroupProgressStatus, MirrorPreference, format_bytes_human, format_eta_human,
};
use roarel_providers::llama_tts::{
	QWEN3_VOICE_PRESETS, hvpt_voice_ids_for_accent, normalize_qwen3_voice_id,
};
use roarel_providers::registry::InstalledRuntimeInfo;
use gpui::{
	AnyElement, Context, FocusHandle, FontWeight, Hsla, Image, ImageFormat, KeyDownEvent,
	KeyUpEvent, MouseButton, PathBuilder, ScrollEvent, ScrollHandle, SharedString, Window,
	WindowControlArea, canvas, div, img, point, prelude::*, px, relative, rgb, transparent_black,
};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock, mpsc};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static APP_ICON: LazyLock<Arc<Image>> = LazyLock::new(|| {
	Arc::new(Image::from_bytes(
		ImageFormat::Png,
		include_bytes!("../../../assets/icon-64.png").to_vec(),
	))
});

#[derive(Debug, Clone)]
enum AppUpdateState {
	Idle,
	Checking,
	UpToDate,
	Available(Box<ReleaseInfo>),
	Downloading {
		version: String,
		downloaded: u64,
		total: Option<u64>,
	},
	Extracting,
	ReadyToRestart(Box<StagedUpdate>),
	Failed {
		kind: UpdateFailure,
		release: Option<Box<ReleaseInfo>>,
	},
}

enum UpdateEvent {
	CheckFinished {
		silent: bool,
		result: Result<CheckOutcome, UpdateFailure>,
	},
	Progress(UpdateProgress),
	DownloadFinished {
		release: Box<ReleaseInfo>,
		result: Result<StagedUpdate, UpdateFailure>,
	},
}

fn update_failure_message(s: &'static Strings, kind: UpdateFailure) -> &'static str {
	match kind {
		UpdateFailure::Network => s.update_err_network,
		UpdateFailure::RateLimited => s.update_err_rate_limited,
		UpdateFailure::NotWritable => s.update_err_not_writable,
		UpdateFailure::Integrity => s.update_err_integrity,
		UpdateFailure::ApplyFailed => s.update_err_apply_failed,
		UpdateFailure::Generic => s.update_err_generic,
	}
}

const SPEECH_RATES: &[f32] = &[0.85, 1.0, 1.15];
const MISSION_TURN_OPTIONS: &[u8] = &[3, 5, 8];
const PROFICIENCY_LEVELS: &[&str] = &["A2", "B1-B2", "C1"];

#[derive(Debug, Clone)]
enum BootstrapUiState {
	NotNeeded,
	NeedsSetup,
	Downloading(BootstrapProgress),
	Paused(BootstrapProgress),
	Failed {
		error: String,
		progress: Option<BootstrapProgress>,
	},
}

impl BootstrapUiState {
	fn is_downloading(&self) -> bool {
		matches!(self, Self::Downloading(_))
	}

	fn progress(&self) -> Option<&BootstrapProgress> {
		match self {
			Self::Downloading(p) | Self::Paused(p) => Some(p),
			Self::Failed { progress, .. } => progress.as_ref(),
			Self::NotNeeded | Self::NeedsSetup => None,
		}
	}

	fn on_setup_required(&mut self) {
		if !self.is_downloading() {
			*self = Self::NeedsSetup;
		}
	}

	fn on_progress(&mut self, progress: BootstrapProgress) {
		*self = Self::Downloading(progress);
	}

	fn on_paused(&mut self, progress: BootstrapProgress) {
		*self = Self::Paused(progress);
	}

	fn on_failed(&mut self, error: String, progress: Option<BootstrapProgress>) {
		*self = Self::Failed { error, progress };
	}

	fn on_completed(&mut self, still_needs_core_setup: bool) {
		*self = if still_needs_core_setup {
			Self::NeedsSetup
		} else {
			Self::NotNeeded
		};
	}
}

fn progress_fraction(downloaded: u64, total: u64) -> f32 {
	if total == 0 {
		return 0.0;
	}
	(downloaded as f64 / total as f64).clamp(0.0, 1.0) as f32
}

fn progress_percent(downloaded: u64, total: u64) -> u8 {
	(progress_fraction(downloaded, total) * 100.0)
		.round()
		.clamp(0.0, 100.0) as u8
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActivePage {
	Setup,
	Chat,
	Course,
	Settings(SettingsCategory),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsCategory {
	General,
	VoiceAndAccent,
	Recording,
	Learning,
	Updates,
}

impl SettingsCategory {
	fn label(self, s: &'static Strings) -> &'static str {
		match self {
			Self::General => s.settings_nav_general,
			Self::VoiceAndAccent => s.settings_nav_voice,
			Self::Recording => s.settings_nav_recording,
			Self::Learning => s.settings_nav_learning,
			Self::Updates => s.settings_nav_updates,
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveModal {
	SessionSummary,
	WarmupMaterials,
	DueReviews,
	PronunciationGuide,
	FluencySprint,
}

#[derive(Debug, Clone)]
struct FluencySprintState {
	preset: SprintPreset,
	topic_index: usize,
	rounds: Vec<SprintRoundResult>,
	is_listening: bool,
	is_scoring: bool,
	remaining_ms: u32,
	island_saved: bool,
}

impl Default for FluencySprintState {
	fn default() -> Self {
		let preset = SprintPreset::Quick60_45_30;
		Self {
			preset,
			topic_index: 0,
			rounds: Vec::new(),
			is_listening: false,
			is_scoring: false,
			remaining_ms: preset.round_seconds()[0] * 1000,
			island_saved: false,
		}
	}
}

impl FluencySprintState {
	fn active_round_index(&self) -> u8 {
		(self.rounds.len().min(2)) as u8
	}

	fn active_target_seconds(&self) -> u32 {
		self.preset.round_seconds()[self.active_round_index() as usize]
	}

	fn reset_rounds(&mut self) {
		self.rounds.clear();
		self.is_listening = false;
		self.is_scoring = false;
		self.remaining_ms = self.preset.round_seconds()[0] * 1000;
		self.island_saved = false;
	}
}

const COACH_PANE_AUTO_OPEN_MIN_WIDTH_PX: f32 = 1260.0;
const CHAT_FOLLOW_BOTTOM_THRESHOLD_PX: f32 = 36.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChatScrollPending {
	None,
	Follow,
	ForceBottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ChatScrollController {
	auto_follow: bool,
	pending: ChatScrollPending,
}

impl ChatScrollController {
	fn new(initial_has_content: bool) -> Self {
		Self {
			auto_follow: true,
			pending: if initial_has_content {
				ChatScrollPending::ForceBottom
			} else {
				ChatScrollPending::None
			},
		}
	}

	fn request_force_bottom(&mut self) {
		self.auto_follow = true;
		self.pending = ChatScrollPending::ForceBottom;
	}

	fn request_follow_bottom(&mut self) {
		if self.pending == ChatScrollPending::None {
			self.pending = ChatScrollPending::Follow;
		}
	}

	fn on_user_scroll(&mut self, delta_y_px: f32, offset_y_px: f32, max_offset_y_px: f32) {
		if delta_y_px > 0.0 {
			self.auto_follow = false;
			if self.pending == ChatScrollPending::Follow {
				self.pending = ChatScrollPending::None;
			}
		} else if delta_y_px < 0.0 {
			let max_y = max_offset_y_px.max(0.0);
			let clamped_y = offset_y_px.clamp(-max_y, 0.0);
			if max_y <= 0.0 || (max_y + clamped_y) <= CHAT_FOLLOW_BOTTOM_THRESHOLD_PX {
				self.auto_follow = true;
			}
		}
	}

	fn take_should_scroll_to_bottom(&mut self) -> bool {
		let pending = std::mem::replace(&mut self.pending, ChatScrollPending::None);
		match pending {
			ChatScrollPending::None => false,
			ChatScrollPending::ForceBottom => {
				self.auto_follow = true;
				true
			}
			ChatScrollPending::Follow => self.auto_follow,
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CoachPaneVisibility {
	Auto,
	PinnedOpen,
	PinnedClosed,
}

fn is_coach_pane_open(visibility: CoachPaneVisibility, viewport_width_px: f32) -> bool {
	match visibility {
		CoachPaneVisibility::Auto => viewport_width_px >= COACH_PANE_AUTO_OPEN_MIN_WIDTH_PX,
		CoachPaneVisibility::PinnedOpen => true,
		CoachPaneVisibility::PinnedClosed => false,
	}
}

fn toggle_coach_pane(
	visibility: CoachPaneVisibility,
	viewport_width_px: f32,
) -> CoachPaneVisibility {
	if is_coach_pane_open(visibility, viewport_width_px) {
		CoachPaneVisibility::PinnedClosed
	} else {
		CoachPaneVisibility::PinnedOpen
	}
}

const MIC_METER_MIN_DBFS: f32 = -60.0;
const MIC_METER_MAX_DBFS: f32 = 0.0;
const MIC_TARGET_DBFS: f32 = -20.0;
const MIC_PEAK_HOLD_DECAY_DB_PER_SEC: f32 = 14.0;
const MIC_TEST_RAW_TAG: &str = "mic-test-raw";
const MIC_TEST_NORM_TAG: &str = "mic-test-norm";

#[derive(Debug, Clone)]
struct MicTestUiState {
	is_recording: bool,
	live_level: LiveInputLevel,
	peak_hold_dbfs: f32,
	last_clip: Option<MicTestClipSummary>,
	device_info: AudioDeviceInfo,
	too_short_notice: bool,
}

impl MicTestUiState {
	fn new(device_info: AudioDeviceInfo, live_level: LiveInputLevel) -> Self {
		Self {
			is_recording: false,
			peak_hold_dbfs: live_level.peak_dbfs,
			live_level,
			last_clip: None,
			device_info,
			too_short_notice: false,
		}
	}

	fn update_live_level(&mut self, live: LiveInputLevel, tick_ms: u32) -> bool {
		let prev_live = self.live_level;
		let prev_hold = self.peak_hold_dbfs;
		let decay = MIC_PEAK_HOLD_DECAY_DB_PER_SEC * (tick_ms as f32 / 1000.0);
		self.live_level = live;
		self.peak_hold_dbfs = if live.peak_dbfs >= self.peak_hold_dbfs {
			live.peak_dbfs
		} else {
			(self.peak_hold_dbfs - decay).max(live.peak_dbfs)
		};
		(self.live_level.rms_dbfs - prev_live.rms_dbfs).abs() > 0.05
			|| (self.live_level.peak_dbfs - prev_live.peak_dbfs).abs() > 0.05
			|| self.live_level.status != prev_live.status
			|| (self.peak_hold_dbfs - prev_hold).abs() > 0.05
	}
}

fn dbfs_to_meter_fraction(dbfs: f32) -> f32 {
	if !dbfs.is_finite() {
		return 0.0;
	}
	((dbfs - MIC_METER_MIN_DBFS) / (MIC_METER_MAX_DBFS - MIC_METER_MIN_DBFS)).clamp(0.0, 1.0)
}

fn mic_status_label_and_tone(
	status: AudioLevelStatus,
	s: &'static Strings,
) -> (&'static str, StatusTone) {
	match status {
		AudioLevelStatus::Silent => (s.settings_mic_status_silent, StatusTone::Neutral),
		AudioLevelStatus::TooQuiet => (s.settings_mic_status_quiet, StatusTone::Warn),
		AudioLevelStatus::Good => (s.settings_mic_status_good, StatusTone::Good),
		AudioLevelStatus::TooLoud => (s.settings_mic_status_loud, StatusTone::Bad),
	}
}

fn mic_status_hint(status: AudioLevelStatus, s: &'static Strings) -> &'static str {
	match status {
		AudioLevelStatus::Silent => s.settings_mic_hint_silent,
		AudioLevelStatus::TooQuiet => s.settings_mic_hint_quiet,
		AudioLevelStatus::Good => s.settings_mic_hint_good,
		AudioLevelStatus::TooLoud => s.settings_mic_hint_loud,
	}
}

fn format_audio_device_summary(
	name: Option<&str>,
	sample_rate_hz: Option<u32>,
	channels: Option<u16>,
	fallback: &str,
) -> String {
	let Some(name) = name.map(str::trim).filter(|n| !n.is_empty()) else {
		return fallback.to_string();
	};
	let mut details = Vec::new();
	if let Some(sr) = sample_rate_hz.filter(|&r| r > 0) {
		if sr % 1000 == 0 {
			details.push(format!("{} kHz", sr / 1000));
		} else {
			details.push(format!("{:.1} kHz", sr as f32 / 1000.0));
		}
	}
	if let Some(ch) = channels.filter(|&c| c > 0) {
		details.push(format!("{ch}ch"));
	}
	if details.is_empty() {
		name.to_string()
	} else {
		format!("{name} ({})", details.join(" · "))
	}
}

fn format_single_dbfs(dbfs: f32) -> String {
	if !dbfs.is_finite() || dbfs <= -95.0 {
		"-- dBFS".to_string()
	} else {
		format!("{dbfs:.1} dBFS")
	}
}

fn format_live_level_readout(rms_dbfs: f32, peak_dbfs: f32) -> String {
	if (!rms_dbfs.is_finite() || rms_dbfs <= -95.0)
		&& (!peak_dbfs.is_finite() || peak_dbfs <= -95.0)
	{
		"-- dBFS".to_string()
	} else {
		format!(
			"RMS {} · Peak {}",
			format_single_dbfs(rms_dbfs),
			format_single_dbfs(peak_dbfs),
		)
	}
}

struct PronunciationGuideState {
	plan: WordArticulationPlan,
	source_turn_id: Option<TurnId>,
	source_span: Option<(Millis, Millis)>,
	word_score: Option<f32>,
	initial_score: Option<f32>,
	is_listening: bool,
	is_scoring: bool,
	latest_outcome: Option<WordDrillOutcome>,
	has_attempt_audio: bool,
	selected_step: usize,
	animating_word: bool,
	slow_mode: bool,
	anim_elapsed_ms: u32,
	clock_ms: u32,
}

#[derive(Debug, Clone)]
struct FocusedPracticeDock {
	turn_id: TurnId,
	target_kind: u8,
	sentence: String,
	before_score: f32,
	latest_outcome: Option<RetryDrillOutcome>,
}

pub struct SpeakingCoachView {
	orchestrator: Arc<CoachOrchestrator>,
	event_rx: mpsc::Receiver<PipelineEvent>,
	root_focus: FocusHandle,
	composer_focus: FocusHandle,
	composer: TextInputState,
	chat_scroll: ScrollHandle,
	chat_scroll_ctrl: ChatScrollController,
	active_page: ActivePage,
	last_settings_category: SettingsCategory,
	active_modal: Option<ActiveModal>,
	settings: UserSettings,
	has_audio_hw: bool,
	scenario_id: ScenarioId,
	sub_scenario_id: Option<&'static str>,
	leetcode_input: TextInputState,
	leetcode_input_focus: FocusHandle,
	leetcode_problem: ResolvedLeetCodeProblem,
	leetcode_style: LeetCodeInterviewStyle,
	leetcode_difficulty_filter: Option<LeetCodeDifficulty>,
	sysdesign_input: TextInputState,
	sysdesign_input_focus: FocusHandle,
	sysdesign_problem: ResolvedSystemDesignProblem,
	sysdesign_level: SystemDesignLevel,
	custom_prompt_input: TextInputState,
	custom_prompt_focus: FocusHandle,
	custom_scenario_generating: bool,
	curveballs_enabled: bool,
	active_curveball: Option<&'static CurveballSpec>,
	used_curveball_ids: Vec<&'static str>,
	auto_curveball_triggered: bool,
	scratchpad_open: bool,
	scratchpad_input: TextInputState,
	scratchpad_focus: FocusHandle,
	interview_debrief: Option<InterviewDebrief>,
	debrief_generating: bool,
	shuffle_counter: u64,
	mission: SessionMission,
	turns: Vec<TurnRecord>,
	streaming_assistant: Option<(TurnId, String)>,
	cards_by_turn: HashMap<TurnId, CoachDiagnosis>,
	retry_by_turn: HashMap<TurnId, RetryDrillOutcome>,
	shadowing_by_turn: HashMap<TurnId, ShadowingOverlay>,
	practice_target_by_turn: HashMap<TurnId, u8>,
	card_order: Vec<TurnId>,
	selected_card_turn_id: Option<TurnId>,
	learning_stages: HashMap<TurnId, TurnLearningStage>,
	expanded_details_by_turn: HashSet<TurnId>,
	practice_dock: Option<FocusedPracticeDock>,
	coach_pane_visibility: CoachPaneVisibility,
	show_targets_shelf: bool,
	auto_summary_shown_for_target: u8,
	materials: Vec<MaterialCard>,
	past_sessions: Vec<SessionSummary>,
	confirm_delete_session_id: Option<SessionId>,
	confirm_clear_old_sessions: bool,
	due_reviews_list: Vec<ReviewItem>,
	due_review_count: usize,
	all_due_review_count: usize,
	review_scope_all: bool,
	selected_review_id: Option<ReviewItemId>,
	review_listening: bool,
	review_scoring: bool,
	review_drill_outcomes: HashMap<ReviewItemId, ReviewDrillOutcome>,
	confirm_clear_reviews: bool,
	return_to_modal: Option<ActiveModal>,
	is_demo_playing: bool,
	active_demo_tag: Option<SharedString>,
	audio_owner: AudioPlaybackOwner,
	avatar_animator: AvatarAnimator,
	pronunciation_guide: Option<PronunciationGuideState>,
	fluency_sprint: FluencySprintState,
	course: CoursePageState,
	hvpt_voice_cursor: usize,
	hvpt_last_pair_key: Option<String>,
	engines_ready: bool,
	loading_banner: Option<SharedString>,
	turn_state: TurnState,
	waveform: Vec<f32>,
	status_banner: SharedString,
	active_profile_name: SharedString,
	runtime_info: InstalledRuntimeInfo,
	bootstrap_inventory: BootstrapInventory,
	bootstrap_state: BootstrapUiState,
	bootstrap_mirror: MirrorPreference,
	audio_hw_label: SharedString,
	mic_test: MicTestUiState,
	app_update: AppUpdateState,
	update_tx: mpsc::Sender<UpdateEvent>,
	update_rx: mpsc::Receiver<UpdateEvent>,
}

impl SpeakingCoachView {
	pub fn new(
		orchestrator: Arc<CoachOrchestrator>,
		event_rx: mpsc::Receiver<PipelineEvent>,
		active_profile_name: String,
		has_audio_hw: bool,
		window: &mut Window,
		cx: &mut Context<Self>,
	) -> Self {
		let settings = orchestrator.settings();
		let runtime_info = orchestrator.runtime_info();
		let bootstrap_inventory = orchestrator.bootstrap_inventory();
		let locale = settings.ui_locale;
		let s = i18n::strings(locale);

		let (turns, cards, due_review_count, materials) = orchestrator.load_initial_snapshot();
		let mic_test = MicTestUiState::new(
			orchestrator.audio_device_info(),
			orchestrator.live_input_level(),
		);
		let course = CoursePageState::new(settings.target_accent, orchestrator.list_course_progress());
		let past_sessions = orchestrator.list_sessions(50);
		let all_due_review_count = orchestrator.count_all_due_review_items();
		let due_reviews = orchestrator.list_due_review_items(6);
		let mut mission = SessionMission::for_saved_scenario(
			&orchestrator.profile().scenario,
			locale,
			settings.mission_target_turns,
			&due_reviews,
		);
		let scenario_id = mission.scenario_id.unwrap_or(ScenarioId::SmallTalk);
		let sub_scenario_id = mission
			.sub_scenario_id
			.or_else(|| default_sub_scenario(scenario_id).map(|s| s.id));
		let leetcode_problem = mission
			.leetcode_problem
			.clone()
			.unwrap_or_else(default_leetcode_problem);
		let leetcode_style = mission.leetcode_style;
		let sysdesign_problem = mission
			.system_design_problem
			.clone()
			.unwrap_or_else(default_system_design_problem);
		let sysdesign_level = mission.system_design_level;
		for turn in &turns {
			if turn.role == TurnRole::User {
				mission.record_utterance(turn.turn_id, &turn.fast_transcript);
			}
		}
		orchestrator.set_mission_context(
			mission.effective_target_turns(),
			mission.targets.iter().map(|t| t.phrase.clone()).collect(),
			mission.scenario_directive.clone(),
			mission.technical_interview_kind(),
		);

		let mut cards_by_turn = HashMap::new();
		let mut card_order = Vec::new();
		let mut learning_stages = HashMap::new();
		for c in cards {
			let stage = if c.status == AnalysisStatus::Completed {
				advance_stage(
					TurnLearningStage::Analyzing,
					LearningStageEvent::DiagnosisCompleted,
				)
			} else {
				TurnLearningStage::Analyzing
			};
			learning_stages.insert(c.turn_id, stage);
			card_order.push(c.turn_id);
			cards_by_turn.insert(c.turn_id, c);
		}
		let selected_card_turn_id = card_order.last().copied();
		let user_turns = turns.iter().filter(|t| t.role == TurnRole::User).count();
		let eff_target = mission.effective_target_turns();
		let auto_summary_shown_for_target = if user_turns >= eff_target as usize {
			eff_target
		} else {
			0
		};

		let waveform = orchestrator.waveform_snapshot();
		let engines_ready = orchestrator.is_ready();

		let root_focus = cx.focus_handle();
		let composer_focus = cx.focus_handle();
		let leetcode_input_focus = cx.focus_handle();
		let sysdesign_input_focus = cx.focus_handle();
		let custom_prompt_focus = cx.focus_handle();
		let scratchpad_focus = cx.focus_handle();
		window.focus(&root_focus, cx);

		let (update_tx, update_rx) = mpsc::channel();
		let app_update = if update::supports_updates() && settings.auto_check_updates {
			let tx = update_tx.clone();
			std::thread::spawn(move || {
				let result = update::check_for_updates().map_err(|err| {
					tracing::warn!(error = %err, "startup update check failed");
					err.kind
				});
				let _ = tx.send(UpdateEvent::CheckFinished {
					silent: true,
					result,
				});
			});
			AppUpdateState::Checking
		} else {
			AppUpdateState::Idle
		};

		cx.spawn(async move |this, cx| {
			loop {
				cx.background_executor()
					.timer(Duration::from_millis(33))
					.await;
				let alive = this.update(cx, |view, cx| {
					view.poll_tick(33, cx);
				});
				if alive.is_err() {
					break;
				}
			}
		})
		.detach();

		let chat_scroll_ctrl = ChatScrollController::new(!turns.is_empty());
		let needs_setup = bootstrap_inventory.needs_core_setup;
		let initial_page = if needs_setup {
			ActivePage::Setup
		} else {
			ActivePage::Chat
		};
		let initial_bootstrap_state = if needs_setup {
			BootstrapUiState::NeedsSetup
		} else {
			BootstrapUiState::NotNeeded
		};

		Self {
			orchestrator,
			event_rx,
			root_focus,
			composer_focus,
			composer: TextInputState::new(),
			chat_scroll: ScrollHandle::new(),
			chat_scroll_ctrl,
			active_page: initial_page,
			last_settings_category: SettingsCategory::General,
			active_modal: None,
			settings,
			has_audio_hw,
			scenario_id,
			sub_scenario_id,
			leetcode_input: TextInputState::new(),
			leetcode_input_focus,
			leetcode_problem,
			leetcode_style,
			leetcode_difficulty_filter: None,
			sysdesign_input: TextInputState::new(),
			sysdesign_input_focus,
			sysdesign_problem,
			sysdesign_level,
			custom_prompt_input: TextInputState::new(),
			custom_prompt_focus,
			custom_scenario_generating: false,
			curveballs_enabled: true,
			active_curveball: None,
			used_curveball_ids: Vec::new(),
			auto_curveball_triggered: false,
			scratchpad_open: false,
			scratchpad_input: TextInputState::new(),
			scratchpad_focus,
			interview_debrief: None,
			debrief_generating: false,
			shuffle_counter: 0,
			mission,
			turns,
			streaming_assistant: None,
			cards_by_turn,
			retry_by_turn: HashMap::new(),
			shadowing_by_turn: HashMap::new(),
			practice_target_by_turn: HashMap::new(),
			card_order,
			selected_card_turn_id,
			learning_stages,
			expanded_details_by_turn: HashSet::new(),
			practice_dock: None,
			coach_pane_visibility: CoachPaneVisibility::Auto,
			show_targets_shelf: false,
			auto_summary_shown_for_target,
			materials,
			past_sessions,
			confirm_delete_session_id: None,
			confirm_clear_old_sessions: false,
			due_reviews_list: Vec::new(),
			due_review_count,
			all_due_review_count,
			review_scope_all: false,
			selected_review_id: None,
			review_listening: false,
			review_scoring: false,
			review_drill_outcomes: HashMap::new(),
			confirm_clear_reviews: false,
			return_to_modal: None,
			is_demo_playing: false,
			active_demo_tag: None,
			audio_owner: AudioPlaybackOwner::None,
			avatar_animator: AvatarAnimator::new(),
			pronunciation_guide: None,
			fluency_sprint: FluencySprintState::default(),
			course,
			hvpt_voice_cursor: 0,
			hvpt_last_pair_key: None,
			engines_ready,
			loading_banner: if engines_ready || needs_setup {
				None
			} else {
				Some(SharedString::from(s.status_starting_engines))
			},
			turn_state: TurnState::Idle,
			waveform,
			status_banner: SharedString::from(if needs_setup {
				s.setup_subtitle
			} else if engines_ready {
				s.status_ready
			} else {
				s.status_loading_models
			}),
			active_profile_name: SharedString::from(active_profile_name),
			runtime_info,
			bootstrap_inventory,
			bootstrap_state: initial_bootstrap_state,
			bootstrap_mirror: MirrorPreference::Auto,
			audio_hw_label: SharedString::from(if has_audio_hw {
				s.sidebar_audio_ready
			} else {
				s.audio_hw_headless
			}),
			mic_test,
			app_update,
			update_tx,
			update_rx,
		}
	}

	fn locale(&self) -> UiLocale {
		self.settings.ui_locale
	}

	fn strings(&self) -> &'static Strings {
		i18n::strings(self.settings.ui_locale)
	}

	fn coach_pane_open(&self, window: &Window) -> bool {
		is_coach_pane_open(
			self.coach_pane_visibility,
			f32::from(window.viewport_size().width),
		)
	}

	fn user_turn_count(&self) -> usize {
		self.turns.iter().filter(|t| t.role == TurnRole::User).count()
	}

	fn current_voice_index(&self) -> usize {
		let normalized = normalize_qwen3_voice_id(
			self.settings.voice_id.as_deref(),
			self.settings.target_accent,
		);
		QWEN3_VOICE_PRESETS
			.iter()
			.position(|(id, _, _)| *id == normalized)
			.unwrap_or(0)
	}

	fn current_rate_index(&self) -> usize {
		SPEECH_RATES
			.iter()
			.enumerate()
			.min_by(|(_, a), (_, b)| {
				(**a - self.settings.speech_rate)
					.abs()
					.total_cmp(&(**b - self.settings.speech_rate).abs())
			})
			.map(|(i, _)| i)
			.unwrap_or(1)
	}

	fn next_shuffle_seed(&mut self) -> u64 {
		self.shuffle_counter = self.shuffle_counter.wrapping_add(1);
		let nanos = SystemTime::now()
			.duration_since(UNIX_EPOCH)
			.map(|d| d.as_nanos() as u64)
			.unwrap_or(0);
		self.shuffle_counter ^ nanos
	}

	fn mission_title(&self) -> SharedString {
		if let Some(custom) = &self.mission.custom_title {
			SharedString::from(custom.clone())
		} else if let Some(problem) = &self.mission.leetcode_problem {
			SharedString::from(format!("LeetCode · {}", problem.display_label()))
		} else if let Some(problem) = &self.mission.system_design_problem {
			SharedString::from(format!(
				"{} · {}",
				scenario_spec(ScenarioId::SystemDesign)
					.title
					.get(self.locale()),
				problem.display_label()
			))
		} else if let Some(custom) = &self.mission.custom_scenario {
			SharedString::from(format!(
				"{} · {}",
				scenario_spec(ScenarioId::Custom).title.get(self.locale()),
				custom.title
			))
		} else if let Some(sub) = self.mission.active_sub_scenario() {
			SharedString::from(format!(
				"{} · {}",
				scenario_spec(sub.category).title.get(self.locale()),
				sub.title.get(self.locale())
			))
		} else {
			let id = self.mission.scenario_id.unwrap_or(self.scenario_id);
			SharedString::from(scenario_spec(id).title.get(self.locale()))
		}
	}

	fn sync_mission_context(&self) {
		self.orchestrator.set_mission_context(
			self.mission.effective_target_turns(),
			self.mission
				.targets
				.iter()
				.map(|t| t.phrase.clone())
				.collect(),
			self.mission.scenario_directive.clone(),
			self.mission.technical_interview_kind(),
		);
	}

	fn stage_for_turn(&self, turn_id: TurnId) -> TurnLearningStage {
		self.learning_stages
			.get(&turn_id)
			.copied()
			.unwrap_or_default()
	}

	fn advance_turn_stage(&mut self, turn_id: TurnId, event: LearningStageEvent) {
		let cur = self.stage_for_turn(turn_id);
		self.learning_stages.insert(turn_id, advance_stage(cur, event));
	}

	fn sentence_for_target_kind(card: &CoachDiagnosis, target_kind: u8) -> Option<String> {
		let text = match target_kind {
			1 if !card.native_casual.trim().is_empty() => card.native_casual.trim(),
			2 if !card.native_workplace.trim().is_empty() => card.native_workplace.trim(),
			_ if !card.grammar_corrected.trim().is_empty() => card.grammar_corrected.trim(),
			_ if !card.native_casual.trim().is_empty() => card.native_casual.trim(),
			_ => card.verbatim_text.trim(),
		};
		if text.is_empty() {
			None
		} else {
			Some(text.to_string())
		}
	}

	fn card_avg_score(card: &CoachDiagnosis) -> f32 {
		if card.words.is_empty() {
			0.75
		} else {
			card.words.iter().map(|w| w.pronunciation_score).sum::<f32>() / card.words.len() as f32
		}
	}

	fn open_practice_dock(
		&mut self,
		turn_id: TurnId,
		target_kind: Option<u8>,
		autoplay_demo: bool,
		window: &mut Window,
		cx: &mut Context<Self>,
	) {
		let Some(card) = self.cards_by_turn.get(&turn_id) else {
			return;
		};
		let grammar_differs = !card.grammar_corrected.trim().is_empty()
			&& !card
				.grammar_corrected
				.trim()
				.eq_ignore_ascii_case(card.grammar_original.trim());
		let default_kind = if grammar_differs || card.native_casual.trim().is_empty() {
			0
		} else {
			1
		};
		let kind = target_kind.unwrap_or_else(|| {
			self.practice_target_by_turn
				.get(&turn_id)
				.copied()
				.unwrap_or(default_kind)
		});
		let Some(sentence) = Self::sentence_for_target_kind(card, kind) else {
			return;
		};
		let before_score = Self::card_avg_score(card);

		if self.turn_state == TurnState::Listening {
			self.orchestrator.on_cancel_listening();
			self.turn_state = self.orchestrator.turn_state();
		}
		if !autoplay_demo && self.is_demo_playing {
			self.stop_demo_playback(cx);
		}

		self.practice_target_by_turn.insert(turn_id, kind);
		self.selected_card_turn_id = Some(turn_id);
		self.practice_dock = Some(FocusedPracticeDock {
			turn_id,
			target_kind: kind,
			sentence: sentence.clone(),
			before_score,
			latest_outcome: self.retry_by_turn.get(&turn_id).cloned(),
		});
		self.orchestrator
			.arm_retry_drill(turn_id, sentence.clone(), before_score);
		self.chat_scroll_ctrl.request_follow_bottom();
		window.focus(&self.root_focus, cx);

		if autoplay_demo && self.engines_ready {
			self.advance_turn_stage(turn_id, LearningStageEvent::ListenedNative);
			self.is_demo_playing = true;
			self.active_demo_tag = Some(SharedString::from("practice-dock-listen"));
			self.audio_owner = AudioPlaybackOwner::TeacherDemo;
			self.orchestrator
				.speak_reference_text_with_rate(sentence.clone(), None);
		}
		self.status_banner = SharedString::from(i18n::fmt_retry_armed(
			self.locale(),
			self.settings.turn_mode,
			&sentence,
		));
		cx.notify();
	}

	fn switch_practice_dock_target(&mut self, next_kind: u8, cx: &mut Context<Self>) {
		let Some(turn_id) = self.practice_dock.as_ref().map(|d| d.turn_id) else {
			return;
		};
		let Some((sentence, before_score)) = self.cards_by_turn.get(&turn_id).and_then(|card| {
			Self::sentence_for_target_kind(card, next_kind)
				.map(|sentence| (sentence, Self::card_avg_score(card)))
		}) else {
			return;
		};
		if self.is_demo_playing {
			self.stop_demo_playback(cx);
		}
		self.practice_target_by_turn.insert(turn_id, next_kind);
		if let Some(dock) = self.practice_dock.as_mut() {
			dock.target_kind = next_kind;
			dock.sentence = sentence.clone();
			dock.before_score = before_score;
			dock.latest_outcome = None;
		}
		self.orchestrator
			.arm_retry_drill(turn_id, sentence.clone(), before_score);
		self.status_banner = SharedString::from(i18n::fmt_retry_armed(
			self.locale(),
			self.settings.turn_mode,
			&sentence,
		));
		cx.notify();
	}

	fn close_practice_dock(&mut self, cx: &mut Context<Self>) {
		if self.turn_state == TurnState::Listening {
			self.orchestrator.on_cancel_listening();
			self.turn_state = self.orchestrator.turn_state();
		}
		if self.is_demo_playing {
			self.stop_demo_playback(cx);
		}
		self.orchestrator.cancel_retry_drill();
		self.practice_dock = None;
		self.status_banner = SharedString::from(self.strings().status_ready);
		cx.notify();
	}

	fn complete_practice_dock_mastered(&mut self, cx: &mut Context<Self>) {
		if let Some(turn_id) = self.practice_dock.as_ref().map(|d| d.turn_id) {
			if let Some(card) = self.cards_by_turn.get(&turn_id).cloned() {
				self.orchestrator
					.rate_card_review_items(&card, FsrsRating::Good);
			}
			self.advance_turn_stage(turn_id, LearningStageEvent::RatedFsrs);
		}
		self.close_practice_dock(cx);
	}

	fn set_locale(&mut self, locale: UiLocale, cx: &mut Context<Self>) {
		self.settings.ui_locale = locale;
		self.orchestrator.update_settings(self.settings.clone());
		self.mission.relocalize_hints(locale);
		let s = i18n::strings(locale);
		self.audio_hw_label = SharedString::from(if self.has_audio_hw {
			s.sidebar_audio_ready
		} else {
			s.audio_hw_headless
		});
		self.status_banner = SharedString::from(s.settings_saved_status);
		cx.notify();
	}

	fn set_target_accent(&mut self, accent: TargetAccent, cx: &mut Context<Self>) {
		self.settings.target_accent = accent;
		let normalized = normalize_qwen3_voice_id(self.settings.voice_id.as_deref(), accent);
		let current_matches = QWEN3_VOICE_PRESETS
			.iter()
			.find(|(id, _, _)| *id == normalized)
			.is_some_and(|(_, _, acc)| *acc == accent);
		if current_matches {
			self.settings.voice_id = Some(normalized.to_string());
		} else if let Some((default_id, _, _)) = QWEN3_VOICE_PRESETS
			.iter()
			.find(|(_, _, acc)| *acc == accent)
		{
			self.settings.voice_id = Some((*default_id).to_string());
		}
		self.orchestrator.update_settings(self.settings.clone());
		let s = self.strings();
		let accent_label = match accent {
			TargetAccent::GeneralAmerican => s.accent_us_label,
			TargetAccent::BritishRp => s.accent_uk_label,
		};
		self.status_banner = SharedString::from(i18n::fmt_accent_status(
			self.locale(),
			accent_label,
		));
		cx.notify();
	}

	fn open_course_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
		self.confirm_delete_session_id = None;
		self.cancel_mic_test_recording();
		if self.active_modal.is_some() {
			self.cancel_active_review_recording();
			self.cancel_word_drill_recording();
			self.cancel_sprint_recording();
			self.confirm_clear_old_sessions = false;
			self.confirm_clear_reviews = false;
			self.return_to_modal = None;
			self.active_modal = None;
		}
		if self.turn_state == TurnState::Listening {
			self.orchestrator.on_cancel_listening();
			self.turn_state = self.orchestrator.turn_state();
		}
		if self.is_demo_playing {
			self.stop_demo_playback(cx);
		}
		self.course
			.sync_progress(self.orchestrator.list_course_progress());
		self.course.confirm_reset = false;
		self.active_page = ActivePage::Course;
		window.focus(&self.root_focus, cx);
		cx.notify();
	}

	fn cancel_course_recording(&mut self) {
		if self.course.recording_state == CourseRecordingState::Listening {
			self.orchestrator.cancel_course_drill_capture();
			self.course.recording_state = CourseRecordingState::Idle;
		}
	}

	fn is_mic_test_playback_tag(tag: Option<&str>) -> bool {
		matches!(tag, Some(MIC_TEST_RAW_TAG | MIC_TEST_NORM_TAG))
	}

	fn cancel_mic_test_recording(&mut self) {
		if self.mic_test.is_recording {
			self.orchestrator.cancel_mic_test_capture();
			self.mic_test.is_recording = false;
		}
	}

	fn toggle_mic_test_recording(&mut self, cx: &mut Context<Self>) {
		if self.mic_test.is_recording {
			self.mic_test.is_recording = false;
			if let Some(summary) = self.orchestrator.stop_mic_test_capture() {
				self.mic_test.last_clip = Some(summary);
				self.mic_test.too_short_notice = false;
			} else {
				self.mic_test.too_short_notice = true;
			}
			cx.notify();
			return;
		}
		if !self.has_audio_hw {
			return;
		}
		if self.is_demo_playing {
			self.stop_demo_playback(cx);
		}
		if self.orchestrator.start_mic_test_capture() {
			self.mic_test.is_recording = true;
			self.mic_test.too_short_notice = false;
			cx.notify();
		}
	}

	fn replay_mic_test(&mut self, mode: MicTestReplayMode, cx: &mut Context<Self>) {
		let tag = match mode {
			MicTestReplayMode::Raw => MIC_TEST_RAW_TAG,
			MicTestReplayMode::Normalized => MIC_TEST_NORM_TAG,
		};
		if self.is_demo_tag_active(tag) {
			self.stop_demo_playback(cx);
			return;
		}
		if self.orchestrator.replay_mic_test(mode).is_some() {
			self.is_demo_playing = true;
			self.active_demo_tag = Some(SharedString::from(tag));
			self.audio_owner = AudioPlaybackOwner::None;
			cx.notify();
		}
	}

	fn toggle_course_speech(
		&mut self,
		tag: impl Into<SharedString>,
		text: String,
		accent: TargetAccent,
		rate_override: Option<f32>,
		cx: &mut Context<Self>,
	) {
		let tag = tag.into();
		if self.is_demo_playing && self.active_demo_tag.as_ref() == Some(&tag) {
			self.stop_demo_playback(cx);
			return;
		}
		if !self.engines_ready || text.trim().is_empty() {
			return;
		}
		self.is_demo_playing = true;
		self.active_demo_tag = Some(tag);
		self.audio_owner = AudioPlaybackOwner::TeacherDemo;
		self.orchestrator
			.speak_course_text(text, accent, rate_override);
		self.status_banner = SharedString::from(self.strings().status_listening_native);
		cx.notify();
	}

	fn toggle_course_recording(&mut self, cx: &mut Context<Self>) {
		if !self.engines_ready || self.course.recording_state == CourseRecordingState::Scoring {
			return;
		}
		match self.course.recording_state {
			CourseRecordingState::Idle => {
				if self.is_demo_playing {
					self.stop_demo_playback(cx);
				}
				let drill_id = self.course.current_drill().id.to_string();
				let accent = self.course.accent;
				self.course.recording_state = CourseRecordingState::Listening;
				self.orchestrator
					.start_course_drill_capture(drill_id, accent);
			}
			CourseRecordingState::Listening => {
				self.course.recording_state = CourseRecordingState::Scoring;
				self.orchestrator.finish_course_drill_capture();
			}
			CourseRecordingState::Scoring => return,
		}
		cx.notify();
	}

	fn replay_course_drill_audio(&mut self, cx: &mut Context<Self>) {
		if self.orchestrator.replay_last_course_drill() {
			self.is_demo_playing = true;
			self.active_demo_tag = Some(SharedString::from("course-replay-mine"));
			self.audio_owner = AudioPlaybackOwner::TeacherDemo;
			cx.notify();
		}
	}

	fn reset_current_course_track(&mut self, cx: &mut Context<Self>) {
		self.cancel_course_recording();
		if self.is_demo_playing {
			self.stop_demo_playback(cx);
		}
		let accent = self.course.accent;
		self.orchestrator.reset_course_progress(accent);
		self.course
			.sync_progress(self.orchestrator.list_course_progress());
		self.course.confirm_reset = false;
		self.course.last_outcome = None;
		let units = course_units_for_accent(accent);
		self.course.select_unit(units[0].id);
		cx.notify();
	}

	fn open_settings_page(
		&mut self,
		category: Option<SettingsCategory>,
		window: &mut Window,
		cx: &mut Context<Self>,
	) {
		self.confirm_delete_session_id = None;
		self.cancel_course_recording();
		if self.active_modal.is_some() {
			self.cancel_active_review_recording();
			self.cancel_word_drill_recording();
			self.confirm_clear_old_sessions = false;
			self.confirm_clear_reviews = false;
			self.return_to_modal = None;
			self.active_modal = None;
			if self.is_demo_playing {
				self.stop_demo_playback(cx);
			}
		}
		let cat = category.unwrap_or(self.last_settings_category);
		if cat == SettingsCategory::Recording {
			let live = self.orchestrator.live_input_level();
			self.mic_test.device_info = self.orchestrator.audio_device_info();
			self.mic_test.live_level = live;
			self.mic_test.peak_hold_dbfs = live.peak_dbfs;
		} else {
			self.cancel_mic_test_recording();
			if self.is_demo_playing
				&& Self::is_mic_test_playback_tag(self.active_demo_tag.as_deref())
			{
				self.stop_demo_playback(cx);
			}
		}
		self.runtime_info = self.orchestrator.runtime_info();
		self.bootstrap_inventory = self.orchestrator.bootstrap_inventory();
		self.last_settings_category = cat;
		self.active_page = ActivePage::Settings(cat);
		window.focus(&self.root_focus, cx);
		cx.notify();
	}

	fn open_setup_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
		self.confirm_delete_session_id = None;
		self.cancel_course_recording();
		self.cancel_mic_test_recording();
		if self.active_modal.is_some() {
			self.cancel_active_review_recording();
			self.cancel_word_drill_recording();
			self.confirm_clear_old_sessions = false;
			self.confirm_clear_reviews = false;
			self.return_to_modal = None;
			self.active_modal = None;
			if self.is_demo_playing {
				self.stop_demo_playback(cx);
			}
		}
		self.runtime_info = self.orchestrator.runtime_info();
		self.bootstrap_inventory = self.orchestrator.bootstrap_inventory();
		self.active_page = ActivePage::Setup;
		window.focus(&self.root_focus, cx);
		cx.notify();
	}

	fn return_to_chat_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
		self.cancel_course_recording();
		self.cancel_mic_test_recording();
		if self.active_modal.is_some() {
			self.cancel_active_review_recording();
			self.cancel_word_drill_recording();
			self.confirm_clear_old_sessions = false;
			self.confirm_clear_reviews = false;
			self.return_to_modal = None;
			self.active_modal = None;
		}
		if self.is_demo_playing {
			self.stop_demo_playback(cx);
		}
		self.active_page = if self.bootstrap_inventory.needs_core_setup {
			ActivePage::Setup
		} else {
			ActivePage::Chat
		};
		window.focus(&self.root_focus, cx);
		cx.notify();
	}

	fn set_bootstrap_mirror(&mut self, mirror: MirrorPreference, cx: &mut Context<Self>) {
		if self.bootstrap_state.is_downloading() {
			return;
		}
		self.bootstrap_mirror = mirror;
		cx.notify();
	}

	fn start_bootstrap_download(&mut self, cx: &mut Context<Self>) {
		if self.bootstrap_state.is_downloading() {
			return;
		}
		let total_est = self.bootstrap_inventory.core_estimated_bytes;
		let done_est = self.bootstrap_inventory.core_installed_bytes
			+ self.bootstrap_inventory.core_partial_bytes;
		self.bootstrap_state.on_progress(BootstrapProgress {
			phase: BootstrapPhase::ProbingMirrors,
			overall_downloaded_bytes: done_est,
			overall_total_bytes: total_est.max(done_est),
			current_group_id: None,
			current_file_label: String::new(),
			current_file_downloaded_bytes: 0,
			current_file_total_bytes: 0,
			resumed_from_bytes: 0,
			speed_bytes_per_sec: 0.0,
			eta_seconds: None,
			active_source_host: String::new(),
			completed_files: 0,
			total_files: 0,
			groups: Vec::new(),
			message: self.strings().setup_phase_probing.to_string(),
		});
		self.orchestrator
			.start_asset_download(self.bootstrap_mirror);
		cx.notify();
	}

	fn pause_bootstrap_download(&mut self, cx: &mut Context<Self>) {
		self.orchestrator.pause_asset_download();
		cx.notify();
	}

	fn rescan_bootstrap_inventory(&mut self, cx: &mut Context<Self>) {
		if self.bootstrap_state.is_downloading() {
			return;
		}
		self.bootstrap_inventory = self.orchestrator.bootstrap_inventory();
		self.runtime_info = self.orchestrator.runtime_info();
		if !self.bootstrap_inventory.needs_core_setup {
			self.bootstrap_state.on_completed(false);
			if self.active_page == ActivePage::Setup {
				self.active_page = ActivePage::Chat;
			}
			if !self.engines_ready {
				self.loading_banner = Some(SharedString::from(self.strings().status_starting_engines));
				self.orchestrator.retry_load_engines();
			}
		} else {
			self.bootstrap_state.on_setup_required();
		}
		cx.notify();
	}

	fn apply_settings(&mut self, cx: &mut Context<Self>) {
		self.orchestrator.update_settings(self.settings.clone());
		self.mission.target_turns = self.settings.mission_target_turns.max(1);
		self.sync_mission_context();
		self.status_banner = SharedString::from(self.strings().settings_saved_status);
		cx.notify();
	}

	fn reset_session_view_state(&mut self) {
		self.turns.clear();
		self.streaming_assistant = None;
		self.cards_by_turn.clear();
		self.retry_by_turn.clear();
		self.shadowing_by_turn.clear();
		self.practice_target_by_turn.clear();
		self.card_order.clear();
		self.selected_card_turn_id = None;
		self.learning_stages.clear();
		self.expanded_details_by_turn.clear();
		self.practice_dock = None;
		self.show_targets_shelf = false;
		self.auto_summary_shown_for_target = 0;
		self.active_curveball = None;
		self.used_curveball_ids.clear();
		self.auto_curveball_triggered = false;
		self.scratchpad_input.clear();
		self.scratchpad_open = false;
		self.interview_debrief = None;
		self.debrief_generating = false;
		self.orchestrator.set_active_curveball(None);
		self.turn_state = TurnState::Idle;
		self.audio_owner = AudioPlaybackOwner::None;
		self.avatar_animator = AvatarAnimator::new();
		self.chat_scroll_ctrl.request_force_bottom();
	}

	fn rebuild_scenario_mission(&mut self) {
		let due_reviews = self.orchestrator.list_due_review_items(6);
		if self.scenario_id == ScenarioId::LeetCode {
			self.mission = SessionMission::for_leetcode(
				self.leetcode_problem.clone(),
				self.leetcode_style,
				self.settings.ui_locale,
				self.settings.mission_target_turns,
				&due_reviews,
			);
		} else if self.scenario_id == ScenarioId::SystemDesign {
			self.mission = SessionMission::for_system_design(
				self.sysdesign_problem.clone(),
				self.sysdesign_level,
				self.settings.ui_locale,
				self.settings.mission_target_turns,
				&due_reviews,
			);
		} else if self.scenario_id == ScenarioId::Custom {
			let generated = self.mission.custom_scenario.clone().unwrap_or_else(|| {
				let prompt = self.custom_prompt_input.text().trim();
				let seed = if prompt.is_empty() {
					CUSTOM_ROLEPLAY_PRESETS[0].get(self.settings.ui_locale)
				} else {
					prompt
				};
				fallback_custom_scenario(seed, self.settings.ui_locale)
			});
			self.mission = SessionMission::for_custom_scenario(
				generated,
				self.settings.mission_target_turns,
				&due_reviews,
			);
		} else if let Some(sub) = self
			.sub_scenario_id
			.and_then(|sid| find_sub_scenario(self.scenario_id, sid))
			.or_else(|| default_sub_scenario(self.scenario_id))
		{
			self.sub_scenario_id = Some(sub.id);
			self.mission = SessionMission::for_sub_scenario(
				sub,
				self.settings.ui_locale,
				self.settings.mission_target_turns,
				&due_reviews,
			);
		} else {
			self.mission = SessionMission::for_scenario(
				self.scenario_id,
				self.settings.ui_locale,
				self.settings.mission_target_turns,
				&due_reviews,
			);
		}
		self.orchestrator
			.set_scenario(self.mission.scenario_storage_tag());
		self.sync_mission_context();
	}

	fn restore_mission_from_saved_scenario(&mut self) {
		let due_reviews = self.orchestrator.list_due_review_items(6);
		let saved_scenario = self.orchestrator.profile().scenario;
		let mut mission = SessionMission::for_saved_scenario(
			&saved_scenario,
			self.settings.ui_locale,
			self.settings.mission_target_turns,
			&due_reviews,
		);
		self.scenario_id = mission.scenario_id.unwrap_or(ScenarioId::SmallTalk);
		if !matches!(
			self.scenario_id,
			ScenarioId::LeetCode | ScenarioId::SystemDesign | ScenarioId::Custom
		) {
			self.sub_scenario_id = mission
				.sub_scenario_id
				.or_else(|| default_sub_scenario(self.scenario_id).map(|s| s.id));
		}
		if let Some(problem) = &mission.leetcode_problem {
			self.leetcode_problem = problem.clone();
			self.leetcode_style = mission.leetcode_style;
		}
		if let Some(problem) = &mission.system_design_problem {
			self.sysdesign_problem = problem.clone();
			self.sysdesign_level = mission.system_design_level;
		}
		for turn in &self.turns {
			if turn.role == TurnRole::User {
				mission.record_utterance(turn.turn_id, &turn.fast_transcript);
			}
		}
		self.mission = mission;
		self.sync_mission_context();
	}

	fn select_scenario(&mut self, id: ScenarioId, cx: &mut Context<Self>) {
		self.scenario_id = id;
		if !matches!(
			id,
			ScenarioId::LeetCode | ScenarioId::SystemDesign | ScenarioId::Custom
		) {
			self.sub_scenario_id = self
				.sub_scenario_id
				.and_then(|sid| find_sub_scenario(id, sid))
				.map(|s| s.id)
				.or_else(|| default_sub_scenario(id).map(|s| s.id));
		}
		if self.turns.is_empty() {
			self.rebuild_scenario_mission();
		} else {
			let tag = if id == ScenarioId::LeetCode {
				build_leetcode_scenario_tag(&self.leetcode_problem, self.leetcode_style)
			} else if id == ScenarioId::SystemDesign {
				build_system_design_scenario_tag(&self.sysdesign_problem, self.sysdesign_level)
			} else if id == ScenarioId::Custom {
				self.mission
					.custom_scenario
					.as_ref()
					.map(|c| build_custom_scenario_tag(&c.title))
					.unwrap_or_else(|| id.english_prompt_desc().to_string())
			} else if let Some(sub) = self
				.sub_scenario_id
				.and_then(|sid| find_sub_scenario(id, sid))
			{
				build_sub_scenario_tag(sub)
			} else {
				id.english_prompt_desc().to_string()
			};
			self.orchestrator.set_scenario(tag);
		}
		self.refresh_sessions_list();
		self.status_banner = SharedString::from(if id == ScenarioId::LeetCode {
			i18n::fmt_leetcode_status(self.locale(), &self.leetcode_problem.display_label())
		} else if id == ScenarioId::SystemDesign {
			i18n::fmt_sysdesign_status(self.locale(), &self.sysdesign_problem.display_label())
		} else {
			let title = scenario_spec(id).title.get(self.locale());
			i18n::fmt_scenario_status(self.locale(), title)
		});
		cx.notify();
	}

	fn select_sub_scenario(&mut self, sub: &'static SubScenarioSpec, cx: &mut Context<Self>) {
		self.scenario_id = sub.category;
		self.sub_scenario_id = Some(sub.id);
		if self.turns.is_empty() {
			self.rebuild_scenario_mission();
		} else {
			self.orchestrator.set_scenario(build_sub_scenario_tag(sub));
		}
		self.refresh_sessions_list();
		let label = format!(
			"{} · {}",
			scenario_spec(sub.category).title.get(self.locale()),
			sub.title.get(self.locale())
		);
		self.status_banner = SharedString::from(i18n::fmt_scenario_status(self.locale(), &label));
		cx.notify();
	}

	fn shuffle_sub_scenario(&mut self, cx: &mut Context<Self>) {
		let seed = self.next_shuffle_seed();
		if let Some(next) = next_random_sub_scenario(self.scenario_id, self.sub_scenario_id, seed)
		{
			self.select_sub_scenario(next, cx);
		}
	}

	fn apply_leetcode_problem(
		&mut self,
		problem: ResolvedLeetCodeProblem,
		sync_input_text: bool,
		cx: &mut Context<Self>,
	) {
		self.scenario_id = ScenarioId::LeetCode;
		if sync_input_text {
			self.leetcode_input.clear();
			self.leetcode_input.insert_str(&problem.display_label());
		}
		self.leetcode_problem = problem;
		if self.turns.is_empty() {
			self.rebuild_scenario_mission();
		} else {
			self.orchestrator.set_scenario(build_leetcode_scenario_tag(
				&self.leetcode_problem,
				self.leetcode_style,
			));
		}
		self.refresh_sessions_list();
		self.status_banner = SharedString::from(i18n::fmt_leetcode_status(
			self.locale(),
			&self.leetcode_problem.display_label(),
		));
		cx.notify();
	}

	fn apply_leetcode_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
		let problem = resolve_leetcode_input(self.leetcode_input.text());
		self.apply_leetcode_problem(problem, false, cx);
		window.focus(&self.root_focus, cx);
	}

	fn pick_random_leetcode(&mut self, cx: &mut Context<Self>) {
		let seed = self.next_shuffle_seed();
		let (idx, spec) = pick_random_curated(
			self.leetcode_problem.number,
			self.leetcode_difficulty_filter,
			seed,
		);
		let problem = problem_from_spec(spec, idx);
		self.apply_leetcode_problem(problem, true, cx);
	}

	fn set_leetcode_style(&mut self, style: LeetCodeInterviewStyle, cx: &mut Context<Self>) {
		self.leetcode_style = style;
		if self.scenario_id == ScenarioId::LeetCode && self.turns.is_empty() {
			self.rebuild_scenario_mission();
		}
		cx.notify();
	}

	fn set_leetcode_difficulty_filter(
		&mut self,
		filter: Option<LeetCodeDifficulty>,
		cx: &mut Context<Self>,
	) {
		self.leetcode_difficulty_filter = filter;
		cx.notify();
	}

	fn apply_sysdesign_problem(
		&mut self,
		problem: ResolvedSystemDesignProblem,
		sync_input_text: bool,
		cx: &mut Context<Self>,
	) {
		self.scenario_id = ScenarioId::SystemDesign;
		if sync_input_text {
			self.sysdesign_input.clear();
			self.sysdesign_input.insert_str(&problem.display_label());
		}
		self.sysdesign_problem = problem;
		if self.turns.is_empty() {
			self.rebuild_scenario_mission();
		} else {
			self.orchestrator
				.set_scenario(build_system_design_scenario_tag(
					&self.sysdesign_problem,
					self.sysdesign_level,
				));
		}
		self.refresh_sessions_list();
		self.status_banner = SharedString::from(i18n::fmt_sysdesign_status(
			self.locale(),
			&self.sysdesign_problem.display_label(),
		));
		cx.notify();
	}

	fn apply_sysdesign_input(&mut self, window: &mut Window, cx: &mut Context<Self>) {
		let problem = resolve_system_design_input(self.sysdesign_input.text());
		self.apply_sysdesign_problem(problem, false, cx);
		window.focus(&self.root_focus, cx);
	}

	fn pick_random_sysdesign(&mut self, cx: &mut Context<Self>) {
		let seed = self.next_shuffle_seed();
		let (idx, spec) = pick_random_system_design(self.sysdesign_problem.id, seed);
		let problem = system_design_from_spec(spec, idx);
		self.apply_sysdesign_problem(problem, true, cx);
	}

	fn set_sysdesign_level(&mut self, level: SystemDesignLevel, cx: &mut Context<Self>) {
		self.sysdesign_level = level;
		if self.scenario_id == ScenarioId::SystemDesign && self.turns.is_empty() {
			self.rebuild_scenario_mission();
		}
		cx.notify();
	}

	fn apply_custom_scenario_preset(&mut self, preset: &str, cx: &mut Context<Self>) {
		self.scenario_id = ScenarioId::Custom;
		self.custom_prompt_input.clear();
		self.custom_prompt_input.insert_str(preset);
		if self.turns.is_empty() {
			let due_reviews = self.orchestrator.list_due_review_items(6);
			let generated = fallback_custom_scenario(preset, self.settings.ui_locale);
			self.mission = SessionMission::for_custom_scenario(
				generated,
				self.settings.mission_target_turns,
				&due_reviews,
			);
			self.orchestrator
				.set_scenario(self.mission.scenario_storage_tag());
			self.sync_mission_context();
			self.refresh_sessions_list();
		}
		cx.notify();
	}

	fn trigger_generate_custom_scenario(&mut self, window: &mut Window, cx: &mut Context<Self>) {
		if self.custom_scenario_generating {
			return;
		}
		let trimmed = self.custom_prompt_input.text().trim().to_string();
		let prompt = if trimmed.is_empty() {
			let fallback = CUSTOM_ROLEPLAY_PRESETS[0].get(self.locale()).to_string();
			self.custom_prompt_input.clear();
			self.custom_prompt_input.insert_str(&fallback);
			fallback
		} else {
			trimmed
		};
		self.scenario_id = ScenarioId::Custom;
		self.custom_scenario_generating = true;
		self.orchestrator.generate_custom_scenario(prompt);
		self.status_banner = SharedString::from(self.strings().custom_roleplay_generating_btn);
		window.focus(&self.root_focus, cx);
		cx.notify();
	}

	fn apply_generated_custom_scenario(&mut self, generated: GeneratedCustomScenario) {
		self.custom_scenario_generating = false;
		let title = generated.title.clone();
		if self.turns.is_empty() {
			self.scenario_id = ScenarioId::Custom;
			let due_reviews = self.orchestrator.list_due_review_items(6);
			self.mission = SessionMission::for_custom_scenario(
				generated,
				self.settings.mission_target_turns,
				&due_reviews,
			);
			self.orchestrator
				.set_scenario(self.mission.scenario_storage_tag());
			self.sync_mission_context();
			self.refresh_sessions_list();
		}
		self.status_banner = SharedString::from(i18n::fmt_scenario_status(self.locale(), &title));
	}

	fn toggle_curveballs_enabled(&mut self, cx: &mut Context<Self>) {
		self.curveballs_enabled = !self.curveballs_enabled;
		if !self.curveballs_enabled && self.turns.is_empty() {
			self.active_curveball = None;
			self.orchestrator.set_active_curveball(None);
		}
		cx.notify();
	}

	fn arm_curveball(&mut self, is_auto: bool) {
		let category = self.mission.scenario_id.unwrap_or(self.scenario_id);
		let seed = self.next_shuffle_seed();
		let spec = pick_curveball(category, &self.used_curveball_ids, seed);
		if !self.used_curveball_ids.contains(&spec.id) {
			self.used_curveball_ids.push(spec.id);
		}
		self.active_curveball = Some(spec);
		if is_auto {
			self.auto_curveball_triggered = true;
		}
		self.orchestrator
			.set_active_curveball(Some(spec.prompt_injection.to_string()));
		self.status_banner = SharedString::from(i18n::fmt_curveball_triggered(
			self.locale(),
			spec.title.get(self.locale()),
		));
	}

	fn trigger_curveball(&mut self, is_auto: bool, cx: &mut Context<Self>) {
		self.arm_curveball(is_auto);
		cx.notify();
	}

	fn trigger_interview_debrief(&mut self, kind: TechnicalInterviewKind, cx: &mut Context<Self>) {
		if self.debrief_generating || self.user_turn_count() == 0 {
			return;
		}
		self.debrief_generating = true;
		self.orchestrator.generate_interview_debrief(
			kind,
			self.mission_title().to_string(),
			self.scratchpad_input.text().to_string(),
		);
		self.status_banner = SharedString::from(self.strings().debrief_generating_btn);
		cx.notify();
	}

	fn extend_mission_turns(&mut self, extra: u8, cx: &mut Context<Self>) {
		self.mission.extend_turns(extra);
		self.sync_mission_context();
		self.status_banner = SharedString::from(self.strings().status_mission_extended);
		cx.notify();
	}

	fn check_app_updates(&mut self, cx: &mut Context<Self>) {
		if !update::supports_updates()
			|| matches!(
				self.app_update,
				AppUpdateState::Checking
					| AppUpdateState::Downloading { .. }
					| AppUpdateState::Extracting
			)
		{
			return;
		}
		self.app_update = AppUpdateState::Checking;
		let tx = self.update_tx.clone();
		std::thread::spawn(move || {
			let result = update::check_for_updates().map_err(|err| {
				tracing::warn!(error = %err, "manual update check failed");
				err.kind
			});
			let _ = tx.send(UpdateEvent::CheckFinished {
				silent: false,
				result,
			});
		});
		cx.notify();
	}

	fn download_app_update(&mut self, cx: &mut Context<Self>) {
		if !update::supports_updates() {
			return;
		}
		let release = match &self.app_update {
			AppUpdateState::Available(r) => r.clone(),
			AppUpdateState::Failed {
				release: Some(r), ..
			} => r.clone(),
			_ => return,
		};
		self.app_update = AppUpdateState::Downloading {
			version: release.version.clone(),
			downloaded: 0,
			total: release.asset_size,
		};
		let tx = self.update_tx.clone();
		std::thread::spawn(move || {
			let mut last_emit = Instant::now();
			let result = update::download_and_stage(&release, |progress| match progress {
				UpdateProgress::Extracting => {
					let _ = tx.send(UpdateEvent::Progress(progress));
				}
				UpdateProgress::Downloading { downloaded, total } => {
					let done = total.is_some_and(|t| downloaded >= t);
					if downloaded == 0 || done || last_emit.elapsed() >= Duration::from_millis(50) {
						last_emit = Instant::now();
						let _ = tx.send(UpdateEvent::Progress(progress));
					}
				}
			})
			.map_err(|err| {
				tracing::warn!(error = %err, "update download failed");
				err.kind
			});
			let _ = tx.send(UpdateEvent::DownloadFinished { release, result });
		});
		cx.notify();
	}

	fn restart_and_apply_update(&mut self, cx: &mut Context<Self>) {
		let staged = match &self.app_update {
			AppUpdateState::ReadyToRestart(st) => st.clone(),
			_ => return,
		};
		match update::launch_updater(&staged) {
			Ok(()) => {
				cx.quit();
			}
			Err(err) => {
				tracing::error!(error = %err, "failed to launch updater helper");
				self.app_update = AppUpdateState::Failed {
					kind: err.kind,
					release: None,
				};
				cx.notify();
			}
		}
	}

	fn poll_tick(&mut self, tick_ms: u32, cx: &mut Context<Self>) {
		self.orchestrator.poll_hands_free_tick(tick_ms);
		let mut changed = false;

		while let Ok(ev) = self.event_rx.try_recv() {
			changed = true;
			match ev {
				PipelineEvent::SetupRequired(inv) => {
					self.bootstrap_inventory = *inv;
					self.runtime_info = self.orchestrator.runtime_info();
					self.engines_ready = false;
					self.loading_banner = None;
					self.bootstrap_state.on_setup_required();
					if !matches!(self.active_page, ActivePage::Settings(_)) {
						self.active_page = ActivePage::Setup;
					}
					self.status_banner = SharedString::from(self.strings().setup_subtitle);
				}
				PipelineEvent::BootstrapProgress(prog) => {
					self.bootstrap_state.on_progress(*prog);
				}
				PipelineEvent::BootstrapPaused(prog) => {
					self.bootstrap_inventory = self.orchestrator.bootstrap_inventory();
					self.runtime_info = self.orchestrator.runtime_info();
					self.bootstrap_state.on_paused(*prog);
					self.status_banner = SharedString::from(self.strings().setup_paused_notice);
				}
				PipelineEvent::BootstrapFailed { error, progress } => {
					self.bootstrap_inventory = self.orchestrator.bootstrap_inventory();
					self.runtime_info = self.orchestrator.runtime_info();
					self.status_banner = SharedString::from(error.clone());
					self.bootstrap_state
						.on_failed(error, progress.map(|b| *b));
				}
				PipelineEvent::BootstrapCompleted(inv) => {
					self.bootstrap_inventory = *inv;
					self.runtime_info = self.orchestrator.runtime_info();
					let still_needs_core = self.bootstrap_inventory.needs_core_setup;
					self.bootstrap_state.on_completed(still_needs_core);
					if !still_needs_core && self.active_page == ActivePage::Setup {
						self.active_page = ActivePage::Chat;
						if !self.engines_ready {
							self.loading_banner = Some(SharedString::from(
								self.strings().status_starting_engines,
							));
							self.status_banner =
								SharedString::from(self.strings().status_loading_models);
						}
					}
				}
				PipelineEvent::EnginesLoading(msg) => {
					self.engines_ready = false;
					self.loading_banner = Some(SharedString::from(msg));
				}
				PipelineEvent::EnginesReady => {
					self.engines_ready = true;
					self.loading_banner = None;
					self.runtime_info = self.orchestrator.runtime_info();
					self.bootstrap_inventory = self.orchestrator.bootstrap_inventory();
					self.status_banner = SharedString::from(self.strings().status_ready);
				}
				PipelineEvent::EnginesFailed(err) => {
					self.engines_ready = false;
					let msg = i18n::fmt_engine_load_failed(self.locale(), &err);
					self.loading_banner = Some(SharedString::from(msg.clone()));
					self.status_banner = SharedString::from(msg);
				}
				PipelineEvent::TurnStateChanged(st) => {
					self.turn_state = st;
					if st == TurnState::Listening && self.practice_dock.is_none() {
						self.chat_scroll_ctrl.request_force_bottom();
					}
				}
				PipelineEvent::UserTurnCommitted(turn) => {
					let activated = self
						.mission
						.record_utterance(turn.turn_id, &turn.fast_transcript);
					if !activated.is_empty() {
						self.status_banner = SharedString::from(
							i18n::fmt_phrase_activated_status(self.locale(), &activated),
						);
					}
					self.turns.push(turn);
					if self.curveballs_enabled
						&& should_auto_trigger_curveball(
							self.user_turn_count(),
							self.mission.effective_target_turns(),
							self.auto_curveball_triggered,
						) {
						self.arm_curveball(true);
					}
					self.chat_scroll_ctrl.request_force_bottom();
					self.refresh_sessions_list();
				}
				PipelineEvent::AssistantStreamStart { turn_id } => {
					self.streaming_assistant = Some((turn_id, String::new()));
					self.audio_owner = AudioPlaybackOwner::TeacherReply(turn_id);
					self.chat_scroll_ctrl.request_follow_bottom();
				}
				PipelineEvent::AssistantTokenDelta { turn_id, delta } => {
					if let Some((cur_id, buf)) = self.streaming_assistant.as_mut()
						&& *cur_id == turn_id
					{
						buf.push_str(&delta);
						self.chat_scroll_ctrl.request_follow_bottom();
					}
				}
				PipelineEvent::AssistantTurnCompleted(turn) => {
					self.streaming_assistant = None;
					self.audio_owner = AudioPlaybackOwner::TeacherReply(turn.turn_id);
					self.turns.push(turn);
					self.chat_scroll_ctrl.request_follow_bottom();
					self.refresh_sessions_list();
					let eff = self.mission.effective_target_turns();
					if self.user_turn_count() >= eff as usize
						&& self.auto_summary_shown_for_target < eff
						&& self.active_modal.is_none()
					{
						self.auto_summary_shown_for_target = eff;
						self.active_modal = Some(ActiveModal::SessionSummary);
					}
				}
				PipelineEvent::CoachCardUpdated(card) => {
					let card = *card;
					let tid = card.turn_id;
					let is_new = !self.cards_by_turn.contains_key(&tid);
					if is_new {
						self.card_order.push(tid);
						self.learning_stages
							.entry(tid)
							.or_insert(TurnLearningStage::Analyzing);
					}
					if card.status == AnalysisStatus::Completed {
						self.advance_turn_stage(tid, LearningStageEvent::DiagnosisCompleted);
						self.selected_card_turn_id = Some(tid);
					} else if is_new {
						self.selected_card_turn_id = Some(tid);
					}
					self.cards_by_turn.insert(tid, card);
					self.chat_scroll_ctrl.request_follow_bottom();
				}
				PipelineEvent::RetryDrillCompleted(outcome) => {
					let tid = outcome.source_turn_id;
					self.retry_by_turn.insert(tid, outcome.clone());
					self.advance_turn_stage(tid, LearningStageEvent::RetryDrillFinished);
					self.chat_scroll_ctrl.request_follow_bottom();
					if let Some(dock) = self.practice_dock.as_mut()
						&& dock.turn_id == tid
					{
						dock.latest_outcome = Some(outcome);
						if self.settings.turn_mode == TurnModeConfig::HandsFree {
							self.orchestrator.arm_retry_drill(
								dock.turn_id,
								dock.sentence.clone(),
								dock.before_score,
							);
						}
					}
				}
				PipelineEvent::ReviewListeningChanged(listening) => {
					self.review_listening = listening;
				}
				PipelineEvent::ReviewDrillCompleted(outcome) => {
					self.review_scoring = false;
					self.review_listening = false;
					self.review_drill_outcomes.insert(outcome.item_id, outcome);
				}
				PipelineEvent::WordDrillListeningChanged(listening) => {
					if let Some(guide) = self.pronunciation_guide.as_mut() {
						guide.is_listening = listening;
					}
				}
				PipelineEvent::WordDrillCompleted(outcome) => {
					if let Some(g) = self.pronunciation_guide.as_mut()
						&& g.plan.word.eq_ignore_ascii_case(&outcome.target_word)
					{
						g.is_listening = false;
						g.is_scoring = false;
						g.has_attempt_audio = true;
						g.word_score = Some(outcome.score);
						if let Some(wt) = outcome.word_timing.as_ref() {
							let new_plan = WordArticulationPlan::from_word_timing_with_accent(
								wt,
								self.settings.target_accent,
							);
							if !new_plan.steps.is_empty() {
								g.plan = new_plan;
								if let Some((weakest_idx, weakest_score)) = g
									.plan
									.steps
									.iter()
									.enumerate()
									.filter_map(|(i, st)| st.gop_score.map(|sc| (i, sc)))
									.min_by(|a, b| a.1.total_cmp(&b.1))
									&& weakest_score < 0.78
								{
									g.selected_step = weakest_idx;
									g.animating_word = false;
									g.anim_elapsed_ms = (weakest_idx as u32).saturating_mul(
										WordArticulationPlan::step_duration_ms(g.slow_mode),
									);
								} else {
									g.selected_step =
										g.selected_step.min(g.plan.steps.len() - 1);
								}
							}
						}
						g.latest_outcome = Some(outcome);
					}
				}
				PipelineEvent::CourseDrillListeningChanged(listening) => {
					if listening {
						self.course.recording_state = CourseRecordingState::Listening;
					} else if self.course.recording_state == CourseRecordingState::Listening {
						self.course.recording_state = CourseRecordingState::Idle;
					}
				}
				PipelineEvent::CourseDrillCompleted(outcome) => {
					self.course.apply_outcome(*outcome);
				}
				PipelineEvent::SprintListeningChanged(listening) => {
					self.fluency_sprint.is_listening = listening;
				}
				PipelineEvent::SprintRoundCompleted(res) => {
					self.fluency_sprint.is_listening = false;
					self.fluency_sprint.is_scoring = false;
					self.fluency_sprint.island_saved = false;
					let res = *res;
					let idx = res.round_index as usize;
					if idx < self.fluency_sprint.rounds.len() {
						self.fluency_sprint.rounds[idx] = res;
					} else {
						self.fluency_sprint.rounds.push(res);
					}
					let next_secs = self.fluency_sprint.active_target_seconds();
					self.fluency_sprint.remaining_ms = next_secs * 1000;
				}
				PipelineEvent::ShadowingOverlayReady { turn_id, overlay } => {
					self.shadowing_by_turn.insert(turn_id, overlay);
				}
				PipelineEvent::DueReviewCountChanged(n) => {
					self.due_review_count = n;
					self.all_due_review_count = self.orchestrator.count_all_due_review_items();
					if self.active_modal == Some(ActiveModal::DueReviews) {
						self.refresh_due_reviews_list();
					}
				}
				PipelineEvent::MaterialsUpdated(list) => {
					self.materials = list;
				}
				PipelineEvent::CustomScenarioGenerated(generated) => {
					self.apply_generated_custom_scenario(*generated);
				}
				PipelineEvent::InterviewDebriefReady(debrief) => {
					self.debrief_generating = false;
					self.interview_debrief = Some(*debrief);
				}
				PipelineEvent::ReferencePlaybackChanged(playing) => {
					self.is_demo_playing = playing;
					if playing {
						if self.audio_owner == AudioPlaybackOwner::None
							&& !Self::is_mic_test_playback_tag(self.active_demo_tag.as_deref())
						{
							self.audio_owner = AudioPlaybackOwner::TeacherDemo;
						}
					} else {
						self.active_demo_tag = None;
					}
				}
				PipelineEvent::StatusMessage(msg) => {
					if msg.contains("too short") || msg.contains("No English speech detected") {
						if self.review_scoring {
							self.review_scoring = false;
						}
						if self.fluency_sprint.is_scoring {
							self.fluency_sprint.is_scoring = false;
						}
						if let Some(g) = self.pronunciation_guide.as_mut()
							&& g.is_scoring
						{
							g.is_scoring = false;
						}
						if self.course.recording_state == CourseRecordingState::Scoring {
							self.course.recording_state = CourseRecordingState::Idle;
						}
					}
					self.status_banner = SharedString::from(msg);
				}
			}
		}

		let is_audio_playing = self.orchestrator.is_audio_playing();
		if self.is_demo_playing && !is_audio_playing {
			self.is_demo_playing = false;
			self.active_demo_tag = None;
			changed = true;
		}
		if !is_audio_playing
			&& !self.is_demo_playing
			&& self.turn_state != TurnState::AssistantSpeaking
			&& self.streaming_assistant.is_none()
			&& self.audio_owner != AudioPlaybackOwner::None
		{
			self.audio_owner = AudioPlaybackOwner::None;
			changed = true;
		}

		let speaking_target = self.current_speaking_target(is_audio_playing);
		if self
			.avatar_animator
			.tick(tick_ms, speaking_target != SpeakingTarget::None)
		{
			changed = true;
		}

		while let Ok(ev) = self.update_rx.try_recv() {
			changed = true;
			match ev {
				UpdateEvent::CheckFinished { silent, result } => match result {
					Ok(CheckOutcome::UpToDate) => {
						self.app_update = AppUpdateState::UpToDate;
					}
					Ok(CheckOutcome::Available(release)) => {
						self.app_update = AppUpdateState::Available(release);
					}
					Err(kind) => {
						self.app_update = if silent {
							AppUpdateState::Idle
						} else {
							AppUpdateState::Failed {
								kind,
								release: None,
							}
						};
					}
				},
				UpdateEvent::Progress(progress) => match progress {
					UpdateProgress::Downloading { downloaded, total } => {
						if let AppUpdateState::Downloading {
							downloaded: d,
							total: t,
							..
						} = &mut self.app_update
						{
							*d = downloaded;
							*t = total;
						}
					}
					UpdateProgress::Extracting => {
						if matches!(self.app_update, AppUpdateState::Downloading { .. }) {
							self.app_update = AppUpdateState::Extracting;
						}
					}
				},
				UpdateEvent::DownloadFinished { release, result } => match result {
					Ok(staged) => {
						self.app_update = AppUpdateState::ReadyToRestart(Box::new(staged));
					}
					Err(kind) => {
						self.app_update = AppUpdateState::Failed {
							kind,
							release: Some(release),
						};
					}
				},
			}
		}

		if self.active_modal == Some(ActiveModal::FluencySprint)
			&& self.fluency_sprint.is_listening
		{
			self.waveform = self.orchestrator.waveform_snapshot();
			self.fluency_sprint.remaining_ms =
				self.fluency_sprint.remaining_ms.saturating_sub(tick_ms);
			changed = true;
			if self.fluency_sprint.remaining_ms == 0 {
				self.fluency_sprint.is_listening = false;
				self.fluency_sprint.is_scoring = true;
				self.orchestrator.finish_sprint_round_capture();
			}
		}

		if self.active_modal == Some(ActiveModal::PronunciationGuide)
			&& let Some(guide) = self.pronunciation_guide.as_mut()
		{
			guide.clock_ms = guide.clock_ms.wrapping_add(tick_ms);
			if guide.animating_word && !guide.plan.steps.is_empty() {
				let total = guide.plan.total_duration_ms(guide.slow_mode).max(1);
				guide.anim_elapsed_ms = guide.anim_elapsed_ms.wrapping_add(tick_ms) % total;
				if let Some((step_idx, _, _)) = guide
					.plan
					.sample_pose_at(guide.anim_elapsed_ms, guide.slow_mode)
				{
					guide.selected_step = step_idx;
				}
			}
			changed = true;
		}

		if self.active_page == ActivePage::Settings(SettingsCategory::Recording) {
			let live = self.orchestrator.live_input_level();
			if self.mic_test.update_live_level(live, tick_ms) || self.mic_test.is_recording {
				changed = true;
			}
		}

		let next_wave = self.orchestrator.waveform_snapshot();
		if self.turn_state == TurnState::Listening
			|| self.review_listening
			|| self.mic_test.is_recording
			|| self
				.pronunciation_guide
				.as_ref()
				.is_some_and(|g| g.is_listening)
			|| next_wave != self.waveform
		{
			self.waveform = next_wave;
			changed = true;
		}

		if changed {
			cx.notify();
		}
	}

	fn refresh_sessions_list(&mut self) {
		self.past_sessions = self.orchestrator.list_sessions(50);
	}

	fn refresh_due_review_counts(&mut self) {
		self.due_review_count = self.orchestrator.count_due_review_items_for_active_session();
		self.all_due_review_count = self.orchestrator.count_all_due_review_items();
	}

	fn refresh_due_reviews_list(&mut self) {
		self.due_reviews_list = if self.review_scope_all {
			self.orchestrator.list_all_due_review_items(40)
		} else {
			self.orchestrator.list_due_review_items(40)
		};
		self.refresh_due_review_counts();
		let selected_valid = self
			.selected_review_id
			.is_some_and(|id| self.due_reviews_list.iter().any(|r| r.id == id));
		if !selected_valid {
			self.selected_review_id = self.due_reviews_list.first().map(|r| r.id);
		}
	}

	fn active_review_item(&self) -> Option<&ReviewItem> {
		self.selected_review_id
			.and_then(|id| self.due_reviews_list.iter().find(|r| r.id == id))
			.or_else(|| self.due_reviews_list.first())
	}

	fn review_uses_push_to_talk(&self) -> bool {
		self.settings.turn_mode == TurnModeConfig::PushToTalk
	}

	fn on_review_mic_press(&mut self, cx: &mut Context<Self>) {
		if self.review_uses_push_to_talk() {
			self.start_active_review_recording(cx);
		} else if self.review_listening {
			self.finish_active_review_recording(cx);
		} else {
			self.start_active_review_recording(cx);
		}
	}

	fn on_review_mic_release(&mut self, cx: &mut Context<Self>) {
		if self.review_uses_push_to_talk() {
			self.finish_active_review_recording(cx);
		}
	}

	fn start_word_drill_recording(&mut self, cx: &mut Context<Self>) {
		if !self.engines_ready {
			return;
		}
		let Some(g) = self.pronunciation_guide.as_mut() else {
			return;
		};
		if g.is_listening || g.is_scoring {
			return;
		}
		let word = g.plan.word.clone();
		g.is_listening = true;
		self.orchestrator.start_word_drill_capture(word);
		cx.notify();
	}

	fn finish_word_drill_recording(&mut self, cx: &mut Context<Self>) {
		let Some(g) = self.pronunciation_guide.as_mut() else {
			return;
		};
		if !g.is_listening {
			return;
		}
		g.is_listening = false;
		g.is_scoring = true;
		self.orchestrator.finish_word_drill_capture();
		cx.notify();
	}

	fn cancel_word_drill_recording(&mut self) {
		if let Some(g) = self.pronunciation_guide.as_mut()
			&& g.is_listening
		{
			g.is_listening = false;
			g.is_scoring = false;
			self.orchestrator.cancel_word_drill_capture();
		}
	}

	fn on_word_drill_mic_press(&mut self, cx: &mut Context<Self>) {
		if self.review_uses_push_to_talk() {
			self.start_word_drill_recording(cx);
		} else if self
			.pronunciation_guide
			.as_ref()
			.is_some_and(|g| g.is_listening)
		{
			self.finish_word_drill_recording(cx);
		} else {
			self.start_word_drill_recording(cx);
		}
	}

	fn on_word_drill_mic_release(&mut self, cx: &mut Context<Self>) {
		if self.review_uses_push_to_talk() {
			self.finish_word_drill_recording(cx);
		}
	}

	fn on_primary_mic_press(&mut self, cx: &mut Context<Self>) {
		if self.is_demo_playing && self.turn_state == TurnState::Idle {
			self.orchestrator.stop_reference_playback();
			self.is_demo_playing = false;
			self.active_demo_tag = None;
			self.audio_owner = AudioPlaybackOwner::None;
		}
		if let Some(dock) = self.practice_dock.as_ref()
			&& self.turn_state == TurnState::Idle
			&& self.orchestrator.active_retry_target().is_none()
		{
			self.orchestrator.arm_retry_drill(
				dock.turn_id,
				dock.sentence.clone(),
				dock.before_score,
			);
		}
		match self.settings.turn_mode {
			TurnModeConfig::ToggleToTalk => {
				self.orchestrator.on_toggle_talk();
				self.turn_state = self.orchestrator.turn_state();
				cx.notify();
			}
			TurnModeConfig::PushToTalk => {
				self.orchestrator.on_ptt_press();
				self.turn_state = self.orchestrator.turn_state();
				cx.notify();
			}
			TurnModeConfig::HandsFree => {}
		}
	}

	fn on_primary_mic_release(&mut self, cx: &mut Context<Self>) {
		if self.settings.turn_mode == TurnModeConfig::PushToTalk {
			self.orchestrator.on_ptt_release();
			self.turn_state = self.orchestrator.turn_state();
			cx.notify();
		}
	}

	fn cancel_active_review_recording(&mut self) {
		if self.review_listening {
			self.orchestrator.cancel_review_drill_capture();
			self.review_listening = false;
			self.review_scoring = false;
		}
	}

	fn start_active_review_recording(&mut self, cx: &mut Context<Self>) {
		if !self.engines_ready || self.review_listening || self.review_scoring {
			return;
		}
		let Some(item) = self.active_review_item() else {
			return;
		};
		let item_id = item.id;
		let Some(sentence) = review_item_speakable_text(item) else {
			return;
		};
		self.orchestrator
			.start_review_drill_capture(item_id, sentence);
		self.review_listening = true;
		cx.notify();
	}

	fn finish_active_review_recording(&mut self, cx: &mut Context<Self>) {
		if !self.review_listening {
			return;
		}
		self.review_listening = false;
		self.review_scoring = true;
		self.orchestrator.finish_review_drill_capture();
		cx.notify();
	}

	fn rate_active_review_item(
		&mut self,
		item_id: ReviewItemId,
		rating: FsrsRating,
		cx: &mut Context<Self>,
	) {
		self.cancel_active_review_recording();
		if self.is_demo_playing {
			self.stop_demo_playback(cx);
		}
		self.orchestrator.rate_review_item(item_id, rating);
		self.review_drill_outcomes.remove(&item_id);
		self.refresh_due_reviews_list();
		self.status_banner = SharedString::from(self.strings().status_review_rated);
		cx.notify();
	}

	fn delete_review_item(&mut self, item_id: ReviewItemId, cx: &mut Context<Self>) {
		self.cancel_active_review_recording();
		if self.orchestrator.delete_review_item(item_id).is_ok() {
			self.review_drill_outcomes.remove(&item_id);
			self.confirm_clear_reviews = false;
			self.refresh_due_reviews_list();
			self.status_banner = SharedString::from(self.strings().status_review_deleted);
			cx.notify();
		}
	}

	fn clear_reviews(&mut self, cx: &mut Context<Self>) {
		self.cancel_active_review_recording();
		if let Ok(removed) = self.orchestrator.clear_review_items(!self.review_scope_all) {
			self.confirm_clear_reviews = false;
			self.review_drill_outcomes.clear();
			self.refresh_due_reviews_list();
			self.status_banner = SharedString::from(i18n::fmt_cleared_reviews(
				self.locale(),
				removed,
			));
			cx.notify();
		}
	}

	fn open_due_reviews_modal(
		&mut self,
		scope_all: bool,
		window: &mut Window,
		cx: &mut Context<Self>,
	) {
		self.review_scope_all = scope_all;
		self.open_modal(ActiveModal::DueReviews, window, cx);
	}

	fn open_modal(&mut self, modal: ActiveModal, window: &mut Window, cx: &mut Context<Self>) {
		self.confirm_delete_session_id = None;
		self.confirm_clear_old_sessions = false;
		self.confirm_clear_reviews = false;
		self.cancel_course_recording();
		self.cancel_mic_test_recording();
		if modal != ActiveModal::PronunciationGuide {
			self.return_to_modal = None;
		}
		if self.active_modal == Some(ActiveModal::DueReviews) && modal != ActiveModal::DueReviews {
			self.cancel_active_review_recording();
			if self.is_demo_playing {
				self.stop_demo_playback(cx);
			}
		}
		if self.active_modal == Some(ActiveModal::PronunciationGuide)
			&& modal != ActiveModal::PronunciationGuide
		{
			self.cancel_word_drill_recording();
			if self.is_demo_playing {
				self.stop_demo_playback(cx);
			}
		}
		if self.active_modal == Some(ActiveModal::FluencySprint)
			&& modal != ActiveModal::FluencySprint
		{
			self.cancel_sprint_recording();
			if self.is_demo_playing {
				self.stop_demo_playback(cx);
			}
		}
		self.active_modal = Some(modal);
		match modal {
			ActiveModal::SessionSummary
			| ActiveModal::WarmupMaterials
			| ActiveModal::PronunciationGuide
			| ActiveModal::FluencySprint => {
				window.focus(&self.root_focus, cx);
			}
			ActiveModal::DueReviews => {
				self.confirm_clear_reviews = false;
				self.review_listening = false;
				self.review_scoring = false;
				self.refresh_due_reviews_list();
				window.focus(&self.root_focus, cx);
			}
		}
		cx.notify();
	}

	fn cancel_sprint_recording(&mut self) {
		if self.fluency_sprint.is_listening {
			self.orchestrator.cancel_sprint_round_capture();
			self.fluency_sprint.is_listening = false;
			self.fluency_sprint.remaining_ms = self.fluency_sprint.active_target_seconds() * 1000;
		}
	}

	fn toggle_sprint_recording(&mut self, cx: &mut Context<Self>) {
		if !self.engines_ready || self.fluency_sprint.is_scoring {
			return;
		}
		if self.fluency_sprint.is_listening {
			self.fluency_sprint.is_listening = false;
			self.fluency_sprint.is_scoring = true;
			self.orchestrator.finish_sprint_round_capture();
		} else {
			if self.fluency_sprint.rounds.len() >= 3 {
				self.fluency_sprint.reset_rounds();
			}
			let round_idx = self.fluency_sprint.active_round_index();
			let target_secs = self.fluency_sprint.active_target_seconds();
			let topic = SPRINT_TOPICS[self.fluency_sprint.topic_index % SPRINT_TOPICS.len()];
			self.fluency_sprint.remaining_ms = target_secs * 1000;
			self.fluency_sprint.is_listening = true;
			self.orchestrator.start_sprint_round_capture(
				round_idx,
				target_secs,
				topic.prompt_en.to_string(),
			);
		}
		cx.notify();
	}

	fn play_hvpt_word(
		&mut self,
		pair_key: String,
		tag: SharedString,
		word: String,
		cx: &mut Context<Self>,
	) {
		if !self.engines_ready || word.trim().is_empty() {
			return;
		}
		let voices = hvpt_voice_ids_for_accent(self.settings.target_accent);
		if self.hvpt_last_pair_key.as_deref() != Some(pair_key.as_str()) {
			if self.hvpt_last_pair_key.is_some() {
				self.hvpt_voice_cursor = self.hvpt_voice_cursor.wrapping_add(1);
			}
			self.hvpt_last_pair_key = Some(pair_key);
		}
		let voice_id = voices[self.hvpt_voice_cursor % voices.len()].to_string();
		self.is_demo_playing = true;
		self.active_demo_tag = Some(tag);
		self.audio_owner = AudioPlaybackOwner::TeacherDemo;
		self.orchestrator
			.speak_reference_text_with_voice(word, Some(0.92), Some(voice_id));
		self.status_banner = SharedString::from(self.strings().status_listening_native);
		cx.notify();
	}

	fn close_modal(&mut self, window: &mut Window, cx: &mut Context<Self>) {
		self.cancel_active_review_recording();
		self.cancel_word_drill_recording();
		self.cancel_sprint_recording();
		self.confirm_clear_old_sessions = false;
		self.confirm_clear_reviews = false;
		if self.is_demo_playing {
			self.stop_demo_playback(cx);
		}
		if self.active_modal == Some(ActiveModal::PronunciationGuide)
			&& let Some(prev) = self.return_to_modal.take()
		{
			self.active_modal = Some(prev);
			if prev == ActiveModal::DueReviews {
				self.refresh_due_reviews_list();
			}
			window.focus(&self.root_focus, cx);
			cx.notify();
			return;
		}
		self.return_to_modal = None;
		if self.active_modal.take().is_some() {
			window.focus(&self.root_focus, cx);
			cx.notify();
		}
	}

	fn submit_composer(&mut self, cx: &mut Context<Self>) {
		if let Some(text) = self.composer.take_trimmed() {
			self.orchestrator.submit_text_turn(text);
			cx.notify();
		}
	}

	fn handle_text_input_key(
		input: &mut TextInputState,
		ev: &KeyDownEvent,
		cx: &mut Context<Self>,
	) -> bool {
		let key = ev.keystroke.key.as_str();
		let mods = ev.keystroke.modifiers;
		let primary_mod = mods.control || mods.platform;

		if primary_mod && key.eq_ignore_ascii_case("v") {
			if let Some(item) = cx.read_from_clipboard()
				&& let Some(text) = item.text()
			{
				input.insert_str(&text);
				return true;
			}
			return false;
		}
		if primary_mod && key.eq_ignore_ascii_case("a") {
			input.move_end();
			return true;
		}

		match key {
			"backspace" => input.backspace(),
			"delete" => input.delete_forward(),
			"left" => {
				input.move_left();
				true
			}
			"right" => {
				input.move_right();
				true
			}
			"home" => {
				input.move_home();
				true
			}
			"end" => {
				input.move_end();
				true
			}
			"space" if !primary_mod && !mods.alt => {
				input.insert_str(" ");
				true
			}
			_ if !primary_mod && !mods.alt => {
				if let Some(ch) = ev.keystroke.key_char.as_deref()
					&& !ch.is_empty()
					&& !ch.chars().all(|c| c.is_control())
				{
					input.insert_str(ch);
					return true;
				}
				false
			}
			_ => false,
		}
	}

	fn any_text_input_focused(&self, window: &Window) -> bool {
		self.composer_focus.is_focused(window)
			|| self.leetcode_input_focus.is_focused(window)
			|| self.sysdesign_input_focus.is_focused(window)
			|| self.custom_prompt_focus.is_focused(window)
			|| self.scratchpad_focus.is_focused(window)
	}

	fn on_root_key_down(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
		let key = ev.keystroke.key.as_str();
		let mods = ev.keystroke.modifiers;
		let primary_mod = mods.control || mods.platform;

		if primary_mod && key == "," {
			if matches!(self.active_page, ActivePage::Settings(_)) && self.active_modal.is_none() {
				self.return_to_chat_page(window, cx);
			} else {
				self.open_settings_page(None, window, cx);
			}
			return;
		}

		if key == "escape" {
			if self.active_modal == Some(ActiveModal::DueReviews) && self.review_listening {
				self.cancel_active_review_recording();
				self.status_banner =
					SharedString::from(self.strings().status_recording_cancelled);
				cx.notify();
				return;
			}
			if self.active_modal == Some(ActiveModal::PronunciationGuide)
				&& self
					.pronunciation_guide
					.as_ref()
					.is_some_and(|g| g.is_listening)
			{
				self.cancel_word_drill_recording();
				self.status_banner =
					SharedString::from(self.strings().status_recording_cancelled);
				cx.notify();
				return;
			}
			if self.active_modal == Some(ActiveModal::FluencySprint)
				&& self.fluency_sprint.is_listening
			{
				self.cancel_sprint_recording();
				self.status_banner =
					SharedString::from(self.strings().status_recording_cancelled);
				cx.notify();
				return;
			}
			if self.active_modal.is_some() {
				self.close_modal(window, cx);
				return;
			}
			if self.confirm_delete_session_id.take().is_some() {
				cx.notify();
				return;
			}
			if matches!(self.active_page, ActivePage::Settings(_)) {
				if self.mic_test.is_recording {
					self.cancel_mic_test_recording();
					self.status_banner =
						SharedString::from(self.strings().status_recording_cancelled);
					cx.notify();
					return;
				}
				self.return_to_chat_page(window, cx);
				return;
			}
			if self.active_page == ActivePage::Course {
				if self.course.recording_state == CourseRecordingState::Listening {
					self.cancel_course_recording();
					self.status_banner =
						SharedString::from(self.strings().status_recording_cancelled);
					cx.notify();
					return;
				}
				if self.course.show_licenses {
					self.course.show_licenses = false;
					cx.notify();
					return;
				}
				if self.course.confirm_reset {
					self.course.confirm_reset = false;
					cx.notify();
					return;
				}
				if self.is_demo_playing {
					self.stop_demo_playback(cx);
					return;
				}
				self.return_to_chat_page(window, cx);
				return;
			}
			if self.turn_state == TurnState::Listening {
				self.orchestrator.on_cancel_listening();
				self.turn_state = self.orchestrator.turn_state();
				self.status_banner =
					SharedString::from(self.strings().status_recording_cancelled);
				cx.notify();
				return;
			}
			if self.is_demo_playing {
				self.stop_demo_playback(cx);
				return;
			}
			if self.any_text_input_focused(window) {
				window.focus(&self.root_focus, cx);
				cx.notify();
				return;
			}
			if self.practice_dock.is_some() {
				self.close_practice_dock(cx);
				return;
			}
			if self.orchestrator.active_retry_target().is_some() {
				self.orchestrator.cancel_retry_drill();
				self.status_banner = SharedString::from(self.strings().status_retry_cancelled);
				cx.notify();
			}
			return;
		}

		if self.active_modal == Some(ActiveModal::DueReviews) {
			if key == "space" && !ev.is_held {
				self.on_review_mic_press(cx);
			}
			return;
		}

		if self.active_modal == Some(ActiveModal::PronunciationGuide) {
			if key == "space" && !ev.is_held {
				self.on_word_drill_mic_press(cx);
			}
			return;
		}

		if self.active_modal == Some(ActiveModal::FluencySprint) {
			if key == "space" && !ev.is_held {
				self.toggle_sprint_recording(cx);
			}
			return;
		}

		if self.active_page == ActivePage::Course && self.active_modal.is_none() {
			if key == "space" && !ev.is_held {
				self.toggle_course_recording(cx);
			}
			return;
		}

		if self.active_modal.is_some() || self.active_page != ActivePage::Chat {
			return;
		}

		if self.composer_focus.is_focused(window) {
			if key == "enter" {
				if mods.shift {
					self.composer.insert_str("\n");
					cx.notify();
				} else {
					self.submit_composer(cx);
				}
				return;
			}
			if Self::handle_text_input_key(&mut self.composer, ev, cx) {
				cx.notify();
			}
			return;
		}

		if self.leetcode_input_focus.is_focused(window) {
			if key == "enter" {
				self.apply_leetcode_input(window, cx);
				return;
			}
			if Self::handle_text_input_key(&mut self.leetcode_input, ev, cx) {
				cx.notify();
			}
			return;
		}

		if self.sysdesign_input_focus.is_focused(window) {
			if key == "enter" {
				self.apply_sysdesign_input(window, cx);
				return;
			}
			if Self::handle_text_input_key(&mut self.sysdesign_input, ev, cx) {
				cx.notify();
			}
			return;
		}

		if self.custom_prompt_focus.is_focused(window) {
			if key == "enter" {
				self.trigger_generate_custom_scenario(window, cx);
				return;
			}
			if Self::handle_text_input_key(&mut self.custom_prompt_input, ev, cx) {
				cx.notify();
			}
			return;
		}

		if self.scratchpad_focus.is_focused(window) {
			if key == "enter" {
				self.scratchpad_input.insert_str("\n");
				cx.notify();
				return;
			}
			if Self::handle_text_input_key(&mut self.scratchpad_input, ev, cx) {
				cx.notify();
			}
			return;
		}

		if ev.is_held {
			return;
		}
		if key == "space" {
			self.on_primary_mic_press(cx);
		}
	}

	fn on_root_key_up(&mut self, ev: &KeyUpEvent, window: &mut Window, cx: &mut Context<Self>) {
		if self.active_modal == Some(ActiveModal::DueReviews) {
			if ev.keystroke.key.as_str() == "space" {
				self.on_review_mic_release(cx);
			}
			return;
		}
		if self.active_modal == Some(ActiveModal::PronunciationGuide) {
			if ev.keystroke.key.as_str() == "space" {
				self.on_word_drill_mic_release(cx);
			}
			return;
		}
		if self.active_modal.is_some()
			|| self.active_page != ActivePage::Chat
			|| self.any_text_input_focused(window)
		{
			return;
		}
		if ev.keystroke.key.as_str() == "space" {
			self.on_primary_mic_release(cx);
		}
	}

	fn hydrate_loaded_cards(&mut self, cards: Vec<CoachDiagnosis>) {
		for c in cards {
			let stage = if c.status == AnalysisStatus::Completed {
				advance_stage(
					TurnLearningStage::Analyzing,
					LearningStageEvent::DiagnosisCompleted,
				)
			} else {
				TurnLearningStage::Analyzing
			};
			self.learning_stages.insert(c.turn_id, stage);
			self.card_order.push(c.turn_id);
			self.cards_by_turn.insert(c.turn_id, c);
		}
		self.selected_card_turn_id = self.card_order.last().copied();
		let eff = self.mission.effective_target_turns();
		self.auto_summary_shown_for_target = if self.user_turn_count() >= eff as usize {
			eff
		} else {
			0
		};
	}

	fn is_demo_tag_active(&self, tag: &str) -> bool {
		self.is_demo_playing && self.active_demo_tag.as_deref() == Some(tag)
	}

	fn stop_demo_playback(&mut self, cx: &mut Context<Self>) {
		self.orchestrator.stop_reference_playback();
		self.is_demo_playing = false;
		self.active_demo_tag = None;
		self.audio_owner = AudioPlaybackOwner::None;
		self.status_banner = SharedString::from(self.strings().status_demo_stopped);
		cx.notify();
	}

	fn toggle_demo_speech(
		&mut self,
		tag: impl Into<SharedString>,
		text: String,
		rate_override: Option<f32>,
		cx: &mut Context<Self>,
	) {
		self.toggle_owned_speech(
			tag,
			text,
			rate_override,
			AudioPlaybackOwner::TeacherDemo,
			cx,
		);
	}

	fn toggle_teacher_turn_speech(
		&mut self,
		turn_id: TurnId,
		tag: impl Into<SharedString>,
		text: String,
		cx: &mut Context<Self>,
	) {
		self.toggle_owned_speech(
			tag,
			text,
			None,
			AudioPlaybackOwner::TeacherReply(turn_id),
			cx,
		);
	}

	fn toggle_owned_speech(
		&mut self,
		tag: impl Into<SharedString>,
		text: String,
		rate_override: Option<f32>,
		owner: AudioPlaybackOwner,
		cx: &mut Context<Self>,
	) {
		let tag = tag.into();
		if self.is_demo_playing && self.active_demo_tag.as_ref() == Some(&tag) {
			self.stop_demo_playback(cx);
			return;
		}
		if !self.engines_ready || text.trim().is_empty() {
			return;
		}
		self.is_demo_playing = true;
		self.active_demo_tag = Some(tag);
		self.audio_owner = owner;
		self.orchestrator
			.speak_reference_text_with_rate(text, rate_override);
		self.status_banner = SharedString::from(self.strings().status_listening_native);
		cx.notify();
	}

	fn delete_past_session(
		&mut self,
		session_id: SessionId,
		window: &mut Window,
		cx: &mut Context<Self>,
	) {
		self.confirm_delete_session_id = None;
		self.confirm_clear_old_sessions = false;
		if let Ok(switched) = self.orchestrator.delete_session(session_id) {
			if let Some((_new_sid, turns, cards)) = switched {
				self.reset_session_view_state();
				self.turns = turns;
				self.restore_mission_from_saved_scenario();
				self.hydrate_loaded_cards(cards);
				self.review_drill_outcomes.clear();
				self.selected_review_id = None;
				window.focus(&self.root_focus, cx);
			}
			self.refresh_due_review_counts();
			self.refresh_sessions_list();
			self.status_banner = SharedString::from(self.strings().status_session_deleted);
			cx.notify();
		}
	}

	fn clear_old_sessions(&mut self, cx: &mut Context<Self>) {
		self.confirm_delete_session_id = None;
		if let Ok(removed) = self.orchestrator.clear_inactive_sessions() {
			self.confirm_clear_old_sessions = false;
			self.refresh_due_review_counts();
			self.refresh_sessions_list();
			self.status_banner = SharedString::from(i18n::fmt_cleared_old_sessions(
				self.locale(),
				removed,
			));
			cx.notify();
		}
	}

	fn open_pronunciation_guide_for_word_timing(
		&mut self,
		turn_id: TurnId,
		w: &WordTiming,
		window: &mut Window,
		cx: &mut Context<Self>,
	) {
		let accent = self.settings.target_accent;
		let mut plan = WordArticulationPlan::from_word_timing_with_accent(w, accent);
		if plan.steps.is_empty() {
			let arpabet = self.orchestrator.lookup_word_arpabet(&w.word);
			plan = WordArticulationPlan::from_arpabet_with_accent(w.word.clone(), &arpabet, accent);
		}
		let selected_step = plan
			.steps
			.iter()
			.enumerate()
			.filter_map(|(i, st)| st.gop_score.map(|sc| (i, sc)))
			.min_by(|a, b| a.1.total_cmp(&b.1))
			.map(|(i, _)| i)
			.unwrap_or(0);
		let animating_word = !plan.steps.is_empty();
		self.pronunciation_guide = Some(PronunciationGuideState {
			plan,
			source_turn_id: Some(turn_id),
			source_span: Some((w.start_ms, w.end_ms)),
			word_score: Some(w.pronunciation_score),
			initial_score: Some(w.pronunciation_score),
			is_listening: false,
			is_scoring: false,
			latest_outcome: None,
			has_attempt_audio: false,
			selected_step,
			animating_word,
			slow_mode: false,
			anim_elapsed_ms: 0,
			clock_ms: 0,
		});
		self.open_modal(ActiveModal::PronunciationGuide, window, cx);
	}

	fn open_pronunciation_guide_for_review_word(
		&mut self,
		w: &WordTiming,
		window: &mut Window,
		cx: &mut Context<Self>,
	) {
		self.open_pronunciation_guide_for_word_with_accent(
			w,
			self.settings.target_accent,
			window,
			cx,
		);
	}

	fn open_pronunciation_guide_for_word_with_accent(
		&mut self,
		w: &WordTiming,
		accent: TargetAccent,
		window: &mut Window,
		cx: &mut Context<Self>,
	) {
		let mut plan = WordArticulationPlan::from_word_timing_with_accent(w, accent);
		if plan.steps.is_empty() {
			let arpabet = self.orchestrator.lookup_word_arpabet(&w.word);
			plan = WordArticulationPlan::from_arpabet_with_accent(w.word.clone(), &arpabet, accent);
		}
		let selected_step = plan
			.steps
			.iter()
			.enumerate()
			.filter_map(|(i, st)| st.gop_score.map(|sc| (i, sc)))
			.min_by(|a, b| a.1.total_cmp(&b.1))
			.map(|(i, _)| i)
			.unwrap_or(0);
		let animating_word = !plan.steps.is_empty();
		self.pronunciation_guide = Some(PronunciationGuideState {
			plan,
			source_turn_id: None,
			source_span: None,
			word_score: Some(w.pronunciation_score),
			initial_score: Some(w.pronunciation_score),
			is_listening: false,
			is_scoring: false,
			latest_outcome: None,
			has_attempt_audio: false,
			selected_step,
			animating_word,
			slow_mode: false,
			anim_elapsed_ms: 0,
			clock_ms: 0,
		});
		self.open_modal(ActiveModal::PronunciationGuide, window, cx);
	}

	fn open_pronunciation_guide_for_word(
		&mut self,
		word: String,
		window: &mut Window,
		cx: &mut Context<Self>,
	) {
		let accent = self.settings.target_accent;
		let arpabet = self.orchestrator.lookup_word_arpabet(&word);
		let plan = WordArticulationPlan::from_arpabet_with_accent(word, &arpabet, accent);
		let animating_word = !plan.steps.is_empty();
		self.pronunciation_guide = Some(PronunciationGuideState {
			plan,
			source_turn_id: None,
			source_span: None,
			word_score: None,
			initial_score: None,
			is_listening: false,
			is_scoring: false,
			latest_outcome: None,
			has_attempt_audio: false,
			selected_step: 0,
			animating_word,
			slow_mode: false,
			anim_elapsed_ms: 0,
			clock_ms: 0,
		});
		self.open_modal(ActiveModal::PronunciationGuide, window, cx);
	}

	fn render_modal_shell(
		&self,
		header: ModalHeader,
		body: AnyElement,
		cx: &mut Context<Self>,
	) -> AnyElement {
		modal_shell(
			header,
			body,
			cx.listener(|view, _, window, cx| view.close_modal(window, cx)),
			cx.listener(|view, _, window, cx| view.close_modal(window, cx)),
		)
	}

	fn load_past_session(
		&mut self,
		session_id: SessionId,
		window: &mut Window,
		cx: &mut Context<Self>,
	) {
		self.confirm_delete_session_id = None;
		self.cancel_course_recording();
		self.cancel_mic_test_recording();
		if session_id == self.orchestrator.active_session_id() {
			self.return_to_chat_page(window, cx);
			return;
		}
		if let Ok((turns, cards)) = self.orchestrator.switch_to_session(session_id) {
			self.reset_session_view_state();
			self.turns = turns;
			self.restore_mission_from_saved_scenario();
			self.hydrate_loaded_cards(cards);
			self.refresh_due_review_counts();
			self.refresh_sessions_list();
			self.review_drill_outcomes.clear();
			self.selected_review_id = None;
			self.active_modal = None;
			self.active_page = ActivePage::Chat;
			window.focus(&self.root_focus, cx);
			cx.notify();
		}
	}

	fn adjust_grace_ms(&mut self, delta: i32, cx: &mut Context<Self>) {
		if self.settings.turn_mode == TurnModeConfig::HandsFree {
			self.settings.silence_grace_ms =
				(self.settings.silence_grace_ms as i32 + delta).clamp(600, 4000) as u32;
			self.apply_settings(cx);
		}
	}

	fn start_new_session(&mut self, window: &mut Window, cx: &mut Context<Self>) {
		self.confirm_delete_session_id = None;
		self.cancel_course_recording();
		self.cancel_mic_test_recording();
		if self.turns.is_empty()
			&& self.streaming_assistant.is_none()
			&& self.mission.custom_title.is_none()
		{
			self.rebuild_scenario_mission();
			self.refresh_sessions_list();
			self.return_to_chat_page(window, cx);
			return;
		}
		if self.orchestrator.start_new_session().is_ok() {
			self.reset_session_view_state();
			self.rebuild_scenario_mission();
			self.refresh_due_review_counts();
			self.review_drill_outcomes.clear();
			self.selected_review_id = None;
			self.refresh_sessions_list();
			self.return_to_chat_page(window, cx);
		}
	}

	fn activate_material_topic(
		&mut self,
		card: &MaterialCard,
		window: &mut Window,
		cx: &mut Context<Self>,
	) {
		self.confirm_delete_session_id = None;
		let scenario = format!(
			"Warmup topic '{}': {}. Encourage using collocations: {}",
			card.title,
			card.discussion_prompt,
			card.collocations.join(", ")
		);
		if self.orchestrator.start_new_session().is_ok() {
			self.orchestrator.set_scenario(scenario);
			self.reset_session_view_state();
			self.mission = SessionMission::for_warmup(card, self.settings.mission_target_turns);
			self.sync_mission_context();
			self.refresh_due_review_counts();
			self.review_drill_outcomes.clear();
			self.selected_review_id = None;
			self.refresh_sessions_list();
		}
		self.active_modal = None;
		self.active_page = ActivePage::Chat;
		window.focus(&self.root_focus, cx);
		self.status_banner = SharedString::from(i18n::fmt_topic_active_status(
			self.locale(),
			&card.title,
		));
		cx.notify();
	}

	fn play_slice_for_turn(
		&mut self,
		turn_id: TurnId,
		span: Option<(Millis, Millis)>,
		cx: &mut Context<Self>,
	) {
		if let Some(turn) = self.turns.iter().find(|t| t.turn_id == turn_id)
			&& let Some(rel) = turn.audio_rel_path.as_deref()
		{
			let locale = self.locale();
			match self.orchestrator.play_turn_audio_slice(rel, span) {
				Ok(()) => {
					self.audio_owner = AudioPlaybackOwner::StudentReplay(turn_id);
					self.status_banner = SharedString::from(match span {
						Some((s, e)) => i18n::fmt_replay_slice(locale, s.0, e.0),
						None => i18n::strings(locale).status_replaying_turn.to_string(),
					});
				}
				Err(err) => {
					self.status_banner = SharedString::from(i18n::fmt_audio_replay_error(
						locale,
						&err.to_string(),
					));
				}
			}
			cx.notify();
		}
	}

	fn render_titlebar(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();
		let ready_dot = if self.engines_ready {
			StatusTone::Good.colors().dot
		} else {
			StatusTone::Warn.colors().dot
		};

		let drag_strip = div()
			.id("window-drag")
			.flex_1()
			.min_w(px(0.0))
			.h_full()
			.pl_3()
			.flex()
			.items_center()
			.gap_2()
			.child(
				img(Arc::clone(&APP_ICON))
					.size(px(22.0))
					.rounded_full()
					.flex_shrink_0(),
			)
			.child(
				div()
					.text_sm()
					.font_weight(FontWeight::SEMIBOLD)
					.text_color(theme::text_primary())
					.whitespace_nowrap()
					.child(s.app_title),
			)
			.child(
				div()
					.text_xs()
					.text_color(theme::text_muted())
					.whitespace_nowrap()
					.child(format!("v{}", update::CURRENT_VERSION)),
			)
			.child(
				div()
					.w(px(7.0))
					.h(px(7.0))
					.rounded_full()
					.bg(ready_dot)
					.flex_shrink_0(),
			)
			.when(cfg!(windows), |area| {
				area.block_mouse_except_scroll()
					.window_control_area(WindowControlArea::Drag)
			});

		let update_pill = match &self.app_update {
			AppUpdateState::Available(r) => Some((
				i18n::fmt_update_available(locale, &r.version),
				StatusTone::Primary,
			)),
			AppUpdateState::ReadyToRestart(st) => Some((
				i18n::fmt_update_ready(locale, &st.version),
				StatusTone::Good,
			)),
			_ => None,
		};

		let mut bar = div()
			.w_full()
			.h(px(40.0))
			.flex_shrink_0()
			.bg(theme::bg_rail())
			.border_b_1()
			.border_color(theme::border_subtle())
			.flex()
			.items_center()
			.child(drag_strip);

		{
			let needs_setup = self.bootstrap_inventory.needs_core_setup;
			let (tone, pill_label): (StatusTone, SharedString) = if needs_setup {
				if let BootstrapUiState::Downloading(prog) = &self.bootstrap_state {
					let pct = progress_percent(
						prog.overall_downloaded_bytes,
						prog.overall_total_bytes,
					);
					(
						StatusTone::Info,
						SharedString::from(i18n::fmt_bootstrap_group_pct(locale, pct)),
					)
				} else {
					(StatusTone::Warn, SharedString::from(s.setup_titlebar_pill))
				}
			} else if self.engines_ready {
				(
					StatusTone::Good,
					SharedString::from(self.runtime_info.active_summary.clone()),
				)
			} else {
				(
					StatusTone::Info,
					SharedString::from(self.runtime_info.active_summary.clone()),
				)
			};
			let c = tone.colors();
			bar = bar.child(
				div()
					.id("btn-titlebar-runtime")
					.mr_2()
					.px(px(10.0))
					.py(px(3.0))
					.rounded_full()
					.bg(c.bg)
					.border_1()
					.border_color(c.border)
					.text_xs()
					.font_weight(FontWeight::MEDIUM)
					.text_color(c.fg)
					.flex()
					.items_center()
					.gap(px(6.0))
					.flex_shrink_0()
					.cursor_pointer()
					.hover(move |st| st.border_color(c.fg))
					.on_click(cx.listener(move |view, _, window, cx| {
						if view.bootstrap_inventory.needs_core_setup {
							view.open_setup_page(window, cx);
						} else {
							view.open_settings_page(Some(SettingsCategory::General), window, cx);
						}
					}))
					.child(div().w(px(6.0)).h(px(6.0)).rounded_full().bg(c.dot))
					.child(pill_label),
			);
		}

		if let Some((label, tone)) = update_pill {
			let c = tone.colors();
			bar = bar.child(
				div()
					.id("btn-titlebar-update")
					.mr_2()
					.px(px(10.0))
					.py(px(3.0))
					.rounded_full()
					.bg(c.bg)
					.border_1()
					.border_color(c.border)
					.text_xs()
					.font_weight(FontWeight::MEDIUM)
					.text_color(c.fg)
					.flex()
					.items_center()
					.gap(px(6.0))
					.flex_shrink_0()
					.cursor_pointer()
					.hover(move |st| st.border_color(c.fg))
					.on_click(cx.listener(|view, _, window, cx| {
						view.open_settings_page(Some(SettingsCategory::Updates), window, cx);
					}))
					.child(div().w(px(6.0)).h(px(6.0)).rounded_full().bg(c.dot))
					.child(label),
			);
		}

		bar.when(cfg!(windows), |el| {
			el.child(render_window_caption_controls(window.is_maximized()))
		})
		.into_any_element()
	}

	fn render_left_sidebar(&self, cx: &mut Context<Self>) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();
		let active_id = self.orchestrator.active_session_id();
		let today = chrono::Local::now().date_naive();
		let grouped = sidebar::group_sessions(&self.past_sessions, today);

		let review_tone = if self.all_due_review_count > 0 {
			StatusTone::Primary
		} else {
			StatusTone::Neutral
		};
		let accent_short = match self.settings.target_accent {
			TargetAccent::GeneralAmerican => s.accent_us_short,
			TargetAccent::BritishRp => s.accent_uk_short,
		};

		let mut sessions_scroll = div()
			.id("sidebar-sessions-scroll")
			.flex_1()
			.min_h(px(0.0))
			.w_full()
			.overflow_y_scroll()
			.px_2()
			.py_2()
			.flex()
			.flex_col()
			.gap_3();

		if grouped.is_empty() {
			sessions_scroll = sessions_scroll.child(
				div()
					.px_3()
					.py_4()
					.text_xs()
					.text_color(theme::text_muted())
					.child(s.sidebar_no_sessions),
			);
		} else {
			let mut row_idx = 0usize;
			let bad_colors = StatusTone::Bad.colors();

			for (bucket, items) in grouped {
				let bucket_label = match bucket {
					TimeBucket::Today => s.sidebar_bucket_today,
					TimeBucket::Yesterday => s.sidebar_bucket_yesterday,
					TimeBucket::Last7Days => s.sidebar_bucket_last_7_days,
					TimeBucket::Earlier => s.sidebar_bucket_earlier,
				};

				let mut group_col = div().w_full().flex().flex_col().gap(px(2.0)).child(
					div()
						.px_2()
						.pt_1()
						.pb(px(2.0))
						.child(section_label(bucket_label)),
				);

				for summary in items {
					let row = sidebar::format_session_row(
						summary,
						locale,
						s.sidebar_empty_chat,
						s.sidebar_warmup_tag,
					);
					let sid = row.session_id;
					let is_active = self.active_page == ActivePage::Chat && sid == active_id;
					let is_confirming = self.confirm_delete_session_id == Some(sid);
					let meta = i18n::fmt_sidebar_session_meta(
						locale,
						&row.scenario_label,
						row.user_turn_count,
					);
					let si = row_idx;
					row_idx += 1;

					if is_confirming {
						group_col = group_col.child(
							div()
								.id(SharedString::from(format!("sidebar-session-confirm-{si}")))
								.w_full()
								.px_2()
								.py_2()
								.rounded_lg()
								.bg(theme::bg_elevated())
								.border_1()
								.border_color(bad_colors.border)
								.flex()
								.flex_col()
								.gap_2()
								.child(
									div()
										.text_xs()
										.font_weight(FontWeight::MEDIUM)
										.text_color(theme::text_primary())
										.overflow_hidden()
										.whitespace_nowrap()
										.text_ellipsis()
										.child(row.title),
								)
								.child(
									div()
										.w_full()
										.flex()
										.items_center()
										.gap(px(6.0))
										.child(
											div()
												.id(SharedString::from(format!(
													"sidebar-confirm-del-{si}"
												)))
												.px_2()
												.py(px(3.0))
												.rounded_md()
												.bg(bad_colors.bg)
												.border_1()
												.border_color(bad_colors.border)
												.text_xs()
												.font_weight(FontWeight::MEDIUM)
												.text_color(bad_colors.fg)
												.cursor_pointer()
												.hover(move |st| st.border_color(bad_colors.fg))
												.on_click(cx.listener(move |view, _, window, cx| {
													view.delete_past_session(sid, window, cx);
												}))
												.child(s.sidebar_confirm_delete),
										)
										.child(
											div()
												.id(SharedString::from(format!(
													"sidebar-cancel-del-{si}"
												)))
												.px_2()
												.py(px(3.0))
												.rounded_md()
												.text_xs()
												.font_weight(FontWeight::MEDIUM)
												.text_color(theme::text_secondary())
												.cursor_pointer()
												.hover(|st| {
													st.bg(theme::bg_hover())
														.text_color(theme::text_primary())
												})
												.on_click(cx.listener(|view, _, _, cx| {
													view.confirm_delete_session_id = None;
													cx.notify();
												}))
												.child(s.sessions_cancel_clear_btn),
										),
								),
						);
						continue;
					}

					let group_name = SharedString::from(format!("session-item-{si}"));
					let del_btn = div()
						.id(SharedString::from(format!("sidebar-session-del-{si}")))
						.flex_shrink_0()
						.w(px(22.0))
						.h(px(22.0))
						.rounded_md()
						.flex()
						.items_center()
						.justify_center()
						.text_xs()
						.text_color(theme::text_muted())
						.opacity(0.0)
						.group_hover(group_name.clone(), |st| st.opacity(1.0))
						.hover(move |st| st.bg(theme::bg_hover()).text_color(bad_colors.fg))
						.cursor_pointer()
						.on_mouse_down(MouseButton::Left, |_, _, cx| {
							cx.stop_propagation();
						})
						.on_click(cx.listener(move |view, _, _, cx| {
							cx.stop_propagation();
							view.confirm_delete_session_id = Some(sid);
							cx.notify();
						}))
						.child("×");

					group_col = group_col.child(
						div()
							.id(SharedString::from(format!("sidebar-session-{si}")))
							.group(group_name)
							.relative()
							.w_full()
							.pl(px(10.0))
							.pr(px(6.0))
							.py(px(7.0))
							.rounded_lg()
							.cursor_pointer()
							.flex()
							.items_center()
							.justify_between()
							.gap_1()
							.when(is_active, |el| el.bg(theme::bg_elevated()))
							.when(!is_active, |el| el.hover(|st| st.bg(theme::bg_hover())))
							.on_click(cx.listener(move |view, _, window, cx| {
								view.load_past_session(sid, window, cx);
							}))
							.when(is_active, |el| {
								el.child(
									div()
										.absolute()
										.left(px(0.0))
										.top(px(6.0))
										.bottom(px(6.0))
										.w(px(2.5))
										.rounded_full()
										.bg(theme::primary()),
								)
							})
							.child(
								div()
									.flex_1()
									.min_w(px(0.0))
									.flex()
									.flex_col()
									.gap(px(2.0))
									.child(
										div()
											.text_sm()
											.font_weight(if is_active {
												FontWeight::MEDIUM
											} else {
												FontWeight::NORMAL
											})
											.text_color(if is_active {
												theme::text_primary()
											} else {
												theme::text_secondary()
											})
											.overflow_hidden()
											.whitespace_nowrap()
											.text_ellipsis()
											.child(row.title),
									)
									.child(
										div()
											.text_xs()
											.text_color(theme::text_muted())
											.overflow_hidden()
											.whitespace_nowrap()
											.text_ellipsis()
											.child(meta),
									),
							)
							.child(del_btn),
					);
				}

				sessions_scroll = sessions_scroll.child(group_col);
			}
		}

		let audio_dot_color = if self.has_audio_hw {
			StatusTone::Good.colors().dot
		} else {
			StatusTone::Warn.colors().dot
		};
		let audio_label_color = if self.has_audio_hw {
			theme::text_muted()
		} else {
			StatusTone::Warn.colors().fg
		};

		div()
			.w(px(248.0))
			.flex_shrink_0()
			.h_full()
			.bg(theme::bg_rail())
			.border_r_1()
			.border_color(theme::border_subtle())
			.flex()
			.flex_col()
			.child(
				div()
					.w_full()
					.px_3()
					.pt_3()
					.pb_3()
					.border_b_1()
					.border_color(theme::border_subtle())
					.flex()
					.flex_col()
					.gap_2()
					.child(
						action_button(
							"btn-new-session",
							s.new_mission_btn,
							ButtonVariant::Tonal,
							true,
							cx.listener(|view, _, window, cx| {
								view.start_new_session(window, cx);
							}),
						)
						.w_full(),
					)
					.child(
						div()
							.w_full()
							.flex()
							.flex_col()
							.gap(px(2.0))
							.child({
								let (course_passed, course_total) = track_completion_stats(
									self.course.accent,
									&self.course.progress,
								);
								let course_tone = if course_total > 0 && course_passed == course_total {
									StatusTone::Good
								} else if course_passed > 0 {
									StatusTone::Primary
								} else {
									StatusTone::Neutral
								};
								sidebar_nav_item(
									"nav-accent-course",
									s.nav_accent_course,
									Some((
										SharedString::from(format!("{course_passed}/{course_total}")),
										course_tone,
									)),
									None,
									self.active_page == ActivePage::Course
										&& self.active_modal.is_none(),
									cx.listener(|view, _, window, cx| {
										view.open_course_page(window, cx);
									}),
								)
							})
							.child(sidebar_nav_item(
								"nav-due-reviews",
								s.nav_due_reviews,
								Some((
									SharedString::from(self.all_due_review_count.to_string()),
									review_tone,
								)),
								None,
								self.active_modal == Some(ActiveModal::DueReviews),
								cx.listener(|view, _, window, cx| {
									view.open_due_reviews_modal(true, window, cx);
								}),
							))
							.child(sidebar_nav_item(
								"nav-fluency-sprint",
								s.nav_fluency_sprint,
								None,
								None,
								self.active_modal == Some(ActiveModal::FluencySprint),
								cx.listener(|view, _, window, cx| {
									view.open_modal(ActiveModal::FluencySprint, window, cx);
								}),
							))
							.child(sidebar_nav_item(
								"nav-warmup",
								s.nav_warmup,
								None,
								None,
								self.active_modal == Some(ActiveModal::WarmupMaterials),
								cx.listener(|view, _, window, cx| {
									view.open_modal(ActiveModal::WarmupMaterials, window, cx);
								}),
							)),
					),
			)
			.child(sessions_scroll)
			.child(
				div()
					.w_full()
					.px_3()
					.py_2()
					.border_t_1()
					.border_color(theme::border_subtle())
					.child(sidebar_nav_item(
						"nav-settings",
						s.nav_settings,
						None,
						Some("Ctrl+,"),
						matches!(self.active_page, ActivePage::Settings(_))
							&& self.active_modal.is_none(),
						cx.listener(|view, _, window, cx| {
							view.open_settings_page(None, window, cx);
						}),
					)),
			)
			.child(
				div()
					.w_full()
					.px_4()
					.py(px(10.0))
					.border_t_1()
					.border_color(theme::border_subtle())
					.flex()
					.items_center()
					.justify_between()
					.gap_2()
					.child(
						div()
							.id("footer-audio-status")
							.flex()
							.items_center()
							.gap(px(6.0))
							.min_w(px(0.0))
							.overflow_hidden()
							.cursor_pointer()
							.on_click(cx.listener(|view, _, window, cx| {
								view.open_settings_page(
									Some(SettingsCategory::Recording),
									window,
									cx,
								);
							}))
							.child(
								div()
									.w(px(6.0))
									.h(px(6.0))
									.flex_shrink_0()
									.rounded_full()
									.bg(audio_dot_color),
							)
							.child(
								div()
									.text_xs()
									.text_color(audio_label_color)
									.whitespace_nowrap()
									.overflow_hidden()
									.text_ellipsis()
									.child(self.audio_hw_label.clone()),
							),
					)
					.child(
						div()
							.id("footer-accent-pill")
							.flex_shrink_0()
							.px_2()
							.py(px(2.0))
							.rounded_full()
							.bg(theme::bg_elevated())
							.border_1()
							.border_color(theme::border_subtle())
							.text_xs()
							.font_weight(FontWeight::MEDIUM)
							.text_color(theme::text_secondary())
							.cursor_pointer()
							.hover(|st| {
								st.border_color(theme::border_strong())
									.text_color(theme::text_primary())
							})
							.on_click(cx.listener(|view, _, window, cx| {
								view.open_settings_page(
									Some(SettingsCategory::VoiceAndAccent),
									window,
									cx,
								);
							}))
							.child(accent_short),
					),
			)
			.into_any_element()
	}

	fn render_inline_waveform(&self) -> AnyElement {
		let bar_color = if self.review_listening
			|| self.mic_test.is_recording
			|| self
				.pronunciation_guide
				.as_ref()
				.is_some_and(|g| g.is_listening)
		{
			theme::wave_active()
		} else {
			match self.turn_state {
				TurnState::Listening => theme::wave_active(),
				TurnState::AssistantSpeaking => theme::wave_assistant(),
				TurnState::AssistantThinking | TurnState::FinalizingUserTurn => {
					theme::wave_thinking()
				}
				TurnState::Idle => theme::wave_idle(),
			}
		};

		let mut row = div()
			.w(px(110.0))
			.h(px(22.0))
			.flex_shrink_0()
			.flex()
			.items_center()
			.justify_between()
			.gap(px(2.0));

		let bar_count = 24usize;
		let len = self.waveform.len();
		for i in 0..bar_count {
			let v = if len == 0 {
				0.0
			} else {
				let idx = (i * len) / bar_count;
				self.waveform[idx.min(len - 1)]
			};
			let height = (v * 85.0).clamp(3.0, 20.0);
			row = row.child(div().w(px(2.5)).h(px(height)).rounded_full().bg(bar_color));
		}

		row.into_any_element()
	}

	fn render_focused_practice_dock(
		&self,
		dock: FocusedPracticeDock,
		cx: &mut Context<Self>,
	) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();
		let dock_turn_id = dock.turn_id;
		let is_listening = self.turn_state == TurnState::Listening;
		let is_scoring = self.turn_state == TurnState::FinalizingUserTurn;
		let is_interactive_mic =
			self.engines_ready && !is_scoring && self.settings.turn_mode != TurnModeConfig::HandsFree;

		let listen_tag = SharedString::from("practice-dock-listen");
		let slow_tag = SharedString::from("practice-dock-slow");
		let chorus_tag = SharedString::from("practice-dock-chorus");
		let listen_active = self.is_demo_tag_active(listen_tag.as_ref());
		let slow_active = self.is_demo_tag_active(slow_tag.as_ref());
		let chorus_active = self.is_demo_tag_active(chorus_tag.as_ref());
		let sentence_normal = dock.sentence.clone();
		let sentence_slow = dock.sentence.clone();
		let sentence_chorus = dock.sentence.clone();
		let backchain_steps = build_backchain_steps(&dock.sentence);

		let top_row = div()
			.w_full()
			.flex()
			.flex_wrap()
			.items_center()
			.justify_between()
			.gap_2()
			.child(
				div()
					.flex()
					.flex_wrap()
					.items_center()
					.gap_2()
					.child(status_pill(s.practice_dock_badge, StatusTone::Primary, true))
					.child(
						div()
							.bg(theme::bg_panel())
							.rounded_lg()
							.p(px(2.0))
							.flex()
							.items_center()
							.gap(px(2.0))
							.child(segmented_tab(
								"dock-tgt-grammar",
								s.tab_grammar,
								dock.target_kind == 0,
								cx.listener(|view, _, _, cx| {
									view.switch_practice_dock_target(0, cx);
								}),
							))
							.child(segmented_tab(
								"dock-tgt-casual",
								s.tab_casual,
								dock.target_kind == 1,
								cx.listener(|view, _, _, cx| {
									view.switch_practice_dock_target(1, cx);
								}),
							))
							.child(segmented_tab(
								"dock-tgt-workplace",
								s.tab_workplace,
								dock.target_kind == 2,
								cx.listener(|view, _, _, cx| {
									view.switch_practice_dock_target(2, cx);
								}),
							)),
					),
			)
			.child(action_button(
				"btn-practice-dock-back",
				s.practice_dock_back_btn,
				ButtonVariant::Ghost,
				true,
				cx.listener(|view, _, _, cx| {
					view.close_practice_dock(cx);
				}),
			));

		let mut target_block = div()
			.w_full()
			.min_w(px(0.0))
			.flex()
			.flex_col()
			.gap_2()
			.child(
				div()
					.pl_3()
					.border_l_2()
					.border_color(theme::primary())
					.text_lg()
					.line_height(relative(1.55))
					.font_weight(FontWeight::MEDIUM)
					.text_color(theme::text_primary())
					.child(format!("\"{}\"", dock.sentence)),
			);

		if let Some(card) = self.cards_by_turn.get(&dock_turn_id) {
			let weak_words: Vec<_> = card
				.words
				.iter()
				.enumerate()
				.filter(|(_, w)| w.traffic_light != TrafficLight::Green)
				.take(6)
				.collect();
			if !weak_words.is_empty() {
				let mut chips = div().w_full().flex().flex_wrap().items_center().gap(px(6.0));
				for (wi, w) in weak_words {
					chips = chips.child(self.render_word_pill(
						SharedString::from(format!("dock-weak-word-{wi}")),
						dock_turn_id,
						w,
						cx,
					));
				}
				target_block = target_block.child(chips);
			}
		}

		let mic_colors = if is_listening {
			StatusTone::Bad.colors()
		} else {
			StatusTone::Good.colors()
		};
		let mic_label = if !self.engines_ready {
			s.ptt_loading
		} else {
			match (self.settings.turn_mode, is_listening) {
				(TurnModeConfig::ToggleToTalk, false) => s.practice_dock_tap_speak,
				(TurnModeConfig::ToggleToTalk, true) => s.practice_dock_tap_stop,
				(TurnModeConfig::PushToTalk, false) => s.practice_dock_hold_speak,
				(TurnModeConfig::PushToTalk, true) => s.ptt_listening,
				(TurnModeConfig::HandsFree, false) => s.hf_auto_listening_btn,
				(TurnModeConfig::HandsFree, true) => s.hf_recording_btn,
			}
		};

		let mic_btn = div()
			.id("btn-practice-dock-mic")
			.px_4()
			.py(px(6.0))
			.rounded_full()
			.bg(mic_colors.bg)
			.border_1()
			.border_color(mic_colors.border)
			.text_color(mic_colors.fg)
			.text_sm()
			.font_weight(FontWeight::SEMIBOLD)
			.flex()
			.items_center()
			.gap(px(6.0))
			.flex_shrink_0()
			.when(is_interactive_mic, |el| {
				el.cursor_pointer()
					.hover(move |st| st.border_color(mic_colors.fg))
			})
			.when(!self.engines_ready || is_scoring, |el| el.opacity(0.42))
			.on_mouse_down(
				MouseButton::Left,
				cx.listener(|view, _, window, cx| {
					window.focus(&view.root_focus, cx);
					view.on_primary_mic_press(cx);
				}),
			)
			.on_mouse_up(
				MouseButton::Left,
				cx.listener(|view, _, _, cx| {
					view.on_primary_mic_release(cx);
				}),
			)
			.on_mouse_up_out(
				MouseButton::Left,
				cx.listener(|view, _, _, cx| {
					view.on_primary_mic_release(cx);
				}),
			)
			.child(
				div()
					.w(px(7.0))
					.h(px(7.0))
					.rounded_full()
					.bg(mic_colors.dot),
			)
			.child(mic_label);

		let mut action_bar = div()
			.w_full()
			.flex()
			.flex_wrap()
			.items_center()
			.gap_2()
			.child(action_button(
				listen_tag.clone(),
				if listen_active {
					s.stop_short_btn
				} else {
					s.practice_dock_listen_btn
				},
				if listen_active {
					ButtonVariant::Tinted(StatusTone::Bad)
				} else {
					ButtonVariant::Tonal
				},
				listen_active || self.engines_ready,
				cx.listener(move |view, _, _, cx| {
					if !view.is_demo_tag_active(listen_tag.as_ref()) {
						view.advance_turn_stage(dock_turn_id, LearningStageEvent::ListenedNative);
					}
					view.toggle_demo_speech(
						listen_tag.clone(),
						sentence_normal.clone(),
						Some(1.0),
						cx,
					);
				}),
			))
			.child(action_button(
				slow_tag.clone(),
				if slow_active {
					s.stop_short_btn
				} else {
					s.practice_dock_slow_btn
				},
				if slow_active {
					ButtonVariant::Tinted(StatusTone::Bad)
				} else {
					ButtonVariant::Subtle
				},
				slow_active || self.engines_ready,
				cx.listener(move |view, _, _, cx| {
					if !view.is_demo_tag_active(slow_tag.as_ref()) {
						view.advance_turn_stage(dock_turn_id, LearningStageEvent::ListenedNative);
					}
					view.toggle_demo_speech(
						slow_tag.clone(),
						sentence_slow.clone(),
						Some(0.75),
						cx,
					);
				}),
			))
			.child(action_button(
				chorus_tag.clone(),
				if chorus_active {
					s.stop_short_btn
				} else {
					s.dock_chorus_btn
				},
				if chorus_active {
					ButtonVariant::Tinted(StatusTone::Bad)
				} else {
					ButtonVariant::Subtle
				},
				chorus_active || self.engines_ready,
				cx.listener(move |view, _, _, cx| {
					if !view.is_demo_tag_active(chorus_tag.as_ref()) {
						view.advance_turn_stage(dock_turn_id, LearningStageEvent::ListenedNative);
					}
					let repeated = format!("{sentence_chorus} {sentence_chorus}");
					view.toggle_demo_speech(chorus_tag.clone(), repeated, Some(0.85), cx);
				}),
			))
			.child(mic_btn);

		if is_listening {
			action_bar = action_bar.child(self.render_inline_waveform());
			if self.settings.turn_mode == TurnModeConfig::ToggleToTalk {
				action_bar = action_bar.child(action_button(
					"btn-practice-dock-cancel-rec",
					s.cancel_esc,
					ButtonVariant::Ghost,
					true,
					cx.listener(|view, _, _, cx| {
						view.orchestrator.on_cancel_listening();
						view.turn_state = view.orchestrator.turn_state();
						view.status_banner =
							SharedString::from(view.strings().status_recording_cancelled);
						cx.notify();
					}),
				));
			}
		}

		let mut card = div()
			.id("practice-dock-card")
			.w_full()
			.max_w(px(1080.0))
			.mx_auto()
			.overflow_hidden()
			.p_4()
			.rounded_2xl()
			.bg(theme::bg_card())
			.border_1()
			.border_color(theme::primary_container_border())
			.flex()
			.flex_col()
			.gap_3()
			.child(top_row)
			.child(target_block)
			.child(action_bar);

		if !backchain_steps.is_empty() {
			let mut chain_row = div().w_full().flex().flex_wrap().items_center().gap(px(6.0));
			for (bi, step_text) in backchain_steps.into_iter().enumerate() {
				let step_tag = SharedString::from(format!("dock-backchain-{bi}"));
				let active = self.is_demo_tag_active(step_tag.as_ref());
				let label = format!("{}. {}", bi + 1, step_text);
				let speak_text = step_text;
				chain_row = chain_row.child(action_button(
					step_tag.clone(),
					label,
					if active {
						ButtonVariant::Tinted(StatusTone::Primary)
					} else {
						ButtonVariant::Subtle
					},
					active || self.engines_ready,
					cx.listener(move |view, _, _, cx| {
						view.toggle_demo_speech(
							step_tag.clone(),
							speak_text.clone(),
							Some(0.90),
							cx,
						);
					}),
				));
			}
			card = card.child(
				div()
					.w_full()
					.pt_2()
					.border_t_1()
					.border_color(theme::border_subtle())
					.flex()
					.flex_col()
					.gap(px(6.0))
					.child(section_label(s.dock_backchain_label))
					.child(chain_row),
			);
		}

		if is_scoring {
			card = card.child(
				div()
					.w_full()
					.px_3()
					.py_2()
					.rounded_lg()
					.bg(theme::bg_panel())
					.border_1()
					.border_color(theme::border_subtle())
					.text_xs()
					.text_color(theme::text_secondary())
					.child(s.practice_dock_scoring),
			);
		} else if let Some(outcome) = &dock.latest_outcome {
			let delta_pct = (outcome.after_score - outcome.before_score) * 100.0;
			let score_tone = if delta_pct >= 0.0 || outcome.after_score >= 0.80 {
				StatusTone::Good
			} else {
				StatusTone::Warn
			};

			let mut result_box = div()
				.w_full()
				.p_3()
				.rounded_xl()
				.bg(theme::bg_panel())
				.border_1()
				.border_color(theme::border_subtle())
				.flex()
				.flex_col()
				.gap_2()
				.child(
					div()
						.w_full()
						.flex()
						.flex_wrap()
						.items_center()
						.justify_between()
						.gap_2()
						.child(
							div()
								.flex()
								.flex_wrap()
								.items_center()
								.gap_2()
								.child(status_pill(
									i18n::fmt_retry_result(
										locale,
										outcome.before_score * 100.0,
										outcome.after_score * 100.0,
										delta_pct,
									),
									score_tone,
									true,
								))
								.child(
									div()
										.text_xs()
										.text_color(theme::text_secondary())
										.child(i18n::fmt_heard_text(
											locale,
											&outcome.observed_text,
										)),
								),
						)
						.child(
							div()
								.flex()
								.items_center()
								.gap_2()
								.flex_shrink_0()
								.child(action_button(
									"btn-practice-dock-mastered",
									s.practice_dock_mastered_btn,
									ButtonVariant::Tinted(StatusTone::Good),
									true,
									cx.listener(|view, _, _, cx| {
										view.complete_practice_dock_mastered(cx);
									}),
								))
								.child(action_button(
									"btn-practice-dock-done-back",
									s.practice_dock_back_btn,
									ButtonVariant::Ghost,
									true,
									cx.listener(|view, _, _, cx| {
										view.close_practice_dock(cx);
									}),
								)),
						),
				);

			if !outcome.words.is_empty() {
				let mut word_pills = div().w_full().flex().flex_wrap().gap(px(6.0));
				for (wi, w) in outcome.words.iter().enumerate() {
					word_pills = word_pills.child(self.render_scored_word_pill(
						SharedString::from(format!("dock-scored-word-{wi}")),
						w,
						None,
						cx,
					));
				}
				result_box = result_box.child(word_pills);
			}

			card = card.child(result_box);
		}

		div()
			.w_full()
			.min_w(px(0.0))
			.flex_shrink_0()
			.px_6()
			.pb_4()
			.pt_2()
			.flex()
			.flex_col()
			.gap(px(6.0))
			.child(card)
			.child(
				div()
					.w_full()
					.max_w(px(1080.0))
					.mx_auto()
					.px_2()
					.overflow_hidden()
					.whitespace_nowrap()
					.text_ellipsis()
					.text_xs()
					.text_color(theme::text_muted())
					.child(self.status_banner.clone()),
			)
			.into_any_element()
	}

	fn render_floating_composer(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
		if let Some(dock) = self.practice_dock.clone() {
			return self.render_focused_practice_dock(dock, cx);
		}
		let s = self.strings();
		let is_focused = self.composer_focus.is_focused(window);
		let is_empty = self.composer.is_empty();
		let can_send = self.engines_ready && !self.composer.text().trim().is_empty();
		let is_listening = self.turn_state == TurnState::Listening;
		let is_ai_active = matches!(
			self.turn_state,
			TurnState::AssistantThinking | TurnState::AssistantSpeaking
		);

		let input_display: AnyElement = if is_empty && !is_focused {
			div()
				.w_full()
				.min_w(px(0.0))
				.text_base()
				.line_height(relative(1.6))
				.text_color(theme::text_muted())
				.child(s.composer_placeholder)
				.into_any_element()
		} else {
			let before = self.composer.before_cursor().to_string();
			let after = self.composer.after_cursor().to_string();
			let mut line = div()
				.w_full()
				.min_w(px(0.0))
				.flex()
				.flex_wrap()
				.items_center()
				.text_base()
				.line_height(relative(1.6))
				.text_color(theme::text_primary());
			if !before.is_empty() {
				line = line.child(before);
			}
			if is_focused {
				line = line.child(
					div()
						.w(px(2.0))
						.h(px(18.0))
						.mx(px(1.0))
						.bg(theme::primary()),
				);
			}
			if !after.is_empty() {
				line = line.child(after);
			} else if is_empty && is_focused {
				line = line.child(
					div()
						.text_base()
						.text_color(theme::text_muted())
						.child(s.composer_placeholder_focused),
				);
			}
			line.into_any_element()
		};

		let ptt_colors = if is_listening {
			StatusTone::Bad.colors()
		} else {
			StatusTone::Good.colors()
		};
		let is_interactive_mic =
			self.engines_ready && self.settings.turn_mode != TurnModeConfig::HandsFree;
		let mic_label = if !self.engines_ready {
			s.ptt_loading
		} else {
			match (self.settings.turn_mode, is_listening) {
				(TurnModeConfig::ToggleToTalk, false) => s.toggle_click_to_speak,
				(TurnModeConfig::ToggleToTalk, true) => s.toggle_listening_tap_send,
				(TurnModeConfig::PushToTalk, false) => s.ptt_hold_to_speak,
				(TurnModeConfig::PushToTalk, true) => s.ptt_listening,
				(TurnModeConfig::HandsFree, false) => s.hf_auto_listening_btn,
				(TurnModeConfig::HandsFree, true) => s.hf_recording_btn,
			}
		};

		let mut left_actions = div()
			.flex()
			.items_center()
			.gap_2()
			.child(
				div()
					.id("btn-hold-ptt")
					.px_3()
					.py(px(6.0))
					.rounded_full()
					.bg(ptt_colors.bg)
					.border_1()
					.border_color(ptt_colors.border)
					.text_color(ptt_colors.fg)
					.flex()
					.items_center()
					.gap(px(6.0))
					.when(is_interactive_mic, |el| {
						el.cursor_pointer()
							.hover(move |st| st.border_color(ptt_colors.fg))
					})
					.when(!self.engines_ready, |el| el.opacity(0.42))
					.text_xs()
					.font_weight(FontWeight::MEDIUM)
					.on_mouse_down(
						MouseButton::Left,
						cx.listener(|view, _, window, cx| {
							window.focus(&view.root_focus, cx);
							view.on_primary_mic_press(cx);
						}),
					)
					.on_mouse_up(
						MouseButton::Left,
						cx.listener(|view, _, _, cx| {
							view.on_primary_mic_release(cx);
						}),
					)
					.on_mouse_up_out(
						MouseButton::Left,
						cx.listener(|view, _, _, cx| {
							view.on_primary_mic_release(cx);
						}),
					)
					.child(
						div()
							.w(px(6.0))
							.h(px(6.0))
							.rounded_full()
							.bg(ptt_colors.dot),
					)
					.child(mic_label),
			)
			.child(self.render_inline_waveform());

		if is_listening && self.settings.turn_mode == TurnModeConfig::ToggleToTalk {
			left_actions = left_actions.child(action_button(
				"btn-cancel-recording",
				s.cancel_esc,
				ButtonVariant::Ghost,
				true,
				cx.listener(|view, _, _, cx| {
					view.orchestrator.on_cancel_listening();
					view.turn_state = view.orchestrator.turn_state();
					view.status_banner =
						SharedString::from(view.strings().status_recording_cancelled);
					cx.notify();
				}),
			));
		}

		if is_ai_active {
			left_actions = left_actions.child(action_button(
				"btn-barge-in",
				s.stop_ai_btn,
				ButtonVariant::Tinted(StatusTone::Bad),
				true,
				cx.listener(|view, _, _, cx| {
					view.orchestrator.trigger_barge_in();
					view.audio_owner = AudioPlaybackOwner::None;
					view.turn_state = view.orchestrator.turn_state();
					cx.notify();
				}),
			));
		} else if self.is_demo_playing {
			left_actions = left_actions.child(action_button(
				"btn-stop-demo",
				s.stop_demo_btn,
				ButtonVariant::Tinted(StatusTone::Bad),
				true,
				cx.listener(|view, _, _, cx| {
					view.stop_demo_playback(cx);
				}),
			));
		}

		if self.mission.is_technical_interview() {
			left_actions = left_actions.child(action_button(
				"btn-composer-scratchpad",
				s.scratchpad_toggle_btn,
				if self.scratchpad_open {
					ButtonVariant::Tonal
				} else {
					ButtonVariant::Subtle
				},
				true,
				cx.listener(|view, _, window, cx| {
					view.scratchpad_open = !view.scratchpad_open;
					if view.scratchpad_open {
						window.focus(&view.scratchpad_focus, cx);
					} else {
						window.focus(&view.root_focus, cx);
					}
					cx.notify();
				}),
			));
		}

		div()
			.w_full()
			.min_w(px(0.0))
			.flex_shrink_0()
			.px_6()
			.pb_4()
			.pt_2()
			.flex()
			.flex_col()
			.gap(px(6.0))
			.child(
				div()
					.id("composer-card")
					.w_full()
					.max_w(px(1080.0))
					.mx_auto()
					.overflow_hidden()
					.rounded_2xl()
					.bg(theme::bg_card())
					.border_1()
					.border_color(if is_focused {
						theme::border_focus()
					} else {
						theme::border_default()
					})
					.flex()
					.flex_col()
					.child(
						div()
							.id("composer-input-area")
							.track_focus(&self.composer_focus)
							.w_full()
							.min_w(px(0.0))
							.min_h(px(64.0))
							.px_5()
							.pt_3()
							.pb_2()
							.cursor_text()
							.on_mouse_down(
								MouseButton::Left,
								cx.listener(|view, _, window, cx| {
									window.focus(&view.composer_focus, cx);
									cx.notify();
								}),
							)
							.child(input_display),
					)
					.child(
						div()
							.w_full()
							.min_w(px(0.0))
							.px_3()
							.pb_3()
							.pt_2()
							.flex()
							.flex_wrap()
							.items_center()
							.justify_between()
							.gap_3()
							.child(left_actions)
							.child(
								div()
									.flex()
									.items_center()
									.gap_3()
									.child(
										div()
											.text_xs()
											.text_color(theme::text_muted())
											.child(s.enter_hint),
									)
									.child(action_button(
										"btn-send-text",
										s.send_btn,
										ButtonVariant::Primary,
										can_send,
										cx.listener(|view, _, _, cx| {
											view.submit_composer(cx);
										}),
									)),
							),
					),
			)
			.child(
				div()
					.w_full()
					.max_w(px(1080.0))
					.mx_auto()
					.px_2()
					.overflow_hidden()
					.whitespace_nowrap()
					.text_ellipsis()
					.text_xs()
					.text_color(theme::text_muted())
					.child(self.status_banner.clone()),
			)
			.into_any_element()
	}

	fn render_leetcode_studio(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();
		let is_focused = self.leetcode_input_focus.is_focused(window);
		let is_empty = self.leetcode_input.is_empty();
		let active_problem = self
			.mission
			.leetcode_problem
			.as_ref()
			.unwrap_or(&self.leetcode_problem);

		let input_display: AnyElement = if is_empty && !is_focused {
			div()
				.flex_1()
				.min_w(px(0.0))
				.text_sm()
				.line_height(relative(1.5))
				.text_color(theme::text_muted())
				.child(s.leetcode_input_placeholder)
				.into_any_element()
		} else {
			let before = self.leetcode_input.before_cursor().to_string();
			let after = self.leetcode_input.after_cursor().to_string();
			let mut line = div()
				.flex_1()
				.min_w(px(0.0))
				.flex()
				.flex_wrap()
				.items_center()
				.text_sm()
				.line_height(relative(1.5))
				.text_color(theme::text_primary());
			if !before.is_empty() {
				line = line.child(before);
			}
			if is_focused {
				line = line.child(
					div()
						.w(px(2.0))
						.h(px(16.0))
						.mx(px(1.0))
						.bg(theme::primary()),
				);
			}
			if !after.is_empty() {
				line = line.child(after);
			} else if is_empty && is_focused {
				line = line.child(
					div()
						.text_sm()
						.text_color(theme::text_muted())
						.child(s.leetcode_input_placeholder),
				);
			}
			line.into_any_element()
		};

		let mut input_box = div()
			.id("leetcode-problem-input")
			.track_focus(&self.leetcode_input_focus)
			.flex_1()
			.min_w(px(220.0))
			.min_h(px(36.0))
			.px_3()
			.py(px(6.0))
			.rounded_lg()
			.bg(theme::bg_card())
			.border_1()
			.border_color(if is_focused {
				theme::border_focus()
			} else {
				theme::border_default()
			})
			.cursor_text()
			.flex()
			.items_center()
			.justify_between()
			.gap_2()
			.on_mouse_down(
				MouseButton::Left,
				cx.listener(|view, _, window, cx| {
					window.focus(&view.leetcode_input_focus, cx);
					cx.notify();
				}),
			)
			.child(input_display);

		if !is_empty {
			input_box = input_box.child(
				div()
					.id("leetcode-input-clear")
					.px(px(6.0))
					.py(px(2.0))
					.rounded_md()
					.text_xs()
					.text_color(theme::text_muted())
					.cursor_pointer()
					.hover(|st| st.bg(theme::bg_hover()).text_color(theme::text_primary()))
					.on_mouse_down(MouseButton::Left, |_, _, cx| {
						cx.stop_propagation();
					})
					.on_click(cx.listener(|view, _, window, cx| {
						cx.stop_propagation();
						view.leetcode_input.clear();
						window.focus(&view.leetcode_input_focus, cx);
						cx.notify();
					}))
					.child("×"),
			);
		}

		let input_section = div()
			.w_full()
			.min_w(px(0.0))
			.flex()
			.flex_col()
			.gap(px(6.0))
			.child(section_label(s.leetcode_input_label))
			.child(
				div()
					.w_full()
					.min_w(px(0.0))
					.flex()
					.flex_wrap()
					.items_center()
					.gap_2()
					.child(input_box)
					.child(action_button(
						"btn-leetcode-apply",
						s.leetcode_apply_btn,
						ButtonVariant::Primary,
						true,
						cx.listener(|view, _, window, cx| {
							view.apply_leetcode_input(window, cx);
						}),
					))
					.child(action_button(
						"btn-leetcode-random",
						s.leetcode_random_btn,
						ButtonVariant::Tonal,
						true,
						cx.listener(|view, _, _, cx| {
							view.pick_random_leetcode(cx);
						}),
					)),
			);

		let mut style_pills = div().flex().flex_wrap().items_center().gap(px(6.0));
		for style in LeetCodeInterviewStyle::ALL {
			style_pills = style_pills.child(option_pill(
				SharedString::from(format!("lc-style-{}", style.slug())),
				style.label(locale),
				self.leetcode_style == style,
				cx.listener(move |view, _, _, cx| view.set_leetcode_style(style, cx)),
			));
		}

		let style_section = div()
			.w_full()
			.min_w(px(0.0))
			.flex()
			.flex_col()
			.gap(px(6.0))
			.child(
				div()
					.w_full()
					.flex()
					.flex_wrap()
					.items_center()
					.justify_between()
					.gap_2()
					.child(section_label(s.leetcode_style_label))
					.child(style_pills),
			)
			.child(
				div()
					.text_xs()
					.line_height(relative(1.5))
					.text_color(theme::text_muted())
					.child(self.leetcode_style.description(locale)),
			);

		let mut diff_filters = div()
			.flex()
			.flex_wrap()
			.items_center()
			.gap(px(6.0))
			.child(option_pill(
				"lc-diff-all",
				s.leetcode_filter_all,
				self.leetcode_difficulty_filter.is_none(),
				cx.listener(|view, _, _, cx| view.set_leetcode_difficulty_filter(None, cx)),
			));
		for diff in LeetCodeDifficulty::ALL {
			diff_filters = diff_filters.child(option_pill(
				SharedString::from(format!("lc-diff-{}", diff.slug())),
				diff.label(locale),
				self.leetcode_difficulty_filter == Some(diff),
				cx.listener(move |view, _, _, cx| {
					view.set_leetcode_difficulty_filter(Some(diff), cx);
				}),
			));
		}

		let mut curated_pills = div()
			.w_full()
			.min_w(px(0.0))
			.flex()
			.flex_wrap()
			.items_center()
			.gap(px(6.0));
		for (idx, spec) in CURATED_LEETCODE_PROBLEMS.iter().enumerate() {
			if let Some(filter) = self.leetcode_difficulty_filter
				&& spec.difficulty != filter
			{
				continue;
			}
			let active = active_problem.curated_index == Some(idx);
			curated_pills = curated_pills.child(option_pill(
				SharedString::from(format!("lc-curated-{}", spec.number)),
				SharedString::from(format!("#{} {}", spec.number, spec.title)),
				active,
				cx.listener(move |view, _, _, cx| {
					view.apply_leetcode_problem(problem_from_spec(spec, idx), true, cx);
				}),
			));
		}

		let curated_section = div()
			.w_full()
			.min_w(px(0.0))
			.flex()
			.flex_col()
			.gap_2()
			.child(
				div()
					.w_full()
					.flex()
					.flex_wrap()
					.items_center()
					.justify_between()
					.gap_2()
					.child(section_label(s.leetcode_curated_label))
					.child(diff_filters),
			)
			.child(curated_pills);

		let controls_panel = div()
			.w_full()
			.min_w(px(0.0))
			.p_4()
			.rounded_xl()
			.bg(theme::bg_panel())
			.border_1()
			.border_color(theme::border_subtle())
			.flex()
			.flex_col()
			.gap_3()
			.child(input_section)
			.child(style_section)
			.child(curated_section);

		let mut meta_pills = div()
			.flex()
			.flex_wrap()
			.items_center()
			.gap(px(6.0))
			.child(status_pill(
				if active_problem.is_curated {
					s.leetcode_curated_badge
				} else {
					s.leetcode_custom_badge
				},
				if active_problem.is_curated {
					StatusTone::Primary
				} else {
					StatusTone::Warn
				},
				false,
			));
		if let Some(diff) = active_problem.difficulty {
			let tone = match diff {
				LeetCodeDifficulty::Easy => StatusTone::Good,
				LeetCodeDifficulty::Medium => StatusTone::Warn,
				LeetCodeDifficulty::Hard => StatusTone::Bad,
			};
			meta_pills = meta_pills.child(status_pill(diff.label(locale), tone, true));
		}
		if let Some(pattern) = active_problem.pattern {
			meta_pills = meta_pills.child(status_pill(
				pattern.label(locale),
				StatusTone::Neutral,
				false,
			));
		}

		let mut roadmap_pills = div().flex().flex_wrap().items_center().gap(px(6.0));
		for stage in LEETCODE_INTERVIEW_STAGES {
			roadmap_pills = roadmap_pills.child(status_pill(
				stage.get(locale),
				StatusTone::Neutral,
				false,
			));
		}

		let problem_card = div()
			.w_full()
			.min_w(px(0.0))
			.p_4()
			.rounded_xl()
			.bg(theme::bg_panel())
			.border_1()
			.border_color(theme::primary_container_border())
			.flex()
			.flex_col()
			.gap_3()
			.child(
				div()
					.w_full()
					.flex()
					.flex_wrap()
					.items_center()
					.justify_between()
					.gap_2()
					.child(
						div()
							.text_xl()
							.font_weight(FontWeight::SEMIBOLD)
							.text_color(theme::text_primary())
							.child(active_problem.display_label()),
					)
					.child(meta_pills),
			)
			.child(
				div()
					.w_full()
					.min_w(px(0.0))
					.flex()
					.flex_col()
					.gap(px(4.0))
					.child(section_label(s.leetcode_statement_label))
					.child(
						div()
							.text_sm()
							.line_height(relative(1.6))
							.text_color(theme::text_primary())
							.child(active_problem.spoken_statement.clone()),
					),
			)
			.child(
				div()
					.w_full()
					.min_w(px(0.0))
					.flex()
					.flex_col()
					.gap(px(6.0))
					.child(section_label(s.leetcode_roadmap_label))
					.child(roadmap_pills),
			);

		div()
			.w_full()
			.min_w(px(0.0))
			.flex()
			.flex_col()
			.gap_3()
			.child(controls_panel)
			.child(problem_card)
			.into_any_element()
	}

	fn render_sysdesign_studio(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();
		let is_focused = self.sysdesign_input_focus.is_focused(window);
		let is_empty = self.sysdesign_input.is_empty();
		let active_problem = self
			.mission
			.system_design_problem
			.as_ref()
			.unwrap_or(&self.sysdesign_problem);

		let input_display: AnyElement = if is_empty && !is_focused {
			div()
				.flex_1()
				.min_w(px(0.0))
				.text_sm()
				.line_height(relative(1.5))
				.text_color(theme::text_muted())
				.child(s.sysdesign_input_placeholder)
				.into_any_element()
		} else {
			let before = self.sysdesign_input.before_cursor().to_string();
			let after = self.sysdesign_input.after_cursor().to_string();
			let mut line = div()
				.flex_1()
				.min_w(px(0.0))
				.flex()
				.flex_wrap()
				.items_center()
				.text_sm()
				.line_height(relative(1.5))
				.text_color(theme::text_primary());
			if !before.is_empty() {
				line = line.child(before);
			}
			if is_focused {
				line = line.child(
					div()
						.w(px(2.0))
						.h(px(16.0))
						.mx(px(1.0))
						.bg(theme::primary()),
				);
			}
			if !after.is_empty() {
				line = line.child(after);
			} else if is_empty && is_focused {
				line = line.child(
					div()
						.text_sm()
						.text_color(theme::text_muted())
						.child(s.sysdesign_input_placeholder),
				);
			}
			line.into_any_element()
		};

		let mut input_box = div()
			.id("sysdesign-problem-input")
			.track_focus(&self.sysdesign_input_focus)
			.flex_1()
			.min_w(px(220.0))
			.min_h(px(36.0))
			.px_3()
			.py(px(6.0))
			.rounded_lg()
			.bg(theme::bg_card())
			.border_1()
			.border_color(if is_focused {
				theme::border_focus()
			} else {
				theme::border_default()
			})
			.cursor_text()
			.flex()
			.items_center()
			.justify_between()
			.gap_2()
			.on_mouse_down(
				MouseButton::Left,
				cx.listener(|view, _, window, cx| {
					window.focus(&view.sysdesign_input_focus, cx);
					cx.notify();
				}),
			)
			.child(input_display);

		if !is_empty {
			input_box = input_box.child(
				div()
					.id("sysdesign-input-clear")
					.px(px(6.0))
					.py(px(2.0))
					.rounded_md()
					.text_xs()
					.text_color(theme::text_muted())
					.cursor_pointer()
					.hover(|st| st.bg(theme::bg_hover()).text_color(theme::text_primary()))
					.on_mouse_down(MouseButton::Left, |_, _, cx| {
						cx.stop_propagation();
					})
					.on_click(cx.listener(|view, _, window, cx| {
						cx.stop_propagation();
						view.sysdesign_input.clear();
						window.focus(&view.sysdesign_input_focus, cx);
						cx.notify();
					}))
					.child("×"),
			);
		}

		let input_section = div()
			.w_full()
			.min_w(px(0.0))
			.flex()
			.flex_col()
			.gap(px(6.0))
			.child(section_label(s.sysdesign_input_label))
			.child(
				div()
					.w_full()
					.min_w(px(0.0))
					.flex()
					.flex_wrap()
					.items_center()
					.gap_2()
					.child(input_box)
					.child(action_button(
						"btn-sysdesign-apply",
						s.sysdesign_apply_btn,
						ButtonVariant::Primary,
						true,
						cx.listener(|view, _, window, cx| {
							view.apply_sysdesign_input(window, cx);
						}),
					))
					.child(action_button(
						"btn-sysdesign-random",
						s.sysdesign_random_btn,
						ButtonVariant::Tonal,
						true,
						cx.listener(|view, _, _, cx| {
							view.pick_random_sysdesign(cx);
						}),
					)),
			);

		let mut level_pills = div().flex().flex_wrap().items_center().gap(px(6.0));
		for level in SystemDesignLevel::ALL {
			level_pills = level_pills.child(option_pill(
				SharedString::from(format!("sd-level-{}", level.slug())),
				level.label(locale),
				self.sysdesign_level == level,
				cx.listener(move |view, _, _, cx| view.set_sysdesign_level(level, cx)),
			));
		}

		let level_section = div()
			.w_full()
			.min_w(px(0.0))
			.flex()
			.flex_col()
			.gap(px(6.0))
			.child(
				div()
					.w_full()
					.flex()
					.flex_wrap()
					.items_center()
					.justify_between()
					.gap_2()
					.child(section_label(s.sysdesign_level_label))
					.child(level_pills),
			)
			.child(
				div()
					.text_xs()
					.line_height(relative(1.5))
					.text_color(theme::text_muted())
					.child(self.sysdesign_level.description(locale)),
			);

		let mut curated_pills = div()
			.w_full()
			.min_w(px(0.0))
			.flex()
			.flex_wrap()
			.items_center()
			.gap(px(6.0));
		for (idx, spec) in CURATED_SYSTEM_DESIGN_PROBLEMS.iter().enumerate() {
			let active = active_problem.curated_index == Some(idx);
			curated_pills = curated_pills.child(option_pill(
				SharedString::from(format!("sd-curated-{}", spec.id)),
				spec.title,
				active,
				cx.listener(move |view, _, _, cx| {
					view.apply_sysdesign_problem(system_design_from_spec(spec, idx), true, cx);
				}),
			));
		}

		let curated_section = div()
			.w_full()
			.min_w(px(0.0))
			.flex()
			.flex_col()
			.gap_2()
			.child(section_label(s.sysdesign_curated_label))
			.child(curated_pills);

		let controls_panel = div()
			.w_full()
			.min_w(px(0.0))
			.p_4()
			.rounded_xl()
			.bg(theme::bg_panel())
			.border_1()
			.border_color(theme::border_subtle())
			.flex()
			.flex_col()
			.gap_3()
			.child(input_section)
			.child(level_section)
			.child(curated_section);

		let mut meta_pills = div()
			.flex()
			.flex_wrap()
			.items_center()
			.gap(px(6.0))
			.child(status_pill(
				if active_problem.is_curated {
					s.sysdesign_curated_badge
				} else {
					s.sysdesign_custom_badge
				},
				if active_problem.is_curated {
					StatusTone::Primary
				} else {
					StatusTone::Warn
				},
				false,
			));
		let active_level = active_problem
			.recommended_level
			.unwrap_or(self.sysdesign_level);
		let level_tone = match active_level {
			SystemDesignLevel::Mid => StatusTone::Good,
			SystemDesignLevel::Senior => StatusTone::Warn,
			SystemDesignLevel::Staff => StatusTone::Bad,
		};
		meta_pills = meta_pills.child(status_pill(active_level.label(locale), level_tone, true));
		if let Some(domain) = active_problem.domain {
			meta_pills = meta_pills.child(status_pill(
				domain.label(locale),
				StatusTone::Neutral,
				false,
			));
		}

		let mut roadmap_pills = div().flex().flex_wrap().items_center().gap(px(6.0));
		for stage in SYSTEM_DESIGN_INTERVIEW_STAGES {
			roadmap_pills = roadmap_pills.child(status_pill(
				stage.get(locale),
				StatusTone::Neutral,
				false,
			));
		}

		let problem_card = div()
			.w_full()
			.min_w(px(0.0))
			.p_4()
			.rounded_xl()
			.bg(theme::bg_panel())
			.border_1()
			.border_color(theme::primary_container_border())
			.flex()
			.flex_col()
			.gap_3()
			.child(
				div()
					.w_full()
					.flex()
					.flex_wrap()
					.items_center()
					.justify_between()
					.gap_2()
					.child(
						div()
							.text_xl()
							.font_weight(FontWeight::SEMIBOLD)
							.text_color(theme::text_primary())
							.child(active_problem.display_label()),
					)
					.child(meta_pills),
			)
			.child(
				div()
					.w_full()
					.min_w(px(0.0))
					.flex()
					.flex_col()
					.gap(px(4.0))
					.child(section_label(s.sysdesign_statement_label))
					.child(
						div()
							.text_sm()
							.line_height(relative(1.6))
							.text_color(theme::text_primary())
							.child(active_problem.spoken_statement.clone()),
					),
			)
			.child(
				div()
					.w_full()
					.min_w(px(0.0))
					.flex()
					.flex_col()
					.gap(px(6.0))
					.child(section_label(s.sysdesign_roadmap_label))
					.child(roadmap_pills),
			);

		div()
			.w_full()
			.min_w(px(0.0))
			.flex()
			.flex_col()
			.gap_3()
			.child(controls_panel)
			.child(problem_card)
			.into_any_element()
	}

	fn render_custom_roleplay_studio(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();
		let is_focused = self.custom_prompt_focus.is_focused(window);
		let is_empty = self.custom_prompt_input.is_empty();

		let input_display: AnyElement = if is_empty && !is_focused {
			div()
				.flex_1()
				.min_w(px(0.0))
				.text_sm()
				.line_height(relative(1.5))
				.text_color(theme::text_muted())
				.child(s.custom_roleplay_placeholder)
				.into_any_element()
		} else {
			let before = self.custom_prompt_input.before_cursor().to_string();
			let after = self.custom_prompt_input.after_cursor().to_string();
			let mut line = div()
				.flex_1()
				.min_w(px(0.0))
				.flex()
				.flex_wrap()
				.items_center()
				.text_sm()
				.line_height(relative(1.5))
				.text_color(theme::text_primary());
			if !before.is_empty() {
				line = line.child(before);
			}
			if is_focused {
				line = line.child(
					div()
						.w(px(2.0))
						.h(px(16.0))
						.mx(px(1.0))
						.bg(theme::primary()),
				);
			}
			if !after.is_empty() {
				line = line.child(after);
			} else if is_empty && is_focused {
				line = line.child(
					div()
						.text_sm()
						.text_color(theme::text_muted())
						.child(s.custom_roleplay_placeholder),
				);
			}
			line.into_any_element()
		};

		let mut input_box = div()
			.id("custom-roleplay-input")
			.track_focus(&self.custom_prompt_focus)
			.flex_1()
			.min_w(px(220.0))
			.min_h(px(36.0))
			.px_3()
			.py(px(6.0))
			.rounded_lg()
			.bg(theme::bg_card())
			.border_1()
			.border_color(if is_focused {
				theme::border_focus()
			} else {
				theme::border_default()
			})
			.cursor_text()
			.flex()
			.items_center()
			.justify_between()
			.gap_2()
			.on_mouse_down(
				MouseButton::Left,
				cx.listener(|view, _, window, cx| {
					window.focus(&view.custom_prompt_focus, cx);
					cx.notify();
				}),
			)
			.child(input_display);

		if !is_empty {
			input_box = input_box.child(
				div()
					.id("custom-roleplay-clear")
					.px(px(6.0))
					.py(px(2.0))
					.rounded_md()
					.text_xs()
					.text_color(theme::text_muted())
					.cursor_pointer()
					.hover(|st| st.bg(theme::bg_hover()).text_color(theme::text_primary()))
					.on_mouse_down(MouseButton::Left, |_, _, cx| {
						cx.stop_propagation();
					})
					.on_click(cx.listener(|view, _, window, cx| {
						cx.stop_propagation();
						view.custom_prompt_input.clear();
						window.focus(&view.custom_prompt_focus, cx);
						cx.notify();
					}))
					.child("×"),
			);
		}

		let mut preset_pills = div()
			.w_full()
			.min_w(px(0.0))
			.flex()
			.flex_wrap()
			.items_center()
			.gap(px(6.0));
		for (idx, preset) in CUSTOM_ROLEPLAY_PRESETS.iter().enumerate() {
			let label = preset.get(locale);
			let active = self.custom_prompt_input.text().trim() == label;
			preset_pills = preset_pills.child(option_pill(
				SharedString::from(format!("custom-preset-{idx}")),
				label,
				active,
				cx.listener(move |view, _, _, cx| {
					view.apply_custom_scenario_preset(label, cx);
				}),
			));
		}

		let controls_panel = div()
			.w_full()
			.min_w(px(0.0))
			.p_4()
			.rounded_xl()
			.bg(theme::bg_panel())
			.border_1()
			.border_color(theme::border_subtle())
			.flex()
			.flex_col()
			.gap_3()
			.child(
				div()
					.w_full()
					.min_w(px(0.0))
					.flex()
					.flex_col()
					.gap(px(6.0))
					.child(section_label(s.custom_roleplay_input_label))
					.child(
						div()
							.w_full()
							.min_w(px(0.0))
							.flex()
							.flex_wrap()
							.items_center()
							.gap_2()
							.child(input_box)
							.child(action_button(
								"btn-custom-generate",
								if self.custom_scenario_generating {
									s.custom_roleplay_generating_btn
								} else {
									s.custom_roleplay_generate_btn
								},
								ButtonVariant::Primary,
								!self.custom_scenario_generating,
								cx.listener(|view, _, window, cx| {
									view.trigger_generate_custom_scenario(window, cx);
								}),
							)),
					),
			)
			.child(
				div()
					.w_full()
					.min_w(px(0.0))
					.flex()
					.flex_col()
					.gap_2()
					.child(section_label(s.custom_roleplay_presets_label))
					.child(preset_pills),
			);

		let mut wrapper = div()
			.w_full()
			.min_w(px(0.0))
			.flex()
			.flex_col()
			.gap_3()
			.child(controls_panel);

		if let Some(custom) = &self.mission.custom_scenario {
			let mut header = div()
				.w_full()
				.flex()
				.flex_wrap()
				.items_center()
				.justify_between()
				.gap_2()
				.child(
					div()
						.text_xl()
						.font_weight(FontWeight::SEMIBOLD)
						.text_color(theme::text_primary())
						.child(custom.title.clone()),
				);
			if self.custom_scenario_generating {
				header = header.child(status_pill(
					s.custom_roleplay_generating_btn,
					StatusTone::Warn,
					true,
				));
			}

			let mut preview_card = div()
				.w_full()
				.min_w(px(0.0))
				.p_4()
				.rounded_xl()
				.bg(theme::bg_panel())
				.border_1()
				.border_color(theme::primary_container_border())
				.flex()
				.flex_col()
				.gap_2()
				.child(header);
			if !custom.scene_summary.trim().is_empty() {
				preview_card = preview_card
					.child(section_label(s.brief_context_label))
					.child(
						div()
							.text_sm()
							.line_height(relative(1.6))
							.text_color(theme::text_primary())
							.child(custom.scene_summary.clone()),
					);
			}
			wrapper = wrapper.child(preview_card);
		}

		wrapper.into_any_element()
	}

	fn render_mission_brief(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();
		let scenario_spec_opt = self.mission.scenario_id.map(scenario_spec);
		let active_sub = self.mission.active_sub_scenario();

		let mut scenario_pills = div().flex().flex_wrap().items_center().gap_2();
		for id in ScenarioId::ALL {
			let active = self.mission.scenario_id == Some(id);
			scenario_pills = scenario_pills.child(option_pill(
				SharedString::from(format!("brief-scenario-{}", id.slug())),
				scenario_spec(id).title.get(locale),
				active,
				cx.listener(move |view, _, _, cx| view.select_scenario(id, cx)),
			));
		}

		let accent_pills = div()
			.flex()
			.items_center()
			.gap(px(6.0))
			.child(option_pill(
				"brief-accent-us",
				s.accent_us_label,
				self.settings.target_accent == TargetAccent::GeneralAmerican,
				cx.listener(|view, _, _, cx| {
					view.set_target_accent(TargetAccent::GeneralAmerican, cx);
				}),
			))
			.child(option_pill(
				"brief-accent-uk",
				s.accent_uk_label,
				self.settings.target_accent == TargetAccent::BritishRp,
				cx.listener(|view, _, _, cx| {
					view.set_target_accent(TargetAccent::BritishRp, cx);
				}),
			));

		let brief_selectors = div()
			.w_full()
			.flex()
			.flex_wrap()
			.items_center()
			.justify_between()
			.gap_2()
			.child(scenario_pills)
			.child(accent_pills);

		let mut target_cards = div().w_full().min_w(px(0.0)).flex().flex_col().gap_2();
		for (ti, target) in self.mission.targets.iter().enumerate() {
			let speak_text = if target.example_sentence.trim().is_empty() {
				target.phrase.clone()
			} else {
				target.example_sentence.clone()
			};
			let mut title_row = div()
				.flex()
				.flex_wrap()
				.items_center()
				.gap_2()
				.min_w(px(0.0))
				.flex_1()
				.child(
					div()
						.text_sm()
						.font_weight(FontWeight::SEMIBOLD)
						.text_color(theme::text_primary())
						.child(target.phrase.clone()),
				);
			if target.is_fsrs_review {
				title_row = title_row.child(status_pill(
					s.fsrs_review_tag,
					StatusTone::Primary,
					false,
				));
			}

			let brief_tag = SharedString::from(format!("brief-listen-{ti}"));
			let brief_active = self.is_demo_tag_active(brief_tag.as_ref());
			let brief_tag_click = brief_tag.clone();

			let mut item_card = div()
				.w_full()
				.min_w(px(0.0))
				.p_3()
				.rounded_xl()
				.bg(theme::bg_panel())
				.border_1()
				.border_color(if target.is_fsrs_review {
					theme::primary_container_border()
				} else {
					theme::border_subtle()
				})
				.flex()
				.flex_col()
				.gap(px(4.0))
				.child(
					div()
						.w_full()
						.flex()
						.items_center()
						.justify_between()
						.gap_2()
						.child(title_row)
						.child(action_button(
							brief_tag,
							if brief_active {
								s.stop_short_btn
							} else {
								s.worked_example_listen
							},
							if brief_active {
								ButtonVariant::Tinted(StatusTone::Bad)
							} else {
								ButtonVariant::Ghost
							},
							brief_active || self.engines_ready,
							cx.listener(move |view, _, _, cx| {
								view.toggle_demo_speech(
									brief_tag_click.clone(),
									speak_text.clone(),
									None,
									cx,
								);
							}),
						)),
				);

			if !target.hint.trim().is_empty() {
				item_card = item_card.child(
					div()
						.text_xs()
						.line_height(relative(1.5))
						.text_color(theme::text_muted())
						.child(target.hint.clone()),
				);
			}
			if !target.example_sentence.trim().is_empty() {
				item_card = item_card.child(
					div()
						.text_sm()
						.line_height(relative(1.55))
						.text_color(theme::text_secondary())
						.child(format!("\"{}\"", target.example_sentence)),
				);
			}

			target_cards = target_cards.child(item_card);
		}

		let starter_for_btn = self.mission.starter_question.clone();

		let mut brief_card = div()
			.w_full()
			.min_w(px(0.0))
			.p_5()
			.rounded_2xl()
			.bg(theme::bg_card())
			.border_1()
			.border_color(theme::border_subtle())
			.flex()
			.flex_col()
			.gap_4()
			.child(
				div()
					.w_full()
					.flex()
					.flex_wrap()
					.items_center()
					.justify_between()
					.gap_2()
					.child(status_pill(s.mission_brief_badge, StatusTone::Primary, true))
					.child(
						div()
							.flex()
							.flex_wrap()
							.items_center()
							.gap_2()
							.child(option_pill(
								"brief-curveball-toggle",
								if self.curveballs_enabled {
									s.curveball_auto_on
								} else {
									s.curveball_auto_off
								},
								self.curveballs_enabled,
								cx.listener(|view, _, _, cx| {
									view.toggle_curveballs_enabled(cx);
								}),
							))
							.child(status_pill(
								i18n::fmt_mission_turns_option(
									locale,
									self.mission.effective_target_turns(),
								),
								StatusTone::Neutral,
								false,
							)),
					),
			)
			.child(brief_selectors);

		match self.mission.scenario_id {
			Some(ScenarioId::LeetCode) => {
				brief_card = brief_card.child(self.render_leetcode_studio(window, cx));
			}
			Some(ScenarioId::SystemDesign) => {
				brief_card = brief_card.child(self.render_sysdesign_studio(window, cx));
			}
			Some(ScenarioId::Custom) => {
				brief_card = brief_card.child(self.render_custom_roleplay_studio(window, cx));
			}
			_ => {
				if let Some(cat) = self.mission.scenario_id {
					let subs = sub_scenarios_for(cat);
					if !subs.is_empty() {
						let mut sub_pills = div()
							.w_full()
							.min_w(px(0.0))
							.flex()
							.flex_wrap()
							.items_center()
							.gap(px(6.0));
						for sub in subs {
							let is_active = self.mission.sub_scenario_id == Some(sub.id);
							sub_pills = sub_pills.child(option_pill(
								SharedString::from(format!("brief-sub-{}", sub.id)),
								sub.title.get(locale),
								is_active,
								cx.listener(move |view, _, _, cx| view.select_sub_scenario(sub, cx)),
							));
						}
						brief_card = brief_card.child(
							div()
								.w_full()
								.min_w(px(0.0))
								.p_3()
								.rounded_xl()
								.bg(theme::bg_panel())
								.border_1()
								.border_color(theme::border_subtle())
								.flex()
								.flex_col()
								.gap_2()
								.child(
									div()
										.w_full()
										.flex()
										.flex_wrap()
										.items_center()
										.justify_between()
										.gap_2()
										.child(section_label(s.brief_sub_scenario_label))
										.child(action_button(
											"brief-shuffle",
											s.brief_shuffle_btn,
											ButtonVariant::Tonal,
											true,
											cx.listener(|view, _, _, cx| {
												view.shuffle_sub_scenario(cx);
											}),
										)),
								)
								.child(sub_pills),
						);
					}
				}

				let subtitle_text = active_sub
					.map(|sub| sub.subtitle.get(locale))
					.or_else(|| scenario_spec_opt.map(|spec| spec.subtitle.get(locale)));
				let mut title_block = div()
					.w_full()
					.min_w(px(0.0))
					.flex()
					.flex_col()
					.gap_1()
					.child(
						div()
							.text_xl()
							.font_weight(FontWeight::SEMIBOLD)
							.text_color(theme::text_primary())
							.child(self.mission_title()),
					);
				if let Some(sub_text) = subtitle_text {
					title_block = title_block.child(
						div()
							.text_sm()
							.line_height(relative(1.6))
							.text_color(theme::text_secondary())
							.child(sub_text),
					);
				}
				brief_card = brief_card.child(title_block);

				let goal_text = active_sub
					.map(|sub| sub.mission_goal.get(locale))
					.or_else(|| scenario_spec_opt.map(|spec| spec.mission_goal.get(locale)));
				if let Some(goal) = goal_text {
					brief_card = brief_card.child(
						div()
							.w_full()
							.min_w(px(0.0))
							.p_3()
							.rounded_xl()
							.bg(theme::bg_panel())
							.border_1()
							.border_color(theme::border_subtle())
							.flex()
							.flex_col()
							.gap(px(4.0))
							.child(section_label(s.mission_goal_label))
							.child(
								div()
									.text_sm()
									.line_height(relative(1.6))
									.text_color(theme::text_primary())
									.child(goal),
							),
					);
				}
			}
		}

		if !self.mission.targets.is_empty() {
			brief_card = brief_card.child(
				div()
					.w_full()
					.min_w(px(0.0))
					.flex()
					.flex_col()
					.gap_2()
					.child(section_label(s.target_phrases_label))
					.child(target_cards),
			);
		}

		let begin_btn_label = match self.mission.scenario_id {
			Some(ScenarioId::LeetCode) => s.leetcode_begin_btn,
			Some(ScenarioId::SystemDesign) => s.sysdesign_begin_btn,
			Some(ScenarioId::Custom) => s.custom_roleplay_begin_btn,
			_ => s.begin_with_ai_btn,
		};
		let tip_body_label = match self.mission.scenario_id {
			Some(ScenarioId::LeetCode) => s.leetcode_tip_body,
			Some(ScenarioId::SystemDesign) => s.sysdesign_tip_body,
			Some(ScenarioId::Custom) => s.custom_roleplay_tip_body,
			_ => s.mission_tip_body,
		};

		brief_card
			.child(
				div()
					.w_full()
					.min_w(px(0.0))
					.p_4()
					.rounded_xl()
					.bg(theme::primary_container())
					.border_1()
					.border_color(theme::primary_container_border())
					.flex()
					.flex_col()
					.gap_3()
					.child(section_label(s.starter_prompt_label))
					.child(
						div()
							.text_base()
							.line_height(relative(1.6))
							.font_weight(FontWeight::MEDIUM)
							.text_color(theme::on_primary_container())
							.child(format!("\"{}\"", self.mission.starter_question)),
					)
					.child(
						div()
							.flex()
							.flex_wrap()
							.items_center()
							.gap_2()
							.child(action_button(
								"btn-begin-with-ai",
								begin_btn_label,
								ButtonVariant::Primary,
								true,
								cx.listener(move |view, _, window, cx| {
									window.focus(&view.root_focus, cx);
									view.orchestrator
										.start_mission_opening(starter_for_btn.clone());
									cx.notify();
								}),
							))
							.child(action_button(
								"hero-warmup",
								s.hero_warmup_btn,
								ButtonVariant::Subtle,
								true,
								cx.listener(|view, _, window, cx| {
									view.open_modal(ActiveModal::WarmupMaterials, window, cx);
								}),
							))
							.child(action_button(
								"hero-simulate",
								s.hero_simulate_btn,
								ButtonVariant::Ghost,
								self.engines_ready,
								cx.listener(|view, _, _, cx| {
									view.orchestrator.simulate_sample_turn();
									cx.notify();
								}),
							)),
					),
			)
			.child(
				div()
					.text_xs()
					.line_height(relative(1.55))
					.text_color(theme::text_muted())
					.child(tip_body_label),
			)
			.into_any_element()
	}

	fn render_active_targets_strip(&self, cx: &mut Context<Self>) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();
		let used = self.mission.used_target_count();
		let total = self.mission.targets.len();

		let mut pills = div()
			.flex_1()
			.min_w(px(0.0))
			.flex()
			.flex_wrap()
			.items_center()
			.gap(px(6.0));

		for (ti, target) in self.mission.targets.iter().enumerate() {
			let speak_text = if target.example_sentence.trim().is_empty() {
				target.phrase.clone()
			} else {
				target.example_sentence.clone()
			};
			let is_used = target.is_used();
			let (bg, border, fg, prefix) = if is_used {
				let c = StatusTone::Good.colors();
				(c.bg, c.border, c.fg, "✓")
			} else if target.is_fsrs_review {
				let c = StatusTone::Primary.colors();
				(c.bg, c.border, c.fg, "○")
			} else {
				(
					theme::bg_elevated(),
					theme::border_subtle(),
					theme::text_secondary(),
					"○",
				)
			};

			let target_tag = SharedString::from(format!("active-target-{ti}"));
			let target_tag_click = target_tag.clone();

			pills = pills.child(
				div()
					.id(target_tag)
					.px_2()
					.py(px(3.0))
					.rounded_full()
					.bg(bg)
					.border_1()
					.border_color(border)
					.text_color(fg)
					.text_xs()
					.font_weight(FontWeight::MEDIUM)
					.cursor_pointer()
					.hover(|st| st.border_color(theme::primary()))
					.on_click(cx.listener(move |view, _, _, cx| {
						view.toggle_demo_speech(
							target_tag_click.clone(),
							speak_text.clone(),
							None,
							cx,
						);
					}))
					.child(format!("{prefix} {}", target.phrase)),
			);
		}

		let mut strip_actions = div()
			.flex_shrink_0()
			.flex()
			.items_center()
			.gap(px(6.0))
			.child(action_button(
				"btn-throw-curveball",
				s.curveball_throw_btn,
				ButtonVariant::Tinted(StatusTone::Warn),
				true,
				cx.listener(|view, _, _, cx| {
					view.trigger_curveball(false, cx);
				}),
			));

		if self.mission.is_technical_interview() {
			strip_actions = strip_actions.child(action_button(
				"btn-targets-scratchpad",
				s.scratchpad_toggle_btn,
				if self.scratchpad_open {
					ButtonVariant::Tonal
				} else {
					ButtonVariant::Subtle
				},
				true,
				cx.listener(|view, _, window, cx| {
					view.scratchpad_open = !view.scratchpad_open;
					if view.scratchpad_open {
						window.focus(&view.scratchpad_focus, cx);
					} else {
						window.focus(&view.root_focus, cx);
					}
					cx.notify();
				}),
			));
		}

		div()
			.w_full()
			.min_w(px(0.0))
			.flex_shrink_0()
			.px_6()
			.py_2()
			.bg(theme::bg_panel())
			.border_b_1()
			.border_color(theme::border_subtle())
			.flex()
			.flex_wrap()
			.items_center()
			.gap_2()
			.child(
				div()
					.flex_shrink_0()
					.text_xs()
					.font_weight(FontWeight::MEDIUM)
					.text_color(theme::text_muted())
					.child(format!(
						"{} · {}",
						s.active_targets_strip_label,
						i18n::fmt_expressions_progress(locale, used, total)
					)),
			)
			.child(pills)
			.child(strip_actions)
			.into_any_element()
	}

	fn render_active_curveball_banner(&self) -> Option<AnyElement> {
		let cb = self.active_curveball?;
		let locale = self.locale();
		let s = self.strings();
		let c = StatusTone::Warn.colors();

		Some(
			div()
				.w_full()
				.min_w(px(0.0))
				.flex_shrink_0()
				.px_6()
				.py_2()
				.bg(c.bg)
				.border_b_1()
				.border_color(c.border)
				.flex()
				.flex_wrap()
				.items_center()
				.gap_2()
				.child(status_pill(s.curveball_active_badge, StatusTone::Warn, true))
				.child(
					div()
						.text_xs()
						.font_weight(FontWeight::SEMIBOLD)
						.text_color(c.fg)
						.child(cb.title.get(locale)),
				)
				.child(
					div()
						.flex_1()
						.min_w(px(160.0))
						.text_xs()
						.line_height(relative(1.45))
						.text_color(theme::text_secondary())
						.child(cb.hint.get(locale)),
				)
				.into_any_element(),
		)
	}

	fn render_interview_scratchpad(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
		let s = self.strings();
		let is_focused = self.scratchpad_focus.is_focused(window);
		let is_empty = self.scratchpad_input.is_empty();

		let text_display: AnyElement = if is_empty && !is_focused {
			div()
				.w_full()
				.min_w(px(0.0))
				.text_sm()
				.line_height(relative(1.55))
				.text_color(theme::text_muted())
				.child(s.scratchpad_placeholder)
				.into_any_element()
		} else {
			let before = self.scratchpad_input.before_cursor().to_string();
			let after = self.scratchpad_input.after_cursor().to_string();
			let before_lines: Vec<&str> = before.split('\n').collect();
			let after_lines: Vec<&str> = after.split('\n').collect();
			let mut container = div()
				.w_full()
				.min_w(px(0.0))
				.flex()
				.flex_col()
				.gap(px(2.0))
				.text_sm()
				.line_height(relative(1.55))
				.text_color(theme::text_primary());
			if before_lines.len() > 1 {
				for &line_text in &before_lines[..before_lines.len() - 1] {
					container = container.child(
						div()
							.w_full()
							.min_h(px(18.0))
							.child(line_text.to_string()),
					);
				}
			}
			let cursor_before = before_lines.last().copied().unwrap_or("");
			let cursor_after = after_lines.first().copied().unwrap_or("");
			let mut cursor_line = div()
				.w_full()
				.min_h(px(18.0))
				.flex()
				.flex_wrap()
				.items_center();
			if !cursor_before.is_empty() {
				cursor_line = cursor_line.child(cursor_before.to_string());
			}
			if is_focused {
				cursor_line = cursor_line.child(
					div()
						.w(px(2.0))
						.h(px(16.0))
						.mx(px(1.0))
						.bg(theme::primary()),
				);
			}
			if !cursor_after.is_empty() {
				cursor_line = cursor_line.child(cursor_after.to_string());
			} else if is_empty && is_focused {
				cursor_line = cursor_line.child(
					div()
						.text_sm()
						.text_color(theme::text_muted())
						.child(s.scratchpad_placeholder),
				);
			}
			container = container.child(cursor_line);
			if after_lines.len() > 1 {
				for &line_text in &after_lines[1..] {
					container = container.child(
						div()
							.w_full()
							.min_h(px(18.0))
							.child(line_text.to_string()),
					);
				}
			}
			container.into_any_element()
		};

		div()
			.w_full()
			.min_w(px(0.0))
			.flex_shrink_0()
			.px_6()
			.pt_2()
			.child(
				div()
					.w_full()
					.max_w(px(1080.0))
					.mx_auto()
					.p_3()
					.rounded_xl()
					.bg(theme::bg_panel())
					.border_1()
					.border_color(if is_focused {
						theme::border_focus()
					} else {
						theme::border_default()
					})
					.flex()
					.flex_col()
					.gap_2()
					.child(
						div()
							.w_full()
							.flex()
							.flex_wrap()
							.items_center()
							.justify_between()
							.gap_2()
							.child(section_label(s.scratchpad_title))
							.child(
								div()
									.flex()
									.items_center()
									.gap(px(6.0))
									.child(action_button(
										"btn-scratchpad-clear",
										s.scratchpad_clear_btn,
										ButtonVariant::Ghost,
										!is_empty,
										cx.listener(|view, _, window, cx| {
											view.scratchpad_input.clear();
											window.focus(&view.scratchpad_focus, cx);
											cx.notify();
										}),
									))
									.child(action_button(
										"btn-scratchpad-close",
										"×",
										ButtonVariant::Ghost,
										true,
										cx.listener(|view, _, window, cx| {
											view.scratchpad_open = false;
											window.focus(&view.root_focus, cx);
											cx.notify();
										}),
									)),
							),
					)
					.child(
						div()
							.id("interview-scratchpad-input")
							.track_focus(&self.scratchpad_focus)
							.w_full()
							.min_w(px(0.0))
							.min_h(px(72.0))
							.max_h(px(140.0))
							.overflow_y_scroll()
							.px_3()
							.py_2()
							.rounded_lg()
							.bg(theme::bg_card())
							.border_1()
							.border_color(if is_focused {
								theme::border_focus()
							} else {
								theme::border_subtle()
							})
							.cursor_text()
							.on_mouse_down(
								MouseButton::Left,
								cx.listener(|view, _, window, cx| {
									window.focus(&view.scratchpad_focus, cx);
									cx.notify();
								}),
							)
							.child(text_display),
					),
			)
			.into_any_element()
	}

	fn latest_teacher_turn_id(&self) -> Option<TurnId> {
		self.turns
			.iter()
			.rev()
			.find(|t| t.role == TurnRole::Assistant)
			.map(|t| t.turn_id)
	}

	fn current_speaking_target(&self, is_audio_playing: bool) -> SpeakingTarget {
		resolve_speaking_target(
			self.turn_state,
			self.streaming_assistant.is_some(),
			self.practice_dock.as_ref().map(|d| d.turn_id),
			self.audio_owner,
			is_audio_playing,
			self.latest_teacher_turn_id(),
		)
	}

	fn render_avatar(&self, role: AvatarRole, pose: AvatarPose, is_speaking: bool) -> AnyElement {
		let border_color: Hsla = if !is_speaking {
			transparent_black()
		} else {
			match role {
				AvatarRole::Teacher => theme::primary().into(),
				AvatarRole::Student => StatusTone::Good.colors().dot.into(),
			}
		};

		div()
			.size(px(52.0))
			.p(px(2.0))
			.rounded_full()
			.flex_shrink_0()
			.border_2()
			.border_color(border_color)
			.flex()
			.items_center()
			.justify_center()
			.child(img(avatar_image(role, pose)).size(px(48.0)).rounded_full())
			.into_any_element()
	}

	fn render_center_canvas(&self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();
		let speaking_target = self.current_speaking_target(self.orchestrator.is_audio_playing());
		let user_turns = self.user_turn_count();
		let eff_target = self.mission.effective_target_turns();
		let mission_complete = user_turns >= eff_target as usize;
		let progress_frac = if eff_target == 0 {
			0.0
		} else {
			(user_turns as f32 / eff_target as f32).clamp(0.0, 1.0)
		};

		let (turn_label, turn_tone) = match self.turn_state {
			TurnState::Listening => (s.turn_listening, StatusTone::Good),
			TurnState::AssistantSpeaking => (s.turn_speaking, StatusTone::Primary),
			TurnState::AssistantThinking | TurnState::FinalizingUserTurn => {
				(s.turn_thinking, StatusTone::Warn)
			}
			TurnState::Idle => (s.turn_ready, StatusTone::Neutral),
		};

		let is_mock = self.active_profile_name.as_ref() == "mock_dev";

		let mut column = div()
			.w_full()
			.max_w(px(1080.0))
			.mx_auto()
			.flex()
			.flex_col()
			.gap_5();

		if self.turns.is_empty() && self.streaming_assistant.is_none() {
			column = column.child(self.render_mission_brief(window, cx));
		}

		for (ti, turn) in self.turns.iter().enumerate() {
			if turn.role == TurnRole::User {
				let turn_id = turn.turn_id;
				let is_dock_turn = self
					.practice_dock
					.as_ref()
					.is_some_and(|d| d.turn_id == turn_id);
				let is_active = speaking_target == SpeakingTarget::StudentTurn(turn_id);
				let pose = self.avatar_animator.pose_for(is_active);
				let meta = if turn.duration_ms.0 > 0 {
					i18n::fmt_you_voice_meta(locale, turn.duration_ms.0 as f32 / 1000.0)
				} else {
					s.you_text_meta.to_string()
				};
				let mut bubble = div()
					.max_w(relative(0.86))
					.min_w(px(0.0))
					.px_5()
					.py(px(14.0))
					.rounded_2xl()
					.rounded_tr(px(4.0))
					.bg(theme::bg_card())
					.border_1()
					.border_color(if is_dock_turn || is_active {
						theme::primary()
					} else {
						theme::primary_container_border()
					})
					.flex()
					.flex_col()
					.gap(px(6.0))
					.child(
						div()
							.text_xs()
							.font_weight(FontWeight::MEDIUM)
							.text_color(theme::text_muted())
							.child(meta),
					)
					.child(
						div()
							.text_base()
							.line_height(relative(1.65))
							.text_color(theme::text_primary())
							.child(turn.fast_transcript.clone()),
					);

				if self.settings.guided_uptake
					&& let Some(card) = self.cards_by_turn.get(&turn_id)
				{
					match card.status {
						AnalysisStatus::Pending | AnalysisStatus::Running => {
							bubble = bubble.child(
								div()
									.w_full()
									.pt_2()
									.mt_1()
									.border_t_1()
									.border_color(theme::border_subtle())
									.text_xs()
									.text_color(theme::text_muted())
									.child(s.status_analyzing),
							);
						}
						AnalysisStatus::Failed => {
							bubble = bubble.child(
								div()
									.w_full()
									.pt_2()
									.mt_1()
									.border_t_1()
									.border_color(theme::border_subtle())
									.flex()
									.items_center()
									.justify_between()
									.gap_2()
									.child(
										div()
											.text_xs()
											.text_color(StatusTone::Bad.colors().fg)
											.child(s.status_failed),
									)
									.child(action_button(
										SharedString::from(format!("inline-details-failed-{ti}")),
										s.inline_details_btn,
										ButtonVariant::Ghost,
										true,
										cx.listener(move |view, _, _, cx| {
											view.selected_card_turn_id = Some(turn_id);
											view.coach_pane_visibility =
												CoachPaneVisibility::PinnedOpen;
											cx.notify();
										}),
									)),
							);
						}
						AnalysisStatus::Completed => {
							let stage = self.stage_for_turn(turn_id);
							let is_practiced = matches!(
								stage,
								TurnLearningStage::Drilled | TurnLearningStage::Mastered
							);
							let grammar_differs = !card.grammar_corrected.trim().is_empty()
								&& !card
									.grammar_corrected
									.trim()
									.eq_ignore_ascii_case(card.grammar_original.trim());
							let upgrade_line = if grammar_differs {
								Some((
									s.inline_upgrade_label,
									card.grammar_corrected.trim().to_string(),
								))
							} else if !card.native_casual.trim().is_empty() {
								Some((
									s.inline_natural_label,
									card.native_casual.trim().to_string(),
								))
							} else {
								None
							};
							let listen_sentence = upgrade_line
								.as_ref()
								.map(|(_, text)| text.clone())
								.or_else(|| Self::sentence_for_target_kind(card, 0));

							let mut footer = div()
								.w_full()
								.min_w(px(0.0))
								.pt_2()
								.mt_1()
								.border_t_1()
								.border_color(theme::border_subtle())
								.flex()
								.flex_col()
								.gap_2();

							if let Some((label, sentence)) = upgrade_line {
								footer = footer.child(
									div()
										.w_full()
										.min_w(px(0.0))
										.flex()
										.flex_wrap()
										.items_baseline()
										.gap_2()
										.child(
											div()
												.flex_shrink_0()
												.text_xs()
												.font_weight(FontWeight::SEMIBOLD)
												.text_color(theme::primary())
												.child(label),
										)
										.child(
											div()
												.flex_1()
												.min_w(px(120.0))
												.text_sm()
												.line_height(relative(1.55))
												.text_color(theme::text_primary())
												.child(sentence),
										),
								);
							}

							let weak_words: Vec<_> = card
								.words
								.iter()
								.enumerate()
								.filter(|(_, w)| w.traffic_light != TrafficLight::Green)
								.take(4)
								.collect();
							if !weak_words.is_empty() {
								let mut pills = div()
									.w_full()
									.min_w(px(0.0))
									.flex()
									.flex_wrap()
									.items_center()
									.gap(px(6.0));
								for (wi, w) in weak_words {
									pills = pills.child(self.render_word_pill(
										SharedString::from(format!("inline-weak-{ti}-{wi}")),
										turn_id,
										w,
										cx,
									));
								}
								footer = footer.child(pills);
							}

							let mut left_btns =
								div().flex().flex_wrap().items_center().gap_2();

							if let Some(speak_text) = listen_sentence {
								let listen_tag =
									SharedString::from(format!("inline-listen-{ti}"));
								let listen_active =
									self.is_demo_tag_active(listen_tag.as_ref());
								let listen_tag_click = listen_tag.clone();
								left_btns = left_btns.child(action_button(
									listen_tag,
									if listen_active {
										s.stop_short_btn
									} else {
										s.worked_example_listen
									},
									if listen_active {
										ButtonVariant::Tinted(StatusTone::Bad)
									} else {
										ButtonVariant::Ghost
									},
									listen_active || self.engines_ready,
									cx.listener(move |view, _, _, cx| {
										if !view.is_demo_tag_active(listen_tag_click.as_ref()) {
											view.advance_turn_stage(
												turn_id,
												LearningStageEvent::ListenedNative,
											);
										}
										view.toggle_demo_speech(
											listen_tag_click.clone(),
											speak_text.clone(),
											None,
											cx,
										);
									}),
								));
							}

							left_btns = left_btns
								.child(action_button(
									SharedString::from(format!("inline-practice-{ti}")),
									if is_practiced {
										s.inline_practice_again_btn
									} else {
										s.inline_practice_btn
									},
									if is_dock_turn {
										ButtonVariant::Primary
									} else if is_practiced {
										ButtonVariant::Subtle
									} else {
										ButtonVariant::Tonal
									},
									true,
									cx.listener(move |view, _, window, cx| {
										view.open_practice_dock(turn_id, None, true, window, cx);
									}),
								))
								.child(action_button(
									SharedString::from(format!("inline-details-{ti}")),
									s.inline_details_btn,
									ButtonVariant::Ghost,
									true,
									cx.listener(move |view, _, _, cx| {
										view.selected_card_turn_id = Some(turn_id);
										view.coach_pane_visibility =
											CoachPaneVisibility::PinnedOpen;
										cx.notify();
									}),
								));

							let mut action_row = div()
								.w_full()
								.flex()
								.flex_wrap()
								.items_center()
								.justify_between()
								.gap_2()
								.child(left_btns);

							if is_practiced {
								action_row = action_row.child(status_pill(
									s.inline_done_badge,
									StatusTone::Good,
									true,
								));
							}

							bubble = bubble.child(footer.child(action_row));
						}
					}
				}

				column = column.child(
					div()
						.w_full()
						.flex()
						.items_start()
						.justify_end()
						.gap_3()
						.child(bubble)
						.child(self.render_avatar(AvatarRole::Student, pose, is_active)),
				);
			} else {
				let turn_id = turn.turn_id;
				let is_active = speaking_target == SpeakingTarget::TeacherTurn(turn_id);
				let pose = self.avatar_animator.pose_for(is_active);
				let replay_tag = SharedString::from(format!("teacher-replay-{ti}"));
				let replay_active = self.is_demo_tag_active(replay_tag.as_ref());
				let replay_tag_click = replay_tag.clone();
				let replay_text = turn.fast_transcript.clone();
				let can_replay = replay_active
					|| (self.engines_ready
						&& !replay_text.trim().is_empty()
						&& self.streaming_assistant.is_none()
						&& self.turn_state != TurnState::AssistantSpeaking);

				column = column.child(
					div()
						.w_full()
						.flex()
						.items_start()
						.justify_start()
						.gap_3()
						.child(self.render_avatar(AvatarRole::Teacher, pose, is_active))
						.child(
							div()
								.max_w(relative(0.86))
								.min_w(px(0.0))
								.px_5()
								.py(px(14.0))
								.rounded_2xl()
								.rounded_tl(px(4.0))
								.bg(theme::bg_panel())
								.border_1()
								.border_color(if is_active {
									theme::primary_container_border()
								} else {
									theme::border_subtle()
								})
								.flex()
								.flex_col()
								.gap(px(6.0))
								.child(
									div()
										.flex()
										.items_center()
										.gap(px(6.0))
										.child(
											div()
												.w(px(6.0))
												.h(px(6.0))
												.rounded_full()
												.bg(theme::primary()),
										)
										.child(
											div()
												.text_xs()
												.font_weight(FontWeight::SEMIBOLD)
												.text_color(if is_active {
													theme::primary()
												} else {
													theme::text_secondary()
												})
												.child(if is_active {
													s.ai_tutor_speaking
												} else {
													s.ai_tutor_label
												}),
										),
								)
								.child(
									div()
										.text_base()
										.line_height(relative(1.7))
										.text_color(theme::text_primary())
										.child(turn.fast_transcript.clone()),
								)
								.child(
									div()
										.pt_1()
										.flex()
										.items_center()
										.gap_2()
										.child(action_button(
											replay_tag,
											if replay_active {
												s.stop_short_btn
											} else {
												s.ai_tutor_replay_btn
											},
											if replay_active {
												ButtonVariant::Tinted(StatusTone::Bad)
											} else {
												ButtonVariant::Ghost
											},
											can_replay,
											cx.listener(move |view, _, _, cx| {
												view.toggle_teacher_turn_speech(
													turn_id,
													replay_tag_click.clone(),
													replay_text.clone(),
													cx,
												);
											}),
										)),
								),
						),
				);
			}
		}

		if let Some((_, partial)) = &self.streaming_assistant {
			let is_active = speaking_target == SpeakingTarget::TeacherStreaming;
			let pose = self.avatar_animator.pose_for(is_active);
			column = column.child(
				div()
					.w_full()
					.flex()
					.items_start()
					.justify_start()
					.gap_3()
					.child(self.render_avatar(AvatarRole::Teacher, pose, is_active))
					.child(
						div()
							.max_w(relative(0.86))
							.min_w(px(0.0))
							.px_5()
							.py(px(14.0))
							.rounded_2xl()
							.rounded_tl(px(4.0))
							.bg(theme::bg_panel())
							.border_1()
							.border_color(theme::primary())
							.flex()
							.flex_col()
							.gap(px(6.0))
							.child(
								div()
									.text_xs()
									.font_weight(FontWeight::SEMIBOLD)
									.text_color(theme::primary())
									.child(s.ai_tutor_speaking),
							)
							.child(
								div()
									.text_base()
									.line_height(relative(1.7))
									.text_color(theme::text_primary())
									.child(partial.clone()),
							),
					),
			);
		}

		if speaking_target == SpeakingTarget::StudentLive {
			let pose = self.avatar_animator.pose_for(true);
			column = column.child(
				div()
					.w_full()
					.flex()
					.items_start()
					.justify_end()
					.gap_3()
					.child(
						div()
							.px_5()
							.py(px(14.0))
							.rounded_2xl()
							.rounded_tr(px(4.0))
							.bg(theme::bg_card())
							.border_1()
							.border_color(StatusTone::Good.colors().border)
							.flex()
							.items_center()
							.gap_3()
							.child(status_pill(s.turn_listening, StatusTone::Good, true))
							.child(self.render_inline_waveform()),
					)
					.child(self.render_avatar(AvatarRole::Student, pose, true)),
			);
		}

		if mission_complete && self.streaming_assistant.is_none() {
			let c = StatusTone::Good.colors();
			column = column.child(
				div()
					.w_full()
					.min_w(px(0.0))
					.p_4()
					.rounded_xl()
					.bg(c.bg)
					.border_1()
					.border_color(c.border)
					.flex()
					.flex_wrap()
					.items_center()
					.justify_between()
					.gap_3()
					.child(
						div()
							.flex_1()
							.min_w(px(180.0))
							.text_sm()
							.line_height(relative(1.55))
							.font_weight(FontWeight::MEDIUM)
							.text_color(c.fg)
							.child(s.mission_complete_banner),
					)
					.child(
						div()
							.flex()
							.items_center()
							.gap_2()
							.flex_shrink_0()
							.child(action_button(
								"btn-closure-summary",
								s.view_summary_btn,
								ButtonVariant::Primary,
								true,
								cx.listener(|view, _, window, cx| {
									view.open_modal(ActiveModal::SessionSummary, window, cx);
								}),
							))
							.child(action_button(
								"btn-closure-extend",
								s.continue_3_turns_btn,
								ButtonVariant::Subtle,
								true,
								cx.listener(|view, _, _, cx| {
									view.extend_mission_turns(3, cx);
								}),
							)),
					),
			);
		}

		let stream = div()
			.id("chat-scroll")
			.flex_1()
			.w_full()
			.min_w(px(0.0))
			.min_h(px(0.0))
			.overflow_y_scroll()
			.track_scroll(&self.chat_scroll)
			.px_6()
			.py_6()
			.on_scroll(cx.listener(|view, event: &ScrollEvent, window, _| {
				let delta_y = f32::from(event.delta.pixel_delta(window.line_height()).y);
				let offset_y = f32::from(view.chat_scroll.offset().y);
				let max_offset_y = f32::from(view.chat_scroll.max_offset().y);
				view.chat_scroll_ctrl
					.on_user_scroll(delta_y, offset_y, max_offset_y);
			}))
			.on_mouse_down(
				MouseButton::Left,
				cx.listener(|view, _, window, cx| {
					window.focus(&view.root_focus, cx);
					cx.notify();
				}),
			)
			.child(column);

		let bar_fill = if mission_complete {
			StatusTone::Good.colors().dot
		} else {
			theme::primary()
		};

		let mut header_right = div().flex_shrink_0().flex().items_center().gap_2();
		if !self.turns.is_empty() && !self.mission.targets.is_empty() {
			let used = self.mission.used_target_count();
			let total = self.mission.targets.len();
			header_right = header_right.child(action_button(
				"btn-toggle-targets",
				i18n::fmt_expressions_progress(locale, used, total),
				if self.show_targets_shelf {
					ButtonVariant::Tonal
				} else {
					ButtonVariant::Ghost
				},
				true,
				cx.listener(|view, _, _, cx| {
					view.show_targets_shelf = !view.show_targets_shelf;
					view.chat_scroll_ctrl.request_follow_bottom();
					cx.notify();
				}),
			));
		}
		if user_turns > 0 {
			header_right = header_right.child(action_button(
				"btn-header-summary",
				s.finish_summary_btn,
				if mission_complete {
					ButtonVariant::Tonal
				} else {
					ButtonVariant::Ghost
				},
				true,
				cx.listener(|view, _, window, cx| {
					view.open_modal(ActiveModal::SessionSummary, window, cx);
				}),
			));
		}
		let coach_pane_open = self.coach_pane_open(window);
		let coach_btn_label = if self.card_order.is_empty() {
			s.header_coach_drawer_btn.to_string()
		} else {
			format!("{} ({})", s.header_coach_drawer_btn, self.card_order.len())
		};
		header_right = header_right
			.child(action_button(
				"btn-toggle-coach-pane",
				coach_btn_label,
				if coach_pane_open {
					ButtonVariant::Tonal
				} else {
					ButtonVariant::Ghost
				},
				true,
				cx.listener(|view, _, window, cx| {
					view.coach_pane_visibility = toggle_coach_pane(
						view.coach_pane_visibility,
						f32::from(window.viewport_size().width),
					);
					view.chat_scroll_ctrl.request_follow_bottom();
					cx.notify();
				}),
			))
			.child(status_pill(turn_label, turn_tone, true));

		let mut canvas_col = div()
			.flex_1()
			.min_w(px(0.0))
			.min_h(px(0.0))
			.h_full()
			.overflow_hidden()
			.bg(theme::bg_canvas())
			.when(coach_pane_open, |el| {
				el.border_r_1().border_color(theme::border_subtle())
			})
			.flex()
			.flex_col()
			.child(
				div()
					.w_full()
					.h(px(52.0))
					.flex_shrink_0()
					.px_6()
					.border_b_1()
					.border_color(theme::border_subtle())
					.flex()
					.items_center()
					.justify_between()
					.gap_3()
					.child(
						div()
							.min_w(px(0.0))
							.overflow_hidden()
							.flex()
							.items_center()
							.gap_3()
							.child(
								div()
									.min_w(px(0.0))
									.overflow_hidden()
									.whitespace_nowrap()
									.text_ellipsis()
									.text_sm()
									.font_weight(FontWeight::SEMIBOLD)
									.text_color(theme::text_primary())
									.child(self.mission_title()),
							)
							.child(status_pill(
								i18n::fmt_turn_progress(locale, user_turns, eff_target),
								if mission_complete {
									StatusTone::Good
								} else {
									StatusTone::Neutral
								},
								false,
							))
							.child(
								div()
									.w(px(64.0))
									.h(px(5.0))
									.flex_shrink_0()
									.rounded_full()
									.bg(theme::bg_elevated())
									.overflow_hidden()
									.child(
										div()
											.h_full()
											.w(relative(progress_frac))
											.rounded_full()
											.bg(bar_fill),
									),
							),
					)
					.child(header_right),
			);

		if self.show_targets_shelf && !self.turns.is_empty() && !self.mission.targets.is_empty() {
			canvas_col = canvas_col.child(self.render_active_targets_strip(cx));
		}

		if let Some(curveball_banner) = self.render_active_curveball_banner() {
			canvas_col = canvas_col.child(curveball_banner);
		}

		if let Some(loading) = &self.loading_banner {
			let c = StatusTone::Info.colors();
			canvas_col = canvas_col.child(
				div()
					.w_full()
					.flex_shrink_0()
					.px_6()
					.py_2()
					.bg(c.bg)
					.border_b_1()
					.border_color(theme::border_subtle())
					.text_xs()
					.text_color(c.fg)
					.child(loading.clone()),
			);
		}

		if is_mock {
			let c = StatusTone::Warn.colors();
			canvas_col = canvas_col.child(
				div()
					.w_full()
					.flex_shrink_0()
					.px_6()
					.py_2()
					.bg(c.bg)
					.border_b_1()
					.border_color(theme::border_subtle())
					.text_xs()
					.text_color(c.fg)
					.child(s.mock_mode_banner),
			);
		}

		canvas_col = canvas_col.child(stream);
		if self.mission.is_technical_interview() && self.scratchpad_open {
			canvas_col = canvas_col.child(self.render_interview_scratchpad(window, cx));
		}

		canvas_col
			.child(self.render_floating_composer(window, cx))
			.into_any_element()
	}

	fn render_right_coach_pane(&self, cx: &mut Context<Self>) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();

		let mut cards_col = div()
			.id("coach-scroll")
			.flex_1()
			.w_full()
			.min_w(px(0.0))
			.min_h(px(0.0))
			.overflow_y_scroll()
			.flex()
			.flex_col()
			.gap_3()
			.p_4();

		if self.card_order.is_empty() {
			cards_col = cards_col.child(
				div()
					.w_full()
					.min_w(px(0.0))
					.p_5()
					.rounded_xl()
					.bg(theme::bg_card())
					.border_1()
					.border_color(theme::border_subtle())
					.flex()
					.flex_col()
					.gap_3()
					.child(section_label(s.coach_how_it_works))
					.child(render_guide_step(s.guide_step1_title, s.guide_step1_body))
					.child(render_guide_step(s.guide_step2_title, s.guide_step2_body))
					.child(render_guide_step(s.guide_step3_title, s.guide_step3_body)),
			);
		} else {
			let active_turn_id = self
				.selected_card_turn_id
				.filter(|id| self.cards_by_turn.contains_key(id))
				.or_else(|| self.card_order.last().copied());

			let mut turn_strip = div().w_full().min_w(px(0.0)).flex().flex_wrap().gap(px(6.0));
			for (i, &tid) in self.card_order.iter().enumerate() {
				let is_active = Some(tid) == active_turn_id;
				let dot_color = match self.stage_for_turn(tid) {
					TurnLearningStage::Analyzing => StatusTone::Neutral.colors().dot,
					TurnLearningStage::NeedsUptake => StatusTone::Warn.colors().dot,
					TurnLearningStage::Drilled => StatusTone::Info.colors().dot,
					TurnLearningStage::Mastered => StatusTone::Good.colors().dot,
				};
				turn_strip = turn_strip.child(
					div()
						.id(SharedString::from(format!("turn-pill-{i}")))
						.px(px(10.0))
						.py(px(4.0))
						.rounded_full()
						.border_1()
						.text_xs()
						.cursor_pointer()
						.flex()
						.items_center()
						.gap(px(6.0))
						.when(is_active, |el| {
							el.bg(theme::primary_container())
								.border_color(theme::primary_container_border())
								.text_color(theme::on_primary_container())
								.font_weight(FontWeight::SEMIBOLD)
						})
						.when(!is_active, |el| {
							el.bg(theme::bg_card())
								.border_color(theme::border_subtle())
								.text_color(theme::text_secondary())
								.hover(|st| {
									st.bg(theme::bg_hover()).text_color(theme::text_primary())
								})
						})
						.on_click(cx.listener(move |view, _, _, cx| {
							view.selected_card_turn_id = Some(tid);
							cx.notify();
						}))
						.child(div().w(px(6.0)).h(px(6.0)).rounded_full().bg(dot_color))
						.child(i18n::fmt_turn_pill(locale, i + 1)),
				);
			}

			cards_col = cards_col.child(turn_strip);

			if let Some(active_tid) = active_turn_id
				&& let Some(card) = self.cards_by_turn.get(&active_tid)
			{
				let card_idx = self
					.card_order
					.iter()
					.position(|&id| id == active_tid)
					.unwrap_or(0);
				cards_col = cards_col.child(self.render_coach_card(card_idx, card, cx));
			}
		}

		div()
			.w(px(370.0))
			.flex_shrink_0()
			.min_h(px(0.0))
			.h_full()
			.overflow_hidden()
			.bg(theme::bg_panel())
			.flex()
			.flex_col()
			.child(
				div()
					.w_full()
					.h(px(52.0))
					.flex_shrink_0()
					.px_4()
					.border_b_1()
					.border_color(theme::border_subtle())
					.flex()
					.items_center()
					.justify_between()
					.gap_2()
					.child(
						div()
							.flex()
							.items_center()
							.gap_2()
							.child(
								div()
									.text_sm()
									.font_weight(FontWeight::SEMIBOLD)
									.text_color(theme::text_primary())
									.child(s.coach_pane_title),
							)
							.child(status_pill(
								i18n::fmt_cards_count(locale, self.card_order.len()),
								StatusTone::Neutral,
								false,
							)),
					)
					.child(action_button(
						"btn-collapse-coach-pane",
						s.coach_pane_collapse_btn,
						ButtonVariant::Ghost,
						true,
						cx.listener(|view, _, _, cx| {
							view.coach_pane_visibility = CoachPaneVisibility::PinnedClosed;
							cx.notify();
						}),
					)),
			)
			.child(cards_col)
			.into_any_element()
	}

	fn render_word_pill(
		&self,
		id: SharedString,
		turn_id: TurnId,
		w: &WordTiming,
		cx: &mut Context<Self>,
	) -> AnyElement {
		let word_clone = w.clone();
		let (pill_bg, pill_fg, hover_border, dot_color) = match w.traffic_light {
			TrafficLight::Green => {
				let g = StatusTone::Good.colors();
				(theme::bg_panel(), theme::text_secondary(), g.border, g.dot)
			}
			TrafficLight::Yellow => {
				let y = StatusTone::Warn.colors();
				(y.bg, y.fg, y.border, y.dot)
			}
			TrafficLight::Red => {
				let r = StatusTone::Bad.colors();
				(r.bg, r.fg, r.border, r.dot)
			}
		};
		div()
			.id(id)
			.px_2()
			.py(px(3.0))
			.rounded_md()
			.bg(pill_bg)
			.border_1()
			.border_color(transparent_black())
			.text_color(pill_fg)
			.hover(move |st| st.border_color(hover_border))
			.cursor_pointer()
			.flex()
			.items_center()
			.gap(px(5.0))
			.text_xs()
			.font_weight(FontWeight::MEDIUM)
			.on_click(cx.listener(move |view, _, window, cx| {
				view.open_pronunciation_guide_for_word_timing(turn_id, &word_clone, window, cx);
			}))
			.child(div().w(px(5.0)).h(px(5.0)).rounded_full().bg(dot_color))
			.child(format!("{} {:.0}%", w.word, w.pronunciation_score * 100.0))
			.into_any_element()
	}

	fn render_coach_card(
		&self,
		idx: usize,
		card: &CoachDiagnosis,
		cx: &mut Context<Self>,
	) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();
		let turn_id = card.turn_id;

		let (stage_label, stage_tone) = if card.status == AnalysisStatus::Failed {
			(s.status_failed, StatusTone::Bad)
		} else {
			match self.stage_for_turn(turn_id) {
				TurnLearningStage::Analyzing => (s.stage_analyzing, StatusTone::Neutral),
				TurnLearningStage::NeedsUptake => (s.stage_needs_uptake, StatusTone::Warn),
				TurnLearningStage::Drilled => (s.stage_drilled, StatusTone::Info),
				TurnLearningStage::Mastered => (s.stage_mastered, StatusTone::Good),
			}
		};

		let has_audio = self
			.turns
			.iter()
			.find(|t| t.turn_id == turn_id)
			.and_then(|t| t.audio_rel_path.as_ref())
			.is_some();

		let mut header_row = div()
			.w_full()
			.min_w(px(0.0))
			.flex()
			.items_center()
			.justify_between()
			.gap_2()
			.child(status_pill(stage_label, stage_tone, true));

		if has_audio {
			header_row = header_row.child(action_button(
				SharedString::from(format!("replay-full-{idx}")),
				s.replay_audio_btn,
				ButtonVariant::Ghost,
				true,
				cx.listener(move |view, _, _, cx| {
					view.play_slice_for_turn(turn_id, None, cx);
				}),
			));
		}

		let mut box_el = div()
			.w_full()
			.min_w(px(0.0))
			.p_4()
			.rounded_xl()
			.bg(theme::bg_card())
			.border_1()
			.border_color(theme::border_subtle())
			.flex()
			.flex_col()
			.gap_4()
			.child(header_row);

		if card.status == AnalysisStatus::Completed {
			let mut focus_section = div()
				.w_full()
				.min_w(px(0.0))
				.flex()
				.flex_col()
				.gap_2()
				.child(section_label(s.section_focus_fix));

			let grammar_differs = !card.grammar_corrected.trim().is_empty()
				&& !card
					.grammar_corrected
					.trim()
					.eq_ignore_ascii_case(card.grammar_original.trim());
			if grammar_differs {
				focus_section = focus_section.child(render_grammar_diff_section(
					s.section_grammar_diff,
					&card.grammar_original,
					&card.grammar_corrected,
					&card.grammar_explanation_zh,
				));
			} else {
				let g = StatusTone::Good.colors();
				focus_section = focus_section.child(
					div()
						.w_full()
						.min_w(px(0.0))
						.px_3()
						.py_2()
						.rounded_lg()
						.bg(g.bg)
						.border_1()
						.border_color(g.border)
						.text_xs()
						.line_height(relative(1.5))
						.text_color(g.fg)
						.child(s.no_grammar_issues),
				);
				if !card.grammar_explanation_zh.trim().is_empty() {
					focus_section = focus_section.child(
						div()
							.text_sm()
							.line_height(relative(1.6))
							.text_color(theme::text_secondary())
							.child(card.grammar_explanation_zh.clone()),
					);
				}
			}

			let weak_words: Vec<_> = card
				.words
				.iter()
				.enumerate()
				.filter(|(_, w)| w.traffic_light != TrafficLight::Green)
				.collect();
			if !weak_words.is_empty() {
				let mut weak_row = div().w_full().min_w(px(0.0)).flex().flex_wrap().gap(px(6.0));
				for (wi, w) in weak_words {
					weak_row = weak_row.child(self.render_word_pill(
						SharedString::from(format!("weak-word-{idx}-{wi}")),
						turn_id,
						w,
						cx,
					));
				}
				focus_section = focus_section.child(weak_row);
			}

			let target_idx = self
				.practice_target_by_turn
				.get(&turn_id)
				.copied()
				.unwrap_or(0);
			let practice_sentence =
				Self::sentence_for_target_kind(card, target_idx).unwrap_or_default();
			let sentence_for_tts = practice_sentence.clone();
			let sentence_for_shadow = practice_sentence.clone();
			let prosody_opt = card.prosody.clone();

			let hear_tag = SharedString::from(format!("hear-native-{idx}"));
			let hear_active = self.is_demo_tag_active(hear_tag.as_ref());
			let hear_tag_click = hear_tag.clone();

			let mut step_buttons = div()
				.flex()
				.flex_wrap()
				.items_center()
				.gap_2()
				.child(action_button(
					hear_tag,
					if hear_active {
						s.stop_demo_btn
					} else {
						s.step1_listen_native
					},
					if hear_active {
						ButtonVariant::Tinted(StatusTone::Bad)
					} else {
						ButtonVariant::Tonal
					},
					hear_active || self.engines_ready,
					cx.listener(move |view, _, _, cx| {
						if !view.is_demo_tag_active(hear_tag_click.as_ref()) {
							view.advance_turn_stage(turn_id, LearningStageEvent::ListenedNative);
						}
						view.toggle_demo_speech(
							hear_tag_click.clone(),
							sentence_for_tts.clone(),
							None,
							cx,
						);
					}),
				))
				.child(action_button(
					SharedString::from(format!("retry-drill-{idx}")),
					s.step2_repeat_score,
					ButtonVariant::Primary,
					true,
					cx.listener(move |view, _, window, cx| {
						view.open_practice_dock(turn_id, Some(target_idx), false, window, cx);
					}),
				));

			if let Some(prosody_for_shadow) = prosody_opt {
				step_buttons = step_buttons.child(action_button(
					SharedString::from(format!("shadow-f0-{idx}")),
					s.compare_pitch_btn,
					ButtonVariant::Ghost,
					true,
					cx.listener(move |view, _, _, cx| {
						view.orchestrator.generate_shadowing_overlay(
							turn_id,
							sentence_for_shadow.clone(),
							prosody_for_shadow.clone(),
						);
						cx.notify();
					}),
				));
			}

			let mut uptake_loop = div()
				.w_full()
				.min_w(px(0.0))
				.pt_3()
				.border_t_1()
				.border_color(theme::border_subtle())
				.flex()
				.flex_col()
				.gap_3()
				.child(
					div()
						.w_full()
						.min_w(px(0.0))
						.flex()
						.flex_wrap()
						.items_center()
						.justify_between()
						.gap_2()
						.child(section_label(s.section_uptake_loop))
						.child(
							div()
								.bg(theme::bg_panel())
								.rounded_lg()
								.p(px(3.0))
								.flex()
								.items_center()
								.gap(px(2.0))
								.child(segmented_tab(
									SharedString::from(format!("tgt-fix-{idx}")),
									s.tab_grammar,
									target_idx == 0,
									cx.listener(move |view, _, _, cx| {
										view.practice_target_by_turn.insert(turn_id, 0);
										cx.notify();
									}),
								))
								.child(segmented_tab(
									SharedString::from(format!("tgt-cas-{idx}")),
									s.tab_casual,
									target_idx == 1,
									cx.listener(move |view, _, _, cx| {
										view.practice_target_by_turn.insert(turn_id, 1);
										cx.notify();
									}),
								))
								.child(segmented_tab(
									SharedString::from(format!("tgt-wrk-{idx}")),
									s.tab_workplace,
									target_idx == 2,
									cx.listener(move |view, _, _, cx| {
										view.practice_target_by_turn.insert(turn_id, 2);
										cx.notify();
									}),
								)),
						),
				)
				.child(
					div()
						.pl_3()
						.border_l_2()
						.border_color(theme::primary())
						.text_base()
						.line_height(relative(1.65))
						.font_weight(FontWeight::MEDIUM)
						.text_color(theme::text_primary())
						.child(format!("\"{}\"", practice_sentence.trim())),
				)
				.child(step_buttons);

			if let Some(drill) = self.retry_by_turn.get(&turn_id) {
				let delta_pct = (drill.after_score - drill.before_score) * 100.0;
				let tone = if delta_pct >= 0.0 {
					StatusTone::Good
				} else {
					StatusTone::Warn
				};
				let res_c = tone.colors();
				let mut retry_words_row = div().flex().flex_wrap().gap(px(6.0));
				for w in &drill.words {
					let wc = match w.traffic_light {
						TrafficLight::Green => StatusTone::Good.colors(),
						TrafficLight::Yellow => StatusTone::Warn.colors(),
						TrafficLight::Red => StatusTone::Bad.colors(),
					};
					retry_words_row = retry_words_row.child(
						div()
							.px_2()
							.py(px(2.0))
							.rounded_md()
							.bg(wc.bg)
							.text_color(wc.fg)
							.text_xs()
							.font_weight(FontWeight::MEDIUM)
							.child(format!("{} {:.0}%", w.word, w.pronunciation_score * 100.0)),
					);
				}
				uptake_loop = uptake_loop.child(
					div()
						.w_full()
						.min_w(px(0.0))
						.p_3()
						.rounded_lg()
						.bg(theme::bg_panel())
						.border_l_2()
						.border_color(res_c.dot)
						.flex()
						.flex_col()
						.gap_2()
						.child(
							div()
								.text_xs()
								.font_weight(FontWeight::SEMIBOLD)
								.text_color(res_c.fg)
								.child(i18n::fmt_retry_result(
									locale,
									drill.before_score * 100.0,
									drill.after_score * 100.0,
									delta_pct,
								)),
						)
						.child(
							div()
								.text_sm()
								.line_height(relative(1.6))
								.text_color(theme::text_primary())
								.child(i18n::fmt_heard_text(locale, &drill.observed_text)),
						)
						.child(retry_words_row),
				);
			}

			if let Some(overlay) = self.shadowing_by_turn.get(&turn_id) {
				uptake_loop =
					uptake_loop.child(render_shadowing_f0_section(s, locale, overlay.clone()));
			}

			let card_again = card.clone();
			let card_good = card.clone();
			let card_easy = card.clone();
			let mastery_row = div()
				.w_full()
				.min_w(px(0.0))
				.pt_3()
				.border_t_1()
				.border_color(theme::border_subtle())
				.flex()
				.flex_col()
				.gap_2()
				.child(section_label(s.step3_rate_mastery))
				.child(
					div()
						.flex()
						.flex_wrap()
						.items_center()
						.gap_2()
						.child(action_button(
							SharedString::from(format!("fsrs-again-{idx}")),
							s.fsrs_again,
							ButtonVariant::Tinted(StatusTone::Bad),
							true,
							cx.listener(move |view, _, _, cx| {
								view.orchestrator
									.rate_card_review_items(&card_again, FsrsRating::Again);
								view.advance_turn_stage(turn_id, LearningStageEvent::RatedFsrs);
								cx.notify();
							}),
						))
						.child(action_button(
							SharedString::from(format!("fsrs-good-{idx}")),
							s.fsrs_good,
							ButtonVariant::Tinted(StatusTone::Good),
							true,
							cx.listener(move |view, _, _, cx| {
								view.orchestrator
									.rate_card_review_items(&card_good, FsrsRating::Good);
								view.advance_turn_stage(turn_id, LearningStageEvent::RatedFsrs);
								cx.notify();
							}),
						))
						.child(action_button(
							SharedString::from(format!("fsrs-easy-{idx}")),
							s.fsrs_easy,
							ButtonVariant::Tinted(StatusTone::Info),
							true,
							cx.listener(move |view, _, _, cx| {
								view.orchestrator
									.rate_card_review_items(&card_easy, FsrsRating::Easy);
								view.advance_turn_stage(turn_id, LearningStageEvent::RatedFsrs);
								cx.notify();
							}),
						))
						.child(action_button(
							SharedString::from(format!("mark-understood-{idx}")),
							s.mark_understood_btn,
							ButtonVariant::Ghost,
							true,
							cx.listener(move |view, _, _, cx| {
								view.advance_turn_stage(
									turn_id,
									LearningStageEvent::MarkedUnderstood,
								);
								cx.notify();
							}),
						)),
				);

			let is_expanded = self.expanded_details_by_turn.contains(&turn_id);
			let toggle_btn = action_button(
				SharedString::from(format!("toggle-details-{idx}")),
				if is_expanded {
					s.toggle_hide_details
				} else {
					s.toggle_more_details
				},
				ButtonVariant::Subtle,
				true,
				cx.listener(move |view, _, _, cx| {
					if !view.expanded_details_by_turn.remove(&turn_id) {
						view.expanded_details_by_turn.insert(turn_id);
					}
					cx.notify();
				}),
			)
			.w_full();

			box_el = box_el
				.child(focus_section)
				.child(uptake_loop)
				.child(mastery_row)
				.child(toggle_btn);

			if is_expanded {
				if !card.words.is_empty() {
					let mut word_row =
						div().w_full().min_w(px(0.0)).flex().flex_wrap().gap(px(6.0));
					for (wi, w) in card.words.iter().enumerate() {
						word_row = word_row.child(self.render_word_pill(
							SharedString::from(format!("all-word-{idx}-{wi}")),
							turn_id,
							w,
							cx,
						));
					}
					box_el = box_el.child(
						div()
							.w_full()
							.min_w(px(0.0))
							.pt_3()
							.border_t_1()
							.border_color(theme::border_subtle())
							.flex()
							.flex_col()
							.gap_2()
							.child(section_label(s.section_word_scores))
							.child(word_row),
					);
				}

				let mut rewrites = div()
					.w_full()
					.min_w(px(0.0))
					.pt_3()
					.border_t_1()
					.border_color(theme::border_subtle())
					.flex()
					.flex_col()
					.gap_2()
					.child(section_label(s.section_native_rewrites))
					.child(render_rewrite_row(s.label_casual, &card.native_casual))
					.child(render_rewrite_row(
						s.label_workplace,
						&card.native_workplace,
					));

				if !card.chinglish_note_zh.trim().is_empty() {
					rewrites = rewrites.child(
						div()
							.pt_1()
							.text_sm()
							.line_height(relative(1.65))
							.text_color(theme::text_secondary())
							.child(card.chinglish_note_zh.clone()),
					);
				}
				box_el = box_el.child(rewrites);

				if let Some(p) = &card.prosody {
					let mut chips = div()
						.flex()
						.flex_wrap()
						.gap(px(6.0))
						.child(metric_chip(i18n::fmt_wpm_chip(locale, p.wpm)));
					if p.articulation_rate_wpm > 1.0 {
						chips = chips.child(metric_chip(i18n::fmt_art_wpm_chip(
							locale,
							p.articulation_rate_wpm,
						)));
					}
					if p.mean_length_of_run > 0.1 {
						chips = chips.child(metric_chip(i18n::fmt_mlr_chip(
							locale,
							p.mean_length_of_run,
						)));
					}
					chips = chips
						.child(metric_chip(
							i18n::fmt_ending_contour(locale, p.ending_contour).to_string(),
						))
						.child(metric_chip(i18n::fmt_npvi_chip(locale, p.npvi_rhythm)))
						.child(metric_chip(i18n::fmt_pauses_chip(
							locale,
							p.pause_events.len(),
						)));

					let mut prosody_sec = div()
						.w_full()
						.min_w(px(0.0))
						.pt_3()
						.border_t_1()
						.border_color(theme::border_subtle())
						.flex()
						.flex_col()
						.gap_2()
						.child(section_label(s.section_prosody_accent))
						.child(chips);
					if !p.stress_mismatches.is_empty() {
						let warn = StatusTone::Warn.colors();
						let mut stress_col = div().flex().flex_col().gap(px(4.0));
						for m in p.stress_mismatches.iter().take(3) {
							stress_col = stress_col.child(
								div()
									.px_2()
									.py(px(4.0))
									.rounded_md()
									.bg(warn.bg)
									.border_1()
									.border_color(warn.border)
									.text_xs()
									.text_color(warn.fg)
									.child(i18n::fmt_stress_mismatch_chip(
										locale,
										&m.word,
										m.expected_syllable,
										m.observed_syllable,
									)),
							);
						}
						prosody_sec = prosody_sec.child(stress_col);
					}
					if !card.accent_coaching_zh.is_empty() {
						prosody_sec = prosody_sec.child(
							div()
								.text_sm()
								.line_height(relative(1.65))
								.text_color(theme::text_secondary())
								.child(card.accent_coaching_zh.join("\n")),
						);
					}
					box_el = box_el.child(prosody_sec);
				}
			}
		} else {
			if !card.verbatim_text.trim().is_empty() {
				box_el = box_el.child(
					div()
						.text_sm()
						.line_height(relative(1.65))
						.text_color(theme::text_primary())
						.child(card.verbatim_text.clone()),
				);
			}
			if let Some(err) = &card.error_message {
				let turn_for_retry = self.turns.iter().find(|t| t.turn_id == turn_id).cloned();
				let mut err_row = div()
					.w_full()
					.min_w(px(0.0))
					.pt_3()
					.border_t_1()
					.border_color(theme::border_subtle())
					.flex()
					.flex_wrap()
					.items_center()
					.justify_between()
					.gap_2()
					.child(
						div()
							.flex_1()
							.min_w(px(0.0))
							.text_sm()
							.text_color(StatusTone::Bad.colors().fg)
							.child(i18n::fmt_analysis_error(locale, err)),
					);
				if let Some(t) = turn_for_retry {
					err_row = err_row.child(action_button(
						SharedString::from(format!("retry-analysis-{idx}")),
						s.retry_analysis_btn,
						ButtonVariant::Primary,
						true,
						cx.listener(move |view, _, _, cx| {
							view.orchestrator.retry_failed_analysis(&t);
							cx.notify();
						}),
					));
				}
				box_el = box_el.child(err_row);
			} else {
				let pending_note = match card.status {
					AnalysisStatus::Pending => s.status_pending,
					AnalysisStatus::Running => s.status_analyzing,
					AnalysisStatus::Completed | AnalysisStatus::Failed => s.status_failed,
				};
				box_el = box_el.child(
					div()
						.text_xs()
						.text_color(theme::text_muted())
						.child(pending_note),
				);
			}
		}

		box_el.into_any_element()
	}

	fn render_course_page(&self, cx: &mut Context<Self>) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();
		let unit = self.course.current_unit();
		let drill = self.course.current_drill();
		let accent = self.course.accent;
		let accent_short = match accent {
			TargetAccent::GeneralAmerican => s.accent_us_short,
			TargetAccent::BritishRp => s.accent_uk_short,
		};

		let course_rail = self.render_course_rail(cx);

		let header_bar = div()
			.w_full()
			.px_8()
			.py_4()
			.border_b_1()
			.border_color(theme::border_subtle())
			.flex()
			.items_center()
			.justify_between()
			.gap_4()
			.child(
				div()
					.flex_1()
					.min_w(px(0.0))
					.flex()
					.flex_col()
					.gap(px(2.0))
					.child(
						div()
							.flex()
							.items_center()
							.gap_2()
							.child(
								div()
									.text_lg()
									.font_weight(FontWeight::SEMIBOLD)
									.text_color(theme::text_primary())
									.child(s.course_title),
							)
							.child(status_pill(accent_short, StatusTone::Primary, false)),
					)
					.child(
						div()
							.text_xs()
							.text_color(theme::text_muted())
							.child(s.course_subtitle),
					),
			)
			.child(action_button(
				"btn-course-close",
				s.close_esc,
				ButtonVariant::Ghost,
				true,
				cx.listener(|view, _, window, cx| {
					view.return_to_chat_page(window, cx);
				}),
			));

		let mut content = div()
			.w_full()
			.max_w(px(860.0))
			.mx_auto()
			.flex()
			.flex_col()
			.gap_5();

		if self.course.show_licenses {
			content = content.child(self.render_course_licenses_card(locale, s, cx));
		}

		content = content
			.child(self.render_course_unit_header(unit, locale, s, accent_short))
			.child(self.render_course_drill_selector(unit, drill, locale, s, cx))
			.child(self.render_course_drill_card(unit, drill, locale, s, cx));

		div()
			.flex_1()
			.min_h(px(0.0))
			.w_full()
			.overflow_hidden()
			.bg(theme::bg_canvas())
			.flex()
			.flex_row()
			.child(course_rail)
			.child(
				div()
					.flex_1()
					.min_w(px(0.0))
					.h_full()
					.bg(theme::bg_canvas())
					.flex()
					.flex_col()
					.child(header_bar)
					.child(
						div()
							.id("course-page-scroll")
							.flex_1()
							.min_w(px(0.0))
							.min_h(px(0.0))
							.overflow_y_scroll()
							.px_8()
							.py_6()
							.child(content),
					),
			)
			.into_any_element()
	}

	fn render_course_rail(&self, cx: &mut Context<Self>) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();
		let accent = self.course.accent;
		let units = course_units_for_accent(accent);
		let (passed, total) = track_completion_stats(accent, &self.course.progress);
		let progress_frac = if total > 0 {
			(passed as f32 / total as f32).clamp(0.0, 1.0)
		} else {
			0.0
		};
		let has_track_progress = self
			.course
			.progress
			.values()
			.any(|row| row.accent == accent);

		let track_toggle = div()
			.w_full()
			.bg(theme::bg_panel())
			.rounded_lg()
			.p(px(3.0))
			.flex()
			.items_center()
			.gap(px(2.0))
			.child(
				segmented_tab(
					"course-track-us",
					s.course_track_us,
					accent == TargetAccent::GeneralAmerican,
					cx.listener(|view, _, _, cx| {
						view.cancel_course_recording();
						if view.is_demo_playing {
							view.stop_demo_playback(cx);
						}
						view.course.select_accent(TargetAccent::GeneralAmerican);
						cx.notify();
					}),
				)
				.flex_1()
				.text_center(),
			)
			.child(
				segmented_tab(
					"course-track-uk",
					s.course_track_uk,
					accent == TargetAccent::BritishRp,
					cx.listener(|view, _, _, cx| {
						view.cancel_course_recording();
						if view.is_demo_playing {
							view.stop_demo_playback(cx);
						}
						view.course.select_accent(TargetAccent::BritishRp);
						cx.notify();
					}),
				)
				.flex_1()
				.text_center(),
			);

		let progress_fill_color = if total > 0 && passed == total {
			StatusTone::Good.colors().dot
		} else {
			theme::primary()
		};

		let progress_block = div()
			.w_full()
			.flex()
			.flex_col()
			.gap(px(6.0))
			.child(
				div()
					.w_full()
					.flex()
					.items_center()
					.justify_between()
					.child(section_label(s.course_progress_label))
					.child(
						div()
							.text_xs()
							.font_weight(FontWeight::SEMIBOLD)
							.text_color(theme::text_primary())
							.child(format!("{passed} / {total}")),
					),
			)
			.child(
				div()
					.w_full()
					.h(px(6.0))
					.rounded_full()
					.bg(theme::bg_elevated())
					.overflow_hidden()
					.child(
						div()
							.h_full()
							.w(relative(progress_frac))
							.rounded_full()
							.bg(progress_fill_color),
					),
			);

		let mut units_list = div()
			.id("course-units-scroll")
			.flex_1()
			.min_h(px(0.0))
			.overflow_y_scroll()
			.p_3()
			.flex()
			.flex_col()
			.gap(px(6.0))
			.child(
				div()
					.px_2()
					.pb_1()
					.child(section_label(s.course_units_label)),
			);

		for unit in units {
			let unit_id = unit.id;
			let active = self.course.selected_unit_id == unit_id;
			let (u_passed, u_total) = unit_completion_stats(unit, &self.course.progress);
			let badge_tone = if u_total > 0 && u_passed == u_total {
				StatusTone::Good
			} else if u_passed > 0 {
				StatusTone::Primary
			} else {
				StatusTone::Neutral
			};
			let badge_colors = badge_tone.colors();

			units_list = units_list.child(
				div()
					.id(SharedString::from(format!("course-unit-nav-{unit_id}")))
					.w_full()
					.px_3()
					.py_2()
					.rounded_lg()
					.border_1()
					.cursor_pointer()
					.flex()
					.flex_col()
					.gap(px(3.0))
					.when(active, |el| {
						el.bg(theme::bg_elevated())
							.border_color(theme::primary_container_border())
					})
					.when(!active, |el| {
						el.bg(transparent_black())
							.border_color(transparent_black())
							.hover(|st| st.bg(theme::bg_hover()))
					})
					.on_click(cx.listener(move |view, _, _, cx| {
						view.cancel_course_recording();
						if view.is_demo_playing {
							view.stop_demo_playback(cx);
						}
						view.course.select_unit(unit_id);
						cx.notify();
					}))
					.child(
						div()
							.w_full()
							.flex()
							.items_center()
							.justify_between()
							.gap_2()
							.child(
								div()
									.flex()
									.items_center()
									.gap(px(6.0))
									.child(
										div()
											.text_xs()
											.font_weight(FontWeight::SEMIBOLD)
											.text_color(if active {
												theme::primary()
											} else {
												theme::text_muted()
											})
											.child(format!("U{:02}", unit.unit_number)),
									)
									.child(
										div()
											.text_xs()
											.text_color(theme::text_muted())
											.child(unit.phase.label(locale)),
									),
							)
							.child(
								div()
									.px(px(6.0))
									.py(px(1.0))
									.rounded_full()
									.bg(badge_colors.bg)
									.text_color(badge_colors.fg)
									.text_xs()
									.font_weight(FontWeight::MEDIUM)
									.child(format!("{u_passed}/{u_total}")),
							),
					)
					.child(
						div()
							.text_sm()
							.font_weight(if active {
								FontWeight::SEMIBOLD
							} else {
								FontWeight::MEDIUM
							})
							.text_color(if active {
								theme::text_primary()
							} else {
								theme::text_secondary()
							})
							.child(unit.title.get(locale)),
					),
			);
		}

		let reset_controls = if self.course.confirm_reset {
			div()
				.w_full()
				.flex()
				.items_center()
				.gap_2()
				.child(
					action_button(
						"btn-course-reset-confirm",
						s.course_reset_confirm_btn,
						ButtonVariant::Tinted(StatusTone::Bad),
						true,
						cx.listener(|view, _, _, cx| {
							view.reset_current_course_track(cx);
						}),
					)
					.flex_1(),
				)
				.child(action_button(
					"btn-course-reset-cancel",
					s.cancel_esc,
					ButtonVariant::Ghost,
					true,
					cx.listener(|view, _, _, cx| {
						view.course.confirm_reset = false;
						cx.notify();
					}),
				))
				.into_any_element()
		} else {
			action_button(
				"btn-course-reset",
				s.course_reset_progress_btn,
				ButtonVariant::Ghost,
				has_track_progress,
				cx.listener(|view, _, _, cx| {
					view.course.confirm_reset = true;
					cx.notify();
				}),
			)
			.w_full()
			.into_any_element()
		};

		div()
			.w(px(284.0))
			.flex_shrink_0()
			.h_full()
			.bg(theme::bg_rail())
			.border_r_1()
			.border_color(theme::border_subtle())
			.flex()
			.flex_col()
			.child(
				div()
					.w_full()
					.p_3()
					.border_b_1()
					.border_color(theme::border_subtle())
					.flex()
					.flex_col()
					.gap_3()
					.child(
						action_button(
							"btn-course-back-to-chat",
							s.course_back_to_chat,
							ButtonVariant::Subtle,
							true,
							cx.listener(|view, _, window, cx| {
								view.return_to_chat_page(window, cx);
							}),
						)
						.w_full(),
					)
					.child(track_toggle)
					.child(progress_block),
			)
			.child(units_list)
			.child(
				div()
					.w_full()
					.p_3()
					.border_t_1()
					.border_color(theme::border_subtle())
					.flex()
					.flex_col()
					.gap_2()
					.child(
						action_button(
							"btn-course-licenses",
							s.course_licenses_btn,
							if self.course.show_licenses {
								ButtonVariant::Tonal
							} else {
								ButtonVariant::Subtle
							},
							true,
							cx.listener(|view, _, _, cx| {
								view.course.show_licenses = !view.course.show_licenses;
								cx.notify();
							}),
						)
						.w_full(),
					)
					.child(reset_controls),
			)
			.into_any_element()
	}

	fn render_course_licenses_card(
		&self,
		locale: UiLocale,
		s: &'static Strings,
		cx: &mut Context<Self>,
	) -> AnyElement {
		let mut items = div().w_full().flex().flex_col().gap_2();
		for (idx, notice) in COURSE_LICENSE_NOTICES.iter().enumerate() {
			items = items.child(
				div()
					.id(SharedString::from(format!("course-license-{idx}")))
					.w_full()
					.p_3()
					.rounded_lg()
					.bg(theme::bg_card())
					.border_1()
					.border_color(theme::border_subtle())
					.flex()
					.flex_col()
					.gap(px(4.0))
					.child(
						div()
							.w_full()
							.flex()
							.flex_wrap()
							.items_center()
							.justify_between()
							.gap_2()
							.child(
								div()
									.text_sm()
									.font_weight(FontWeight::SEMIBOLD)
									.text_color(theme::text_primary())
									.child(notice.title),
							)
							.child(status_pill(notice.license, StatusTone::Info, false)),
					)
					.child(
						div()
							.text_xs()
							.text_color(theme::text_secondary())
							.child(notice.authors),
					)
					.child(
						div()
							.text_xs()
							.text_color(theme::text_primary())
							.child(notice.role.get(locale)),
					)
					.child(
						div()
							.text_xs()
							.text_color(theme::text_muted())
							.child(notice.url),
					),
			);
		}

		div()
			.w_full()
			.p_5()
			.rounded_xl()
			.bg(theme::bg_panel())
			.border_1()
			.border_color(theme::primary_container_border())
			.flex()
			.flex_col()
			.gap_3()
			.child(
				div()
					.w_full()
					.flex()
					.items_center()
					.justify_between()
					.gap_2()
					.child(
						div()
							.text_sm()
							.font_weight(FontWeight::SEMIBOLD)
							.text_color(theme::text_primary())
							.child(s.course_licenses_title),
					)
					.child(action_button(
						"btn-course-licenses-close",
						s.close_esc,
						ButtonVariant::Ghost,
						true,
						cx.listener(|view, _, _, cx| {
							view.course.show_licenses = false;
							cx.notify();
						}),
					)),
			)
			.child(items)
			.into_any_element()
	}

	fn render_course_unit_header(
		&self,
		unit: &'static CourseUnit,
		locale: UiLocale,
		s: &'static Strings,
		accent_short: &'static str,
	) -> AnyElement {
		let (u_passed, u_total) = unit_completion_stats(unit, &self.course.progress);
		let completion_tone = if u_total > 0 && u_passed == u_total {
			StatusTone::Good
		} else if u_passed > 0 {
			StatusTone::Primary
		} else {
			StatusTone::Neutral
		};

		div()
			.w_full()
			.p_5()
			.rounded_xl()
			.bg(theme::bg_panel())
			.border_1()
			.border_color(theme::border_subtle())
			.flex()
			.flex_col()
			.gap_3()
			.child(
				div()
					.w_full()
					.flex()
					.flex_wrap()
					.items_center()
					.gap_2()
					.child(status_pill(
						format!("Unit {:02}", unit.unit_number),
						StatusTone::Primary,
						false,
					))
					.child(status_pill(
						unit.phase.label(locale),
						StatusTone::Neutral,
						false,
					))
					.child(status_pill(accent_short, StatusTone::Info, false))
					.child(status_pill(
						format!("{u_passed}/{u_total}"),
						completion_tone,
						false,
					)),
			)
			.child(
				div()
					.flex()
					.flex_col()
					.gap(px(4.0))
					.child(
						div()
							.text_lg()
							.font_weight(FontWeight::SEMIBOLD)
							.text_color(theme::text_primary())
							.child(unit.title.get(locale)),
					)
					.child(
						div()
							.text_sm()
							.text_color(theme::text_secondary())
							.child(unit.subtitle.get(locale)),
					),
			)
			.child(
				div()
					.text_sm()
					.text_color(theme::text_primary())
					.child(unit.lesson_summary.get(locale)),
			)
			.child(
				div()
					.w_full()
					.p_3()
					.rounded_lg()
					.bg(theme::primary_container())
					.border_1()
					.border_color(theme::primary_container_border())
					.flex()
					.flex_col()
					.gap(px(4.0))
					.child(section_label(s.course_rule_label))
					.child(
						div()
							.text_sm()
							.font_weight(FontWeight::MEDIUM)
							.text_color(theme::on_primary_container())
							.child(unit.key_rule.get(locale)),
					),
			)
			.child(
				div()
					.text_xs()
					.text_color(theme::text_muted())
					.child(format!("{}: {}", s.course_source_label, unit.source_attribution)),
			)
			.into_any_element()
	}

	fn render_course_drill_selector(
		&self,
		unit: &'static CourseUnit,
		active_drill: &'static CourseDrillItem,
		locale: UiLocale,
		s: &'static Strings,
		cx: &mut Context<Self>,
	) -> AnyElement {
		let mut tabs = div().w_full().flex().flex_wrap().items_center().gap_2();
		for (idx, item) in unit.drills.iter().enumerate() {
			let item_id = item.id;
			let passed = self
				.course
				.progress
				.get(item_id)
				.is_some_and(|p| p.passed);
			let label = if passed {
				format!("{}. {} ✓", idx + 1, item.title.get(locale))
			} else {
				format!("{}. {}", idx + 1, item.title.get(locale))
			};
			tabs = tabs.child(option_pill(
				SharedString::from(format!("course-drill-tab-{item_id}")),
				label,
				active_drill.id == item_id,
				cx.listener(move |view, _, _, cx| {
					view.cancel_course_recording();
					if view.is_demo_playing {
						view.stop_demo_playback(cx);
					}
					view.course.select_drill(item_id);
					cx.notify();
				}),
			));
		}

		div()
			.w_full()
			.flex()
			.flex_col()
			.gap_2()
			.child(section_label(s.course_drills_label))
			.child(tabs)
			.into_any_element()
	}

	fn render_course_drill_card(
		&self,
		unit: &'static CourseUnit,
		drill: &'static CourseDrillItem,
		locale: UiLocale,
		s: &'static Strings,
		cx: &mut Context<Self>,
	) -> AnyElement {
		let accent = self.course.accent;
		let active_outcome = self.course.active_outcome_for_current_drill();
		let prev_progress = self.course.progress.get(drill.id);

		let mut badges_row = div()
			.w_full()
			.flex()
			.flex_wrap()
			.items_center()
			.gap_2()
			.child(status_pill(
				drill.kind.label(locale),
				StatusTone::Neutral,
				false,
			));

		match drill.expected_contour {
			ExpectedContour::Rising => {
				badges_row = badges_row.child(status_pill(
					s.course_contour_expected_rising,
					StatusTone::Info,
					false,
				));
			}
			ExpectedContour::Falling => {
				badges_row = badges_row.child(status_pill(
					s.course_contour_expected_falling,
					StatusTone::Info,
					false,
				));
			}
			ExpectedContour::Any => {}
		}

		if let Some(progress) = prev_progress {
			let tone = if progress.passed {
				StatusTone::Good
			} else {
				StatusTone::Warn
			};
			let label = if progress.passed {
				format!("{:.0}% ✓", progress.best_score * 100.0)
			} else {
				format!("{:.0}%", progress.best_score * 100.0)
			};
			badges_row = badges_row.child(status_pill(label, tone, false));
		}

		let prompt_for_normal = drill.prompt_text.to_string();
		let prompt_for_slow = drill.prompt_text.to_string();
		let listen_tag = SharedString::from(format!("course-listen-1x-{}", drill.id));
		let slow_tag = SharedString::from(format!("course-listen-slow-{}", drill.id));
		let listen_active = self.is_demo_tag_active(&listen_tag);
		let slow_active = self.is_demo_tag_active(&slow_tag);

		let (record_label, record_variant, record_enabled) = match self.course.recording_state {
			CourseRecordingState::Idle => (
				s.course_record_btn,
				ButtonVariant::Primary,
				self.engines_ready,
			),
			CourseRecordingState::Listening => (
				s.course_stop_btn,
				ButtonVariant::Tinted(StatusTone::Bad),
				true,
			),
			CourseRecordingState::Scoring => {
				(s.course_scoring_label, ButtonVariant::Subtle, false)
			}
		};

		let mut actions_row = div()
			.w_full()
			.flex()
			.flex_wrap()
			.items_center()
			.gap_2()
			.child(action_button(
				"btn-course-listen-1x",
				if listen_active {
					s.stop_short_btn
				} else {
					s.course_listen_btn
				},
				if listen_active {
					ButtonVariant::Tinted(StatusTone::Primary)
				} else {
					ButtonVariant::Tonal
				},
				self.engines_ready,
				cx.listener(move |view, _, _, cx| {
					view.toggle_course_speech(
						listen_tag.clone(),
						prompt_for_normal.clone(),
						accent,
						Some(1.0),
						cx,
					);
				}),
			))
			.child(action_button(
				"btn-course-listen-slow",
				if slow_active {
					s.stop_short_btn
				} else {
					s.course_slow_btn
				},
				if slow_active {
					ButtonVariant::Tinted(StatusTone::Primary)
				} else {
					ButtonVariant::Subtle
				},
				self.engines_ready,
				cx.listener(move |view, _, _, cx| {
					view.toggle_course_speech(
						slow_tag.clone(),
						prompt_for_slow.clone(),
						accent,
						Some(0.85),
						cx,
					);
				}),
			))
			.child(action_button(
				"btn-course-record",
				record_label,
				record_variant,
				record_enabled,
				cx.listener(|view, _, _, cx| {
					view.toggle_course_recording(cx);
				}),
			))
			.child(action_button(
				"btn-course-replay-mine",
				s.course_replay_mine_btn,
				ButtonVariant::Subtle,
				active_outcome.is_some(),
				cx.listener(|view, _, _, cx| {
					view.replay_course_drill_audio(cx);
				}),
			));

		if let Some((next_unit, _)) = next_drill_in_track(accent, drill.id) {
			let next_label = if next_unit.id == unit.id {
				s.course_next_drill_btn
			} else {
				s.course_next_unit_btn
			};
			let next_variant = if prev_progress.is_some_and(|p| p.passed) {
				ButtonVariant::Tonal
			} else {
				ButtonVariant::Ghost
			};
			actions_row = actions_row.child(action_button(
				"btn-course-next-drill",
				next_label,
				next_variant,
				true,
				cx.listener(|view, _, _, cx| {
					view.cancel_course_recording();
					if view.is_demo_playing {
						view.stop_demo_playback(cx);
					}
					if view.course.advance_to_next_drill() {
						cx.notify();
					}
				}),
			));
		}

		let mut card = div()
			.w_full()
			.p_5()
			.rounded_xl()
			.bg(theme::bg_panel())
			.border_1()
			.border_color(theme::border_subtle())
			.flex()
			.flex_col()
			.gap_4()
			.child(badges_row)
			.child(
				div()
					.w_full()
					.p_3()
					.rounded_lg()
					.bg(theme::bg_card())
					.border_1()
					.border_color(theme::border_subtle())
					.flex()
					.flex_col()
					.gap(px(4.0))
					.child(section_label(s.course_notation_label))
					.child(
						div()
							.text_sm()
							.font_weight(FontWeight::MEDIUM)
							.text_color(theme::on_primary_container())
							.child(drill.visual_notation),
					),
			)
			.child(
				div()
					.text_xl()
					.font_weight(FontWeight::SEMIBOLD)
					.text_color(theme::text_primary())
					.child(drill.prompt_text),
			)
			.child(
				div()
					.flex()
					.flex_col()
					.gap(px(4.0))
					.child(section_label(s.course_coaching_label))
					.child(
						div()
							.text_sm()
							.text_color(theme::text_secondary())
							.child(drill.coaching_note.get(locale)),
					),
			)
			.child(actions_row);

		if let Some(outcome) = active_outcome {
			card = card.child(self.render_course_outcome_section(outcome, s, cx));
		}

		card.into_any_element()
	}

	fn render_course_outcome_section(
		&self,
		outcome: &CourseDrillOutcome,
		s: &'static Strings,
		cx: &mut Context<Self>,
	) -> AnyElement {
		let score_tone = if outcome.passed {
			StatusTone::Good
		} else {
			StatusTone::Warn
		};

		let mut summary_row = div()
			.w_full()
			.flex()
			.flex_wrap()
			.items_center()
			.gap_2()
			.child(status_pill(
				format!("{:.0}%", outcome.overall_score * 100.0),
				score_tone,
				true,
			))
			.child(status_pill(
				if outcome.passed {
					s.course_passed_badge
				} else {
					s.course_try_again_badge
				},
				score_tone,
				false,
			));

		if let Some(matched) = outcome.contour_matched {
			summary_row = summary_row.child(status_pill(
				if matched {
					s.course_contour_matched
				} else {
					s.course_contour_mismatch
				},
				if matched {
					StatusTone::Good
				} else {
					StatusTone::Warn
				},
				false,
			));
		}

		let mut section = div()
			.w_full()
			.pt_4()
			.border_t_1()
			.border_color(theme::border_subtle())
			.flex()
			.flex_col()
			.gap_3()
			.child(summary_row);

		if !outcome.observed_text.trim().is_empty() {
			section = section.child(
				div()
					.text_xs()
					.text_color(theme::text_secondary())
					.child(format!("{}: {}", s.course_observed_label, outcome.observed_text)),
			);
		}

		if !outcome.words.is_empty() {
			let course_accent = outcome.accent;
			let mut chips = div().w_full().flex().flex_wrap().items_center().gap(px(6.0));
			for (idx, word) in outcome.words.iter().enumerate() {
				let word_clone = word.clone();
				let (pill_bg, pill_fg, hover_border, dot_color) = match word.traffic_light {
					TrafficLight::Green => {
						let g = StatusTone::Good.colors();
						(theme::bg_elevated(), theme::text_secondary(), g.border, g.dot)
					}
					TrafficLight::Yellow => {
						let y = StatusTone::Warn.colors();
						(y.bg, y.fg, y.border, y.dot)
					}
					TrafficLight::Red => {
						let r = StatusTone::Bad.colors();
						(r.bg, r.fg, r.border, r.dot)
					}
				};
				chips = chips.child(
					div()
						.id(SharedString::from(format!(
							"course-word-{}-{idx}",
							outcome.drill_id
						)))
						.px_2()
						.py(px(3.0))
						.rounded_md()
						.bg(pill_bg)
						.border_1()
						.border_color(transparent_black())
						.text_color(pill_fg)
						.hover(move |st| st.border_color(hover_border))
						.cursor_pointer()
						.flex()
						.items_center()
						.gap(px(5.0))
						.text_xs()
						.font_weight(FontWeight::MEDIUM)
						.on_click(cx.listener(move |view, _, window, cx| {
							view.return_to_modal = None;
							view.open_pronunciation_guide_for_word_with_accent(
								&word_clone,
								course_accent,
								window,
								cx,
							);
						}))
						.child(div().w(px(5.0)).h(px(5.0)).rounded_full().bg(dot_color))
						.child(format!(
							"{} {:.0}%",
							word.word,
							word.pronunciation_score * 100.0
						)),
				);
			}

			section = section.child(
				div()
					.w_full()
					.flex()
					.flex_col()
					.gap(px(6.0))
					.child(
						div()
							.text_xs()
							.text_color(theme::text_muted())
							.child(s.course_words_hint),
					)
					.child(chips),
			);
		}

		if let Some(prosody) = outcome.prosody.as_ref()
			&& prosody
				.pitch_semitones
				.iter()
				.filter(|(_, v)| v.is_some())
				.count()
				>= 2
		{
			section = section.child(course_view::render_course_pitch_canvas(
				prosody.pitch_semitones.clone(),
			));
		}

		section.into_any_element()
	}

	fn render_settings_page(
		&self,
		category: SettingsCategory,
		cx: &mut Context<Self>,
	) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();

		let update_badge = match &self.app_update {
			AppUpdateState::ReadyToRestart(_) => {
				Some((SharedString::from("●"), StatusTone::Good))
			}
			AppUpdateState::Available(_) => {
				Some((SharedString::from("●"), StatusTone::Primary))
			}
			_ => None,
		};

		let settings_rail = div()
			.w(px(248.0))
			.flex_shrink_0()
			.h_full()
			.bg(theme::bg_rail())
			.border_r_1()
			.border_color(theme::border_subtle())
			.flex()
			.flex_col()
			.child(
				div()
					.w_full()
					.px_3()
					.py_3()
					.border_b_1()
					.border_color(theme::border_subtle())
					.child(
						action_button(
							"btn-settings-back-to-chat",
							s.settings_back_to_chat,
							ButtonVariant::Subtle,
							true,
							cx.listener(|view, _, window, cx| {
								view.return_to_chat_page(window, cx);
							}),
						)
						.w_full(),
					),
			)
			.child(
				div()
					.id("settings-nav-scroll")
					.flex_1()
					.min_h(px(0.0))
					.overflow_y_scroll()
					.p_3()
					.flex()
					.flex_col()
					.gap_1()
					.child(
						div()
							.px_3()
							.pt_1()
							.pb_2()
							.child(section_label(s.settings_title)),
					)
					.child(sidebar_nav_item(
						"settings-cat-general",
						s.settings_nav_general,
						None,
						None,
						category == SettingsCategory::General,
						cx.listener(|view, _, window, cx| {
							view.open_settings_page(Some(SettingsCategory::General), window, cx);
						}),
					))
					.child(sidebar_nav_item(
						"settings-cat-voice",
						s.settings_nav_voice,
						None,
						None,
						category == SettingsCategory::VoiceAndAccent,
						cx.listener(|view, _, window, cx| {
							view.open_settings_page(
								Some(SettingsCategory::VoiceAndAccent),
								window,
								cx,
							);
						}),
					))
					.child(sidebar_nav_item(
						"settings-cat-recording",
						s.settings_nav_recording,
						None,
						None,
						category == SettingsCategory::Recording,
						cx.listener(|view, _, window, cx| {
							view.open_settings_page(Some(SettingsCategory::Recording), window, cx);
						}),
					))
					.child(sidebar_nav_item(
						"settings-cat-learning",
						s.settings_nav_learning,
						None,
						None,
						category == SettingsCategory::Learning,
						cx.listener(|view, _, window, cx| {
							view.open_settings_page(Some(SettingsCategory::Learning), window, cx);
						}),
					))
					.child(sidebar_nav_item(
						"settings-cat-updates",
						s.settings_nav_updates,
						update_badge,
						None,
						category == SettingsCategory::Updates,
						cx.listener(|view, _, window, cx| {
							view.open_settings_page(Some(SettingsCategory::Updates), window, cx);
						}),
					)),
			)
			.child(
				div()
					.w_full()
					.px_4()
					.py(px(10.0))
					.border_t_1()
					.border_color(theme::border_subtle())
					.flex()
					.items_center()
					.justify_between()
					.child(
						div()
							.text_xs()
							.text_color(theme::text_muted())
							.child(format!("v{}", update::CURRENT_VERSION)),
					)
					.child(
						div()
							.text_xs()
							.text_color(theme::text_muted())
							.child("Esc"),
					),
			);

		let settings_card = || {
			div()
				.w_full()
				.p_5()
				.rounded_xl()
				.bg(theme::bg_panel())
				.border_1()
				.border_color(theme::border_subtle())
				.flex()
				.flex_col()
				.gap_3()
		};

		let mut content = div()
			.w_full()
			.max_w(px(760.0))
			.mx_auto()
			.flex()
			.flex_col()
			.gap_5();

		match category {
			SettingsCategory::General => {
				let mut lang_row = div().flex().flex_wrap().items_center().gap_2();
				for loc in UiLocale::ALL {
					lang_row = lang_row.child(option_pill(
						SharedString::from(format!("settings-lang-{}", loc.code())),
						loc.native_name(),
						locale == loc,
						cx.listener(move |view, _, _, cx| view.set_locale(loc, cx)),
					));
				}

				let active_id = self.orchestrator.active_session_id();
				let old_count = self
					.past_sessions
					.iter()
					.filter(|item| item.session_id != active_id)
					.count();

				let storage_action = if old_count == 0 {
					div()
						.text_xs()
						.text_color(theme::text_muted())
						.child(s.settings_storage_none)
						.into_any_element()
				} else if self.confirm_clear_old_sessions {
					div()
						.flex()
						.flex_wrap()
						.items_center()
						.gap_2()
						.child(action_button(
							"btn-confirm-clear-sessions",
							i18n::fmt_confirm_clear_sessions(locale, old_count),
							ButtonVariant::Tinted(StatusTone::Bad),
							true,
							cx.listener(|view, _, _, cx| view.clear_old_sessions(cx)),
						))
						.child(action_button(
							"btn-cancel-clear-sessions",
							s.sessions_cancel_clear_btn,
							ButtonVariant::Ghost,
							true,
							cx.listener(|view, _, _, cx| {
								view.confirm_clear_old_sessions = false;
								cx.notify();
							}),
						))
						.into_any_element()
				} else {
					div()
						.flex()
						.flex_wrap()
						.items_center()
						.gap_2()
						.child(action_button(
							"btn-clear-old-sessions",
							format!("{} ({old_count})", s.sessions_clear_old_btn),
							ButtonVariant::Subtle,
							true,
							cx.listener(|view, _, _, cx| {
								view.confirm_clear_old_sessions = true;
								cx.notify();
							}),
						))
						.into_any_element()
				};

				let render_asset_row = |item: &roarel_providers::registry::InstalledAssetInfo| {
					let tone = if item.installed {
						StatusTone::Good
					} else {
						StatusTone::Bad
					};
					let c = tone.colors();
					let badge = if item.installed {
						s.settings_runtime_status_ok
					} else {
						s.settings_runtime_status_missing
					};
					let pill_text = if item.installed && item.size_bytes > 0 {
						format!("{badge} · {}", item.format_size())
					} else {
						badge.to_string()
					};
					div()
						.w_full()
						.px_3()
						.py_2()
						.rounded(px(8.0))
						.bg(theme::bg_elevated())
						.border_1()
						.border_color(theme::border_subtle())
						.flex()
						.items_center()
						.justify_between()
						.gap_3()
						.child(
							div()
								.flex_1()
								.min_w(px(0.0))
								.flex()
								.flex_col()
								.gap(px(2.0))
								.child(
									div()
										.text_xs()
										.font_weight(FontWeight::MEDIUM)
										.text_color(theme::text_primary())
										.child(format!("{} · {}", item.role, item.name)),
								)
								.child(
									div()
										.text_xs()
										.text_color(theme::text_muted())
										.child(item.accelerator.clone()),
								),
						)
						.child(
							div()
								.px(px(8.0))
								.py(px(2.0))
								.rounded_full()
								.bg(c.bg)
								.border_1()
								.border_color(c.border)
								.text_xs()
								.text_color(c.fg)
								.child(pill_text),
						)
				};

				let mut accel_list = div().flex().flex_col().gap(px(6.0));
				for item in &self.runtime_info.accelerators {
					accel_list = accel_list.child(render_asset_row(item));
				}

				let mut model_list = div().flex().flex_col().gap(px(6.0));
				for item in &self.runtime_info.models {
					model_list = model_list.child(render_asset_row(item));
				}

				let is_downloading = self.bootstrap_state.is_downloading();
				let show_settings_progress = matches!(
					self.bootstrap_state,
					BootstrapUiState::Downloading(_)
						| BootstrapUiState::Paused(_)
						| BootstrapUiState::Failed { .. }
				);

				let core_action_bar: AnyElement = if self.bootstrap_inventory.needs_core_setup {
					let primary_label = if self.bootstrap_inventory.core_partial_bytes > 0 {
						s.setup_resume_btn
					} else {
						s.setup_settings_download_missing_btn
					};
					div()
						.w_full()
						.p_3()
						.rounded_lg()
						.bg(StatusTone::Warn.colors().bg)
						.border_1()
						.border_color(StatusTone::Warn.colors().border)
						.flex()
						.flex_col()
						.gap_2()
						.child(
							div()
								.text_xs()
								.text_color(StatusTone::Warn.colors().fg)
								.child(s.setup_missing_core_hint),
						)
						.child(
							div()
								.flex()
								.flex_wrap()
								.items_center()
								.gap_2()
								.child(action_button(
									"settings-download-core",
									primary_label,
									ButtonVariant::Primary,
									!is_downloading,
									cx.listener(|view, _, _, cx| {
										view.start_bootstrap_download(cx);
									}),
								))
								.child(action_button(
									"settings-open-setup",
									s.setup_open_setup_btn,
									ButtonVariant::Subtle,
									true,
									cx.listener(|view, _, window, cx| {
										view.open_setup_page(window, cx);
									}),
								))
								.child(action_button(
									"settings-rescan-missing",
									s.setup_rescan_btn,
									ButtonVariant::Ghost,
									!is_downloading,
									cx.listener(|view, _, _, cx| {
										view.rescan_bootstrap_inventory(cx);
									}),
								)),
						)
						.into_any_element()
				} else {
					div()
						.w_full()
						.flex()
						.flex_wrap()
						.items_center()
						.justify_between()
						.gap_2()
						.child(status_pill(s.setup_core_ready_badge, StatusTone::Good, true))
						.child(
							div()
								.flex()
								.flex_wrap()
								.items_center()
								.gap_2()
								.when(!self.engines_ready, |el| {
									el.child(action_button(
										"settings-retry-load-engines",
										s.setup_retry_load_engines_btn,
										ButtonVariant::Tonal,
										!is_downloading,
										cx.listener(|view, _, _, cx| {
											view.loading_banner = Some(SharedString::from(
												view.strings().status_starting_engines,
											));
											view.orchestrator.retry_load_engines();
											cx.notify();
										}),
									))
								})
								.child(action_button(
									"settings-rescan-ready",
									s.setup_rescan_btn,
									ButtonVariant::Subtle,
									!is_downloading,
									cx.listener(|view, _, _, cx| {
										view.rescan_bootstrap_inventory(cx);
									}),
								)),
						)
						.into_any_element()
				};

				content = content
					.child(
						settings_card()
							.child(section_label(s.settings_sec_runtime))
							.child(
								div()
									.text_xs()
									.text_color(theme::text_muted())
									.child(format!(
										"{} ({}, {})",
										s.settings_runtime_desc,
										self.runtime_info.profile_name,
										self.runtime_info.format_total_models_size()
									)),
							)
							.child(core_action_bar)
							.child(self.render_mirror_selector("settings-mirror", cx))
							.when(show_settings_progress, |el| {
								el.child(self.render_bootstrap_progress_panel("settings", cx))
							})
							.child(
								div()
									.pt_2()
									.text_xs()
									.font_weight(FontWeight::SEMIBOLD)
									.text_color(theme::text_secondary())
									.child(s.settings_runtime_accel_label),
							)
							.child(accel_list)
							.child(
								div()
									.pt_2()
									.text_xs()
									.font_weight(FontWeight::SEMIBOLD)
									.text_color(theme::text_secondary())
									.child(s.settings_runtime_models_label),
							)
							.child(model_list),
					)
					.child(
						settings_card()
							.child(section_label(s.settings_sec_language))
							.child(
								div()
									.text_xs()
									.text_color(theme::text_muted())
									.child(s.settings_language_desc),
							)
							.child(lang_row),
					)
					.child(
						settings_card()
							.child(section_label(s.settings_sec_storage))
							.child(
								div()
									.text_xs()
									.text_color(theme::text_muted())
									.child(s.settings_storage_desc),
							)
							.child(storage_action),
					);
			}
			SettingsCategory::VoiceAndAccent => {
				let active_voice_idx = self.current_voice_index();
				let active_rate_idx = self.current_rate_index();

				let accent_row = div()
					.flex()
					.flex_wrap()
					.items_center()
					.gap_2()
					.child(option_pill(
						"settings-accent-us",
						s.accent_us_label,
						self.settings.target_accent == TargetAccent::GeneralAmerican,
						cx.listener(|view, _, _, cx| {
							view.set_target_accent(TargetAccent::GeneralAmerican, cx);
						}),
					))
					.child(option_pill(
						"settings-accent-uk",
						s.accent_uk_label,
						self.settings.target_accent == TargetAccent::BritishRp,
						cx.listener(|view, _, _, cx| {
							view.set_target_accent(TargetAccent::BritishRp, cx);
						}),
					));

				let mut us_voices_row = div().flex().flex_wrap().items_center().gap_2();
				let mut uk_voices_row = div().flex().flex_wrap().items_center().gap_2();
				for (vi, &(vid, vlabel, vaccent)) in QWEN3_VOICE_PRESETS.iter().enumerate() {
					let pill = option_pill(
						SharedString::from(format!("settings-voice-{vid}")),
						vlabel,
						vi == active_voice_idx,
						cx.listener(move |view, _, _, cx| {
							view.settings.voice_id = Some(vid.to_string());
							view.settings.target_accent = vaccent;
							view.apply_settings(cx);
						}),
					);
					match vaccent {
						TargetAccent::GeneralAmerican => {
							us_voices_row = us_voices_row.child(pill);
						}
						TargetAccent::BritishRp => {
							uk_voices_row = uk_voices_row.child(pill);
						}
					}
				}

				let mut rate_row = div().flex().flex_wrap().items_center().gap_2();
				for (ri, &r) in SPEECH_RATES.iter().enumerate() {
					rate_row = rate_row.child(option_pill(
						SharedString::from(format!("settings-rate-{ri}")),
						format!("{r:.2}x"),
						ri == active_rate_idx,
						cx.listener(move |view, _, _, cx| {
							view.settings.speech_rate = r;
							view.apply_settings(cx);
						}),
					));
				}

				let test_active = self.is_demo_tag_active("btn-test-voice");
				let test_btn = action_button(
					"btn-test-voice",
					if test_active {
						s.stop_short_btn
					} else {
						s.settings_test_voice
					},
					if test_active {
						ButtonVariant::Tinted(StatusTone::Bad)
					} else {
						ButtonVariant::Tonal
					},
					test_active || self.engines_ready,
					cx.listener(|view, _, _, cx| {
						let sample = match view.settings.target_accent {
							TargetAccent::BritishRp => {
								view.strings().settings_test_voice_sample_uk.to_string()
							}
							TargetAccent::GeneralAmerican => {
								view.strings().settings_test_voice_sample.to_string()
							}
						};
						view.toggle_demo_speech("btn-test-voice", sample, None, cx);
					}),
				);

				content = content
					.child(
						settings_card()
							.child(section_label(s.settings_target_accent))
							.child(
								div()
									.text_xs()
									.text_color(theme::text_muted())
									.child(s.settings_target_accent_desc),
							)
							.child(accent_row),
					)
					.child(
						settings_card()
							.child(
								div()
									.w_full()
									.flex()
									.items_center()
									.justify_between()
									.gap_2()
									.child(section_label(s.settings_tutor_voice))
									.child(test_btn),
							)
							.child(
								div()
									.w_full()
									.flex()
									.flex_col()
									.gap_2()
									.child(
										div()
											.text_xs()
											.font_weight(FontWeight::MEDIUM)
											.text_color(
												if self.settings.target_accent
													== TargetAccent::GeneralAmerican
												{
													theme::text_primary()
												} else {
													theme::text_muted()
												},
											)
											.child(s.accent_us_label),
									)
									.child(us_voices_row),
							)
							.child(
								div()
									.w_full()
									.pt_1()
									.flex()
									.flex_col()
									.gap_2()
									.child(
										div()
											.text_xs()
											.font_weight(FontWeight::MEDIUM)
											.text_color(
												if self.settings.target_accent
													== TargetAccent::BritishRp
												{
													theme::text_primary()
												} else {
													theme::text_muted()
												},
											)
											.child(s.accent_uk_label),
									)
									.child(uk_voices_row),
							),
					)
					.child(
						settings_card()
							.child(section_label(s.settings_speech_rate))
							.child(rate_row),
					);
			}
			SettingsCategory::Recording => {
				let live = self.mic_test.live_level;
				let header_status = if self.mic_test.is_recording
					|| live.status != AudioLevelStatus::Silent
				{
					live.status
				} else if let Some(clip) = self.mic_test.last_clip {
					clip.metrics.status
				} else {
					live.status
				};
				let (header_status_label, header_status_tone) =
					mic_status_label_and_tone(header_status, s);
				let (_, live_tone) = mic_status_label_and_tone(live.status, s);
				let live_colors = live_tone.colors();
				let rms_frac = dbfs_to_meter_fraction(live.rms_dbfs);
				let peak_hold_frac = dbfs_to_meter_fraction(self.mic_test.peak_hold_dbfs);
				let target_frac = dbfs_to_meter_fraction(MIC_TARGET_DBFS);

				let input_summary = format_audio_device_summary(
					self.mic_test.device_info.input_device_name.as_deref(),
					self.mic_test.device_info.input_sample_rate_hz,
					self.mic_test.device_info.input_channels,
					s.settings_mic_device_none,
				);
				let output_summary = format_audio_device_summary(
					self.mic_test.device_info.output_device_name.as_deref(),
					self.mic_test.device_info.output_sample_rate_hz,
					self.mic_test.device_info.output_channels,
					s.settings_mic_device_none,
				);

				let mut mic_controls = div().flex().flex_wrap().items_center().gap_2().child(
					action_button(
						"btn-mic-test-record",
						if self.mic_test.is_recording {
							s.settings_mic_stop_btn
						} else {
							s.settings_mic_record_btn
						},
						if self.mic_test.is_recording {
							ButtonVariant::Tinted(StatusTone::Bad)
						} else {
							ButtonVariant::Primary
						},
						self.has_audio_hw,
						cx.listener(|view, _, _, cx| view.toggle_mic_test_recording(cx)),
					),
				);

				if self.mic_test.is_recording {
					mic_controls = mic_controls.child(self.render_inline_waveform());
				} else if let Some(clip) = self.mic_test.last_clip {
					let raw_active = self.is_demo_tag_active(MIC_TEST_RAW_TAG);
					let norm_active = self.is_demo_tag_active(MIC_TEST_NORM_TAG);
					mic_controls = mic_controls
						.child(action_button(
							"btn-mic-test-replay-raw",
							if raw_active {
								s.settings_mic_stop_playback_btn
							} else {
								s.settings_mic_replay_raw_btn
							},
							if raw_active {
								ButtonVariant::Tonal
							} else {
								ButtonVariant::Subtle
							},
							self.has_audio_hw,
							cx.listener(|view, _, _, cx| {
								view.replay_mic_test(MicTestReplayMode::Raw, cx);
							}),
						))
						.child(action_button(
							"btn-mic-test-replay-norm",
							if norm_active {
								SharedString::from(s.settings_mic_stop_playback_btn)
							} else {
								SharedString::from(i18n::fmt_mic_replay_norm_btn(
									locale,
									clip.recommended_replay_gain_db,
								))
							},
							if norm_active {
								ButtonVariant::Tinted(StatusTone::Good)
							} else {
								ButtonVariant::Tonal
							},
							self.has_audio_hw,
							cx.listener(|view, _, _, cx| {
								view.replay_mic_test(MicTestReplayMode::Normalized, cx);
							}),
						));
				}

				let mut mic_card = settings_card()
					.child(
						div()
							.w_full()
							.flex()
							.items_center()
							.justify_between()
							.gap_2()
							.child(section_label(s.settings_mic_test_title))
							.child(status_pill(header_status_label, header_status_tone, true)),
					)
					.child(
						div()
							.text_xs()
							.text_color(theme::text_muted())
							.child(s.settings_mic_test_desc),
					)
					.child(
						div()
							.w_full()
							.p_3()
							.rounded_lg()
							.bg(theme::bg_elevated())
							.border_1()
							.border_color(theme::border_subtle())
							.flex()
							.flex_col()
							.gap(px(6.0))
							.child(
								div()
									.w_full()
									.flex()
									.items_center()
									.justify_between()
									.gap_3()
									.child(
										div()
											.text_xs()
											.text_color(theme::text_muted())
											.flex_shrink_0()
											.child(s.settings_mic_input_device),
									)
									.child(
										div()
											.text_xs()
											.text_color(
												if self.mic_test.device_info.input_device_name.is_some()
												{
													theme::text_primary()
												} else {
													theme::text_muted()
												},
											)
											.whitespace_nowrap()
											.overflow_hidden()
											.text_ellipsis()
											.child(input_summary),
									),
							)
							.child(
								div()
									.w_full()
									.flex()
									.items_center()
									.justify_between()
									.gap_3()
									.child(
										div()
											.text_xs()
											.text_color(theme::text_muted())
											.flex_shrink_0()
											.child(s.settings_mic_output_device),
									)
									.child(
										div()
											.text_xs()
											.text_color(
												if self.mic_test.device_info.output_device_name.is_some()
												{
													theme::text_primary()
												} else {
													theme::text_muted()
												},
											)
											.whitespace_nowrap()
											.overflow_hidden()
											.text_ellipsis()
											.child(output_summary),
									),
							),
					)
					.child(
						div()
							.w_full()
							.flex()
							.flex_col()
							.gap(px(6.0))
							.child(
								div()
									.w_full()
									.flex()
									.items_center()
									.justify_between()
									.gap_2()
									.child(
										div()
											.text_xs()
											.font_weight(FontWeight::MEDIUM)
											.text_color(theme::text_secondary())
											.child(s.settings_mic_live_level),
									)
									.child(
										div()
											.text_xs()
											.text_color(theme::text_muted())
											.child(format_live_level_readout(
												live.rms_dbfs,
												live.peak_dbfs,
											)),
									),
							)
							.child(
								div()
									.relative()
									.w_full()
									.h(px(10.0))
									.rounded_full()
									.bg(theme::bg_elevated())
									.border_1()
									.border_color(theme::border_subtle())
									.overflow_hidden()
									.child(
										div()
											.absolute()
											.top_0()
											.bottom_0()
											.left_0()
											.w(relative(rms_frac))
											.rounded_full()
											.bg(live_colors.dot),
									)
									.child(
										div()
											.absolute()
											.top_0()
											.bottom_0()
											.left(relative(target_frac))
											.w(px(1.5))
											.bg(theme::border_strong()),
									)
									.when(peak_hold_frac > 0.01, |el| {
										el.child(
											div()
												.absolute()
												.top_0()
												.bottom_0()
												.left(relative(peak_hold_frac.min(0.992)))
												.w(px(2.5))
												.rounded_full()
												.bg(live_colors.fg),
										)
									}),
							),
					)
					.child(mic_controls);

				if self.mic_test.too_short_notice {
					let warn = StatusTone::Warn.colors();
					mic_card = mic_card.child(
						div()
							.w_full()
							.p_3()
							.rounded_lg()
							.bg(warn.bg)
							.border_1()
							.border_color(warn.border)
							.text_xs()
							.text_color(warn.fg)
							.child(s.settings_mic_too_short),
					);
				} else if let Some(clip) = self.mic_test.last_clip {
					let (clip_label, clip_tone) =
						mic_status_label_and_tone(clip.metrics.status, s);
					let clip_hint = mic_status_hint(clip.metrics.status, s);
					mic_card = mic_card.child(
						div()
							.w_full()
							.p_3()
							.rounded_lg()
							.bg(theme::bg_elevated())
							.border_1()
							.border_color(theme::border_subtle())
							.flex()
							.flex_col()
							.gap(px(6.0))
							.child(
								div()
									.w_full()
									.flex()
									.items_center()
									.justify_between()
									.gap_2()
									.child(
										div()
											.text_xs()
											.font_weight(FontWeight::MEDIUM)
											.text_color(theme::text_primary())
											.child(i18n::fmt_mic_clip_stats(
												locale,
												clip.duration_ms,
												clip.metrics.active_rms_dbfs,
												clip.metrics.peak_dbfs,
											)),
									)
									.child(status_pill(clip_label, clip_tone, true)),
							)
							.child(
								div()
									.text_xs()
									.text_color(theme::text_secondary())
									.child(clip_hint),
							),
					);
				}

				let mode_row = div()
					.flex()
					.flex_wrap()
					.items_center()
					.gap_2()
					.child(option_pill(
						"settings-mode-toggle",
						s.settings_mode_toggle,
						self.settings.turn_mode == TurnModeConfig::ToggleToTalk,
						cx.listener(|view, _, _, cx| {
							view.settings.turn_mode = TurnModeConfig::ToggleToTalk;
							view.apply_settings(cx);
						}),
					))
					.child(option_pill(
						"settings-mode-ptt",
						s.settings_mode_ptt,
						self.settings.turn_mode == TurnModeConfig::PushToTalk,
						cx.listener(|view, _, _, cx| {
							view.settings.turn_mode = TurnModeConfig::PushToTalk;
							view.apply_settings(cx);
						}),
					))
					.child(option_pill(
						"settings-mode-hf",
						s.settings_mode_hands_free,
						self.settings.turn_mode == TurnModeConfig::HandsFree,
						cx.listener(|view, _, _, cx| {
							view.settings.turn_mode = TurnModeConfig::HandsFree;
							view.apply_settings(cx);
						}),
					));

				let is_hands_free = self.settings.turn_mode == TurnModeConfig::HandsFree;
				content = content
					.child(mic_card)
					.child(
						settings_card()
							.child(section_label(s.settings_turn_mode))
							.child(mode_row),
					)
					.child(
						settings_card()
							.when(is_hands_free, |el| {
								el.border_color(theme::primary_container_border())
							})
							.when(!is_hands_free, |el| el.opacity(0.55))
							.child(
								div()
									.w_full()
									.flex()
									.items_center()
									.justify_between()
									.gap_2()
									.child(section_label(s.settings_silence_grace))
									.child(
										div()
											.flex()
											.items_center()
											.gap_2()
											.child(action_button(
												"settings-grace-down",
												"-0.3s",
												ButtonVariant::Subtle,
												is_hands_free,
												cx.listener(|view, _, _, cx| {
													view.adjust_grace_ms(-300, cx);
												}),
											))
											.child(status_pill(
												i18n::fmt_grace_seconds(
													self.settings.silence_grace_ms,
												),
												if is_hands_free {
													StatusTone::Primary
												} else {
													StatusTone::Neutral
												},
												false,
											))
											.child(action_button(
												"settings-grace-up",
												"+0.3s",
												ButtonVariant::Subtle,
												is_hands_free,
												cx.listener(|view, _, _, cx| {
													view.adjust_grace_ms(300, cx);
												}),
											)),
									),
							),
					);
			}
			SettingsCategory::Learning => {
				let mut scenario_row = div().flex().flex_wrap().items_center().gap_2();
				for id in ScenarioId::ALL {
					scenario_row = scenario_row.child(option_pill(
						SharedString::from(format!("settings-scenario-{}", id.slug())),
						scenario_spec(id).title.get(locale),
						self.scenario_id == id,
						cx.listener(move |view, _, _, cx| view.select_scenario(id, cx)),
					));
				}

				let mut turns_row = div().flex().flex_wrap().items_center().gap_2();
				for &n in MISSION_TURN_OPTIONS {
					turns_row = turns_row.child(option_pill(
						SharedString::from(format!("settings-turns-{n}")),
						i18n::fmt_mission_turns_option(locale, n),
						self.settings.mission_target_turns == n,
						cx.listener(move |view, _, _, cx| {
							view.settings.mission_target_turns = n;
							view.apply_settings(cx);
						}),
					));
				}

				let mut prof_row = div().flex().flex_wrap().items_center().gap_2();
				for &lvl in PROFICIENCY_LEVELS {
					prof_row = prof_row.child(option_pill(
						SharedString::from(format!("settings-level-{lvl}")),
						lvl,
						self.settings.proficiency_level.eq_ignore_ascii_case(lvl),
						cx.listener(move |view, _, _, cx| {
							view.settings.proficiency_level = lvl.to_string();
							view.apply_settings(cx);
						}),
					));
				}

				let guided_row = div()
					.flex()
					.flex_wrap()
					.items_center()
					.gap_2()
					.child(option_pill(
						"settings-guided-on",
						s.settings_guided_on,
						self.settings.guided_uptake,
						cx.listener(|view, _, _, cx| {
							view.settings.guided_uptake = true;
							view.apply_settings(cx);
						}),
					))
					.child(option_pill(
						"settings-guided-off",
						s.settings_guided_off,
						!self.settings.guided_uptake,
						cx.listener(|view, _, _, cx| {
							view.settings.guided_uptake = false;
							view.apply_settings(cx);
						}),
					));

				content = content
					.child(
						settings_card()
							.child(section_label(s.settings_scenario_label))
							.child(
								div()
									.text_xs()
									.text_color(theme::text_muted())
									.child(s.settings_scenario_desc),
							)
							.child(scenario_row),
					)
					.child(
						settings_card()
							.child(section_label(s.settings_mission_length))
							.child(
								div()
									.text_xs()
									.text_color(theme::text_muted())
									.child(s.settings_mission_length_desc),
							)
							.child(turns_row),
					)
					.child(
						settings_card()
							.child(section_label(s.settings_proficiency))
							.child(prof_row),
					)
					.child(
						settings_card()
							.child(section_label(s.settings_guided_uptake))
							.child(
								div()
									.text_xs()
									.text_color(theme::text_muted())
									.child(s.settings_guided_uptake_desc),
							)
							.child(guided_row),
					);
			}
			SettingsCategory::Updates => {
				content = content.child(self.render_settings_updates_section(cx));
			}
		}

		let header_bar = div()
			.w_full()
			.h(px(56.0))
			.flex_shrink_0()
			.px_8()
			.border_b_1()
			.border_color(theme::border_subtle())
			.flex()
			.items_center()
			.justify_between()
			.gap_3()
			.child(
				div()
					.flex_1()
					.min_w(px(0.0))
					.flex()
					.flex_col()
					.gap(px(2.0))
					.child(
						div()
							.text_base()
							.font_weight(FontWeight::SEMIBOLD)
							.text_color(theme::text_primary())
							.child(category.label(s)),
					)
					.child(
						div()
							.text_xs()
							.text_color(theme::text_muted())
							.child(s.settings_subtitle),
					),
			)
			.child(action_button(
				"btn-settings-close-top",
				s.close_esc,
				ButtonVariant::Ghost,
				true,
				cx.listener(|view, _, window, cx| {
					view.return_to_chat_page(window, cx);
				}),
			));

		div()
			.flex_1()
			.min_h(px(0.0))
			.w_full()
			.overflow_hidden()
			.bg(theme::bg_canvas())
			.flex()
			.flex_row()
			.child(settings_rail)
			.child(
				div()
					.flex_1()
					.min_w(px(0.0))
					.h_full()
					.bg(theme::bg_canvas())
					.flex()
					.flex_col()
					.child(header_bar)
					.child(
						div()
							.id("settings-page-scroll")
							.flex_1()
							.min_w(px(0.0))
							.min_h(px(0.0))
							.overflow_y_scroll()
							.px_8()
							.py_6()
							.child(content),
					),
			)
			.into_any_element()
	}

	fn render_settings_updates_section(&self, cx: &mut Context<Self>) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();
		let supported = update::supports_updates();
		let busy = matches!(
			self.app_update,
			AppUpdateState::Checking
				| AppUpdateState::Downloading { .. }
				| AppUpdateState::Extracting
		);

		let header_right: AnyElement = if supported {
			let check_label = if matches!(self.app_update, AppUpdateState::Checking) {
				s.settings_checking_updates
			} else {
				s.settings_check_updates_btn
			};
			action_button(
				"settings-check-updates",
				check_label,
				ButtonVariant::Tonal,
				!busy,
				cx.listener(|view, _, _, cx| view.check_app_updates(cx)),
			)
			.into_any_element()
		} else {
			status_pill(s.settings_local_build_badge, StatusTone::Neutral, false).into_any_element()
		};

		let mut status_panel = div()
			.w_full()
			.p_3()
			.rounded_lg()
			.bg(theme::bg_card())
			.border_1()
			.border_color(theme::border_subtle())
			.flex()
			.flex_col()
			.gap_2();

		let mut status_top = div()
			.w_full()
			.flex()
			.flex_wrap()
			.items_center()
			.justify_between()
			.gap_2()
			.child(
				div()
					.text_sm()
					.font_weight(FontWeight::MEDIUM)
					.text_color(theme::text_primary())
					.child(i18n::fmt_current_version(locale, update::CURRENT_VERSION)),
			);

		if supported {
			let badge: Option<(SharedString, StatusTone)> = match &self.app_update {
				AppUpdateState::Idle => None,
				AppUpdateState::Checking => {
					Some((s.settings_checking_updates.into(), StatusTone::Info))
				}
				AppUpdateState::UpToDate => Some((s.settings_up_to_date.into(), StatusTone::Good)),
				AppUpdateState::Available(r) => Some((
					i18n::fmt_update_available(locale, &r.version).into(),
					StatusTone::Primary,
				)),
				AppUpdateState::Downloading {
					version,
					downloaded,
					total,
				} => Some((
					i18n::fmt_update_downloading(locale, version, *downloaded, *total).into(),
					StatusTone::Info,
				)),
				AppUpdateState::Extracting => {
					Some((s.settings_extracting_update.into(), StatusTone::Info))
				}
				AppUpdateState::ReadyToRestart(st) => Some((
					i18n::fmt_update_ready(locale, &st.version).into(),
					StatusTone::Good,
				)),
				AppUpdateState::Failed { .. } => Some((s.status_failed.into(), StatusTone::Bad)),
			};
			if let Some((label, tone)) = badge {
				status_top = status_top.child(status_pill(label, tone, true));
			}
		}

		status_panel = status_panel.child(status_top);

		if !supported {
			status_panel = status_panel
				.child(
					div()
						.text_xs()
						.line_height(relative(1.45))
						.text_color(theme::text_secondary())
						.child(s.settings_local_build_note),
				)
				.child(
					div().pt_1().flex().flex_wrap().items_center().gap_2().child(
						action_button(
							"settings-open-releases-local",
							s.settings_open_releases_btn,
							ButtonVariant::Subtle,
							true,
							cx.listener(|_, _, _, cx| {
								cx.open_url(&update::releases_page_url());
							}),
						),
					),
				);
		} else {
			match &self.app_update {
				AppUpdateState::Idle | AppUpdateState::Checking | AppUpdateState::UpToDate => {
					status_panel = status_panel.child(
						div().pt_1().flex().flex_wrap().items_center().gap_2().child(
							action_button(
								"settings-open-releases",
								s.settings_open_releases_btn,
								ButtonVariant::Subtle,
								true,
								cx.listener(|_, _, _, cx| {
									cx.open_url(&update::releases_page_url());
								}),
							),
						),
					);
				}
				AppUpdateState::Available(r) => {
					let notes_url = r.html_url.clone();
					if let Some(notes) = &r.notes {
						status_panel = status_panel.child(
							div()
								.w_full()
								.p_2()
								.rounded_md()
								.bg(theme::bg_panel())
								.border_1()
								.border_color(theme::border_subtle())
								.text_xs()
								.line_height(relative(1.45))
								.text_color(theme::text_secondary())
								.child(notes.clone()),
						);
					}
					status_panel = status_panel.child(
						div()
							.pt_1()
							.flex()
							.flex_wrap()
							.items_center()
							.gap_2()
							.child(action_button(
								"settings-download-update",
								s.settings_download_update_btn,
								ButtonVariant::Primary,
								true,
								cx.listener(|view, _, _, cx| view.download_app_update(cx)),
							))
							.child(action_button(
								"settings-release-notes",
								s.settings_view_release_notes_btn,
								ButtonVariant::Subtle,
								true,
								cx.listener(move |_, _, _, cx| {
									cx.open_url(&notes_url);
								}),
							)),
					);
				}
				AppUpdateState::Downloading {
					version,
					downloaded,
					total,
				} => {
					let frac = total
						.filter(|&t| t > 0)
						.map(|t| (*downloaded as f32 / t as f32).clamp(0.02, 1.0))
						.unwrap_or(0.25);
					status_panel = status_panel
						.child(
							div()
								.w_full()
								.h(px(6.0))
								.rounded_full()
								.bg(theme::bg_elevated())
								.overflow_hidden()
								.child(
									div()
										.h_full()
										.w(relative(frac))
										.rounded_full()
										.bg(theme::primary()),
								),
						)
						.child(
							div()
								.text_xs()
								.text_color(theme::text_muted())
								.child(i18n::fmt_update_downloading(
									locale,
									version,
									*downloaded,
									*total,
								)),
						);
				}
				AppUpdateState::Extracting => {
					status_panel = status_panel
						.child(
							div()
								.w_full()
								.h(px(6.0))
								.rounded_full()
								.bg(theme::bg_elevated())
								.overflow_hidden()
								.child(div().h_full().w_full().rounded_full().bg(theme::primary())),
						)
						.child(
							div()
								.text_xs()
								.text_color(theme::text_secondary())
								.child(s.settings_extracting_update),
						);
				}
				AppUpdateState::ReadyToRestart(st) => {
					let notes_url = st.html_url.clone();
					status_panel = status_panel.child(
						div()
							.pt_1()
							.flex()
							.flex_wrap()
							.items_center()
							.gap_2()
							.child(action_button(
								"settings-restart-update",
								s.settings_restart_update_btn,
								ButtonVariant::Primary,
								true,
								cx.listener(|view, _, _, cx| view.restart_and_apply_update(cx)),
							))
							.child(action_button(
								"settings-staged-notes",
								s.settings_view_release_notes_btn,
								ButtonVariant::Subtle,
								true,
								cx.listener(move |_, _, _, cx| {
									cx.open_url(&notes_url);
								}),
							)),
					);
				}
				AppUpdateState::Failed { kind, release } => {
					let has_release = release.is_some();
					let fallback_url = release
						.as_ref()
						.map(|r| r.html_url.clone())
						.unwrap_or_else(update::releases_page_url);
					status_panel = status_panel
						.child(
							div()
								.text_xs()
								.line_height(relative(1.45))
								.text_color(StatusTone::Bad.colors().fg)
								.child(update_failure_message(s, *kind)),
						)
						.child(
							div()
								.pt_1()
								.flex()
								.flex_wrap()
								.items_center()
								.gap_2()
								.child(action_button(
									"settings-retry-update",
									s.settings_retry_update_btn,
									ButtonVariant::Tonal,
									true,
									cx.listener(move |view, _, _, cx| {
										if has_release {
											view.download_app_update(cx);
										} else {
											view.check_app_updates(cx);
										}
									}),
								))
								.child(action_button(
									"settings-err-open-releases",
									s.settings_open_releases_btn,
									ButtonVariant::Subtle,
									true,
									cx.listener(move |_, _, _, cx| {
										cx.open_url(&fallback_url);
									}),
								)),
						);
				}
			}
		}

		let auto_check_row = div()
			.w_full()
			.flex()
			.flex_wrap()
			.items_center()
			.justify_between()
			.gap_2()
			.child(
				div()
					.text_sm()
					.font_weight(FontWeight::MEDIUM)
					.text_color(theme::text_primary())
					.child(s.settings_auto_check_updates),
			)
			.child(
				div()
					.flex()
					.items_center()
					.gap_2()
					.child(option_pill(
						"settings-autocheck-on",
						s.settings_guided_on,
						self.settings.auto_check_updates,
						cx.listener(|view, _, _, cx| {
							view.settings.auto_check_updates = true;
							view.apply_settings(cx);
						}),
					))
					.child(option_pill(
						"settings-autocheck-off",
						s.settings_guided_off,
						!self.settings.auto_check_updates,
						cx.listener(|view, _, _, cx| {
							view.settings.auto_check_updates = false;
							view.apply_settings(cx);
						}),
					)),
			);

		div()
			.w_full()
			.p_4()
			.rounded_xl()
			.bg(theme::bg_panel())
			.border_1()
			.border_color(theme::border_subtle())
			.flex()
			.flex_col()
			.gap_3()
			.child(
				div()
					.w_full()
					.flex()
					.items_start()
					.justify_between()
					.gap_3()
					.child(
						div()
							.flex_1()
							.min_w(px(0.0))
							.flex()
							.flex_col()
							.gap_1()
							.child(section_label(s.settings_sec_updates))
							.child(
								div()
									.text_xs()
									.text_color(theme::text_muted())
									.child(s.settings_updates_desc),
							),
					)
					.child(header_right),
			)
			.child(status_panel)
			.child(auto_check_row)
			.into_any_element()
	}

	fn render_interview_rubric_section(
		&self,
		kind: TechnicalInterviewKind,
		avg_pronunciation_pct: Option<f32>,
		user_turns: usize,
		cx: &mut Context<Self>,
	) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();
		let user_utterances: Vec<&str> = self
			.turns
			.iter()
			.filter(|t| t.role == TurnRole::User)
			.map(|t| t.fast_transcript.as_str())
			.collect();
		let scorecard = evaluate_technical_interview(
			kind,
			&user_utterances,
			self.scratchpad_input.text(),
			avg_pronunciation_pct,
		);
		let overall_tone = if scorecard.overall_pct >= 80 {
			StatusTone::Good
		} else if scorecard.overall_pct >= 55 {
			StatusTone::Warn
		} else {
			StatusTone::Bad
		};

		let mut dims_col = div().w_full().min_w(px(0.0)).flex().flex_col().gap_2();
		for dim in &scorecard.dimensions {
			let dim_tone = if dim.score_pct >= 80 {
				StatusTone::Good
			} else if dim.score_pct >= 50 {
				StatusTone::Warn
			} else {
				StatusTone::Bad
			};
			let bar_color = dim_tone.colors().dot;
			let mut dim_card = div()
				.w_full()
				.min_w(px(0.0))
				.p_3()
				.rounded_xl()
				.bg(theme::bg_panel())
				.border_1()
				.border_color(theme::border_subtle())
				.flex()
				.flex_col()
				.gap(px(6.0))
				.child(
					div()
						.w_full()
						.flex()
						.items_center()
						.justify_between()
						.gap_2()
						.child(
							div()
								.text_sm()
								.font_weight(FontWeight::SEMIBOLD)
								.text_color(theme::text_primary())
								.child(dim.label.get(locale)),
						)
						.child(status_pill(format!("{}%", dim.score_pct), dim_tone, false)),
				)
				.child(
					div()
						.w_full()
						.h(px(6.0))
						.rounded_full()
						.bg(theme::bg_elevated())
						.overflow_hidden()
						.child(
							div()
								.h_full()
								.w(relative(dim.score_pct as f32 / 100.0))
								.rounded_full()
								.bg(bar_color),
						),
				);

			if !dim.matched_signals.is_empty() {
				let mut chips = div().flex().flex_wrap().gap(px(5.0));
				for sig in &dim.matched_signals {
					chips = chips.child(
						div()
							.px_2()
							.py(px(2.0))
							.rounded_full()
							.bg(theme::bg_elevated())
							.border_1()
							.border_color(theme::border_subtle())
							.text_xs()
							.text_color(theme::text_secondary())
							.child(sig.clone()),
					);
				}
				dim_card = dim_card.child(chips);
			}

			dim_card = dim_card.child(
				div()
					.text_xs()
					.line_height(relative(1.5))
					.text_color(theme::text_secondary())
					.child(dim.missing_tip.get(locale)),
			);
			dims_col = dims_col.child(dim_card);
		}

		let mut section = div()
			.w_full()
			.min_w(px(0.0))
			.flex()
			.flex_col()
			.gap_2()
			.child(
				div()
					.w_full()
					.flex()
					.flex_wrap()
					.items_center()
					.justify_between()
					.gap_2()
					.child(
						div()
							.flex()
							.flex_wrap()
							.items_center()
							.gap_2()
							.child(section_label(s.rubric_section_title))
							.child(status_pill(
								format!(
									"{} · {}% · {}",
									s.rubric_overall_label,
									scorecard.overall_pct,
									scorecard.verdict.get(locale)
								),
								overall_tone,
								true,
							)),
					)
					.child(action_button(
						"btn-generate-debrief",
						if self.debrief_generating {
							s.debrief_generating_btn
						} else {
							s.debrief_generate_btn
						},
						ButtonVariant::Tonal,
						!self.debrief_generating && user_turns > 0,
						cx.listener(move |view, _, _, cx| {
							view.trigger_interview_debrief(kind, cx);
						}),
					)),
			)
			.child(dims_col);

		if let Some(debrief) = &self.interview_debrief {
			let hire_tone = match debrief.hire_signal.as_str() {
				"Strong Hire" | "Hire" => StatusTone::Good,
				"Lean Hire" => StatusTone::Warn,
				_ => StatusTone::Bad,
			};
			let mut debrief_card = div()
				.w_full()
				.min_w(px(0.0))
				.p_4()
				.rounded_xl()
				.bg(theme::bg_panel())
				.border_1()
				.border_color(theme::primary_container_border())
				.flex()
				.flex_col()
				.gap_3()
				.child(
					div()
						.w_full()
						.flex()
						.flex_wrap()
						.items_center()
						.justify_between()
						.gap_2()
						.child(status_pill(debrief.hire_signal.clone(), hire_tone, true)),
				);

			if !debrief.summary_zh.trim().is_empty() {
				debrief_card = debrief_card.child(
					div()
						.text_sm()
						.line_height(relative(1.6))
						.text_color(theme::text_primary())
						.child(debrief.summary_zh.clone()),
				);
			}

			if !debrief.strengths_zh.is_empty() {
				let mut list = div()
					.w_full()
					.flex()
					.flex_col()
					.gap(px(4.0))
					.child(section_label(s.debrief_strengths_label));
				for item in &debrief.strengths_zh {
					list = list.child(
						div()
							.text_xs()
							.line_height(relative(1.55))
							.text_color(StatusTone::Good.colors().fg)
							.child(format!("• {item}")),
					);
				}
				debrief_card = debrief_card.child(list);
			}

			if !debrief.gaps_zh.is_empty() {
				let mut list = div()
					.w_full()
					.flex()
					.flex_col()
					.gap(px(4.0))
					.child(section_label(s.debrief_gaps_label));
				for item in &debrief.gaps_zh {
					list = list.child(
						div()
							.text_xs()
							.line_height(relative(1.55))
							.text_color(StatusTone::Warn.colors().fg)
							.child(format!("• {item}")),
					);
				}
				debrief_card = debrief_card.child(list);
			}

			if !debrief.model_answer_en.trim().is_empty() {
				let model_answer = debrief.model_answer_en.clone();
				let debrief_tag = SharedString::from("debrief-model-answer");
				let debrief_active = self.is_demo_tag_active(debrief_tag.as_ref());
				let debrief_tag_click = debrief_tag.clone();
				debrief_card = debrief_card.child(
					div()
						.w_full()
						.min_w(px(0.0))
						.p_3()
						.rounded_lg()
						.bg(theme::primary_container())
						.border_1()
						.border_color(theme::primary_container_border())
						.flex()
						.flex_col()
						.gap_2()
						.child(
							div()
								.w_full()
								.flex()
								.items_center()
								.justify_between()
								.gap_2()
								.child(section_label(s.debrief_model_answer_label))
								.child(action_button(
									debrief_tag,
									if debrief_active {
										s.stop_short_btn
									} else {
										s.summary_listen_btn
									},
									if debrief_active {
										ButtonVariant::Tinted(StatusTone::Bad)
									} else {
										ButtonVariant::Tonal
									},
									debrief_active || self.engines_ready,
									cx.listener(move |view, _, _, cx| {
										view.toggle_demo_speech(
											debrief_tag_click.clone(),
											model_answer.clone(),
											None,
											cx,
										);
									}),
								)),
						)
						.child(
							div()
								.text_sm()
								.line_height(relative(1.6))
								.text_color(theme::on_primary_container())
								.child(debrief.model_answer_en.clone()),
						),
				);
			}

			section = section.child(debrief_card);
		}

		section.into_any_element()
	}

	fn render_session_summary_modal(&self, cx: &mut Context<Self>) -> AnyElement {
		let s = self.strings();
		let cards: Vec<&CoachDiagnosis> = self
			.card_order
			.iter()
			.filter_map(|id| self.cards_by_turn.get(id))
			.collect();
		let retry_gains: HashMap<TurnId, f32> = self
			.retry_by_turn
			.iter()
			.map(|(&tid, out)| (tid, (out.after_score - out.before_score) * 100.0))
			.collect();
		let summary = build_session_summary(
			&self.mission,
			&self.turns,
			&cards,
			&self.learning_stages,
			&retry_gains,
		);

		let pron_val = summary
			.avg_pronunciation_pct
			.map(|p| format!("{p:.0}%"))
			.unwrap_or_else(|| "--".to_string());
		let gain_val = summary
			.best_retry_gain_pct
			.map(|g| {
				if g >= 0.0 {
					format!("+{g:.0}%")
				} else {
					format!("{g:.0}%")
				}
			})
			.unwrap_or_else(|| "--".to_string());

		let stats_row = div()
			.w_full()
			.flex()
			.flex_wrap()
			.gap_2()
			.child(summary_stat_card(
				s.summary_stat_turns,
				format!("{}/{}", summary.user_turns, summary.target_turns),
			))
			.child(summary_stat_card(
				s.summary_stat_phrases,
				format!("{}/{}", summary.targets_used, summary.targets_total),
			))
			.child(summary_stat_card(
				s.summary_stat_uptake,
				format!(
					"{}/{}",
					summary.uptake_completed, summary.total_diagnosed_turns
				),
			))
			.child(summary_stat_card(s.summary_stat_pronunciation, pron_val))
			.child(summary_stat_card(s.summary_stat_retry_gain, gain_val));

		let mut upgrades_col = div().w_full().min_w(px(0.0)).flex().flex_col().gap_2();
		if summary.upgrades.is_empty() {
			upgrades_col = upgrades_col.child(
				div()
					.p_4()
					.rounded_xl()
					.bg(theme::bg_panel())
					.border_1()
					.border_color(theme::border_subtle())
					.text_sm()
					.text_color(theme::text_secondary())
					.child(s.summary_no_upgrades),
			);
		} else {
			for (ui, up) in summary.upgrades.iter().enumerate() {
				let speak_upgraded = up.upgraded.clone();
				let mut card_div = div()
					.w_full()
					.min_w(px(0.0))
					.p_4()
					.rounded_xl()
					.bg(theme::bg_panel())
					.border_1()
					.border_color(theme::border_subtle())
					.flex()
					.flex_col()
					.gap_2()
					.child(
						div()
							.w_full()
							.flex()
							.items_start()
							.justify_between()
							.gap_2()
							.child(
								div()
									.flex_1()
									.min_w(px(0.0))
									.flex()
									.flex_col()
									.gap_1()
									.child(
										div()
											.text_xs()
											.text_color(theme::text_muted())
											.child(format!(
												"{}: {}",
												s.summary_original_label, up.original
											)),
									)
									.child(
										div()
											.text_sm()
											.font_weight(FontWeight::MEDIUM)
											.line_height(relative(1.55))
											.text_color(theme::text_primary())
											.child(format!(
												"{}: {}",
												s.summary_upgraded_label, up.upgraded
											)),
									),
							)
							.child(
								div()
									.flex()
									.items_center()
									.gap_2()
									.flex_shrink_0()
									.when_some(up.retry_delta_pct, |el, delta| {
										let label = if delta >= 0.0 {
											format!("+{delta:.0}%")
										} else {
											format!("{delta:.0}%")
										};
										let tone = if delta >= 0.0 {
											StatusTone::Good
										} else {
											StatusTone::Warn
										};
										el.child(status_pill(label, tone, false))
									})
									.child({
										let sum_tag = SharedString::from(format!("summary-listen-{ui}"));
										let sum_active = self.is_demo_tag_active(sum_tag.as_ref());
										let sum_tag_click = sum_tag.clone();
										action_button(
											sum_tag,
											if sum_active {
												s.stop_short_btn
											} else {
												s.summary_listen_btn
											},
											if sum_active {
												ButtonVariant::Tinted(StatusTone::Bad)
											} else {
												ButtonVariant::Tonal
											},
											sum_active || self.engines_ready,
											cx.listener(move |view, _, _, cx| {
												view.toggle_demo_speech(
													sum_tag_click.clone(),
													speak_upgraded.clone(),
													None,
													cx,
												);
											}),
										)
									}),
							),
					);
				if !up.explanation.trim().is_empty() {
					card_div = card_div.child(
						div()
							.text_xs()
							.line_height(relative(1.55))
							.text_color(theme::text_secondary())
							.child(up.explanation.clone()),
					);
				}
				upgrades_col = upgrades_col.child(card_div);
			}
		}

		let mut scroll_body = div()
			.id("summary-modal-scroll")
			.max_h(px(520.0))
			.overflow_y_scroll()
			.p_5()
			.flex()
			.flex_col()
			.gap_4()
			.child(stats_row);

		if let Some(kind) = self.mission.technical_interview_kind() {
			scroll_body = scroll_body.child(self.render_interview_rubric_section(
				kind,
				summary.avg_pronunciation_pct,
				summary.user_turns,
				cx,
			));
		}

		scroll_body = scroll_body.child(
			div()
				.w_full()
				.min_w(px(0.0))
				.flex()
				.flex_col()
				.gap_2()
				.child(section_label(s.summary_sec_upgrades))
				.child(upgrades_col),
		);

		if !summary.saved_collocations.is_empty() {
			let mut chips = div().flex().flex_wrap().gap(px(6.0));
			for (ci, col) in summary.saved_collocations.iter().enumerate() {
				let speak_col = col.clone();
				let col_tag = SharedString::from(format!("summary-col-{ci}"));
				let col_tag_click = col_tag.clone();
				chips = chips.child(
					div()
						.id(col_tag)
						.px_3()
						.py(px(4.0))
						.rounded_full()
						.bg(theme::primary_container())
						.border_1()
						.border_color(theme::primary_container_border())
						.text_xs()
						.font_weight(FontWeight::MEDIUM)
						.text_color(theme::on_primary_container())
						.cursor_pointer()
						.on_click(cx.listener(move |view, _, _, cx| {
							view.toggle_demo_speech(
								col_tag_click.clone(),
								speak_col.clone(),
								None,
								cx,
							);
						}))
						.child(col.clone()),
				);
			}
			scroll_body = scroll_body.child(
				div()
					.w_full()
					.flex()
					.flex_col()
					.gap_2()
					.child(section_label(s.summary_sec_collocations))
					.child(chips),
			);
		}

		if !summary.weak_words.is_empty() {
			let c = StatusTone::Warn.colors();
			let mut chips = div().flex().flex_wrap().gap(px(6.0));
			for (wi, word) in summary.weak_words.iter().enumerate() {
				let guide_word = word.clone();
				chips = chips.child(
					div()
						.id(SharedString::from(format!("summary-weak-{wi}")))
						.px_3()
						.py(px(4.0))
						.rounded_full()
						.bg(c.bg)
						.border_1()
						.border_color(c.border)
						.text_xs()
						.font_weight(FontWeight::MEDIUM)
						.text_color(c.fg)
						.cursor_pointer()
						.hover(move |st| st.border_color(c.fg))
						.on_click(cx.listener(move |view, _, window, cx| {
							view.open_pronunciation_guide_for_word(guide_word.clone(), window, cx);
						}))
						.child(word.clone()),
				);
			}
			scroll_body = scroll_body.child(
				div()
					.w_full()
					.flex()
					.flex_col()
					.gap_2()
					.child(section_label(s.summary_sec_weak_words))
					.child(chips),
			);
		}

		let footer = div()
			.w_full()
			.px_5()
			.py_4()
			.border_t_1()
			.border_color(theme::border_subtle())
			.flex()
			.flex_wrap()
			.items_center()
			.justify_end()
			.gap_2()
			.child(action_button(
				"summary-open-reviews",
				s.summary_review_queue_btn,
				ButtonVariant::Tonal,
				self.due_review_count > 0 || self.all_due_review_count > 0,
				cx.listener(|view, _, window, cx| {
					let scope_all = view.due_review_count == 0;
					view.open_due_reviews_modal(scope_all, window, cx);
				}),
			))
			.child(action_button(
				"summary-continue",
				s.summary_continue_btn,
				ButtonVariant::Subtle,
				true,
				cx.listener(|view, _, window, cx| {
					view.extend_mission_turns(3, cx);
					view.close_modal(window, cx);
				}),
			))
			.child(action_button(
				"summary-next-mission",
				s.summary_next_mission_btn,
				ButtonVariant::Primary,
				true,
				cx.listener(|view, _, window, cx| {
					view.start_new_session(window, cx);
				}),
			));

		let body = div()
			.w_full()
			.flex()
			.flex_col()
			.child(scroll_body)
			.child(footer);

		let subtitle = if summary.mission_completed {
			s.summary_subtitle_complete
		} else {
			s.summary_subtitle_in_progress
		};

		self.render_modal_shell(
			ModalHeader {
				id: "summary",
				width_px: 760.0,
				title: s.summary_title.into(),
				subtitle: Some(subtitle.into()),
				close_label: s.close_esc,
				actions: Vec::new(),
			},
			body.into_any_element(),
			cx,
		)
	}

	fn render_warmup_modal(&self, cx: &mut Context<Self>) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();
		let mut cards_list = div()
			.id("warmup-modal-scroll")
			.max_h(px(460.0))
			.overflow_y_scroll()
			.flex()
			.flex_col()
			.gap_3()
			.p_5();

		if self.materials.is_empty() {
			cards_list = cards_list.child(
				div()
					.p_5()
					.rounded_xl()
					.bg(theme::bg_panel())
					.border_1()
					.border_color(theme::border_subtle())
					.text_sm()
					.line_height(relative(1.7))
					.text_color(theme::text_secondary())
					.child(s.warmup_empty),
			);
		}

		for (mi, card) in self.materials.iter().take(6).enumerate() {
			let card_clone = card.clone();
			let clip_rel = card.clip_audio_rel_path.clone();
			let mut actions = div()
				.flex()
				.items_center()
				.gap_2()
				.pt_2()
				.child(action_button(
					SharedString::from(format!("mat-use-{mi}")),
					s.warmup_practice_btn,
					ButtonVariant::Primary,
					true,
					cx.listener(move |view, _, window, cx| {
						view.activate_material_topic(&card_clone, window, cx);
					}),
				));
			if let Some(rel) = clip_rel {
				actions = actions.child(action_button(
					SharedString::from(format!("mat-play-{mi}")),
					s.warmup_play_clip_btn,
					ButtonVariant::Tonal,
					true,
					cx.listener(move |view, _, _, cx| {
						let _ = view.orchestrator.play_turn_audio_slice(&rel, None);
						view.status_banner =
							SharedString::from(view.strings().warmup_playing_clip);
						cx.notify();
					}),
				));
			}

			cards_list = cards_list.child(
				div()
					.w_full()
					.p_4()
					.rounded_xl()
					.bg(theme::bg_panel())
					.border_1()
					.border_color(theme::border_subtle())
					.flex()
					.flex_col()
					.gap_2()
					.child(
						div()
							.text_base()
							.font_weight(FontWeight::SEMIBOLD)
							.text_color(theme::text_primary())
							.child(card.title.clone()),
					)
					.child(
						div()
							.text_sm()
							.line_height(relative(1.65))
							.text_color(theme::text_secondary())
							.child(card.summary_zh.clone()),
					)
					.child(
						div()
							.text_xs()
							.text_color(StatusTone::Info.colors().fg)
							.child(i18n::fmt_collocations_line(
								locale,
								&card.collocations.join(" · "),
							)),
					)
					.child(
						div()
							.text_sm()
							.line_height(relative(1.6))
							.text_color(theme::primary())
							.child(i18n::fmt_discussion_line(locale, &card.discussion_prompt)),
					)
					.child(actions),
			);
		}

		self.render_modal_shell(
			ModalHeader {
				id: "warmup",
				width_px: 780.0,
				title: s.warmup_title.into(),
				subtitle: Some(s.warmup_subtitle.into()),
				close_label: s.close_esc,
				actions: vec![
					action_button(
						"btn-sample-warmup",
						s.warmup_sample_btn,
						ButtonVariant::Primary,
						self.engines_ready,
						cx.listener(|view, _, _, cx| {
							view.orchestrator.generate_sample_warmup_card();
							cx.notify();
						}),
					)
					.into_any_element(),
					action_button(
						"btn-import-clip",
						s.warmup_import_btn,
						ButtonVariant::Subtle,
						true,
						cx.listener(|view, _, _, cx| {
							if let Some(item) = cx.read_from_clipboard()
								&& let Some(text) = item.text()
							{
								view.orchestrator.ingest_local_material(text);
								cx.notify();
								return;
							}
							view.status_banner =
								SharedString::from(view.strings().warmup_copy_path_hint);
							cx.notify();
						}),
					)
					.into_any_element(),
				],
			},
			cards_list.into_any_element(),
			cx,
		)
	}

	fn render_scored_word_pill(
		&self,
		id: SharedString,
		w: &WordTiming,
		return_modal: Option<ActiveModal>,
		cx: &mut Context<Self>,
	) -> AnyElement {
		let word_clone = w.clone();
		let (pill_bg, pill_fg, hover_border, dot_color) = match w.traffic_light {
			TrafficLight::Green => {
				let g = StatusTone::Good.colors();
				(theme::bg_elevated(), theme::text_secondary(), g.border, g.dot)
			}
			TrafficLight::Yellow => {
				let y = StatusTone::Warn.colors();
				(y.bg, y.fg, y.border, y.dot)
			}
			TrafficLight::Red => {
				let r = StatusTone::Bad.colors();
				(r.bg, r.fg, r.border, r.dot)
			}
		};
		div()
			.id(id)
			.px_2()
			.py(px(3.0))
			.rounded_md()
			.bg(pill_bg)
			.border_1()
			.border_color(transparent_black())
			.text_color(pill_fg)
			.hover(move |st| st.border_color(hover_border))
			.cursor_pointer()
			.flex()
			.items_center()
			.gap(px(5.0))
			.text_xs()
			.font_weight(FontWeight::MEDIUM)
			.on_click(cx.listener(move |view, _, window, cx| {
				view.return_to_modal = return_modal;
				view.open_pronunciation_guide_for_review_word(&word_clone, window, cx);
			}))
			.child(div().w(px(5.0)).h(px(5.0)).rounded_full().bg(dot_color))
			.child(format!("{} {:.0}%", w.word, w.pronunciation_score * 100.0))
			.into_any_element()
	}

	fn render_due_reviews_modal(&self, cx: &mut Context<Self>) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();
		let session_count = self.due_review_count;
		let all_count = self.all_due_review_count;

		let scope_tabs = div()
			.bg(theme::bg_panel())
			.rounded_lg()
			.p(px(3.0))
			.flex()
			.items_center()
			.gap(px(2.0))
			.child(segmented_tab(
				"reviews-tab-session",
				i18n::fmt_reviews_tab_session(locale, session_count),
				!self.review_scope_all,
				cx.listener(|view, _, _, cx| {
					if view.review_scope_all {
						view.cancel_active_review_recording();
						if view.is_demo_playing {
							view.stop_demo_playback(cx);
						}
						view.review_scope_all = false;
						view.confirm_clear_reviews = false;
						view.refresh_due_reviews_list();
						cx.notify();
					}
				}),
			))
			.child(segmented_tab(
				"reviews-tab-all",
				i18n::fmt_reviews_tab_all(locale, all_count),
				self.review_scope_all,
				cx.listener(|view, _, _, cx| {
					if !view.review_scope_all {
						view.cancel_active_review_recording();
						if view.is_demo_playing {
							view.stop_demo_playback(cx);
						}
						view.review_scope_all = true;
						view.confirm_clear_reviews = false;
						view.refresh_due_reviews_list();
						cx.notify();
					}
				}),
			));

		let info_c = StatusTone::Info.colors();
		let howto_banner = div()
			.w_full()
			.px_3()
			.py_2()
			.rounded_lg()
			.bg(info_c.bg)
			.border_1()
			.border_color(info_c.border)
			.text_xs()
			.line_height(relative(1.5))
			.text_color(info_c.fg)
			.child(s.reviews_howto_banner);

		let mut body = div()
			.id("reviews-modal-scroll")
			.max_h(px(580.0))
			.overflow_y_scroll()
			.flex()
			.flex_col()
			.gap_4()
			.p_5()
			.child(
				div()
					.w_full()
					.flex()
					.flex_wrap()
					.items_center()
					.justify_between()
					.gap_2()
					.child(scope_tabs),
			)
			.child(howto_banner);

		if self.due_reviews_list.is_empty() {
			let empty_text = if self.review_scope_all {
				s.reviews_empty
			} else {
				s.reviews_empty_session
			};
			let mut empty_card = div()
				.w_full()
				.p_5()
				.rounded_xl()
				.bg(theme::bg_panel())
				.border_1()
				.border_color(theme::border_subtle())
				.flex()
				.flex_col()
				.items_start()
				.gap_3()
				.child(
					div()
						.text_sm()
						.line_height(relative(1.6))
						.text_color(theme::text_secondary())
						.child(empty_text),
				);
			if !self.review_scope_all && all_count > 0 {
				empty_card = empty_card.child(action_button(
					"btn-reviews-switch-all",
					i18n::fmt_reviews_tab_all(locale, all_count),
					ButtonVariant::Tonal,
					true,
					cx.listener(|view, _, _, cx| {
						view.review_scope_all = true;
						view.confirm_clear_reviews = false;
						view.refresh_due_reviews_list();
						cx.notify();
					}),
				));
			}
			body = body.child(empty_card);
		} else if let Some(item) = self.active_review_item() {
			let item_id = item.id;
			let total = self.due_reviews_list.len();
			let pos_idx = self
				.due_reviews_list
				.iter()
				.position(|r| r.id == item_id)
				.unwrap_or(0);
			let speak_opt = review_item_speakable_text(item);
			let sentence_display = speak_opt
				.clone()
				.unwrap_or_else(|| item.key.clone());
			let focus_words = review_item_focus_words(item);

			let card_header = div()
				.w_full()
				.flex()
				.flex_wrap()
				.items_center()
				.justify_between()
				.gap_2()
				.child(
					div()
						.flex()
						.flex_wrap()
						.items_center()
						.gap_2()
						.child(status_pill(
							i18n::fmt_review_position(locale, pos_idx + 1, total),
							StatusTone::Primary,
							false,
						))
						.child(
							div()
								.text_xs()
								.text_color(theme::text_muted())
								.child(i18n::fmt_review_item_stats(
									locale,
									item.state,
									item.reps,
									item.lapses,
								)),
						),
				)
				.child(action_button(
					"btn-review-delete-active",
					s.reviews_delete_item_btn,
					ButtonVariant::Tinted(StatusTone::Bad),
					true,
					cx.listener(move |view, _, _, cx| {
						view.delete_review_item(item_id, cx);
					}),
				));

			let mut sentence_block = div()
				.w_full()
				.pl_3()
				.border_l_2()
				.border_color(theme::primary())
				.flex()
				.flex_col()
				.gap_1()
				.child(
					div()
						.text_lg()
						.line_height(relative(1.5))
						.font_weight(FontWeight::SEMIBOLD)
						.text_color(theme::text_primary())
						.child(format!("\"{sentence_display}\"")),
				);
			if !item.prompt_hint.trim().is_empty()
				&& !item
					.prompt_hint
					.trim()
					.eq_ignore_ascii_case(sentence_display.trim())
			{
				sentence_block = sentence_block.child(
					div()
						.text_sm()
						.line_height(relative(1.55))
						.text_color(theme::text_secondary())
						.child(item.prompt_hint.clone()),
				);
			}

			let mut trainer_card = div()
				.w_full()
				.p_5()
				.rounded_xl()
				.bg(theme::bg_panel())
				.border_1()
				.border_color(theme::border_subtle())
				.flex()
				.flex_col()
				.gap_4()
				.child(card_header)
				.child(sentence_block);

			if !focus_words.is_empty() {
				let mut chips = div().w_full().flex().flex_wrap().items_center().gap_2();
				for (fi, word) in focus_words.into_iter().enumerate() {
					let word_click = word.clone();
					chips = chips.child(
						div()
							.id(SharedString::from(format!("rev-focus-word-{fi}")))
							.px_3()
							.py(px(4.0))
							.rounded_full()
							.bg(theme::bg_elevated())
							.border_1()
							.border_color(theme::border_subtle())
							.text_xs()
							.font_weight(FontWeight::MEDIUM)
							.text_color(theme::text_primary())
							.cursor_pointer()
							.hover(|st| {
								st.bg(theme::bg_hover())
									.border_color(theme::primary())
							})
							.on_click(cx.listener(move |view, _, window, cx| {
								view.return_to_modal = Some(ActiveModal::DueReviews);
								view.open_pronunciation_guide_for_word(
									word_click.clone(),
									window,
									cx,
								);
							}))
							.child(word),
					);
				}
				trainer_card = trainer_card.child(
					div()
						.w_full()
						.flex()
						.flex_col()
						.gap_2()
						.child(section_label(s.reviews_focus_words_label))
						.child(chips),
				);
			}

			let normal_tag = SharedString::from("rev-active-normal");
			let slow_tag = SharedString::from("rev-active-slow");
			let normal_active = self.is_demo_tag_active(normal_tag.as_ref());
			let slow_active = self.is_demo_tag_active(slow_tag.as_ref());
			let speak_normal = speak_opt.clone();
			let speak_slow = speak_opt.clone();
			let can_record =
				self.engines_ready && !self.review_scoring && speak_opt.is_some();

			let rec_colors = if self.review_listening {
				StatusTone::Bad.colors()
			} else {
				StatusTone::Good.colors()
			};
			let rec_label = if !self.engines_ready {
				s.ptt_loading
			} else if self.review_uses_push_to_talk() {
				if self.review_listening {
					s.reviews_step2_recording_btn
				} else {
					s.reviews_step2_hold_speak_btn
				}
			} else if self.review_listening {
				s.reviews_step2_toggle_recording_btn
			} else {
				s.reviews_step2_toggle_speak_btn
			};

			let hold_btn = div()
				.id("btn-review-hold-speak")
				.px_4()
				.py(px(6.0))
				.rounded_full()
				.bg(rec_colors.bg)
				.border_1()
				.border_color(rec_colors.border)
				.text_color(rec_colors.fg)
				.text_sm()
				.font_weight(FontWeight::SEMIBOLD)
				.flex()
				.items_center()
				.gap(px(6.0))
				.flex_shrink_0()
				.when(can_record || self.review_listening, |el| {
					el.cursor_pointer()
						.hover(move |st| st.border_color(rec_colors.fg))
				})
				.when(!can_record && !self.review_listening, |el| el.opacity(0.42))
				.on_mouse_down(
					MouseButton::Left,
					cx.listener(|view, _, window, cx| {
						window.focus(&view.root_focus, cx);
						view.on_review_mic_press(cx);
					}),
				)
				.on_mouse_up(
					MouseButton::Left,
					cx.listener(|view, _, _, cx| {
						view.on_review_mic_release(cx);
					}),
				)
				.on_mouse_up_out(
					MouseButton::Left,
					cx.listener(|view, _, _, cx| {
						view.on_review_mic_release(cx);
					}),
				)
				.child(
					div()
						.w(px(7.0))
						.h(px(7.0))
						.rounded_full()
						.bg(rec_colors.dot),
				)
				.child(rec_label);

			let mut action_row = div()
				.w_full()
				.flex()
				.flex_wrap()
				.items_center()
				.gap_2()
				.child(action_button(
					normal_tag.clone(),
					if normal_active {
						s.stop_short_btn
					} else {
						s.reviews_step1_listen_btn
					},
					if normal_active {
						ButtonVariant::Tinted(StatusTone::Bad)
					} else {
						ButtonVariant::Tonal
					},
					normal_active || (speak_opt.is_some() && self.engines_ready),
					cx.listener(move |view, _, _, cx| {
						if let Some(text) = speak_normal.clone() {
							view.toggle_demo_speech(normal_tag.clone(), text, Some(1.0), cx);
						}
					}),
				))
				.child(action_button(
					slow_tag.clone(),
					if slow_active {
						s.stop_short_btn
					} else {
						s.reviews_step1_slow_btn
					},
					if slow_active {
						ButtonVariant::Tinted(StatusTone::Bad)
					} else {
						ButtonVariant::Subtle
					},
					slow_active || (speak_opt.is_some() && self.engines_ready),
					cx.listener(move |view, _, _, cx| {
						if let Some(text) = speak_slow.clone() {
							view.toggle_demo_speech(slow_tag.clone(), text, Some(0.75), cx);
						}
					}),
				))
				.child(hold_btn);

			if self.review_listening {
				action_row = action_row.child(self.render_inline_waveform());
				if !self.review_uses_push_to_talk() {
					action_row = action_row.child(action_button(
						"btn-review-cancel-recording",
						s.cancel_esc,
						ButtonVariant::Ghost,
						true,
						cx.listener(|view, _, _, cx| {
							view.cancel_active_review_recording();
							view.status_banner =
								SharedString::from(view.strings().status_recording_cancelled);
							cx.notify();
						}),
					));
				}
			}
			trainer_card = trainer_card.child(action_row);

			if self.review_scoring {
				trainer_card = trainer_card.child(
					div()
						.w_full()
						.px_3()
						.py_2()
						.rounded_lg()
						.bg(theme::bg_elevated())
						.border_1()
						.border_color(theme::border_subtle())
						.text_xs()
						.text_color(theme::text_secondary())
						.child(s.reviews_step2_scoring_label),
				);
			} else if let Some(outcome) = self.review_drill_outcomes.get(&item_id) {
				let pct = outcome.overall_score * 100.0;
				let score_tone = if outcome.overall_score >= 0.80 {
					StatusTone::Good
				} else if outcome.overall_score >= 0.60 {
					StatusTone::Warn
				} else {
					StatusTone::Bad
				};

				let mut result_box = div()
					.w_full()
					.p_3()
					.rounded_lg()
					.bg(theme::bg_card())
					.border_1()
					.border_color(theme::border_subtle())
					.flex()
					.flex_col()
					.gap_2()
					.child(
						div()
							.w_full()
							.flex()
							.flex_wrap()
							.items_center()
							.gap_2()
							.child(status_pill(
								i18n::fmt_review_score_result(locale, pct),
								score_tone,
								true,
							))
							.child(
								div()
									.text_xs()
									.text_color(theme::text_secondary())
									.child(i18n::fmt_heard_text(locale, &outcome.observed_text)),
							),
					);

				if !outcome.words.is_empty() {
					let mut word_pills = div().w_full().flex().flex_wrap().gap(px(6.0));
					for (wi, w) in outcome.words.iter().enumerate() {
						word_pills = word_pills.child(self.render_scored_word_pill(
							SharedString::from(format!("rev-scored-word-{wi}")),
							w,
							Some(ActiveModal::DueReviews),
							cx,
						));
					}
					result_box = result_box.child(word_pills).child(
						div()
							.text_xs()
							.text_color(theme::text_muted())
							.child(s.reviews_word_tap_hint),
					);
				}

				trainer_card = trainer_card.child(result_box);
			}

			let rating_row = div()
				.w_full()
				.pt_3()
				.border_t_1()
				.border_color(theme::border_subtle())
				.flex()
				.flex_wrap()
				.items_center()
				.justify_between()
				.gap_2()
				.child(section_label(s.reviews_step3_rate_label))
				.child(
					div()
						.flex()
						.items_center()
						.gap_2()
						.child(action_button(
							"btn-review-rate-again",
							s.fsrs_again,
							ButtonVariant::Tinted(StatusTone::Bad),
							true,
							cx.listener(move |view, _, _, cx| {
								view.rate_active_review_item(item_id, FsrsRating::Again, cx);
							}),
						))
						.child(action_button(
							"btn-review-rate-good",
							s.fsrs_good,
							ButtonVariant::Tinted(StatusTone::Good),
							true,
							cx.listener(move |view, _, _, cx| {
								view.rate_active_review_item(item_id, FsrsRating::Good, cx);
							}),
						))
						.child(action_button(
							"btn-review-rate-easy",
							s.fsrs_easy,
							ButtonVariant::Tinted(StatusTone::Info),
							true,
							cx.listener(move |view, _, _, cx| {
								view.rate_active_review_item(item_id, FsrsRating::Easy, cx);
							}),
						)),
				);

			trainer_card = trainer_card.child(rating_row);
			body = body.child(trainer_card);

			if self.due_reviews_list.len() > 1 {
				let mut queue_section = div()
					.w_full()
					.flex()
					.flex_col()
					.gap_2()
					.child(section_label(s.reviews_queue_label));

				for (ri, row_item) in self.due_reviews_list.iter().enumerate() {
					let row_id = row_item.id;
					let is_selected = row_id == item_id;
					let preview = review_item_speakable_text(row_item)
						.unwrap_or_else(|| row_item.key.clone());

					queue_section = queue_section.child(
						div()
							.w_full()
							.rounded_xl()
							.bg(theme::bg_panel())
							.border_1()
							.border_color(if is_selected {
								theme::primary_container_border()
							} else {
								theme::border_subtle()
							})
							.overflow_hidden()
							.flex()
							.items_center()
							.justify_between()
							.gap_2()
							.child(
								div()
									.id(SharedString::from(format!("rev-queue-row-{ri}")))
									.flex_1()
									.min_w(px(0.0))
									.px_4()
									.py_3()
									.cursor_pointer()
									.hover(|st| st.bg(theme::bg_hover()))
									.flex()
									.flex_col()
									.gap(px(2.0))
									.on_click(cx.listener(move |view, _, _, cx| {
										if view.selected_review_id != Some(row_id) {
											view.cancel_active_review_recording();
											if view.is_demo_playing {
												view.stop_demo_playback(cx);
											}
											view.selected_review_id = Some(row_id);
											view.confirm_clear_reviews = false;
											cx.notify();
										}
									}))
									.child(
										div()
											.text_sm()
											.font_weight(if is_selected {
												FontWeight::SEMIBOLD
											} else {
												FontWeight::MEDIUM
											})
											.text_color(theme::text_primary())
											.child(preview),
									)
									.child(
										div()
											.text_xs()
											.text_color(theme::text_muted())
											.child(i18n::fmt_review_item_stats(
												locale,
												row_item.state,
												row_item.reps,
												row_item.lapses,
											)),
									),
							)
							.child(
								div().pr_3().flex_shrink_0().child(action_button(
									SharedString::from(format!("rev-queue-del-{ri}")),
									s.reviews_delete_item_btn,
									ButtonVariant::Ghost,
									true,
									cx.listener(move |view, _, _, cx| {
										view.delete_review_item(row_id, cx);
									}),
								)),
							),
					);
				}

				body = body.child(queue_section);
			}
		}

		let mut header_actions: Vec<AnyElement> = Vec::new();
		if self.is_demo_playing {
			header_actions.push(
				action_button(
					"btn-reviews-stop-demo",
					s.stop_demo_btn,
					ButtonVariant::Tinted(StatusTone::Bad),
					true,
					cx.listener(|view, _, _, cx| view.stop_demo_playback(cx)),
				)
				.into_any_element(),
			);
		}
		if !self.due_reviews_list.is_empty() {
			if self.confirm_clear_reviews {
				header_actions.push(
					action_button(
						"btn-confirm-clear-reviews",
						i18n::fmt_confirm_clear_reviews(locale, self.due_reviews_list.len()),
						ButtonVariant::Tinted(StatusTone::Bad),
						true,
						cx.listener(|view, _, _, cx| view.clear_reviews(cx)),
					)
					.into_any_element(),
				);
				header_actions.push(
					action_button(
						"btn-cancel-clear-reviews",
						s.sessions_cancel_clear_btn,
						ButtonVariant::Ghost,
						true,
						cx.listener(|view, _, _, cx| {
							view.confirm_clear_reviews = false;
							cx.notify();
						}),
					)
					.into_any_element(),
				);
			} else {
				header_actions.push(
					action_button(
						"btn-clear-reviews",
						s.reviews_clear_btn,
						ButtonVariant::Subtle,
						true,
						cx.listener(|view, _, _, cx| {
							view.confirm_clear_reviews = true;
							cx.notify();
						}),
					)
					.into_any_element(),
				);
			}
		}

		self.render_modal_shell(
			ModalHeader {
				id: "reviews",
				width_px: 820.0,
				title: SharedString::from(i18n::fmt_due_reviews_title(
					locale,
					self.due_reviews_list.len(),
				)),
				subtitle: Some(s.reviews_subtitle.into()),
				close_label: s.close_esc,
				actions: header_actions,
			},
			body.into_any_element(),
			cx,
		)
	}

	fn render_pronunciation_guide_modal(&self, cx: &mut Context<Self>) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();
		let Some(guide) = self.pronunciation_guide.as_ref() else {
			return div().into_any_element();
		};

		let word = guide.plan.word.clone();
		let full_ipa: String = guide
			.plan
			.steps
			.iter()
			.map(|st| st.ipa.as_str())
			.collect::<Vec<_>>()
			.join("");

		let (active_idx, pose) = if guide.plan.steps.is_empty() {
			(
				0usize,
				lookup_articulation_for_accent("AH0", self.settings.target_accent).pose_start,
			)
		} else if guide.animating_word {
			guide
				.plan
				.sample_pose_at(guide.anim_elapsed_ms, guide.slow_mode)
				.map(|(i, p, _)| (i, p))
				.unwrap_or_else(|| (0, guide.plan.steps[0].spec.pose_start))
		} else {
			let idx = guide.selected_step.min(guide.plan.steps.len() - 1);
			let p = guide
				.plan
				.sample_single_step_pose(idx, guide.clock_ms, guide.slow_mode)
				.map(|(p, _)| p)
				.unwrap_or_else(|| guide.plan.steps[idx].spec.pose_start);
			(idx, p)
		};

		let active_step = guide.plan.steps.get(active_idx);
		let active_ipa = active_step.map(|st| st.ipa.as_str()).unwrap_or("");
		let active_arpabet = active_step.map(|st| st.arpabet.as_str()).unwrap_or("");
		let active_place = active_step
			.map(|st| st.spec.place_label.get(locale))
			.unwrap_or("");

		let normal_active = self.is_demo_tag_active("pron-listen-normal");
		let slow_active = self.is_demo_tag_active("pron-listen-slow");
		let word_for_normal = word.clone();
		let word_for_slow = word.clone();

		let mut word_title_row = div()
			.flex()
			.flex_wrap()
			.items_center()
			.gap_2()
			.child(
				div()
					.text_xl()
					.font_weight(FontWeight::BOLD)
					.text_color(theme::text_primary())
					.child(word),
			);
		if !full_ipa.is_empty() {
			word_title_row = word_title_row.child(
				div()
					.px_2()
					.py(px(2.0))
					.rounded_md()
					.bg(theme::bg_elevated())
					.text_sm()
					.font_weight(FontWeight::MEDIUM)
					.text_color(theme::primary())
					.child(format!("/{full_ipa}/")),
			);
		}
		let accent_badge = match self.settings.target_accent {
			TargetAccent::GeneralAmerican => s.accent_us_short,
			TargetAccent::BritishRp => s.accent_uk_short,
		};
		word_title_row = word_title_row.child(status_pill(
			accent_badge,
			StatusTone::Info,
			false,
		));
		if let Some(score) = guide.word_score {
			let tone = if score >= 0.80 {
				StatusTone::Good
			} else if score >= 0.60 {
				StatusTone::Warn
			} else {
				StatusTone::Bad
			};
			word_title_row = word_title_row.child(status_pill(
				format!("{:.0}%", score * 100.0),
				tone,
				true,
			));
		}

		let mut audio_btns = div()
			.flex_shrink_0()
			.flex()
			.flex_wrap()
			.items_center()
			.gap_2()
			.child(action_button(
				"pron-listen-normal",
				if normal_active {
					s.stop_short_btn
				} else {
					s.pron_guide_normal_btn
				},
				if normal_active {
					ButtonVariant::Tinted(StatusTone::Bad)
				} else {
					ButtonVariant::Primary
				},
				normal_active || self.engines_ready,
				cx.listener(move |view, _, _, cx| {
					view.toggle_demo_speech(
						"pron-listen-normal",
						word_for_normal.clone(),
						Some(1.0),
						cx,
					);
				}),
			))
			.child(action_button(
				"pron-listen-slow",
				if slow_active {
					s.stop_short_btn
				} else {
					s.pron_guide_slow_btn
				},
				if slow_active {
					ButtonVariant::Tinted(StatusTone::Bad)
				} else {
					ButtonVariant::Tonal
				},
				slow_active || self.engines_ready,
				cx.listener(move |view, _, _, cx| {
					view.toggle_demo_speech(
						"pron-listen-slow",
						word_for_slow.clone(),
						Some(0.65),
						cx,
					);
				}),
			));

		if let Some(tid) = guide.source_turn_id {
			let has_turn_audio = self
				.turns
				.iter()
				.find(|t| t.turn_id == tid)
				.and_then(|t| t.audio_rel_path.as_ref())
				.is_some();
			if has_turn_audio {
				let span = guide.source_span;
				audio_btns = audio_btns.child(action_button(
					"pron-replay-mine",
					s.pron_guide_replay_mine_btn,
					ButtonVariant::Subtle,
					true,
					cx.listener(move |view, _, _, cx| {
						view.play_slice_for_turn(tid, span, cx);
					}),
				));
			}
		}

		let use_ptt = self.review_uses_push_to_talk();
		let can_practice = self.engines_ready && !guide.is_scoring;
		let mic_colors = if guide.is_listening {
			StatusTone::Bad.colors()
		} else {
			StatusTone::Good.colors()
		};
		let mic_label = if !self.engines_ready {
			s.ptt_loading
		} else if use_ptt {
			if guide.is_listening {
				s.pron_guide_practice_hold_rec
			} else {
				s.pron_guide_practice_hold_btn
			}
		} else if guide.is_listening {
			s.pron_guide_practice_tap_stop
		} else {
			s.pron_guide_practice_tap_btn
		};

		let practice_mic_btn = div()
			.id("btn-pron-practice-mic")
			.px_4()
			.py(px(6.0))
			.rounded_full()
			.bg(mic_colors.bg)
			.border_1()
			.border_color(mic_colors.border)
			.text_color(mic_colors.fg)
			.text_sm()
			.font_weight(FontWeight::SEMIBOLD)
			.flex()
			.items_center()
			.gap(px(6.0))
			.flex_shrink_0()
			.when(can_practice || guide.is_listening, |el| {
				el.cursor_pointer()
					.hover(move |st| st.border_color(mic_colors.fg))
			})
			.when(!can_practice && !guide.is_listening, |el| el.opacity(0.42))
			.on_mouse_down(
				MouseButton::Left,
				cx.listener(|view, _, window, cx| {
					window.focus(&view.root_focus, cx);
					view.on_word_drill_mic_press(cx);
				}),
			)
			.on_mouse_up(
				MouseButton::Left,
				cx.listener(|view, _, _, cx| {
					view.on_word_drill_mic_release(cx);
				}),
			)
			.on_mouse_up_out(
				MouseButton::Left,
				cx.listener(|view, _, _, cx| {
					view.on_word_drill_mic_release(cx);
				}),
			)
			.child(
				div()
					.w(px(7.0))
					.h(px(7.0))
					.rounded_full()
					.bg(mic_colors.dot),
			)
			.child(mic_label);

		audio_btns = audio_btns.child(practice_mic_btn);
		if guide.is_listening {
			audio_btns = audio_btns.child(self.render_inline_waveform());
			if !use_ptt {
				audio_btns = audio_btns.child(action_button(
					"btn-pron-cancel-recording",
					s.cancel_esc,
					ButtonVariant::Ghost,
					true,
					cx.listener(|view, _, _, cx| {
						view.cancel_word_drill_recording();
						view.status_banner =
							SharedString::from(view.strings().status_recording_cancelled);
						cx.notify();
					}),
				));
			}
		}

		let top_bar = div()
			.w_full()
			.p_4()
			.rounded_xl()
			.bg(theme::bg_panel())
			.border_1()
			.border_color(theme::border_subtle())
			.flex()
			.flex_wrap()
			.items_center()
			.justify_between()
			.gap_3()
			.child(word_title_row)
			.child(audio_btns);

		let practice_feedback: Option<AnyElement> = if guide.is_scoring {
			Some(
				div()
					.w_full()
					.px_3()
					.py_2()
					.rounded_lg()
					.bg(theme::bg_elevated())
					.border_1()
					.border_color(theme::border_subtle())
					.text_xs()
					.text_color(theme::text_secondary())
					.child(s.pron_guide_scoring_label)
					.into_any_element(),
			)
		} else if let Some(outcome) = &guide.latest_outcome {
			let passed = outcome.score >= 0.80;
			let score_tone = if passed {
				StatusTone::Good
			} else if outcome.score >= 0.60 {
				StatusTone::Warn
			} else {
				StatusTone::Bad
			};
			let mut top_row = div()
				.w_full()
				.flex()
				.flex_wrap()
				.items_center()
				.justify_between()
				.gap_2()
				.child(
					div()
						.flex()
						.flex_wrap()
						.items_center()
						.gap_2()
						.child(status_pill(
							i18n::fmt_word_drill_score(
								locale,
								guide.initial_score.map(|sc| sc * 100.0),
								outcome.score * 100.0,
							),
							score_tone,
							true,
						))
						.child(
							div()
								.text_xs()
								.text_color(theme::text_secondary())
								.child(i18n::fmt_heard_text(locale, &outcome.observed_text)),
						),
				);
			if guide.has_attempt_audio {
				top_row = top_row.child(action_button(
					"btn-pron-replay-attempt",
					s.pron_guide_replay_attempt_btn,
					ButtonVariant::Ghost,
					true,
					cx.listener(|view, _, _, cx| {
						if view.orchestrator.replay_last_word_drill() {
							view.is_demo_playing = true;
							view.active_demo_tag = None;
							cx.notify();
						}
					}),
				));
			}
			let hint_color = if passed {
				StatusTone::Good.colors().fg
			} else {
				StatusTone::Warn.colors().fg
			};
			Some(
				div()
					.w_full()
					.p_3()
					.rounded_xl()
					.bg(theme::bg_panel())
					.border_1()
					.border_color(score_tone.colors().border)
					.flex()
					.flex_col()
					.gap_1()
					.child(top_row)
					.child(
						div()
							.text_xs()
							.line_height(relative(1.5))
							.text_color(hint_color)
							.child(if passed {
								s.pron_guide_pass_hint
							} else {
								s.pron_guide_retry_hint
							}),
					)
					.into_any_element(),
			)
		} else {
			None
		};

		let mut phoneme_chips = div().w_full().flex().flex_wrap().items_center().gap_2();
		for (si, step) in guide.plan.steps.iter().enumerate() {
			let is_selected = si == active_idx;
			let gop_dot = step.gop_score.map(|sc| {
				if sc >= 0.80 {
					StatusTone::Good.colors().dot
				} else if sc >= 0.60 {
					StatusTone::Warn.colors().dot
				} else {
					StatusTone::Bad.colors().dot
				}
			});
			let mismatch_badge = step
				.observed_ipa
				.as_deref()
				.filter(|obs| !obs.trim().is_empty() && !obs.eq_ignore_ascii_case(&step.ipa))
				.map(|obs| format!("-> /{obs}/"));

			let mut chip = div()
				.id(SharedString::from(format!("pron-step-{si}")))
				.px_3()
				.py(px(6.0))
				.rounded_lg()
				.border_1()
				.cursor_pointer()
				.flex()
				.items_center()
				.gap(px(6.0))
				.when(is_selected, |el| {
					el.bg(theme::primary_container())
						.border_color(theme::primary())
						.text_color(theme::on_primary_container())
				})
				.when(!is_selected, |el| {
					el.bg(theme::bg_panel())
						.border_color(theme::border_subtle())
						.text_color(theme::text_secondary())
						.hover(|st| {
							st.bg(theme::bg_hover())
								.border_color(theme::border_strong())
								.text_color(theme::text_primary())
						})
				})
				.on_click(cx.listener(move |view, _, _, cx| {
					if let Some(g) = view.pronunciation_guide.as_mut() {
						g.selected_step = si;
						g.animating_word = false;
						g.anim_elapsed_ms = (si as u32)
							.saturating_mul(WordArticulationPlan::step_duration_ms(g.slow_mode));
						cx.notify();
					}
				}));

			if let Some(dot) = gop_dot {
				chip = chip.child(div().w(px(6.0)).h(px(6.0)).rounded_full().bg(dot));
			}
			chip = chip
				.child(
					div()
						.text_sm()
						.font_weight(FontWeight::SEMIBOLD)
						.child(format!("/{}/", step.ipa)),
				)
				.child(
					div()
						.text_xs()
						.text_color(if is_selected {
							theme::primary()
						} else {
							theme::text_muted()
						})
						.child(step.arpabet.clone()),
				);
			if let Some(badge) = mismatch_badge {
				let warn = StatusTone::Warn.colors();
				chip = chip.child(
					div()
						.px(px(5.0))
						.py(px(1.0))
						.rounded_sm()
						.bg(warn.bg)
						.text_color(warn.fg)
						.text_xs()
						.child(badge),
				);
			}
			phoneme_chips = phoneme_chips.child(chip);
		}

		let anim_controls = div()
			.flex()
			.items_center()
			.gap_2()
			.child(action_button(
				"pron-toggle-anim",
				if guide.animating_word {
					s.pron_guide_pause_anim_btn
				} else {
					s.pron_guide_play_anim_btn
				},
				if guide.animating_word {
					ButtonVariant::Tonal
				} else {
					ButtonVariant::Subtle
				},
				!guide.plan.steps.is_empty(),
				cx.listener(|view, _, _, cx| {
					if let Some(g) = view.pronunciation_guide.as_mut() {
						g.animating_word = !g.animating_word;
						if g.animating_word && !g.plan.steps.is_empty() {
							let step_dur = WordArticulationPlan::step_duration_ms(g.slow_mode);
							g.anim_elapsed_ms = (g.selected_step as u32).saturating_mul(step_dur);
						}
						cx.notify();
					}
				}),
			))
			.child(option_pill(
				"pron-toggle-slow-anim",
				s.pron_guide_slow_anim_btn,
				guide.slow_mode,
				cx.listener(|view, _, _, cx| {
					if let Some(g) = view.pronunciation_guide.as_mut() {
						g.slow_mode = !g.slow_mode;
						if g.slow_mode {
							g.anim_elapsed_ms = g.anim_elapsed_ms.saturating_mul(2);
						} else {
							g.anim_elapsed_ms /= 2;
						}
						cx.notify();
					}
				}),
			));

		let phoneme_strip = div()
			.w_full()
			.flex()
			.flex_col()
			.gap_2()
			.child(
				div()
					.w_full()
					.flex()
					.flex_wrap()
					.items_center()
					.justify_between()
					.gap_2()
					.child(section_label(s.pron_guide_sec_phonemes))
					.child(anim_controls),
			)
			.child(phoneme_chips);

		let left_stage = div()
			.w(px(360.0))
			.flex_shrink_0()
			.child(articulation_view::render_vocal_tract_stage(
				pose,
				active_ipa,
				active_arpabet,
				active_place,
				guide.clock_ms,
				locale,
			));

		let mut right_detail = div().flex_1().min_w(px(0.0)).flex().flex_col().gap_2();
		if let Some(step) = active_step {
			let spec = step.spec;
			let voice_pill = if pose.voiced {
				status_pill(s.pron_guide_voiced_pill, StatusTone::Good, true)
			} else {
				status_pill(s.pron_guide_voiceless_pill, StatusTone::Neutral, true)
			};
			right_detail = right_detail.child(
				div()
					.w_full()
					.flex()
					.flex_wrap()
					.items_center()
					.gap_2()
					.child(status_pill(
						spec.place_label.get(locale),
						StatusTone::Primary,
						false,
					))
					.child(voice_pill)
					.child(status_pill(
						i18n::fmt_pron_example_word(locale, spec.example_word),
						StatusTone::Neutral,
						false,
					)),
			);

			if let Some(obs) = step.observed_ipa.as_deref()
				&& !obs.trim().is_empty()
				&& !obs.eq_ignore_ascii_case(&step.ipa)
			{
				let warn = StatusTone::Warn.colors();
				right_detail = right_detail.child(
					div()
						.w_full()
						.px_3()
						.py_2()
						.rounded_lg()
						.bg(warn.bg)
						.border_1()
						.border_color(warn.border)
						.text_xs()
						.font_weight(FontWeight::MEDIUM)
						.text_color(warn.fg)
						.child(i18n::fmt_pron_observed_mismatch(locale, obs, &step.ipa)),
				);
			}

			right_detail = right_detail
				.child(render_cue_card(
					s.pron_guide_sec_tongue,
					spec.tongue_cue.get(locale),
					false,
				))
				.child(render_cue_card(
					s.pron_guide_sec_lips_jaw,
					spec.lips_jaw_cue.get(locale),
					false,
				))
				.child(render_cue_card(
					s.pron_guide_sec_airflow,
					spec.airflow_voice_cue.get(locale),
					false,
				))
				.child(render_cue_card(
					s.pron_guide_sec_tip,
					spec.learner_tip.get(locale),
					true,
				));
		} else {
			right_detail = right_detail.child(
				div()
					.p_4()
					.rounded_xl()
					.bg(theme::bg_panel())
					.border_1()
					.border_color(theme::border_subtle())
					.text_sm()
					.line_height(relative(1.6))
					.text_color(theme::text_secondary())
					.child(s.pron_guide_no_phonemes),
			);
		}

		let mut body = div()
			.id("pron-guide-scroll")
			.max_h(px(580.0))
			.overflow_y_scroll()
			.p_5()
			.flex()
			.flex_col()
			.gap_4()
			.child(top_bar);
		if let Some(feedback) = practice_feedback {
			body = body.child(feedback);
		}
		body = body
			.child(phoneme_strip)
			.child(
				div()
					.w_full()
					.flex()
					.flex_row()
					.items_start()
					.gap_4()
					.child(left_stage)
					.child(right_detail),
			);

		if let Some(group) = lookup_minimal_pairs_for_arpabet(active_arpabet) {
			let mut pair_rows = div().w_full().flex().flex_wrap().gap_2();
			for (pi, pair) in group.pairs.iter().enumerate() {
				let t_word = pair.target.to_string();
				let c_word = pair.contrast.to_string();
				let pair_key_a = format!("{}-{pi}", group.id);
				let pair_key_b = pair_key_a.clone();
				let t_tag = SharedString::from(format!("hvpt-{}-{pi}-a", group.id));
				let c_tag = SharedString::from(format!("hvpt-{}-{pi}-b", group.id));
				pair_rows = pair_rows.child(
					div()
						.px_2()
						.py(px(4.0))
						.rounded_lg()
						.bg(theme::bg_elevated())
						.border_1()
						.border_color(theme::border_subtle())
						.flex()
						.items_center()
						.gap(px(6.0))
						.child(action_button(
							t_tag.clone(),
							pair.target,
							ButtonVariant::Tonal,
							self.engines_ready,
							cx.listener(move |view, _, _, cx| {
								view.play_hvpt_word(
									pair_key_a.clone(),
									t_tag.clone(),
									t_word.clone(),
									cx,
								);
							}),
						))
						.child(
							div()
								.text_xs()
								.text_color(theme::text_muted())
								.child("vs"),
						)
						.child(action_button(
							c_tag.clone(),
							pair.contrast,
							ButtonVariant::Subtle,
							self.engines_ready,
							cx.listener(move |view, _, _, cx| {
								view.play_hvpt_word(
									pair_key_b.clone(),
									c_tag.clone(),
									c_word.clone(),
									cx,
								);
							}),
						)),
				);
			}
			body = body.child(
				div()
					.w_full()
					.p_4()
					.rounded_xl()
					.bg(theme::bg_panel())
					.border_1()
					.border_color(theme::border_subtle())
					.flex()
					.flex_col()
					.gap_2()
					.child(
						div()
							.w_full()
							.flex()
							.flex_wrap()
							.items_center()
							.justify_between()
							.gap_2()
							.child(section_label(s.pron_hvpt_title))
							.child(status_pill(
								format!("{} · {}", group.contrast_ipa, group.title_for(locale)),
								StatusTone::Primary,
								false,
							)),
					)
					.child(
						div()
							.text_xs()
							.line_height(relative(1.5))
							.text_color(theme::text_secondary())
							.child(format!(
								"{} {}",
								group.tip_for(locale),
								s.pron_hvpt_subtitle
							)),
					)
					.child(pair_rows),
			);
		}

		self.render_modal_shell(
			ModalHeader {
				id: "pronunciation-guide",
				width_px: 840.0,
				title: s.pron_guide_title.into(),
				subtitle: Some(s.pron_guide_subtitle.into()),
				close_label: s.close_esc,
				actions: Vec::new(),
			},
			body.into_any_element(),
			cx,
		)
	}

	fn render_fluency_sprint_modal(&self, cx: &mut Context<Self>) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();
		let sp = &self.fluency_sprint;
		let topic = SPRINT_TOPICS[sp.topic_index % SPRINT_TOPICS.len()];
		let active_round_num = (sp.active_round_index() + 1).min(3);
		let target_secs = sp.active_target_seconds();
		let rem_secs = (sp.remaining_ms as f32 / 1000.0).ceil() as u32;
		let progression = compute_sprint_progression(&sp.rounds);

		let preset_row = div()
			.flex()
			.flex_wrap()
			.items_center()
			.gap_2()
			.child(section_label(s.sprint_preset_label))
			.child(option_pill(
				"sprint-preset-quick",
				SprintPreset::Quick60_45_30.label(),
				sp.preset == SprintPreset::Quick60_45_30,
				cx.listener(|view, _, _, cx| {
					if !view.fluency_sprint.is_listening && !view.fluency_sprint.is_scoring {
						view.fluency_sprint.preset = SprintPreset::Quick60_45_30;
						view.fluency_sprint.reset_rounds();
						cx.notify();
					}
				}),
			))
			.child(option_pill(
				"sprint-preset-classic",
				SprintPreset::Classic120_90_60.label(),
				sp.preset == SprintPreset::Classic120_90_60,
				cx.listener(|view, _, _, cx| {
					if !view.fluency_sprint.is_listening && !view.fluency_sprint.is_scoring {
						view.fluency_sprint.preset = SprintPreset::Classic120_90_60;
						view.fluency_sprint.reset_rounds();
						cx.notify();
					}
				}),
			));

		let mut topic_row = div().w_full().flex().flex_wrap().gap_2();
		for (ti, t) in SPRINT_TOPICS.iter().enumerate() {
			topic_row = topic_row.child(option_pill(
				SharedString::from(format!("sprint-topic-{ti}")),
				t.title_for(locale),
				sp.topic_index == ti,
				cx.listener(move |view, _, _, cx| {
					if !view.fluency_sprint.is_listening && !view.fluency_sprint.is_scoring {
						view.fluency_sprint.topic_index = ti;
						view.fluency_sprint.reset_rounds();
						cx.notify();
					}
				}),
			));
		}

		let timer_tone = if sp.is_listening {
			if rem_secs <= 10 {
				StatusTone::Bad
			} else {
				StatusTone::Warn
			}
		} else {
			StatusTone::Primary
		};
		let timer_str = format!("{:02}:{:02}", rem_secs / 60, rem_secs % 60);

		let mut controls = div()
			.w_full()
			.flex()
			.flex_wrap()
			.items_center()
			.justify_between()
			.gap_3()
			.child(
				div()
					.flex()
					.items_center()
					.gap_3()
					.child(status_pill(
						i18n::fmt_sprint_round_badge(locale, active_round_num, target_secs),
						timer_tone,
						true,
					))
					.child(
						div()
							.text_2xl()
							.font_weight(FontWeight::BOLD)
							.text_color(timer_tone.colors().fg)
							.child(timer_str),
					),
			)
			.child(
				div()
					.flex()
					.items_center()
					.gap_2()
					.child(action_button(
						"btn-sprint-record",
						if sp.is_listening {
							s.sprint_stop_btn
						} else {
							s.sprint_start_btn
						},
						if sp.is_listening {
							ButtonVariant::Tinted(StatusTone::Bad)
						} else {
							ButtonVariant::Primary
						},
						self.engines_ready && !sp.is_scoring,
						cx.listener(|view, _, _, cx| {
							view.toggle_sprint_recording(cx);
						}),
					))
					.when(!sp.rounds.is_empty() && !sp.is_listening && !sp.is_scoring, |el| {
						el.child(action_button(
							"btn-sprint-reset",
							s.sprint_reset_btn,
							ButtonVariant::Ghost,
							true,
							cx.listener(|view, _, _, cx| {
								view.fluency_sprint.reset_rounds();
								cx.notify();
							}),
						))
					}),
			);

		if sp.is_listening {
			controls = controls.child(self.render_inline_waveform());
		}

		let mut body = div()
			.id("fluency-sprint-scroll")
			.max_h(px(600.0))
			.overflow_y_scroll()
			.p_5()
			.flex()
			.flex_col()
			.gap_4()
			.child(preset_row)
			.child(
				div()
					.w_full()
					.flex()
					.flex_col()
					.gap_2()
					.child(section_label(s.sprint_topic_label))
					.child(topic_row),
			)
			.child(
				div()
					.w_full()
					.p_4()
					.rounded_xl()
					.bg(theme::bg_panel())
					.border_1()
					.border_color(theme::border_subtle())
					.flex()
					.flex_col()
					.gap_3()
					.child(
						div()
							.text_base()
							.font_weight(FontWeight::SEMIBOLD)
							.text_color(theme::text_primary())
							.child(topic.prompt_en),
					)
					.child(
						div()
							.text_xs()
							.line_height(relative(1.5))
							.text_color(theme::text_secondary())
							.child(topic.cue_for(locale)),
					)
					.child(controls),
			);

		if sp.is_scoring {
			body = body.child(
				div()
					.w_full()
					.p_3()
					.rounded_lg()
					.bg(theme::bg_elevated())
					.border_1()
					.border_color(theme::border_subtle())
					.text_xs()
					.text_color(theme::text_secondary())
					.child(s.sprint_scoring_label),
			);
		}

		if let Some(latest) = sp.rounds.last() {
			let upgrade_text = latest.ae_upgraded_text.clone();
			let upgrade_tag = SharedString::from("sprint-listen-upgrade");
			let upgrade_active = self.is_demo_tag_active(upgrade_tag.as_ref());

			let mut ae_box = div()
				.w_full()
				.p_4()
				.rounded_xl()
				.bg(theme::bg_card())
				.border_1()
				.border_color(theme::primary_container_border())
				.flex()
				.flex_col()
				.gap_2()
				.child(
					div()
						.w_full()
						.flex()
						.flex_wrap()
						.items_center()
						.justify_between()
						.gap_2()
						.child(section_label(s.sprint_ae_title))
						.child(action_button(
							upgrade_tag.clone(),
							if upgrade_active {
								s.stop_short_btn
							} else {
								s.sprint_listen_upgrade_btn
							},
							if upgrade_active {
								ButtonVariant::Tinted(StatusTone::Bad)
							} else {
								ButtonVariant::Tonal
							},
							upgrade_active || (self.engines_ready && !upgrade_text.trim().is_empty()),
							cx.listener(move |view, _, _, cx| {
								view.toggle_demo_speech(
									upgrade_tag.clone(),
									upgrade_text.clone(),
									None,
									cx,
								);
							}),
						)),
				);

			if !latest.ae_upgraded_text.trim().is_empty() {
				ae_box = ae_box.child(
					div()
						.pl_3()
						.border_l_2()
						.border_color(theme::primary())
						.text_sm()
						.line_height(relative(1.6))
						.text_color(theme::text_primary())
						.child(latest.ae_upgraded_text.clone()),
				);
			}
			if !latest.ae_tips_zh.is_empty() {
				ae_box = ae_box.child(
					div()
						.text_xs()
						.line_height(relative(1.55))
						.text_color(theme::text_secondary())
						.child(latest.ae_tips_zh.join("\n")),
				);
			}
			if !latest.ae_key_phrases.is_empty() {
				let mut kp_row = div().flex().flex_wrap().gap(px(6.0));
				for kp in &latest.ae_key_phrases {
					kp_row = kp_row.child(status_pill(kp.clone(), StatusTone::Info, false));
				}
				ae_box = ae_box.child(kp_row);
			}
			body = body.child(ae_box);
		}

		if !sp.rounds.is_empty() {
			let mut rounds_col = div()
				.w_full()
				.p_4()
				.rounded_xl()
				.bg(theme::bg_panel())
				.border_1()
				.border_color(theme::border_subtle())
				.flex()
				.flex_col()
				.gap_3();

			let mut header_row = div()
				.w_full()
				.flex()
				.flex_wrap()
				.items_center()
				.justify_between()
				.gap_2()
				.child(section_label(s.sprint_progression_title));

			if sp.rounds.len() >= 2 {
				header_row = header_row.child(status_pill(
					i18n::fmt_sprint_delta_summary(
						locale,
						progression.wpm_delta,
						progression.mlr_delta,
						progression.filler_delta,
					),
					if progression.wpm_delta >= 0.0 || progression.mlr_delta >= 0.0 {
						StatusTone::Good
					} else {
						StatusTone::Neutral
					},
					true,
				));
			}
			rounds_col = rounds_col.child(header_row);

			for r in &sp.rounds {
				rounds_col = rounds_col.child(
					div()
						.w_full()
						.px_3()
						.py_2()
						.rounded_lg()
						.bg(theme::bg_elevated())
						.flex()
						.flex_wrap()
						.items_center()
						.justify_between()
						.gap_2()
						.child(status_pill(
							i18n::fmt_sprint_round_badge(locale, r.round_index + 1, r.target_seconds),
							StatusTone::Neutral,
							false,
						))
						.child(
							div()
								.flex()
								.flex_wrap()
								.gap(px(6.0))
								.child(metric_chip(i18n::fmt_wpm_chip(locale, r.wpm)))
								.child(metric_chip(i18n::fmt_mlr_chip(
									locale,
									r.mean_length_of_run,
								)))
								.child(metric_chip(format!("{:.0}%", r.pronunciation_pct))),
						),
				);
			}

			if let Some(draft) = progression.island_draft {
				let phrases = sp
					.rounds
					.last()
					.map(|r| r.ae_key_phrases.clone())
					.unwrap_or_default();
				let topic_id_str = topic.id.to_string();
				let title_str = topic.title_for(locale).to_string();
				rounds_col = rounds_col.child(if sp.island_saved {
					status_pill(s.sprint_island_saved_badge, StatusTone::Good, true)
						.into_any_element()
				} else {
					action_button(
						"btn-sprint-save-island",
						s.sprint_save_island_btn,
						ButtonVariant::Tinted(StatusTone::Good),
						true,
						cx.listener(move |view, _, _, cx| {
							if let Ok(true) = view.orchestrator.save_speaking_island(
								topic_id_str.clone(),
								title_str.clone(),
								draft.clone(),
								phrases.clone(),
							) {
								view.fluency_sprint.island_saved = true;
								view.refresh_due_review_counts();
								cx.notify();
							}
						}),
					)
					.into_any_element()
				});
			}

			body = body.child(rounds_col);
		}

		self.render_modal_shell(
			ModalHeader {
				id: "fluency-sprint",
				width_px: 840.0,
				title: s.sprint_title.into(),
				subtitle: Some(s.sprint_subtitle.into()),
				close_label: s.close_esc,
				actions: Vec::new(),
			},
			body.into_any_element(),
			cx,
		)
	}

	fn render_mirror_selector(
		&self,
		id_prefix: &'static str,
		cx: &mut Context<Self>,
	) -> AnyElement {
		let s = self.strings();
		let disabled = self.bootstrap_state.is_downloading();
		let options = [
			(MirrorPreference::Auto, "auto", s.setup_mirror_auto),
			(MirrorPreference::FastMirror, "fast", s.setup_mirror_fast),
			(MirrorPreference::Official, "official", s.setup_mirror_official),
		];
		let mut pills = div().flex().flex_wrap().items_center().gap_2();
		for (pref, slug, label) in options {
			let active = self.bootstrap_mirror == pref;
			let pill = option_pill(
				SharedString::from(format!("{id_prefix}-{slug}")),
				label,
				active,
				cx.listener(move |view, _, _, cx| view.set_bootstrap_mirror(pref, cx)),
			)
			.when(disabled, |el| el.opacity(0.45));
			pills = pills.child(pill);
		}
		div()
			.w_full()
			.flex()
			.flex_col()
			.gap(px(6.0))
			.child(
				div()
					.flex()
					.flex_wrap()
					.items_center()
					.justify_between()
					.gap_2()
					.child(
						div()
							.text_xs()
							.font_weight(FontWeight::SEMIBOLD)
							.text_color(theme::text_secondary())
							.child(s.setup_mirror_label),
					)
					.child(pills),
			)
			.child(
				div()
					.text_xs()
					.text_color(theme::text_muted())
					.child(s.setup_mirror_hint),
			)
			.into_any_element()
	}

	fn render_bootstrap_group_status_pill(&self, group: &AssetGroupStatus) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();

		if let Some(prog) = self.bootstrap_state.progress()
			&& let Some(gp) = prog.groups.iter().find(|g| g.id == group.id)
		{
			let (label, tone): (SharedString, StatusTone) = match gp.status {
				GroupProgressStatus::AlreadyInstalled | GroupProgressStatus::Completed => {
					(s.setup_status_installed.into(), StatusTone::Good)
				}
				GroupProgressStatus::Downloading => {
					let pct = progress_percent(gp.completed_bytes, gp.total_bytes);
					(
						i18n::fmt_bootstrap_group_pct(locale, pct).into(),
						StatusTone::Info,
					)
				}
				GroupProgressStatus::Extracting => {
					(s.setup_status_extracting.into(), StatusTone::Primary)
				}
				GroupProgressStatus::Paused => (s.setup_status_paused.into(), StatusTone::Warn),
				GroupProgressStatus::Failed => (s.setup_status_failed.into(), StatusTone::Bad),
				GroupProgressStatus::Pending => {
					if group.partial_bytes > 0 {
						(
							i18n::fmt_bootstrap_group_partial(
								locale,
								&format_bytes_human(group.partial_bytes),
							)
							.into(),
							StatusTone::Warn,
						)
					} else {
						(s.setup_status_pending.into(), StatusTone::Neutral)
					}
				}
			};
			return status_pill(label, tone, true).into_any_element();
		}

		let (label, tone): (SharedString, StatusTone) = match group.state {
			AssetInstallState::Installed => (s.setup_status_installed.into(), StatusTone::Good),
			AssetInstallState::Partial => {
				if group.partial_bytes > 0 {
					(
						i18n::fmt_bootstrap_group_partial(
							locale,
							&format_bytes_human(group.partial_bytes),
						)
						.into(),
						StatusTone::Warn,
					)
				} else {
					(s.setup_status_partial.into(), StatusTone::Warn)
				}
			}
			AssetInstallState::Missing => (s.setup_status_pending.into(), StatusTone::Neutral),
		};
		status_pill(label, tone, true).into_any_element()
	}

	fn render_bootstrap_progress_panel(
		&self,
		id_prefix: &'static str,
		cx: &mut Context<Self>,
	) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();

		let mut panel = div()
			.w_full()
			.p_4()
			.rounded_xl()
			.bg(theme::bg_card())
			.border_1()
			.border_color(theme::border_default())
			.flex()
			.flex_col()
			.gap_3();

		if let Some(prog) = self.bootstrap_state.progress() {
			let overall_frac =
				progress_fraction(prog.overall_downloaded_bytes, prog.overall_total_bytes);
			let overall_pct =
				progress_percent(prog.overall_downloaded_bytes, prog.overall_total_bytes);
			let (phase_label, phase_tone, bar_color) = match &self.bootstrap_state {
				BootstrapUiState::Downloading(p) => match p.phase {
					BootstrapPhase::ProbingMirrors => {
						(s.setup_phase_probing, StatusTone::Info, theme::primary())
					}
					BootstrapPhase::ResolvingRelease => {
						(s.setup_phase_resolving, StatusTone::Info, theme::primary())
					}
					BootstrapPhase::Extracting => (
						s.setup_phase_extracting,
						StatusTone::Primary,
						theme::primary(),
					),
					_ => (
						s.setup_phase_downloading,
						StatusTone::Info,
						theme::primary(),
					),
				},
				BootstrapUiState::Paused(_) => (
					s.setup_status_paused,
					StatusTone::Warn,
					StatusTone::Warn.colors().dot,
				),
				BootstrapUiState::Failed { .. } => (
					s.setup_status_failed,
					StatusTone::Bad,
					StatusTone::Bad.colors().dot,
				),
				_ => (
					s.setup_status_installed,
					StatusTone::Good,
					StatusTone::Good.colors().dot,
				),
			};

			let top_badges = div()
				.w_full()
				.flex()
				.flex_wrap()
				.items_center()
				.justify_between()
				.gap_2()
				.child(
					div()
						.flex()
						.flex_wrap()
						.items_center()
						.gap_2()
						.child(status_pill(phase_label, phase_tone, true))
						.when(!prog.active_source_host.is_empty(), |el| {
							el.child(status_pill(
								i18n::fmt_bootstrap_source_host(locale, &prog.active_source_host),
								StatusTone::Neutral,
								false,
							))
						}),
				)
				.child(
					div()
						.text_sm()
						.font_weight(FontWeight::SEMIBOLD)
						.text_color(theme::text_primary())
						.child(format!("{overall_pct}%")),
				);

			let speed_mb = prog.speed_bytes_per_sec / 1_048_576.0;
			let eta_str = prog.eta_seconds.map(format_eta_human);
			let overall_meta = div()
				.w_full()
				.flex()
				.flex_wrap()
				.items_center()
				.justify_between()
				.gap_2()
				.child(
					div()
						.text_xs()
						.text_color(theme::text_secondary())
						.child(format!(
							"{} · {}",
							s.setup_overall_progress_label,
							i18n::fmt_bootstrap_overall(
								locale,
								&format_bytes_human(prog.overall_downloaded_bytes),
								&format_bytes_human(prog.overall_total_bytes),
								prog.completed_files,
								prog.total_files,
							)
						)),
				)
				.child(
					div()
						.text_xs()
						.text_color(theme::text_muted())
						.child(i18n::fmt_bootstrap_speed_eta(
							locale,
							speed_mb,
							eta_str.as_deref(),
						)),
				);

			let overall_bar = div()
				.w_full()
				.h(px(8.0))
				.rounded_full()
				.bg(theme::bg_elevated())
				.overflow_hidden()
				.child(
					div()
						.h_full()
						.w(relative(overall_frac.max(if overall_pct > 0 { 0.01 } else { 0.0 })))
						.rounded_full()
						.bg(bar_color),
				);

			panel = panel.child(top_badges).child(overall_meta).child(overall_bar);

			if !prog.current_file_label.is_empty() {
				let cur_frac = progress_fraction(
					prog.current_file_downloaded_bytes,
					prog.current_file_total_bytes,
				);
				let cur_pct = progress_percent(
					prog.current_file_downloaded_bytes,
					prog.current_file_total_bytes,
				);
				let cur_header = div()
					.w_full()
					.flex()
					.flex_wrap()
					.items_center()
					.justify_between()
					.gap_2()
					.child(
						div()
							.flex()
							.flex_wrap()
							.items_center()
							.gap_2()
							.child(
								div()
									.text_xs()
									.font_weight(FontWeight::MEDIUM)
									.text_color(theme::text_primary())
									.child(format!(
										"{}: {}",
										s.setup_current_file_label, prog.current_file_label
									)),
							)
							.when(prog.resumed_from_bytes > 0, |el| {
								el.child(status_pill(
									i18n::fmt_bootstrap_resumed(
										locale,
										&format_bytes_human(prog.resumed_from_bytes),
									),
									StatusTone::Info,
									false,
								))
							}),
					)
					.child(
						div()
							.text_xs()
							.text_color(theme::text_muted())
							.child(format!(
								"{} / {} ({cur_pct}%)",
								format_bytes_human(prog.current_file_downloaded_bytes),
								format_bytes_human(prog.current_file_total_bytes),
							)),
					);
				panel = panel.child(
					div()
						.w_full()
						.p_3()
						.rounded_lg()
						.bg(theme::bg_panel())
						.border_1()
						.border_color(theme::border_subtle())
						.flex()
						.flex_col()
						.gap_2()
						.child(cur_header)
						.child(
							div()
								.w_full()
								.h(px(5.0))
								.rounded_full()
								.bg(theme::bg_elevated())
								.overflow_hidden()
								.child(
									div()
										.h_full()
										.w(relative(cur_frac))
										.rounded_full()
										.bg(theme::primary()),
								),
						),
				);
			}
		}

		match &self.bootstrap_state {
			BootstrapUiState::NeedsSetup => {
				let total_remaining = self.bootstrap_inventory.core_missing_estimated_bytes;
				let partial_human = if self.bootstrap_inventory.core_partial_bytes > 0 {
					Some(format_bytes_human(self.bootstrap_inventory.core_partial_bytes))
				} else {
					None
				};
				let primary_label = if self.bootstrap_inventory.core_partial_bytes > 0 {
					s.setup_resume_btn
				} else {
					s.setup_start_btn
				};
				panel = panel
					.child(
						div()
							.text_xs()
							.text_color(theme::text_secondary())
							.child(i18n::fmt_bootstrap_remaining(
								locale,
								&format_bytes_human(total_remaining),
								partial_human.as_deref(),
							)),
					)
					.child(
						div()
							.flex()
							.flex_wrap()
							.items_center()
							.gap_2()
							.child(action_button(
								SharedString::from(format!("{id_prefix}-btn-start")),
								primary_label,
								ButtonVariant::Primary,
								true,
								cx.listener(|view, _, _, cx| {
									view.start_bootstrap_download(cx);
								}),
							))
							.child(action_button(
								SharedString::from(format!("{id_prefix}-btn-rescan")),
								s.setup_rescan_btn,
								ButtonVariant::Subtle,
								true,
								cx.listener(|view, _, _, cx| {
									view.rescan_bootstrap_inventory(cx);
								}),
							)),
					);
			}
			BootstrapUiState::Downloading(_) => {
				panel = panel.child(
					div().flex().flex_wrap().items_center().gap_2().child(
						action_button(
							SharedString::from(format!("{id_prefix}-btn-pause")),
							s.setup_pause_btn,
							ButtonVariant::Tinted(StatusTone::Warn),
							true,
							cx.listener(|view, _, _, cx| view.pause_bootstrap_download(cx)),
						),
					),
				);
			}
			BootstrapUiState::Paused(_) => {
				let warn = StatusTone::Warn.colors();
				panel = panel
					.child(
						div()
							.w_full()
							.px_3()
							.py_2()
							.rounded_lg()
							.bg(warn.bg)
							.border_1()
							.border_color(warn.border)
							.text_xs()
							.text_color(warn.fg)
							.child(s.setup_paused_notice),
					)
					.child(
						div()
							.flex()
							.flex_wrap()
							.items_center()
							.gap_2()
							.child(action_button(
								SharedString::from(format!("{id_prefix}-btn-resume")),
								s.setup_resume_btn,
								ButtonVariant::Primary,
								true,
								cx.listener(|view, _, _, cx| {
									view.start_bootstrap_download(cx);
								}),
							))
							.child(action_button(
								SharedString::from(format!("{id_prefix}-btn-rescan-paused")),
								s.setup_rescan_btn,
								ButtonVariant::Subtle,
								true,
								cx.listener(|view, _, _, cx| {
									view.rescan_bootstrap_inventory(cx);
								}),
							)),
					);
			}
			BootstrapUiState::Failed { error, .. } => {
				let bad = StatusTone::Bad.colors();
				panel = panel
					.child(
						div()
							.w_full()
							.px_3()
							.py_2()
							.rounded_lg()
							.bg(bad.bg)
							.border_1()
							.border_color(bad.border)
							.text_xs()
							.text_color(bad.fg)
							.child(error.clone()),
					)
					.child(
						div()
							.flex()
							.flex_wrap()
							.items_center()
							.gap_2()
							.child(action_button(
								SharedString::from(format!("{id_prefix}-btn-retry")),
								s.setup_retry_btn,
								ButtonVariant::Primary,
								true,
								cx.listener(|view, _, _, cx| {
									view.start_bootstrap_download(cx);
								}),
							))
							.child(action_button(
								SharedString::from(format!("{id_prefix}-btn-rescan-failed")),
								s.setup_rescan_btn,
								ButtonVariant::Subtle,
								true,
								cx.listener(|view, _, _, cx| {
									view.rescan_bootstrap_inventory(cx);
								}),
							)),
					);
			}
			BootstrapUiState::NotNeeded => {}
		}

		panel.into_any_element()
	}

	fn render_setup_page(&self, cx: &mut Context<Self>) -> AnyElement {
		let locale = self.locale();
		let s = self.strings();

		let mut lang_pills = div().flex().flex_wrap().items_center().gap_2();
		for loc in UiLocale::ALL {
			lang_pills = lang_pills.child(option_pill(
				SharedString::from(format!("setup-lang-{}", loc.code())),
				loc.native_name(),
				locale == loc,
				cx.listener(move |view, _, _, cx| view.set_locale(loc, cx)),
			));
		}

		let header = div()
			.w_full()
			.flex()
			.flex_wrap()
			.items_center()
			.justify_between()
			.gap_3()
			.child(
				div()
					.flex_1()
					.min_w(px(240.0))
					.flex()
					.items_center()
					.gap_3()
					.child(
						img(Arc::clone(&APP_ICON))
							.size(px(38.0))
							.rounded_xl()
							.flex_shrink_0(),
					)
					.child(
						div()
							.flex()
							.flex_col()
							.gap(px(2.0))
							.child(
								div()
									.text_xl()
									.font_weight(FontWeight::SEMIBOLD)
									.text_color(theme::text_primary())
									.child(s.setup_title),
							)
							.child(
								div()
									.text_xs()
									.text_color(theme::text_secondary())
									.child(s.setup_subtitle),
							),
					),
			)
			.child(lang_pills);

		let setup_card = || {
			div()
				.w_full()
				.p_5()
				.rounded_xl()
				.bg(theme::bg_panel())
				.border_1()
				.border_color(theme::border_subtle())
				.flex()
				.flex_col()
				.gap_3()
		};

		let mut core_rows = div().flex().flex_col().gap(px(8.0));
		for group in &self.bootstrap_inventory.groups {
			let size_text = if group.state == AssetInstallState::Installed && group.installed_bytes > 0
			{
				format_bytes_human(group.installed_bytes)
			} else {
				format_bytes_human(group.estimated_bytes)
			};
			core_rows = core_rows.child(
				div()
					.w_full()
					.px_3()
					.py(px(10.0))
					.rounded_lg()
					.bg(theme::bg_card())
					.border_1()
					.border_color(theme::border_subtle())
					.flex()
					.items_center()
					.justify_between()
					.gap_3()
					.child(
						div()
							.flex_1()
							.min_w(px(0.0))
							.flex()
							.flex_col()
							.gap(px(2.0))
							.child(
								div()
									.text_sm()
									.font_weight(FontWeight::MEDIUM)
									.text_color(theme::text_primary())
									.child(group.display_name),
							)
							.child(
								div()
									.text_xs()
									.text_color(theme::text_muted())
									.child(group.description),
							),
					)
					.child(
						div()
							.flex_shrink_0()
							.flex()
							.items_center()
							.gap_2()
							.child(
								div()
									.text_xs()
									.text_color(theme::text_muted())
									.child(size_text),
							)
							.child(self.render_bootstrap_group_status_pill(group)),
					),
			);
		}

		div()
			.id("setup-page-scroll")
			.flex_1()
			.min_h(px(0.0))
			.w_full()
			.overflow_y_scroll()
			.px_6()
			.py_6()
			.child(
				div()
					.w_full()
					.max_w(px(820.0))
					.mx_auto()
					.flex()
					.flex_col()
					.gap_5()
					.child(header)
					.child(
						setup_card()
							.child(self.render_mirror_selector("setup-mirror", cx))
							.child(self.render_bootstrap_progress_panel("setup", cx)),
					)
					.child(
						setup_card()
							.child(section_label(s.setup_core_section))
							.child(core_rows),
					),
			)
			.into_any_element()
	}
}

impl Render for SpeakingCoachView {
	fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		let workspace_body = match self.active_page {
			ActivePage::Setup => self.render_setup_page(cx),
			ActivePage::Course => self.render_course_page(cx),
			ActivePage::Settings(category) => self.render_settings_page(category, cx),
			ActivePage::Chat => {
				if self.chat_scroll_ctrl.take_should_scroll_to_bottom() {
					self.chat_scroll.scroll_to_bottom();
				}
				let coach_pane_open = self.coach_pane_open(window);
				div()
					.flex_1()
					.min_h(px(0.0))
					.w_full()
					.overflow_hidden()
					.flex()
					.flex_row()
					.child(self.render_left_sidebar(cx))
					.child(self.render_center_canvas(window, cx))
					.when(coach_pane_open, |el| {
						el.child(self.render_right_coach_pane(cx))
					})
					.into_any_element()
			}
		};

		let mut root = div()
			.id("roarel-root")
			.relative()
			.track_focus(&self.root_focus)
			.on_key_down(cx.listener(Self::on_root_key_down))
			.on_key_up(cx.listener(Self::on_root_key_up))
			.size_full()
			.overflow_hidden()
			.font_family(theme::FONT_UI)
			.bg(theme::bg_canvas())
			.text_color(theme::text_primary())
			.flex()
			.flex_col()
			.child(self.render_titlebar(window, cx))
			.child(workspace_body);

		if let Some(modal) = self.active_modal {
			root = root.child(match modal {
				ActiveModal::SessionSummary => self.render_session_summary_modal(cx),
				ActiveModal::WarmupMaterials => self.render_warmup_modal(cx),
				ActiveModal::DueReviews => self.render_due_reviews_modal(cx),
				ActiveModal::PronunciationGuide => self.render_pronunciation_guide_modal(cx),
				ActiveModal::FluencySprint => self.render_fluency_sprint_modal(cx),
			});
		}

		root
	}
}

fn render_window_caption_controls(maximized: bool) -> AnyElement {
	let min_btn = div()
		.id("win-ctrl-min")
		.w(px(46.0))
		.h_full()
		.flex()
		.items_center()
		.justify_center()
		.cursor_pointer()
		.hover(|s| s.bg(theme::bg_hover()))
		.block_mouse_except_scroll()
		.window_control_area(WindowControlArea::Min)
		.child(div().w(px(10.0)).h(px(1.0)).bg(theme::text_secondary()));

	let max_icon: AnyElement = if maximized {
		div()
			.w(px(11.0))
			.h(px(11.0))
			.relative()
			.child(
				div()
					.absolute()
					.top_0()
					.right_0()
					.w(px(9.0))
					.h(px(9.0))
					.border_1()
					.border_color(theme::text_secondary()),
			)
			.child(
				div()
					.absolute()
					.bottom_0()
					.left_0()
					.w(px(9.0))
					.h(px(9.0))
					.bg(theme::bg_rail())
					.border_1()
					.border_color(theme::text_secondary()),
			)
			.into_any_element()
	} else {
		div()
			.w(px(10.0))
			.h(px(10.0))
			.border_1()
			.border_color(theme::text_secondary())
			.into_any_element()
	};

	let max_btn = div()
		.id("win-ctrl-max")
		.w(px(46.0))
		.h_full()
		.flex()
		.items_center()
		.justify_center()
		.cursor_pointer()
		.hover(|s| s.bg(theme::bg_hover()))
		.block_mouse_except_scroll()
		.window_control_area(WindowControlArea::Max)
		.child(max_icon);

	let close_btn = div()
		.id("win-ctrl-close")
		.w(px(46.0))
		.h_full()
		.flex()
		.items_center()
		.justify_center()
		.cursor_pointer()
		.text_lg()
		.text_color(theme::text_secondary())
		.hover(|s| s.bg(rgb(0xc42b1c)).text_color(rgb(0xffffff)))
		.block_mouse_except_scroll()
		.window_control_area(WindowControlArea::Close)
		.child("×");

	div()
		.h_full()
		.flex_shrink_0()
		.flex()
		.items_center()
		.child(min_btn)
		.child(max_btn)
		.child(close_btn)
		.into_any_element()
}

fn render_cue_card(title: &'static str, body: &'static str, highlighted: bool) -> AnyElement {
	div()
		.w_full()
		.min_w(px(0.0))
		.p_3()
		.rounded_xl()
		.bg(if highlighted {
			theme::primary_container()
		} else {
			theme::bg_panel()
		})
		.border_1()
		.border_color(if highlighted {
			theme::primary_container_border()
		} else {
			theme::border_subtle()
		})
		.flex()
		.flex_col()
		.gap(px(4.0))
		.child(section_label(title))
		.child(
			div()
				.text_sm()
				.line_height(relative(1.55))
				.text_color(if highlighted {
					theme::on_primary_container()
				} else {
					theme::text_primary()
				})
				.child(body),
		)
		.into_any_element()
}

fn summary_stat_card(label: &'static str, value: String) -> AnyElement {
	div()
		.min_w(px(124.0))
		.flex_1()
		.p_3()
		.rounded_xl()
		.bg(theme::bg_panel())
		.border_1()
		.border_color(theme::border_subtle())
		.flex()
		.flex_col()
		.gap(px(4.0))
		.child(
			div()
				.text_xs()
				.text_color(theme::text_muted())
				.child(label),
		)
		.child(
			div()
				.text_lg()
				.font_weight(FontWeight::SEMIBOLD)
				.text_color(theme::text_primary())
				.child(value),
		)
		.into_any_element()
}

fn render_guide_step(title: &'static str, body: &'static str) -> AnyElement {
	div()
		.flex()
		.flex_col()
		.gap(px(2.0))
		.child(
			div()
				.text_sm()
				.font_weight(FontWeight::MEDIUM)
				.text_color(theme::text_primary())
				.child(title),
		)
		.child(
			div()
				.text_xs()
				.line_height(relative(1.6))
				.text_color(theme::text_secondary())
				.child(body),
		)
		.into_any_element()
}

fn render_rewrite_row(label: &'static str, sentence: &str) -> AnyElement {
	div()
		.flex()
		.flex_col()
		.gap(px(2.0))
		.child(
			div()
				.text_xs()
				.font_weight(FontWeight::MEDIUM)
				.text_color(theme::text_muted())
				.child(label),
		)
		.child(
			div()
				.text_sm()
				.line_height(relative(1.6))
				.text_color(theme::text_primary())
				.child(sentence.to_string()),
		)
		.into_any_element()
}

fn metric_chip(text: String) -> AnyElement {
	div()
		.px_2()
		.py(px(3.0))
		.rounded_md()
		.bg(theme::bg_panel())
		.text_xs()
		.text_color(theme::text_secondary())
		.child(text)
		.into_any_element()
}

fn render_grammar_diff_section(
	title: &'static str,
	original: &str,
	corrected: &str,
	explanation: &str,
) -> AnyElement {
	let bad = StatusTone::Bad.colors();
	let good = StatusTone::Good.colors();
	let ops = diff_words(original, corrected);
	let mut tokens = div()
		.flex()
		.flex_wrap()
		.items_center()
		.gap_x(px(5.0))
		.gap_y(px(6.0));
	for op in ops {
		match op {
			DiffOp::Equal(w) => {
				tokens = tokens.child(
					div()
						.text_sm()
						.line_height(relative(1.6))
						.text_color(theme::text_primary())
						.child(w),
				);
			}
			DiffOp::Delete(w) => {
				tokens = tokens.child(
					div()
						.px(px(5.0))
						.py(px(1.0))
						.rounded_sm()
						.bg(bad.bg)
						.text_color(bad.fg)
						.text_sm()
						.line_through()
						.child(w),
				);
			}
			DiffOp::Insert(w) => {
				tokens = tokens.child(
					div()
						.px(px(5.0))
						.py(px(1.0))
						.rounded_sm()
						.bg(good.bg)
						.text_color(good.fg)
						.text_sm()
						.font_weight(FontWeight::SEMIBOLD)
						.child(w),
				);
			}
		}
	}

	let mut container = div()
		.w_full()
		.min_w(px(0.0))
		.p_3()
		.rounded_lg()
		.bg(theme::bg_panel())
		.border_1()
		.border_color(theme::border_subtle())
		.flex()
		.flex_col()
		.gap_2()
		.child(section_label(title))
		.child(tokens);

	if !explanation.trim().is_empty() {
		container = container.child(
			div()
				.text_sm()
				.line_height(relative(1.65))
				.text_color(theme::text_secondary())
				.child(explanation.to_string()),
		);
	}

	container.into_any_element()
}

fn render_shadowing_f0_section(
	s: &'static Strings,
	locale: UiLocale,
	overlay: ShadowingOverlay,
) -> AnyElement {
	let stats = i18n::fmt_pitch_stats(
		locale,
		overlay.similarity_pct,
		overlay.mean_abs_semitone_error,
	);
	let points = overlay.aligned_points;

	let plot = canvas(
		|_bounds, _window, _cx| {},
		move |bounds, _prepaint, window, _cx| {
			let w = f32::from(bounds.size.width).max(1.0);
			let h = f32::from(bounds.size.height).max(1.0);
			let x0 = f32::from(bounds.origin.x);
			let y0 = f32::from(bounds.origin.y);

			let mut base = PathBuilder::stroke(px(1.0));
			base.move_to(point(px(x0), px(y0 + h * 0.5)));
			base.line_to(point(px(x0 + w), px(y0 + h * 0.5)));
			if let Ok(path) = base.build() {
				window.paint_path(path, theme::border_subtle());
			}

			if points.len() < 2 {
				return;
			}
			let map_y = |st: f32| -> f32 {
				let norm = ((st.clamp(-8.0, 8.0) + 8.0) / 16.0).clamp(0.0, 1.0);
				y0 + h - (norm * (h - 14.0) + 7.0)
			};

			let mut ref_path = PathBuilder::stroke(px(2.5));
			let mut lrn_path = PathBuilder::stroke(px(2.5));
			for (i, &(t, ref_st, lrn_st)) in points.iter().enumerate() {
				let x = x0 + t * (w - 8.0) + 4.0;
				let ry = map_y(ref_st);
				let ly = map_y(lrn_st);
				if i == 0 {
					ref_path.move_to(point(px(x), px(ry)));
					lrn_path.move_to(point(px(x), px(ly)));
				} else {
					ref_path.line_to(point(px(x), px(ry)));
					lrn_path.line_to(point(px(x), px(ly)));
				}
			}
			if let Ok(path) = ref_path.build() {
				window.paint_path(path, theme::pitch_native());
			}
			if let Ok(path) = lrn_path.build() {
				window.paint_path(path, theme::pitch_learner());
			}
		},
	)
	.w_full()
	.h(px(108.0))
	.bg(theme::bg_panel())
	.rounded_lg()
	.border_1()
	.border_color(theme::border_subtle());

	div()
		.w_full()
		.min_w(px(0.0))
		.pt_3()
		.border_t_1()
		.border_color(theme::border_subtle())
		.flex()
		.flex_col()
		.gap_2()
		.child(
			div()
				.w_full()
				.flex()
				.flex_wrap()
				.items_center()
				.justify_between()
				.gap_2()
				.child(
					div()
						.flex()
						.items_center()
						.gap_2()
						.child(section_label(s.section_shadowing_pitch))
						.child(
							div()
								.text_xs()
								.text_color(theme::text_secondary())
								.child(stats),
						),
				)
				.child(
					div()
						.flex()
						.items_center()
						.gap_3()
						.child(
							div()
								.flex()
								.items_center()
								.gap(px(5.0))
								.child(
									div()
										.w(px(6.0))
										.h(px(6.0))
										.rounded_full()
										.bg(theme::pitch_native()),
								)
								.child(
									div()
										.text_xs()
										.text_color(theme::text_muted())
										.child(s.pitch_native),
								),
						)
						.child(
							div()
								.flex()
								.items_center()
								.gap(px(5.0))
								.child(
									div()
										.w(px(6.0))
										.h(px(6.0))
										.rounded_full()
										.bg(theme::pitch_learner()),
								)
								.child(
									div()
										.text_xs()
										.text_color(theme::text_muted())
										.child(s.pitch_learner),
								),
						),
				),
		)
		.child(plot)
		.into_any_element()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn is_coach_pane_open_respects_auto_and_pinned_states() {
		assert!(!is_coach_pane_open(CoachPaneVisibility::Auto, 1259.0));
		assert!(is_coach_pane_open(CoachPaneVisibility::Auto, 1260.0));
		assert!(is_coach_pane_open(CoachPaneVisibility::Auto, 1380.0));
		assert!(is_coach_pane_open(CoachPaneVisibility::PinnedOpen, 900.0));
		assert!(!is_coach_pane_open(CoachPaneVisibility::PinnedClosed, 1920.0));
	}

	#[test]
	fn toggle_coach_pane_transitions_to_explicit_pinned_state() {
		assert_eq!(
			toggle_coach_pane(CoachPaneVisibility::Auto, 1260.0),
			CoachPaneVisibility::PinnedClosed
		);
		assert_eq!(
			toggle_coach_pane(CoachPaneVisibility::Auto, 1380.0),
			CoachPaneVisibility::PinnedClosed
		);
		assert_eq!(
			toggle_coach_pane(CoachPaneVisibility::Auto, 1259.0),
			CoachPaneVisibility::PinnedOpen
		);
		assert_eq!(
			toggle_coach_pane(CoachPaneVisibility::PinnedOpen, 900.0),
			CoachPaneVisibility::PinnedClosed
		);
		assert_eq!(
			toggle_coach_pane(CoachPaneVisibility::PinnedClosed, 1920.0),
			CoachPaneVisibility::PinnedOpen
		);
	}

	#[test]
	fn chat_scroll_follows_streaming_and_late_scoring_cards_when_at_bottom() {
		let mut ctrl = ChatScrollController::new(true);
		assert!(ctrl.take_should_scroll_to_bottom());
		assert!(!ctrl.take_should_scroll_to_bottom());

		ctrl.request_follow_bottom();
		assert!(ctrl.take_should_scroll_to_bottom());

		ctrl.request_follow_bottom();
		assert!(ctrl.take_should_scroll_to_bottom());
	}

	#[test]
	fn chat_scroll_pauses_when_user_scrolls_up_and_resumes_at_bottom_or_new_turn() {
		let mut ctrl = ChatScrollController::new(false);
		assert!(!ctrl.take_should_scroll_to_bottom());

		ctrl.request_follow_bottom();
		ctrl.on_user_scroll(12.0, -488.0, 500.0);
		assert!(!ctrl.take_should_scroll_to_bottom());

		ctrl.request_follow_bottom();
		assert!(!ctrl.take_should_scroll_to_bottom());

		ctrl.on_user_scroll(-60.0, -480.0, 500.0);
		ctrl.request_follow_bottom();
		assert!(ctrl.take_should_scroll_to_bottom());

		ctrl.on_user_scroll(80.0, -200.0, 500.0);
		ctrl.request_force_bottom();
		assert!(ctrl.take_should_scroll_to_bottom());
	}

	fn sample_bootstrap_progress(
		phase: BootstrapPhase,
		downloaded: u64,
		total: u64,
	) -> BootstrapProgress {
		BootstrapProgress {
			phase,
			overall_downloaded_bytes: downloaded,
			overall_total_bytes: total,
			current_group_id: Some(roarel_providers::assets::GROUP_MODEL_LLM),
			current_file_label: "Gemma 4 12B".into(),
			current_file_downloaded_bytes: downloaded,
			current_file_total_bytes: total,
			resumed_from_bytes: 0,
			speed_bytes_per_sec: 12_582_912.0,
			eta_seconds: Some(120),
			active_source_host: "hf-mirror.com".into(),
			completed_files: 1,
			total_files: 4,
			groups: Vec::new(),
			message: "Downloading".into(),
		}
	}

	#[test]
	fn progress_fraction_and_percent_clamp_and_handle_zero_total() {
		assert_eq!(progress_fraction(0, 0), 0.0);
		assert_eq!(progress_percent(0, 0), 0);
		assert_eq!(progress_percent(500, 1000), 50);
		assert_eq!(progress_percent(1500, 1000), 100);
		assert!((progress_fraction(250, 1000) - 0.25).abs() < 1e-6);
	}

	#[test]
	fn bootstrap_ui_state_transitions_cleanly_across_lifecycle() {
		let mut state = BootstrapUiState::NotNeeded;
		assert!(!state.is_downloading());
		assert!(state.progress().is_none());

		state.on_setup_required();
		assert!(matches!(state, BootstrapUiState::NeedsSetup));

		state.on_progress(sample_bootstrap_progress(
			BootstrapPhase::Downloading,
			256,
			1024,
		));
		assert!(state.is_downloading());
		assert_eq!(state.progress().unwrap().overall_downloaded_bytes, 256);

		state.on_setup_required();
		assert!(state.is_downloading());

		state.on_paused(sample_bootstrap_progress(BootstrapPhase::Paused, 512, 1024));
		assert!(!state.is_downloading());
		assert!(matches!(state, BootstrapUiState::Paused(_)));
		assert_eq!(state.progress().unwrap().overall_downloaded_bytes, 512);

		state.on_failed(
			"network reset".into(),
			Some(sample_bootstrap_progress(BootstrapPhase::Failed, 512, 1024)),
		);
		assert!(!state.is_downloading());
		assert!(matches!(
			state,
			BootstrapUiState::Failed {
				ref error,
				progress: Some(_)
			} if error == "network reset"
		));

		state.on_completed(true);
		assert!(matches!(state, BootstrapUiState::NeedsSetup));

		state.on_completed(false);
		assert!(matches!(state, BootstrapUiState::NotNeeded));
		assert!(state.progress().is_none());
	}

	#[test]
	fn dbfs_to_meter_fraction_maps_range_and_clamps_bounds() {
		assert_eq!(dbfs_to_meter_fraction(-96.0), 0.0);
		assert_eq!(dbfs_to_meter_fraction(-60.0), 0.0);
		assert!((dbfs_to_meter_fraction(-30.0) - 0.5).abs() < 1e-6);
		assert!((dbfs_to_meter_fraction(-20.0) - (2.0 / 3.0)).abs() < 1e-6);
		assert_eq!(dbfs_to_meter_fraction(0.0), 1.0);
		assert_eq!(dbfs_to_meter_fraction(6.0), 1.0);
		assert_eq!(dbfs_to_meter_fraction(f32::NAN), 0.0);
		assert_eq!(dbfs_to_meter_fraction(f32::NEG_INFINITY), 0.0);
	}

	#[test]
	fn format_audio_device_summary_formats_details_and_fallback() {
		assert_eq!(
			format_audio_device_summary(None, Some(48_000), Some(2), "No audio device"),
			"No audio device"
		);
		assert_eq!(
			format_audio_device_summary(Some("   "), Some(48_000), Some(2), "No audio device"),
			"No audio device"
		);
		assert_eq!(
			format_audio_device_summary(
				Some("Microphone Array"),
				Some(48_000),
				Some(2),
				"No audio device",
			),
			"Microphone Array (48 kHz · 2ch)"
		);
		assert_eq!(
			format_audio_device_summary(Some("USB Mic"), Some(44_100), Some(1), "No audio device"),
			"USB Mic (44.1 kHz · 1ch)"
		);
		assert_eq!(
			format_audio_device_summary(Some("Headset"), None, None, "No audio device"),
			"Headset"
		);
	}

	#[test]
	fn mic_status_label_and_tone_maps_all_statuses() {
		let s = i18n::strings(UiLocale::En);
		assert_eq!(
			mic_status_label_and_tone(AudioLevelStatus::Silent, s),
			(s.settings_mic_status_silent, StatusTone::Neutral)
		);
		assert_eq!(
			mic_status_label_and_tone(AudioLevelStatus::TooQuiet, s),
			(s.settings_mic_status_quiet, StatusTone::Warn)
		);
		assert_eq!(
			mic_status_label_and_tone(AudioLevelStatus::Good, s),
			(s.settings_mic_status_good, StatusTone::Good)
		);
		assert_eq!(
			mic_status_label_and_tone(AudioLevelStatus::TooLoud, s),
			(s.settings_mic_status_loud, StatusTone::Bad)
		);
	}

	#[test]
	fn mic_test_peak_hold_rises_immediately_and_decays_smoothly() {
		let quiet = LiveInputLevel {
			rms_dbfs: -60.0,
			peak_dbfs: -50.0,
			linear_rms: 0.001,
			linear_peak: 0.003,
			status: AudioLevelStatus::Silent,
		};
		let loud = LiveInputLevel {
			rms_dbfs: -18.0,
			peak_dbfs: -10.0,
			linear_rms: 0.12,
			linear_peak: 0.31,
			status: AudioLevelStatus::Good,
		};
		let mut state = MicTestUiState::new(AudioDeviceInfo::default(), quiet);
		assert_eq!(state.peak_hold_dbfs, -50.0);

		assert!(state.update_live_level(loud, 50));
		assert_eq!(state.peak_hold_dbfs, -10.0);

		assert!(state.update_live_level(quiet, 500));
		assert!((state.peak_hold_dbfs - -17.0).abs() < 1e-4);

		assert!(state.update_live_level(quiet, 5_000));
		assert_eq!(state.peak_hold_dbfs, -50.0);
		assert!(!state.update_live_level(quiet, 50));
	}
}
