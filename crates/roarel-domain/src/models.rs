use crate::config::{TargetAccent, TurnModeConfig, UiLocale};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const STANDARD_SAMPLE_RATE_HZ: u32 = 16_000;
pub const DEFAULT_SLICE_PADDING_MS: u32 = 120;
pub const ABNORMAL_PAUSE_THRESHOLD_MS: u32 = 1_000;

macro_rules! define_id {
	($name:ident) => {
		#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
		#[serde(transparent)]
		pub struct $name(pub Uuid);

		impl $name {
			pub fn new_v7() -> Self {
				Self(Uuid::now_v7())
			}

			pub fn parse(s: &str) -> Result<Self, uuid::Error> {
				Ok(Self(Uuid::parse_str(s)?))
			}

			pub fn as_str(&self) -> String {
				self.0.to_string()
			}
		}

		impl std::fmt::Display for $name {
			fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
				write!(f, "{}", self.0)
			}
		}
	};
}

define_id!(SessionId);
define_id!(TurnId);
define_id!(ReviewItemId);
define_id!(MaterialId);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Millis(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SampleRateHz(pub u32);

impl Default for SampleRateHz {
	fn default() -> Self {
		Self(STANDARD_SAMPLE_RATE_HZ)
	}
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LearnerProfile {
	#[serde(default)]
	pub ui_locale: UiLocale,
	pub target_accent: TargetAccent,
	pub proficiency_level: String,
	pub scenario: String,
	pub speech_rate: f32,
	pub voice_reference_rel_path: Option<String>,
	#[serde(default)]
	pub voice_id: Option<String>,
}

impl Default for LearnerProfile {
	fn default() -> Self {
		Self {
			ui_locale: UiLocale::ZhTw,
			target_accent: TargetAccent::GeneralAmerican,
			proficiency_level: "B1-B2".to_string(),
			scenario: "Daily conversation and workplace small talk".to_string(),
			speech_rate: 1.0,
			voice_reference_rel_path: None,
			voice_id: None,
		}
	}
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UserSettings {
	#[serde(default)]
	pub ui_locale: UiLocale,
	pub target_accent: TargetAccent,
	#[serde(default)]
	pub voice_id: Option<String>,
	pub proficiency_level: String,
	pub speech_rate: f32,
	pub turn_mode: TurnModeConfig,
	pub silence_grace_ms: u32,
	#[serde(default = "default_settings_mission_turns")]
	pub mission_target_turns: u8,
	#[serde(default = "default_settings_guided_uptake")]
	pub guided_uptake: bool,
	#[serde(default = "default_settings_auto_check_updates")]
	pub auto_check_updates: bool,
}

fn default_settings_mission_turns() -> u8 {
	5
}

fn default_settings_guided_uptake() -> bool {
	true
}

fn default_settings_auto_check_updates() -> bool {
	true
}

impl UserSettings {
	pub fn from_learner_config(cfg: &crate::config::LearnerConfig) -> Self {
		Self {
			ui_locale: cfg.ui_locale,
			target_accent: cfg.target_accent,
			voice_id: None,
			proficiency_level: cfg.proficiency_level.clone(),
			speech_rate: cfg.speech_rate,
			turn_mode: cfg.turn_mode,
			silence_grace_ms: cfg.silence_grace_ms,
			mission_target_turns: cfg.mission_target_turns,
			guided_uptake: cfg.guided_uptake,
			auto_check_updates: true,
		}
	}
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SessionSummary {
	pub session_id: SessionId,
	pub created_at_ms: i64,
	pub scenario: String,
	pub turn_count: usize,
	pub last_preview: String,
	#[serde(default)]
	pub user_turn_count: usize,
	#[serde(default)]
	pub first_turn_preview: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnRole {
	User,
	Assistant,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TurnRecord {
	pub turn_id: TurnId,
	pub session_id: SessionId,
	pub seq: u32,
	pub role: TurnRole,
	pub fast_transcript: String,
	pub audio_rel_path: Option<String>,
	pub duration_ms: Millis,
	pub created_at_epoch_ms: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrafficLight {
	Green,
	Yellow,
	Red,
}

impl TrafficLight {
	pub fn from_score(score: f32) -> Self {
		if score >= 0.80 {
			Self::Green
		} else if score >= 0.55 {
			Self::Yellow
		} else {
			Self::Red
		}
	}
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PhonemeScore {
	pub expected_arpabet: String,
	pub expected_ipa: String,
	pub observed_ipa: Option<String>,
	pub gop_score: f32,
	pub start_ms: Millis,
	pub end_ms: Millis,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WordTiming {
	pub word: String,
	pub start_ms: Millis,
	pub end_ms: Millis,
	pub pronunciation_score: f32,
	pub traffic_light: TrafficLight,
	pub phonemes: Vec<PhonemeScore>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PauseEvent {
	pub after_word: String,
	pub start_ms: Millis,
	pub duration_ms: Millis,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EndingContour {
	Rising,
	Falling,
	Flat,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StressMismatch {
	pub word: String,
	pub expected_syllable: u8,
	pub observed_syllable: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProsodySummary {
	pub wpm: f32,
	pub pause_events: Vec<PauseEvent>,
	pub pitch_semitones: Vec<(Millis, Option<f32>)>,
	pub ending_contour: EndingContour,
	pub median_f0_hz: Option<f32>,
	pub npvi_rhythm: f32,
	pub stress_mismatches: Vec<StressMismatch>,
	#[serde(default)]
	pub articulation_rate_wpm: f32,
	#[serde(default)]
	pub mean_length_of_run: f32,
	#[serde(default)]
	pub phonation_time_ratio: f32,
	#[serde(default)]
	pub filler_count: u32,
	#[serde(default)]
	pub repetition_count: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnalysisStatus {
	Pending,
	Running,
	Completed,
	Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CoachDiagnosis {
	pub turn_id: TurnId,
	pub status: AnalysisStatus,
	pub verbatim_text: String,
	pub words: Vec<WordTiming>,
	pub prosody: Option<ProsodySummary>,
	pub grammar_original: String,
	pub grammar_corrected: String,
	pub grammar_explanation_zh: String,
	pub native_casual: String,
	pub native_workplace: String,
	pub chinglish_note_zh: String,
	pub accent_coaching_zh: Vec<String>,
	pub collocations_to_save: Vec<String>,
	pub error_message: Option<String>,
}

impl CoachDiagnosis {
	pub fn pending(turn_id: TurnId, verbatim_text: String) -> Self {
		Self {
			turn_id,
			status: AnalysisStatus::Pending,
			verbatim_text: verbatim_text.clone(),
			words: Vec::new(),
			prosody: None,
			grammar_original: verbatim_text,
			grammar_corrected: String::new(),
			grammar_explanation_zh: String::new(),
			native_casual: String::new(),
			native_workplace: String::new(),
			chinglish_note_zh: String::new(),
			accent_coaching_zh: Vec::new(),
			collocations_to_save: Vec::new(),
			error_message: None,
		}
	}

	pub fn failed(turn_id: TurnId, verbatim_text: String, error: impl Into<String>) -> Self {
		let mut card = Self::pending(turn_id, verbatim_text);
		card.status = AnalysisStatus::Failed;
		card.error_message = Some(error.into());
		card
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewItemKind {
	Phoneme,
	Grammar,
	Collocation,
	Hesitation,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FsrsState {
	New,
	Learning,
	Review,
	Relearning,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReviewItem {
	pub id: ReviewItemId,
	#[serde(default)]
	pub session_id: Option<SessionId>,
	pub kind: ReviewItemKind,
	pub key: String,
	pub prompt_hint: String,
	pub examples: Vec<String>,
	#[serde(default)]
	pub focus_words: Vec<String>,
	pub stability: f64,
	pub difficulty: f64,
	pub reps: u32,
	pub lapses: u32,
	pub state: FsrsState,
	pub due_at_ms: i64,
	pub last_reviewed_at_ms: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaterialSourceType {
	LocalMedia,
	LocalText,
	Youtube,
	Article,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MaterialCard {
	pub id: MaterialId,
	pub source_ref: String,
	pub source_type: MaterialSourceType,
	pub title: String,
	pub summary_zh: String,
	pub collocations: Vec<String>,
	pub discussion_prompt: String,
	pub clip_audio_rel_path: Option<String>,
	pub clip_transcript: Option<String>,
	pub created_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LearnerMemoryItem {
	pub key: String,
	pub kind: String,
	pub summary: String,
	pub updated_at_ms: i64,
}
