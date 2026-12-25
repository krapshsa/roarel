use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
	#[error("failed to read config file at {path}: {source}")]
	Read {
		path: PathBuf,
		#[source]
		source: std::io::Error,
	},
	#[error("failed to parse config TOML: {0}")]
	Parse(#[from] toml::de::Error),
	#[error("active profile '{0}' does not exist in [profiles]")]
	MissingActiveProfile(String),
	#[error("invalid configuration value: {0}")]
	Validation(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiLocale {
	#[default]
	ZhTw,
	ZhCn,
	En,
}

impl UiLocale {
	pub const ALL: [UiLocale; 3] = [Self::ZhTw, Self::ZhCn, Self::En];

	pub fn code(self) -> &'static str {
		match self {
			Self::ZhTw => "zh-TW",
			Self::ZhCn => "zh-CN",
			Self::En => "en",
		}
	}

	pub fn native_name(self) -> &'static str {
		match self {
			Self::ZhTw => "繁體中文",
			Self::ZhCn => "简体中文",
			Self::En => "English",
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetAccent {
	GeneralAmerican,
	BritishRp,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnModeConfig {
	#[default]
	ToggleToTalk,
	PushToTalk,
	HandsFree,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearnerConfig {
	#[serde(default)]
	pub ui_locale: UiLocale,
	pub target_accent: TargetAccent,
	pub proficiency_level: String,
	pub scenario: String,
	pub speech_rate: f32,
	pub silence_grace_ms: u32,
	#[serde(default)]
	pub turn_mode: TurnModeConfig,
	#[serde(default)]
	pub voice_reference_path: String,
	#[serde(default = "default_mission_target_turns")]
	pub mission_target_turns: u8,
	#[serde(default = "default_guided_uptake")]
	pub guided_uptake: bool,
}

fn default_mission_target_turns() -> u8 {
	5
}

fn default_guided_uptake() -> bool {
	true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PathsConfig {
	pub runtime_dir: String,
	pub models_dir: String,
	pub data_dir: String,
	pub sqlite_db: String,
	pub audio_dir: String,
	pub ffmpeg_bin: String,
	#[serde(default)]
	pub ffprobe_bin: String,
	pub llama_server_bin: String,
	pub onnxruntime_dll: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProfileConfig {
	pub vad_backend: String,
	#[serde(default)]
	pub vad_model_path: Option<String>,
	pub turn_detector_backend: String,
	#[serde(default)]
	pub turn_detector_model_path: Option<String>,
	pub asr_backend: String,
	#[serde(default)]
	pub asr_model_path: Option<String>,
	pub llm_backend: String,
	#[serde(default)]
	pub llm_model_path: Option<String>,
	#[serde(default)]
	pub llm_mmproj_path: Option<String>,
	#[serde(default)]
	pub llm_device: Option<String>,
	#[serde(default)]
	pub llm_native_audio_input: bool,
	#[serde(default = "default_llm_host")]
	pub llm_host: String,
	#[serde(default = "default_llm_port")]
	pub llm_port: u16,
	#[serde(default = "default_llm_ctx")]
	pub llm_ctx_size: u32,
	#[serde(default)]
	pub llm_parallel_slots: Option<u32>,
	#[serde(default = "default_gpu_layers")]
	pub llm_gpu_layers: u32,
	#[serde(default = "default_kv_quant")]
	pub llm_kv_cache_quant: String,
	pub tts_backend: String,
	#[serde(default)]
	pub tts_model_path: Option<String>,
	#[serde(default)]
	pub tts_server_model_path: Option<String>,
	#[serde(default)]
	pub tts_server_mmproj_path: Option<String>,
	#[serde(default)]
	pub tts_server_device: Option<String>,
	#[serde(default = "default_tts_port")]
	pub tts_server_port: u16,
	#[serde(default)]
	pub tts_speaker_us_wav: Option<String>,
	#[serde(default)]
	pub tts_speaker_us_text: Option<String>,
	#[serde(default)]
	pub tts_speaker_uk_wav: Option<String>,
	#[serde(default)]
	pub tts_speaker_uk_text: Option<String>,
	pub aligner_backend: String,
	#[serde(default)]
	pub aligner_model_path: Option<String>,
	pub gop_backend: String,
	#[serde(default)]
	pub gop_model_path: Option<String>,
	#[serde(default)]
	pub cmudict_path: Option<String>,
	#[serde(default)]
	pub britfone_path: Option<String>,
	pub pitch_backend: String,
	#[serde(default)]
	pub pitch_model_path: Option<String>,
}

fn default_llm_host() -> String {
	"127.0.0.1".to_string()
}

fn default_llm_port() -> u16 {
	18080
}

fn default_tts_port() -> u16 {
	18081
}

fn default_llm_ctx() -> u32 {
	8192
}

fn default_gpu_layers() -> u32 {
	99
}

fn default_kv_quant() -> String {
	"q8_0".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
	pub active_profile: String,
	pub learner: LearnerConfig,
	pub paths: PathsConfig,
	pub profiles: BTreeMap<String, ProfileConfig>,
}

#[derive(Debug, Clone)]
pub struct ResolvedConfig {
	pub root_dir: PathBuf,
	pub raw: AppConfig,
}

impl AppConfig {
	pub fn parse_str(input: &str) -> Result<Self, ConfigError> {
		let cfg: AppConfig = toml::from_str(input)?;
		cfg.validate()?;
		Ok(cfg)
	}

	pub fn load_from_file(path: &Path) -> Result<ResolvedConfig, ConfigError> {
		let content = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
			path: path.to_path_buf(),
			source,
		})?;
		let raw = Self::parse_str(&content)?;
		let root_dir = path
			.parent()
			.map(Path::to_path_buf)
			.unwrap_or_else(|| PathBuf::from("."));
		Ok(ResolvedConfig { root_dir, raw })
	}

	fn validate(&self) -> Result<(), ConfigError> {
		if !self.profiles.contains_key(&self.active_profile) {
			return Err(ConfigError::MissingActiveProfile(
				self.active_profile.clone(),
			));
		}
		if !(0.5..=2.0).contains(&self.learner.speech_rate) {
			return Err(ConfigError::Validation(format!(
				"speech_rate {} must be in 0.5..=2.0",
				self.learner.speech_rate
			)));
		}
		if !(300..=10_000).contains(&self.learner.silence_grace_ms) {
			return Err(ConfigError::Validation(format!(
				"silence_grace_ms {} must be in 300..=10000",
				self.learner.silence_grace_ms
			)));
		}
		if !(1..=20).contains(&self.learner.mission_target_turns) {
			return Err(ConfigError::Validation(format!(
				"mission_target_turns {} must be in 1..=20",
				self.learner.mission_target_turns
			)));
		}
		Ok(())
	}
}

impl ResolvedConfig {
	pub fn resolve_rel(&self, rel: &str) -> PathBuf {
		let p = Path::new(rel);
		if p.is_absolute() {
			p.to_path_buf()
		} else {
			self.root_dir.join(p)
		}
	}

	pub fn sqlite_db_path(&self) -> PathBuf {
		self.resolve_rel(&self.raw.paths.sqlite_db)
	}

	pub fn llama_server_path(&self) -> PathBuf {
		self.resolve_rel(&self.raw.paths.llama_server_bin)
	}

	pub fn ffmpeg_path(&self) -> PathBuf {
		self.resolve_rel(&self.raw.paths.ffmpeg_bin)
	}

	pub fn onnxruntime_dll_path(&self) -> PathBuf {
		self.resolve_rel(&self.raw.paths.onnxruntime_dll)
	}

	pub fn active_profile(&self) -> &ProfileConfig {
		&self.raw.profiles[&self.raw.active_profile]
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn loads_repo_config_toml_and_resolves_relative_paths() {
		let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
			.join("..")
			.join("..");
		let config_path = repo_root.join("config.toml");
		let resolved = AppConfig::load_from_file(&config_path).expect("repo config.toml must parse");
		assert_eq!(resolved.raw.active_profile, "offline_rtx4080");
		assert_eq!(resolved.raw.learner.ui_locale, UiLocale::ZhTw);
		assert_eq!(resolved.raw.learner.turn_mode, TurnModeConfig::ToggleToTalk);
		assert_eq!(resolved.raw.learner.mission_target_turns, 5);
		assert!(resolved.raw.learner.guided_uptake);
		assert_eq!(resolved.raw.learner.target_accent, TargetAccent::GeneralAmerican);
		assert!(resolved.raw.profiles.contains_key("mock_dev"));
		assert!(resolved.raw.profiles.contains_key("offline_rtx4080"));
		assert!(resolved.sqlite_db_path().ends_with(Path::new("data").join("roarel.db")));
		assert!(resolved
			.llama_server_path()
			.ends_with(Path::new("runtime").join("bin").join("llama-server.exe")));
		assert!(resolved.raw.paths.ffprobe_bin.is_empty());
		assert!(resolved.active_profile().tts_model_path.is_none());
		assert_eq!(
			resolved.active_profile().britfone_path.as_deref(),
			Some("models/pronunciation/britfone.main.3.0.1.csv")
		);
		assert!(resolved.raw.profiles["mock_dev"].britfone_path.is_none());

		let legacy_with_ffprobe = include_str!("../../../config.toml")
			.replace(
				"ffmpeg_bin = \"runtime/bin/ffmpeg.exe\"",
				"ffmpeg_bin = \"runtime/bin/ffmpeg.exe\"\nffprobe_bin = \"runtime/bin/ffprobe.exe\"",
			)
			.replace(
				"tts_backend = \"llama_server_tts\"",
				"tts_backend = \"llama_server_tts\"\ntts_model_path = \"models/tts/kokoro\"",
			)
			.replace(
				"britfone_path = \"models/pronunciation/britfone.main.3.0.1.csv\"",
				"britfone_path = \"models/lexicon/britfone.main.3.0.1.csv\"",
			);
		let parsed_legacy =
			AppConfig::parse_str(&legacy_with_ffprobe).expect("legacy config with ffprobe_bin and tts_model_path must parse");
		assert_eq!(parsed_legacy.paths.ffprobe_bin, "runtime/bin/ffprobe.exe");
		assert_eq!(
			parsed_legacy.profiles["offline_rtx4080"].tts_model_path.as_deref(),
			Some("models/tts/kokoro")
		);
		assert_eq!(
			parsed_legacy.profiles["offline_rtx4080"].britfone_path.as_deref(),
			Some("models/lexicon/britfone.main.3.0.1.csv")
		);
	}

	#[test]
	fn rejects_unknown_active_profile() {
		let toml = include_str!("../../../config.toml")
			.replace("active_profile = \"offline_rtx4080\"", "active_profile = \"nonexistent_profile\"");
		let err = AppConfig::parse_str(&toml).expect_err("must reject unknown profile");
		assert!(matches!(err, ConfigError::MissingActiveProfile(_)));
	}

	#[test]
	fn rejects_out_of_range_speech_rate() {
		let toml = include_str!("../../../config.toml").replace("speech_rate = 1.0", "speech_rate = 3.5");
		let err = AppConfig::parse_str(&toml).expect_err("must reject speech_rate > 2.0");
		assert!(matches!(err, ConfigError::Validation(_)));
	}

	#[test]
	fn ui_locale_defaults_and_metadata() {
		assert_eq!(UiLocale::default(), UiLocale::ZhTw);
		assert_eq!(UiLocale::ALL, [UiLocale::ZhTw, UiLocale::ZhCn, UiLocale::En]);
		assert_eq!(UiLocale::ZhTw.code(), "zh-TW");
		assert_eq!(UiLocale::ZhCn.code(), "zh-CN");
		assert_eq!(UiLocale::En.code(), "en");
		assert_eq!(UiLocale::ZhTw.native_name(), "繁體中文");
		assert_eq!(UiLocale::ZhCn.native_name(), "简体中文");
		assert_eq!(UiLocale::En.native_name(), "English");

		let legacy_toml = include_str!("../../../config.toml")
			.replace("ui_locale = \"zh_tw\"\r\n", "")
			.replace("ui_locale = \"zh_tw\"\n", "")
			.replace(
				"turn_mode = \"toggle_to_talk\" # \"toggle_to_talk\" | \"push_to_talk\" | \"hands_free\"\r\n",
				"",
			)
			.replace(
				"turn_mode = \"toggle_to_talk\" # \"toggle_to_talk\" | \"push_to_talk\" | \"hands_free\"\n",
				"",
			)
			.replace("mission_target_turns = 5\r\n", "")
			.replace("mission_target_turns = 5\n", "")
			.replace("guided_uptake = true\r\n", "")
			.replace("guided_uptake = true\n", "");
		let parsed = AppConfig::parse_str(&legacy_toml).expect("legacy config without new fields must parse");
		assert_eq!(parsed.learner.ui_locale, UiLocale::ZhTw);
		assert_eq!(parsed.learner.turn_mode, TurnModeConfig::ToggleToTalk);
		assert_eq!(parsed.learner.mission_target_turns, 5);
		assert!(parsed.learner.guided_uptake);
	}

	#[test]
	fn rejects_out_of_range_mission_target_turns() {
		let zero = include_str!("../../../config.toml")
			.replace("mission_target_turns = 5", "mission_target_turns = 0");
		let err_zero = AppConfig::parse_str(&zero).expect_err("must reject mission_target_turns = 0");
		assert!(matches!(err_zero, ConfigError::Validation(_)));

		let over = include_str!("../../../config.toml")
			.replace("mission_target_turns = 5", "mission_target_turns = 21");
		let err_over = AppConfig::parse_str(&over).expect_err("must reject mission_target_turns > 20");
		assert!(matches!(err_over, ConfigError::Validation(_)));
	}
}
