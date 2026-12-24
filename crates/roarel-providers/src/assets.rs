use roarel_domain::config::ResolvedConfig;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Once};
use std::time::{Duration, Instant};
use thiserror::Error;
use url::Url;

pub type AssetGroupId = &'static str;

pub const GROUP_RUNTIME_ORT: AssetGroupId = "runtime_ort";
pub const GROUP_RUNTIME_LLAMA_VULKAN: AssetGroupId = "runtime_llama_vulkan";
pub const GROUP_MODEL_VAD_TURN: AssetGroupId = "model_vad_turn";
pub const GROUP_MODEL_SWIFTF0: AssetGroupId = "model_swiftf0";
pub const GROUP_MODEL_PRONUNCIATION: AssetGroupId = "model_pronunciation";
pub const GROUP_MODEL_KOKORO: AssetGroupId = "model_kokoro";
pub const GROUP_MODEL_ASR: AssetGroupId = "model_asr";
pub const GROUP_MODEL_LLM: AssetGroupId = "model_llm";
pub const GROUP_ADDON_QWEN3_TTS: AssetGroupId = "addon_qwen3_tts";
pub const GROUP_ADDON_FFMPEG: AssetGroupId = "addon_ffmpeg";

pub const COHERE_REQUIRED_FILES: &[&str] = &[
	"tokenizer.json",
	"encoder_model.onnx",
	"encoder_model.onnx_data",
	"encoder_model.onnx_data_1",
	"decoder_model_merged.onnx",
	"decoder_model_merged.onnx_data",
];

pub const KOKORO_REQUIRED_FILES: &[&str] = &[
	"model_fp16.onnx",
	"voices/af_heart.bin",
	"voices/af_bella.bin",
	"voices/am_michael.bin",
	"voices/am_fenrir.bin",
	"voices/bf_emma.bin",
	"voices/bm_george.bin",
];

const USER_AGENT: &str = "roarel-bootstrap/0.1";
const MAX_REDIRECTS: usize = 8;
const MAX_RETRIES_PER_MIRROR: usize = 3;
const STREAM_BUF_BYTES: usize = 64 * 1024;
const PROGRESS_THROTTLE_MS: u64 = 120;
const PROBE_TIMEOUT_SECS: u64 = 3;
const API_TIMEOUT_SECS: u64 = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MirrorPreference {
	#[default]
	Auto,
	FastMirror,
	Official,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssetTier {
	CoreRuntime,
	CoreModel,
	OptionalAddon,
}

impl AssetTier {
	pub fn is_core(self) -> bool {
		matches!(self, Self::CoreRuntime | Self::CoreModel)
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseAssetMatcher {
	PrefixVersionZip(&'static str),
	EndsWith(&'static str),
}

impl ReleaseAssetMatcher {
	fn matches(self, name: &str) -> bool {
		match self {
			Self::PrefixVersionZip(prefix) => {
				let Some(rest) = name.strip_prefix(prefix) else {
					return false;
				};
				let Some(ver) = rest.strip_suffix(".zip") else {
					return false;
				};
				!ver.is_empty() && ver.chars().all(|c| c.is_ascii_digit() || c == '.')
			}
			Self::EndsWith(suffix) => name.ends_with(suffix),
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZipFileRule {
	Exact(&'static str),
	PrefixSuffix(&'static str, &'static str),
}

impl ZipFileRule {
	pub fn matches(self, filename: &str) -> bool {
		let lower = filename.to_ascii_lowercase();
		match self {
			Self::Exact(expected) => lower == expected.to_ascii_lowercase(),
			Self::PrefixSuffix(prefix, suffix) => {
				lower.starts_with(&prefix.to_ascii_lowercase())
					&& lower.ends_with(&suffix.to_ascii_lowercase())
			}
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetSourceSpec {
	HuggingFace {
		repo: &'static str,
		path: &'static str,
	},
	GitHubRaw {
		owner: &'static str,
		repo: &'static str,
		branch: &'static str,
		path: &'static str,
	},
	GitHubReleaseZip {
		api_url: Option<&'static str>,
		api_returns_list: bool,
		matcher: Option<ReleaseAssetMatcher>,
		fallback_url: &'static str,
	},
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DirectFileSpec {
	pub label: &'static str,
	pub rel_path: &'static str,
	pub estimated_bytes: u64,
	pub source: AssetSourceSpec,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZipArchiveSpec {
	pub label: &'static str,
	pub archive_rel_path: &'static str,
	pub extract_dir_rel: &'static str,
	pub estimated_bytes: u64,
	pub source: AssetSourceSpec,
	pub extract_rules: &'static [ZipFileRule],
	pub required_files: &'static [&'static str],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetPayloadSpec {
	Files(&'static [DirectFileSpec]),
	Zip(ZipArchiveSpec),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssetGroupSpec {
	pub id: AssetGroupId,
	pub display_name: &'static str,
	pub description: &'static str,
	pub tier: AssetTier,
	pub payload: AssetPayloadSpec,
}

impl AssetGroupSpec {
	pub fn estimated_bytes(&self) -> u64 {
		match self.payload {
			AssetPayloadSpec::Files(files) => files.iter().map(|f| f.estimated_bytes).sum(),
			AssetPayloadSpec::Zip(zip) => zip.estimated_bytes,
		}
	}
}

const ORT_EXTRACT_RULES: &[ZipFileRule] = &[ZipFileRule::PrefixSuffix("onnxruntime", ".dll")];
const ORT_REQUIRED_FILES: &[&str] = &["runtime/bin/onnxruntime.dll"];

const LLAMA_EXTRACT_RULES: &[ZipFileRule] = &[
	ZipFileRule::Exact("llama-server.exe"),
	ZipFileRule::Exact("llama-server-impl.dll"),
	ZipFileRule::Exact("llama-common.dll"),
	ZipFileRule::Exact("llama.dll"),
	ZipFileRule::Exact("mtmd.dll"),
	ZipFileRule::Exact("ggml.dll"),
	ZipFileRule::Exact("ggml-base.dll"),
	ZipFileRule::Exact("ggml-vulkan.dll"),
	ZipFileRule::Exact("libomp.dll"),
	ZipFileRule::PrefixSuffix("ggml-cpu-", ".dll"),
];
const LLAMA_REQUIRED_FILES: &[&str] = &[
	"runtime/bin/llama-server.exe",
	"runtime/bin/ggml-vulkan.dll",
	"runtime/bin/mtmd.dll",
];

const FFMPEG_EXTRACT_RULES: &[ZipFileRule] = &[ZipFileRule::Exact("ffmpeg.exe")];
const FFMPEG_REQUIRED_FILES: &[&str] = &["runtime/bin/ffmpeg.exe"];

const SWIFTF0_FILES: &[DirectFileSpec] = &[DirectFileSpec {
	label: "SwiftF0 ONNX",
	rel_path: "models/prosody/swiftf0.onnx",
	estimated_bytes: 400_000,
	source: AssetSourceSpec::HuggingFace {
		repo: "FredrikKarlssonSpeech/swift-f0-onnx",
		path: "onnx/model.onnx",
	},
}];

const VAD_TURN_FILES: &[DirectFileSpec] = &[
	DirectFileSpec {
		label: "Silero VAD v5 ONNX",
		rel_path: "models/vad/silero_vad.onnx",
		estimated_bytes: 2_200_000,
		source: AssetSourceSpec::GitHubRaw {
			owner: "snakers4",
			repo: "silero-vad",
			branch: "master",
			path: "src/silero_vad/data/silero_vad.onnx",
		},
	},
	DirectFileSpec {
		label: "Smart Turn v3.2 CPU ONNX",
		rel_path: "models/vad/smart-turn-v3.2-cpu.onnx",
		estimated_bytes: 8_700_000,
		source: AssetSourceSpec::HuggingFace {
			repo: "pipecat-ai/smart-turn-v3",
			path: "smart-turn-v3.2-cpu.onnx",
		},
	},
];

const KOKORO_FILES: &[DirectFileSpec] = &[
	DirectFileSpec {
		label: "Kokoro Voice af_heart",
		rel_path: "models/tts/kokoro/voices/af_heart.bin",
		estimated_bytes: 522_000,
		source: AssetSourceSpec::HuggingFace {
			repo: "onnx-community/Kokoro-82M-v1.0-ONNX",
			path: "voices/af_heart.bin",
		},
	},
	DirectFileSpec {
		label: "Kokoro Voice af_bella",
		rel_path: "models/tts/kokoro/voices/af_bella.bin",
		estimated_bytes: 522_000,
		source: AssetSourceSpec::HuggingFace {
			repo: "onnx-community/Kokoro-82M-v1.0-ONNX",
			path: "voices/af_bella.bin",
		},
	},
	DirectFileSpec {
		label: "Kokoro Voice am_michael",
		rel_path: "models/tts/kokoro/voices/am_michael.bin",
		estimated_bytes: 522_000,
		source: AssetSourceSpec::HuggingFace {
			repo: "onnx-community/Kokoro-82M-v1.0-ONNX",
			path: "voices/am_michael.bin",
		},
	},
	DirectFileSpec {
		label: "Kokoro Voice am_fenrir",
		rel_path: "models/tts/kokoro/voices/am_fenrir.bin",
		estimated_bytes: 522_000,
		source: AssetSourceSpec::HuggingFace {
			repo: "onnx-community/Kokoro-82M-v1.0-ONNX",
			path: "voices/am_fenrir.bin",
		},
	},
	DirectFileSpec {
		label: "Kokoro Voice bf_emma",
		rel_path: "models/tts/kokoro/voices/bf_emma.bin",
		estimated_bytes: 522_000,
		source: AssetSourceSpec::HuggingFace {
			repo: "onnx-community/Kokoro-82M-v1.0-ONNX",
			path: "voices/bf_emma.bin",
		},
	},
	DirectFileSpec {
		label: "Kokoro Voice bm_george",
		rel_path: "models/tts/kokoro/voices/bm_george.bin",
		estimated_bytes: 522_000,
		source: AssetSourceSpec::HuggingFace {
			repo: "onnx-community/Kokoro-82M-v1.0-ONNX",
			path: "voices/bm_george.bin",
		},
	},
	DirectFileSpec {
		label: "Kokoro-82M FP16 ONNX",
		rel_path: "models/tts/kokoro/model_fp16.onnx",
		estimated_bytes: 163_000_000,
		source: AssetSourceSpec::HuggingFace {
			repo: "onnx-community/Kokoro-82M-v1.0-ONNX",
			path: "onnx/model_fp16.onnx",
		},
	},
];

const PRONUNCIATION_FILES: &[DirectFileSpec] = &[
	DirectFileSpec {
		label: "MMS-300M Vocab",
		rel_path: "models/pronunciation/mms-vocab.json",
		estimated_bytes: 1_024,
		source: AssetSourceSpec::HuggingFace {
			repo: "romara-labs/mms-300m-1130-forced-aligner-ONNX",
			path: "vocab.json",
		},
	},
	DirectFileSpec {
		label: "CMUdict Phonetic Dictionary",
		rel_path: "models/pronunciation/cmudict.dict",
		estimated_bytes: 3_600_000,
		source: AssetSourceSpec::GitHubRaw {
			owner: "cmusphinx",
			repo: "cmudict",
			branch: "master",
			path: "cmudict.dict",
		},
	},
	DirectFileSpec {
		label: "MMS-300M Forced Aligner INT8 ONNX",
		rel_path: "models/pronunciation/mms-300m-fa-int8.onnx",
		estimated_bytes: 356_000_000,
		source: AssetSourceSpec::HuggingFace {
			repo: "romara-labs/mms-300m-1130-forced-aligner-ONNX",
			path: "model.q8.onnx",
		},
	},
];

const ASR_FILES: &[DirectFileSpec] = &[
	DirectFileSpec {
		label: "Cohere ASR Decoder Graph",
		rel_path: "models/asr/cohere-transcribe-2.0-nano/decoder_model_merged.onnx",
		estimated_bytes: 200_000,
		source: AssetSourceSpec::HuggingFace {
			repo: "onnx-community/cohere-transcribe-2.0-nano-ONNX",
			path: "onnx/decoder_model_merged.onnx",
		},
	},
	DirectFileSpec {
		label: "Cohere ASR Encoder Graph",
		rel_path: "models/asr/cohere-transcribe-2.0-nano/encoder_model.onnx",
		estimated_bytes: 900_000,
		source: AssetSourceSpec::HuggingFace {
			repo: "onnx-community/cohere-transcribe-2.0-nano-ONNX",
			path: "onnx/encoder_model.onnx",
		},
	},
	DirectFileSpec {
		label: "Cohere ASR Tokenizer",
		rel_path: "models/asr/cohere-transcribe-2.0-nano/tokenizer.json",
		estimated_bytes: 1_800_000,
		source: AssetSourceSpec::HuggingFace {
			repo: "onnx-community/cohere-transcribe-2.0-nano-ONNX",
			path: "tokenizer.json",
		},
	},
	DirectFileSpec {
		label: "Cohere ASR Decoder Weights",
		rel_path: "models/asr/cohere-transcribe-2.0-nano/decoder_model_merged.onnx_data",
		estimated_bytes: 403_000_000,
		source: AssetSourceSpec::HuggingFace {
			repo: "onnx-community/cohere-transcribe-2.0-nano-ONNX",
			path: "onnx/decoder_model_merged.onnx_data",
		},
	},
	DirectFileSpec {
		label: "Cohere ASR Encoder Weights (Part 2)",
		rel_path: "models/asr/cohere-transcribe-2.0-nano/encoder_model.onnx_data_1",
		estimated_bytes: 419_000_000,
		source: AssetSourceSpec::HuggingFace {
			repo: "onnx-community/cohere-transcribe-2.0-nano-ONNX",
			path: "onnx/encoder_model.onnx_data_1",
		},
	},
	DirectFileSpec {
		label: "Cohere ASR Encoder Weights (Part 1)",
		rel_path: "models/asr/cohere-transcribe-2.0-nano/encoder_model.onnx_data",
		estimated_bytes: 1_070_000_000,
		source: AssetSourceSpec::HuggingFace {
			repo: "onnx-community/cohere-transcribe-2.0-nano-ONNX",
			path: "onnx/encoder_model.onnx_data",
		},
	},
];

const LLM_FILES: &[DirectFileSpec] = &[
	DirectFileSpec {
		label: "Gemma 4 12B Audio mmproj Q8_0",
		rel_path: "models/llm/mmproj-gemma-4-12B-it-Q8_0.gguf",
		estimated_bytes: 159_000_000,
		source: AssetSourceSpec::HuggingFace {
			repo: "ggml-org/gemma-4-12B-it-GGUF",
			path: "mmproj-gemma-4-12B-it-Q8_0.gguf",
		},
	},
	DirectFileSpec {
		label: "Gemma 4 12B Instruct Q4_0 GGUF",
		rel_path: "models/llm/gemma-4-12B-it-Q4_0.gguf",
		estimated_bytes: 7_220_000_000,
		source: AssetSourceSpec::HuggingFace {
			repo: "ggml-org/gemma-4-12B-it-GGUF",
			path: "gemma-4-12B-it-Q4_0.gguf",
		},
	},
];

const QWEN3_TTS_FILES: &[DirectFileSpec] = &[
	DirectFileSpec {
		label: "Qwen3-TTS 1.7B Codec mmproj Q8_0",
		rel_path: "models/tts/qwen3-tts/mmproj-Qwen3-TTS-12Hz-1.7B-Base-Q8_0.gguf",
		estimated_bytes: 446_000_000,
		source: AssetSourceSpec::HuggingFace {
			repo: "ggml-org/Qwen3-TTS-12Hz-1.7B-Base-GGUF",
			path: "mmproj-Qwen3-TTS-12Hz-1.7B-Base-Q8_0.gguf",
		},
	},
	DirectFileSpec {
		label: "Qwen3-TTS 1.7B Base Q4_K_M GGUF",
		rel_path: "models/tts/qwen3-tts/Qwen3-TTS-12Hz-1.7B-Base-Q4_K_M.gguf",
		estimated_bytes: 1_040_000_000,
		source: AssetSourceSpec::HuggingFace {
			repo: "ggml-org/Qwen3-TTS-12Hz-1.7B-Base-GGUF",
			path: "Qwen3-TTS-12Hz-1.7B-Base-Q4_K_M.gguf",
		},
	},
];

pub const ASSET_CATALOG: &[AssetGroupSpec] = &[
	AssetGroupSpec {
		id: GROUP_RUNTIME_ORT,
		display_name: "ONNX Runtime (CPU)",
		description: "CPU speech, VAD, ASR, pronunciation & prosody runtime DLLs",
		tier: AssetTier::CoreRuntime,
		payload: AssetPayloadSpec::Zip(ZipArchiveSpec {
			label: "ONNX Runtime Win x64",
			archive_rel_path: "runtime/tmp/runtime_ort.zip",
			extract_dir_rel: "runtime/bin",
			estimated_bytes: 16_000_000,
			source: AssetSourceSpec::GitHubReleaseZip {
				api_url: Some("https://api.github.com/repos/microsoft/onnxruntime/releases/latest"),
				api_returns_list: false,
				matcher: Some(ReleaseAssetMatcher::PrefixVersionZip(
					"onnxruntime-win-x64-",
				)),
				fallback_url: "https://github.com/microsoft/onnxruntime/releases/download/v1.24.2/onnxruntime-win-x64-1.24.2.zip",
			},
			extract_rules: ORT_EXTRACT_RULES,
			required_files: ORT_REQUIRED_FILES,
		}),
	},
	AssetGroupSpec {
		id: GROUP_RUNTIME_LLAMA_VULKAN,
		display_name: "llama.cpp Vulkan Runtime",
		description: "Local Vulkan GPU inference server for Gemma 4 & Qwen3-TTS",
		tier: AssetTier::CoreRuntime,
		payload: AssetPayloadSpec::Zip(ZipArchiveSpec {
			label: "llama.cpp Windows Vulkan x64",
			archive_rel_path: "runtime/tmp/runtime_llama_vulkan.zip",
			extract_dir_rel: "runtime/bin",
			estimated_bytes: 45_000_000,
			source: AssetSourceSpec::GitHubReleaseZip {
				api_url: Some("https://api.github.com/repos/ggml-org/llama.cpp/releases?per_page=10"),
				api_returns_list: true,
				matcher: Some(ReleaseAssetMatcher::EndsWith("bin-win-vulkan-x64.zip")),
				fallback_url: "https://github.com/ggml-org/llama.cpp/releases/download/b8123/llama-b8123-bin-win-vulkan-x64.zip",
			},
			extract_rules: LLAMA_EXTRACT_RULES,
			required_files: LLAMA_REQUIRED_FILES,
		}),
	},
	AssetGroupSpec {
		id: GROUP_MODEL_SWIFTF0,
		display_name: "SwiftF0 Pitch Tracker",
		description: "Intonation & pitch contour extraction (~0.4 MB)",
		tier: AssetTier::CoreModel,
		payload: AssetPayloadSpec::Files(SWIFTF0_FILES),
	},
	AssetGroupSpec {
		id: GROUP_MODEL_VAD_TURN,
		display_name: "Silero VAD & Smart Turn",
		description: "Voice activity and natural end-of-turn detection (~11 MB)",
		tier: AssetTier::CoreModel,
		payload: AssetPayloadSpec::Files(VAD_TURN_FILES),
	},
	AssetGroupSpec {
		id: GROUP_MODEL_KOKORO,
		display_name: "Kokoro-82M TTS + 6 Voices",
		description: "Fast offline CPU neural speech synthesis (~166 MB)",
		tier: AssetTier::CoreModel,
		payload: AssetPayloadSpec::Files(KOKORO_FILES),
	},
	AssetGroupSpec {
		id: GROUP_MODEL_PRONUNCIATION,
		display_name: "MMS-300M Pronunciation & CMUdict",
		description: "Word/phoneme forced alignment & GOP scoring (~360 MB)",
		tier: AssetTier::CoreModel,
		payload: AssetPayloadSpec::Files(PRONUNCIATION_FILES),
	},
	AssetGroupSpec {
		id: GROUP_MODEL_ASR,
		display_name: "Cohere Transcribe 2.0 Nano",
		description: "Clean & verbatim offline English speech recognition (~1.9 GB)",
		tier: AssetTier::CoreModel,
		payload: AssetPayloadSpec::Files(ASR_FILES),
	},
	AssetGroupSpec {
		id: GROUP_MODEL_LLM,
		display_name: "Gemma 4 12B Instruct",
		description: "Offline AI speaking partner & deep diagnostic coach (~7.4 GB)",
		tier: AssetTier::CoreModel,
		payload: AssetPayloadSpec::Files(LLM_FILES),
	},
	AssetGroupSpec {
		id: GROUP_ADDON_FFMPEG,
		display_name: "FFmpeg Media Toolkit",
		description: "Optional converter for importing MP4/MP3/M4A/FLAC warmup clips (~150 MB)",
		tier: AssetTier::OptionalAddon,
		payload: AssetPayloadSpec::Zip(ZipArchiveSpec {
			label: "FFmpeg Win64 GPL",
			archive_rel_path: "runtime/tmp/addon_ffmpeg.zip",
			extract_dir_rel: "runtime/bin",
			estimated_bytes: 150_000_000,
			source: AssetSourceSpec::GitHubReleaseZip {
				api_url: None,
				api_returns_list: false,
				matcher: None,
				fallback_url: "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip",
			},
			extract_rules: FFMPEG_EXTRACT_RULES,
			required_files: FFMPEG_REQUIRED_FILES,
		}),
	},
	AssetGroupSpec {
		id: GROUP_ADDON_QWEN3_TTS,
		display_name: "Qwen3-TTS 1.7B Expressive Voice",
		description: "Optional Vulkan GPU conversational TTS with voice cloning (~1.5 GB)",
		tier: AssetTier::OptionalAddon,
		payload: AssetPayloadSpec::Files(QWEN3_TTS_FILES),
	},
];

pub fn asset_catalog() -> &'static [AssetGroupSpec] {
	ASSET_CATALOG
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetInstallState {
	Installed,
	Partial,
	Missing,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssetGroupStatus {
	pub id: AssetGroupId,
	pub display_name: &'static str,
	pub description: &'static str,
	pub tier: AssetTier,
	pub state: AssetInstallState,
	pub installed_bytes: u64,
	pub partial_bytes: u64,
	pub estimated_bytes: u64,
	pub installed_files: usize,
	pub total_files: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootstrapInventory {
	pub profile_name: String,
	pub is_mock_profile: bool,
	pub needs_core_setup: bool,
	pub groups: Vec<AssetGroupStatus>,
	pub core_installed_bytes: u64,
	pub core_partial_bytes: u64,
	pub core_estimated_bytes: u64,
	pub core_missing_estimated_bytes: u64,
	pub optional_installed_bytes: u64,
	pub optional_estimated_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootstrapPhase {
	ProbingMirrors,
	ResolvingRelease,
	Downloading,
	Extracting,
	Completed,
	Paused,
	Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupProgressStatus {
	Pending,
	AlreadyInstalled,
	Downloading,
	Extracting,
	Completed,
	Paused,
	Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupProgressState {
	pub id: AssetGroupId,
	pub display_name: &'static str,
	pub tier: AssetTier,
	pub status: GroupProgressStatus,
	pub completed_bytes: u64,
	pub total_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct BootstrapProgress {
	pub phase: BootstrapPhase,
	pub overall_downloaded_bytes: u64,
	pub overall_total_bytes: u64,
	pub current_group_id: Option<AssetGroupId>,
	pub current_file_label: String,
	pub current_file_downloaded_bytes: u64,
	pub current_file_total_bytes: u64,
	pub resumed_from_bytes: u64,
	pub speed_bytes_per_sec: f64,
	pub eta_seconds: Option<u64>,
	pub active_source_host: String,
	pub completed_files: usize,
	pub total_files: usize,
	pub groups: Vec<GroupProgressState>,
	pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BootstrapOutcome {
	Completed {
		downloaded_files: usize,
		skipped_files: usize,
		total_bytes_transferred: u64,
	},
	Paused {
		completed_files: usize,
		total_files: usize,
		total_bytes_transferred: u64,
	},
}

#[derive(Debug, Error)]
pub enum AssetDownloadError {
	#[error("download failed for {label}: {detail}")]
	DownloadFailed { label: String, detail: String },
	#[error("archive extraction failed for {label}: {detail}")]
	ExtractFailed { label: String, detail: String },
	#[error("invalid URL '{url}': {detail}")]
	InvalidUrl { url: String, detail: String },
	#[error("IO error: {0}")]
	Io(#[from] io::Error),
}

pub fn part_path_for(dest: &Path) -> PathBuf {
	let mut os = dest.as_os_str().to_os_string();
	os.push(".part");
	PathBuf::from(os)
}

fn tmp_path_for(dest: &Path) -> PathBuf {
	let mut os = dest.as_os_str().to_os_string();
	os.push(".tmp");
	PathBuf::from(os)
}

fn file_size_if_nonempty(path: &Path) -> Option<u64> {
	let meta = fs::metadata(path).ok()?;
	if meta.is_file() && meta.len() > 0 {
		Some(meta.len())
	} else {
		None
	}
}

pub fn format_bytes_human(bytes: u64) -> String {
	if bytes >= 1_073_741_824 {
		format!("{:.2} GB", bytes as f64 / 1_073_741_824.0)
	} else if bytes >= 1_048_576 {
		format!("{:.1} MB", bytes as f64 / 1_048_576.0)
	} else if bytes == 0 {
		"0 KB".to_string()
	} else {
		format!("{} KB", (bytes / 1024).max(1))
	}
}

pub fn format_eta_human(secs: u64) -> String {
	if secs >= 3600 {
		format!("{}h {}m", secs / 3600, (secs % 3600) / 60)
	} else if secs >= 60 {
		format!("{}m {:02}s", secs / 60, secs % 60)
	} else {
		format!("{secs}s")
	}
}

pub fn inspect_bootstrap_inventory(cfg: &ResolvedConfig) -> BootstrapInventory {
	let is_mock_profile = cfg.raw.active_profile == "mock_dev";
	let mut groups = Vec::with_capacity(ASSET_CATALOG.len());
	let mut core_installed_bytes = 0u64;
	let mut core_partial_bytes = 0u64;
	let mut core_estimated_bytes = 0u64;
	let mut core_missing_estimated_bytes = 0u64;
	let mut optional_installed_bytes = 0u64;
	let mut optional_estimated_bytes = 0u64;

	for spec in ASSET_CATALOG {
		let (installed_files, total_files, installed_bytes, partial_bytes, missing_est) =
			match spec.payload {
				AssetPayloadSpec::Files(files) => {
					let mut inst_files = 0usize;
					let mut inst_bytes = 0u64;
					let mut part_bytes = 0u64;
					let mut rem_est = 0u64;
					for f in files {
						let dest = cfg.resolve_rel(f.rel_path);
						if let Some(len) = file_size_if_nonempty(&dest) {
							inst_files += 1;
							inst_bytes += len;
						} else {
							let part = file_size_if_nonempty(&part_path_for(&dest)).unwrap_or(0);
							part_bytes += part;
							rem_est += f.estimated_bytes.saturating_sub(part);
						}
					}
					(inst_files, files.len(), inst_bytes, part_bytes, rem_est)
				}
				AssetPayloadSpec::Zip(zip) => {
					let mut inst_files = 0usize;
					let mut inst_bytes = 0u64;
					for req in zip.required_files {
						let dest = cfg.resolve_rel(req);
						if let Some(len) = file_size_if_nonempty(&dest) {
							inst_files += 1;
							inst_bytes += len;
						}
					}
					let all_installed =
						inst_files == zip.required_files.len() && !zip.required_files.is_empty();
					let part_bytes = if all_installed {
						0
					} else {
						let archive_path = cfg.resolve_rel(zip.archive_rel_path);
						file_size_if_nonempty(&archive_path).unwrap_or(0)
							+ file_size_if_nonempty(&part_path_for(&archive_path)).unwrap_or(0)
					};
					let rem_est = if all_installed {
						0
					} else {
						zip.estimated_bytes.saturating_sub(part_bytes)
					};
					(
						inst_files,
						zip.required_files.len(),
						inst_bytes,
						part_bytes,
						rem_est,
					)
				}
			};

		let state = if installed_files == total_files && total_files > 0 {
			AssetInstallState::Installed
		} else if installed_files > 0 || partial_bytes > 0 {
			AssetInstallState::Partial
		} else {
			AssetInstallState::Missing
		};

		let estimated_bytes = spec.estimated_bytes();
		if spec.tier.is_core() {
			core_installed_bytes += installed_bytes;
			core_partial_bytes += partial_bytes;
			core_estimated_bytes += estimated_bytes;
			core_missing_estimated_bytes += missing_est;
		} else {
			optional_installed_bytes += installed_bytes;
			optional_estimated_bytes += estimated_bytes;
		}

		groups.push(AssetGroupStatus {
			id: spec.id,
			display_name: spec.display_name,
			description: spec.description,
			tier: spec.tier,
			state,
			installed_bytes,
			partial_bytes,
			estimated_bytes,
			installed_files,
			total_files,
		});
	}

	let needs_core_setup = !is_mock_profile
		&& groups
			.iter()
			.any(|g| g.tier.is_core() && g.state != AssetInstallState::Installed);

	BootstrapInventory {
		profile_name: cfg.raw.active_profile.clone(),
		is_mock_profile,
		needs_core_setup,
		groups,
		core_installed_bytes,
		core_partial_bytes,
		core_estimated_bytes,
		core_missing_estimated_bytes,
		optional_installed_bytes,
		optional_estimated_bytes,
	}
}

fn ensure_rustls_provider() {
	static INIT: Once = Once::new();
	INIT.call_once(|| {
		#[allow(deprecated)]
		let _ = rustls::crypto::ring::default_provider().install_default();
	});
}

fn build_probe_agent() -> ureq::Agent {
	ensure_rustls_provider();
	let tls = ureq::tls::TlsConfig::builder()
		.provider(ureq::tls::TlsProvider::Rustls)
		.root_certs(ureq::tls::RootCerts::WebPki)
		.build();
	ureq::Agent::config_builder()
		.tls_config(tls)
		.max_redirects(0)
		.http_status_as_error(false)
		.timeout_global(Some(Duration::from_secs(PROBE_TIMEOUT_SECS)))
		.build()
		.into()
}

fn build_api_agent() -> ureq::Agent {
	ensure_rustls_provider();
	let tls = ureq::tls::TlsConfig::builder()
		.provider(ureq::tls::TlsProvider::Rustls)
		.root_certs(ureq::tls::RootCerts::WebPki)
		.build();
	ureq::Agent::config_builder()
		.tls_config(tls)
		.max_redirects(0)
		.http_status_as_error(false)
		.timeout_global(Some(Duration::from_secs(API_TIMEOUT_SECS)))
		.build()
		.into()
}

fn build_download_agent() -> ureq::Agent {
	ensure_rustls_provider();
	let tls = ureq::tls::TlsConfig::builder()
		.provider(ureq::tls::TlsProvider::Rustls)
		.root_certs(ureq::tls::RootCerts::WebPki)
		.build();
	ureq::Agent::config_builder()
		.tls_config(tls)
		.max_redirects(0)
		.http_status_as_error(false)
		.timeout_connect(Some(Duration::from_secs(15)))
		.timeout_send_request(Some(Duration::from_secs(15)))
		.timeout_recv_response(Some(Duration::from_secs(30)))
		.build()
		.into()
}

fn validate_download_url(raw: &str) -> Result<Url, AssetDownloadError> {
	let parsed = Url::parse(raw).map_err(|e| AssetDownloadError::InvalidUrl {
		url: raw.to_string(),
		detail: e.to_string(),
	})?;
	if !parsed.username().is_empty() || parsed.password().is_some() {
		return Err(AssetDownloadError::InvalidUrl {
			url: raw.to_string(),
			detail: "embedded credentials are not allowed".into(),
		});
	}
	let Some(host) = parsed.host_str() else {
		return Err(AssetDownloadError::InvalidUrl {
			url: raw.to_string(),
			detail: "missing host".into(),
		});
	};
	let allowed = match parsed.scheme() {
		"https" => true,
		"http" => matches!(host, "127.0.0.1" | "localhost" | "[::1]" | "::1"),
		_ => false,
	};
	if !allowed {
		return Err(AssetDownloadError::InvalidUrl {
			url: raw.to_string(),
			detail: format!("unsupported scheme '{}' for host '{host}'", parsed.scheme()),
		});
	}
	Ok(parsed)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MirrorOrder {
	hf_fast_first: bool,
	gh_raw_fast_first: bool,
	gh_release_fast_first: bool,
}

fn probe_head_latency(url: &str) -> Option<Duration> {
	let agent = build_probe_agent();
	let started = Instant::now();
	let resp = agent.head(url).header("User-Agent", USER_AGENT).call().ok()?;
	let status = resp.status().as_u16();
	if (200..400).contains(&status) {
		Some(started.elapsed())
	} else {
		None
	}
}

fn prefer_fast_from_pair(fast_ms: Option<Duration>, official_ms: Option<Duration>) -> bool {
	match (fast_ms, official_ms) {
		(Some(f), Some(o)) => f <= o,
		(Some(_), None) => true,
		(None, Some(_)) => false,
		(None, None) => false,
	}
}

fn resolve_mirror_order(pref: MirrorPreference) -> MirrorOrder {
	match pref {
		MirrorPreference::Official => MirrorOrder {
			hf_fast_first: false,
			gh_raw_fast_first: false,
			gh_release_fast_first: false,
		},
		MirrorPreference::FastMirror => MirrorOrder {
			hf_fast_first: true,
			gh_raw_fast_first: true,
			gh_release_fast_first: true,
		},
		MirrorPreference::Auto => {
			let urls = [
				"https://hf-mirror.com/FredrikKarlssonSpeech/swift-f0-onnx/resolve/main/onnx/model.onnx",
				"https://huggingface.co/FredrikKarlssonSpeech/swift-f0-onnx/resolve/main/onnx/model.onnx",
				"https://cdn.jsdelivr.net/gh/snakers4/silero-vad@master/src/silero_vad/data/silero_vad.onnx",
				"https://raw.githubusercontent.com/snakers4/silero-vad/master/src/silero_vad/data/silero_vad.onnx",
				"https://gh-proxy.com/https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip",
				"https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip",
			];
			let handles: Vec<_> = urls
				.into_iter()
				.map(|u| std::thread::spawn(move || probe_head_latency(u)))
				.collect();
			let results: Vec<Option<Duration>> = handles
				.into_iter()
				.map(|h| h.join().ok().flatten())
				.collect();
			MirrorOrder {
				hf_fast_first: prefer_fast_from_pair(results[0], results[1]),
				gh_raw_fast_first: prefer_fast_from_pair(results[2], results[3]),
				gh_release_fast_first: prefer_fast_from_pair(results[4], results[5]),
			}
		}
	}
}

#[derive(Deserialize)]
struct GithubReleaseEntry {
	#[serde(default)]
	assets: Vec<GithubReleaseAsset>,
}

#[derive(Deserialize)]
struct GithubReleaseAsset {
	name: String,
	browser_download_url: String,
}

fn resolve_github_release_asset_url(
	api_url: &str,
	api_returns_list: bool,
	matcher: ReleaseAssetMatcher,
) -> Option<String> {
	let agent = build_api_agent();
	let (status, resp, _) = http_get_follow_redirects(&agent, api_url, None, true).ok()?;
	if status != 200 {
		return None;
	}
	let mut body = Vec::new();
	resp.into_body()
		.into_reader()
		.take(2 * 1024 * 1024)
		.read_to_end(&mut body)
		.ok()?;

	if api_returns_list {
		let releases: Vec<GithubReleaseEntry> = serde_json::from_slice(&body).ok()?;
		for rel in releases {
			if let Some(asset) = rel.assets.into_iter().find(|a| matcher.matches(&a.name)) {
				return Some(asset.browser_download_url);
			}
		}
		None
	} else {
		let rel: GithubReleaseEntry = serde_json::from_slice(&body).ok()?;
		rel.assets
			.into_iter()
			.find(|a| matcher.matches(&a.name))
			.map(|a| a.browser_download_url)
	}
}

fn build_candidate_urls(source: AssetSourceSpec, order: MirrorOrder) -> Vec<String> {
	match source {
		AssetSourceSpec::HuggingFace { repo, path } => {
			let fast = format!("https://hf-mirror.com/{repo}/resolve/main/{path}");
			let official = format!("https://huggingface.co/{repo}/resolve/main/{path}");
			if order.hf_fast_first {
				vec![fast, official]
			} else {
				vec![official, fast]
			}
		}
		AssetSourceSpec::GitHubRaw {
			owner,
			repo,
			branch,
			path,
		} => {
			let jsdelivr = format!("https://cdn.jsdelivr.net/gh/{owner}/{repo}@{branch}/{path}");
			let gh_proxy = format!(
				"https://gh-proxy.com/https://raw.githubusercontent.com/{owner}/{repo}/{branch}/{path}"
			);
			let official =
				format!("https://raw.githubusercontent.com/{owner}/{repo}/{branch}/{path}");
			if order.gh_raw_fast_first {
				vec![jsdelivr, gh_proxy, official]
			} else {
				vec![official, jsdelivr, gh_proxy]
			}
		}
		AssetSourceSpec::GitHubReleaseZip {
			api_url,
			api_returns_list,
			matcher,
			fallback_url,
		} => {
			let resolved = api_url
				.zip(matcher)
				.and_then(|(api, m)| resolve_github_release_asset_url(api, api_returns_list, m));
			let mut out = Vec::new();
			let push_pair = |out: &mut Vec<String>, direct: &str| {
				let proxy = format!("https://gh-proxy.com/{direct}");
				if order.gh_release_fast_first {
					out.push(proxy);
					out.push(direct.to_string());
				} else {
					out.push(direct.to_string());
					out.push(proxy);
				}
			};
			if let Some(ref url) = resolved {
				push_pair(&mut out, url);
				if url != fallback_url {
					push_pair(&mut out, fallback_url);
				}
			} else {
				push_pair(&mut out, fallback_url);
			}
			out
		}
	}
}

fn http_get_follow_redirects(
	agent: &ureq::Agent,
	initial_url: &str,
	range_start: Option<u64>,
	github_api: bool,
) -> Result<(u16, ureq::http::Response<ureq::Body>, String), AssetDownloadError> {
	let mut current_url = validate_download_url(initial_url)?;
	for hop in 0..=MAX_REDIRECTS {
		let mut req = agent
			.get(current_url.as_str())
			.header("User-Agent", USER_AGENT);
		if let Some(offset) = range_start
			&& offset > 0
		{
			req = req.header("Range", &format!("bytes={offset}-"));
		}
		if github_api && current_url.host_str() == Some("api.github.com") {
			req = req
				.header("Accept", "application/vnd.github+json")
				.header("X-GitHub-Api-Version", "2022-11-28");
		}
		let resp = req
			.call()
			.map_err(|e| AssetDownloadError::DownloadFailed {
				label: current_url.to_string(),
				detail: format!("HTTP request failed: {e}"),
			})?;
		let status = resp.status().as_u16();
		if matches!(status, 301 | 302 | 303 | 307 | 308) {
			if hop == MAX_REDIRECTS {
				return Err(AssetDownloadError::DownloadFailed {
					label: initial_url.to_string(),
					detail: format!("exceeded maximum redirects ({MAX_REDIRECTS})"),
				});
			}
			let location = resp
				.headers()
				.get("location")
				.and_then(|v| v.to_str().ok())
				.ok_or_else(|| AssetDownloadError::DownloadFailed {
					label: current_url.to_string(),
					detail: format!("redirect {status} missing Location header"),
				})?;
			let next =
				current_url
					.join(location)
					.map_err(|e| AssetDownloadError::InvalidUrl {
						url: location.to_string(),
						detail: e.to_string(),
					})?;
			current_url = validate_download_url(next.as_str())?;
			continue;
		}
		let host = current_url.host_str().unwrap_or_default().to_string();
		return Ok((status, resp, host));
	}
	Err(AssetDownloadError::DownloadFailed {
		label: initial_url.to_string(),
		detail: "redirect loop detected".into(),
	})
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ParsedContentRange {
	Range {
		start: u64,
		end: u64,
		total: Option<u64>,
	},
	Unsatisfied {
		total: Option<u64>,
	},
}

fn parse_content_range(header: &str) -> Option<ParsedContentRange> {
	let trimmed = header.trim();
	let rest = trimmed
		.strip_prefix("bytes ")
		.or_else(|| trimmed.strip_prefix("BYTES "))
		.or_else(|| trimmed.strip_prefix("Bytes "))?;
	let (range_part, total_part) = rest.trim().split_once('/')?;
	let total = if total_part.trim() == "*" {
		None
	} else {
		Some(total_part.trim().parse::<u64>().ok()?)
	};
	if range_part.trim() == "*" {
		return Some(ParsedContentRange::Unsatisfied { total });
	}
	let (start_s, end_s) = range_part.trim().split_once('-')?;
	let start = start_s.trim().parse::<u64>().ok()?;
	let end = end_s.trim().parse::<u64>().ok()?;
	if start > end {
		return None;
	}
	if let Some(t) = total
		&& end >= t
	{
		return None;
	}
	Some(ParsedContentRange::Range { start, end, total })
}

fn header_u64(resp: &ureq::http::Response<ureq::Body>, name: &str) -> Option<u64> {
	resp.headers()
		.get(name)
		.and_then(|v| v.to_str().ok())
		.and_then(|s| s.trim().parse::<u64>().ok())
}

fn atomic_promote(part_path: &Path, dest_path: &Path) -> io::Result<()> {
	if let Some(parent) = dest_path.parent()
		&& !parent.as_os_str().is_empty()
	{
		fs::create_dir_all(parent)?;
	}
	if dest_path.exists() {
		fs::remove_file(dest_path)?;
	}
	fs::rename(part_path, dest_path)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FileDownloadOutcome {
	Completed {
		final_size: u64,
		resumed_from: u64,
		bytes_transferred: u64,
	},
	Paused {
		bytes_transferred: u64,
	},
}

struct FileProgressSample<'a> {
	file_downloaded: u64,
	file_total: u64,
	resumed_from: u64,
	delta_bytes: u64,
	host: &'a str,
	force_emit: bool,
}

fn sleep_with_cancel(dur: Duration, cancel: &AtomicBool) -> bool {
	let deadline = Instant::now() + dur;
	while Instant::now() < deadline {
		if cancel.load(Ordering::Acquire) {
			return true;
		}
		let remain = deadline.saturating_duration_since(Instant::now());
		std::thread::sleep(remain.min(Duration::from_millis(50)));
	}
	cancel.load(Ordering::Acquire)
}

struct FileDownloadRequest<'a> {
	label: &'a str,
	dest_path: &'a Path,
	estimated_bytes: u64,
	candidate_urls: &'a [String],
	retry_backoff_base: Duration,
}

struct StreamTransfer<'a> {
	start_offset: u64,
	resumed_from: u64,
	expected_total: Option<u64>,
	estimated_bytes: u64,
	host: &'a str,
}

fn download_file_with_mirrors(
	agent: &ureq::Agent,
	req: &FileDownloadRequest<'_>,
	cancel: &AtomicBool,
	mut on_chunk: impl FnMut(FileProgressSample<'_>),
) -> Result<FileDownloadOutcome, AssetDownloadError> {
	let label = req.label;
	let dest_path = req.dest_path;
	let estimated_bytes = req.estimated_bytes;
	let candidate_urls = req.candidate_urls;
	let retry_backoff_base = req.retry_backoff_base;
	if candidate_urls.is_empty() {
		return Err(AssetDownloadError::DownloadFailed {
			label: label.to_string(),
			detail: "no candidate download URLs available".into(),
		});
	}
	if let Some(parent) = dest_path.parent()
		&& !parent.as_os_str().is_empty()
	{
		fs::create_dir_all(parent)?;
	}

	let part_path = part_path_for(dest_path);
	let mut total_transferred_this_run = 0u64;
	let mut last_error = String::new();

	'mirrors: for url in candidate_urls {
		let mut restarted_after_416 = false;
		let mut attempt = 0usize;
		while attempt < MAX_RETRIES_PER_MIRROR {
			if cancel.load(Ordering::Acquire) {
				return Ok(FileDownloadOutcome::Paused {
					bytes_transferred: total_transferred_this_run,
				});
			}

			let existing_offset = file_size_if_nonempty(&part_path).unwrap_or(0);
			let range_req = if existing_offset > 0 {
				Some(existing_offset)
			} else {
				None
			};

			let (status, resp, host) = match http_get_follow_redirects(agent, url, range_req, false)
			{
				Ok(v) => v,
				Err(err) => {
					last_error = err.to_string();
					attempt += 1;
					if attempt < MAX_RETRIES_PER_MIRROR
						&& sleep_with_cancel(retry_backoff_base * attempt as u32, cancel)
					{
						return Ok(FileDownloadOutcome::Paused {
							bytes_transferred: total_transferred_this_run,
						});
					}
					continue;
				}
			};

			match status {
				206 => {
					let parsed_range = resp
						.headers()
						.get("content-range")
						.and_then(|v| v.to_str().ok())
						.and_then(parse_content_range);
					let (start, expected_total) = match parsed_range {
						Some(ParsedContentRange::Range { start, total, end })
							if start == existing_offset =>
						{
							let content_len = header_u64(&resp, "content-length");
							let total_size = total
								.or_else(|| content_len.map(|cl| existing_offset + cl))
								.or(Some(end + 1));
							(start, total_size)
						}
						_ => {
							last_error = format!(
								"server returned 206 with invalid Content-Range for offset {existing_offset}"
							);
							continue 'mirrors;
						}
					};

					let mut file = OpenOptions::new()
						.create(true)
						.write(true)
						.truncate(false)
						.open(&part_path)?;
					file.set_len(start)?;
					file.seek(SeekFrom::Start(start))?;

					match stream_body_into_file(
						resp,
						&mut file,
						&StreamTransfer {
							start_offset: start,
							resumed_from: start,
							expected_total,
							estimated_bytes,
							host: &host,
						},
						cancel,
						&mut total_transferred_this_run,
						&mut on_chunk,
					)? {
						StreamResult::Completed { final_size } => {
							file.flush()?;
							file.sync_data()?;
							drop(file);
							atomic_promote(&part_path, dest_path)?;
							return Ok(FileDownloadOutcome::Completed {
								final_size,
								resumed_from: start,
								bytes_transferred: total_transferred_this_run,
							});
						}
						StreamResult::Paused => {
							let _ = file.flush();
							return Ok(FileDownloadOutcome::Paused {
								bytes_transferred: total_transferred_this_run,
							});
						}
						StreamResult::Truncated(reason) => {
							let _ = file.flush();
							drop(file);
							last_error = reason;
							attempt += 1;
							if attempt < MAX_RETRIES_PER_MIRROR
								&& sleep_with_cancel(retry_backoff_base * attempt as u32, cancel)
							{
								return Ok(FileDownloadOutcome::Paused {
									bytes_transferred: total_transferred_this_run,
								});
							}
							continue;
						}
					}
				}
				200 => {
					let expected_total = header_u64(&resp, "content-length");
					let mut file = OpenOptions::new()
						.create(true)
						.write(true)
						.truncate(true)
						.open(&part_path)?;

					match stream_body_into_file(
						resp,
						&mut file,
						&StreamTransfer {
							start_offset: 0,
							resumed_from: 0,
							expected_total,
							estimated_bytes,
							host: &host,
						},
						cancel,
						&mut total_transferred_this_run,
						&mut on_chunk,
					)? {
						StreamResult::Completed { final_size } => {
							file.flush()?;
							file.sync_data()?;
							drop(file);
							atomic_promote(&part_path, dest_path)?;
							return Ok(FileDownloadOutcome::Completed {
								final_size,
								resumed_from: 0,
								bytes_transferred: total_transferred_this_run,
							});
						}
						StreamResult::Paused => {
							let _ = file.flush();
							return Ok(FileDownloadOutcome::Paused {
								bytes_transferred: total_transferred_this_run,
							});
						}
						StreamResult::Truncated(reason) => {
							let _ = file.flush();
							drop(file);
							last_error = reason;
							attempt += 1;
							if attempt < MAX_RETRIES_PER_MIRROR
								&& sleep_with_cancel(retry_backoff_base * attempt as u32, cancel)
							{
								return Ok(FileDownloadOutcome::Paused {
									bytes_transferred: total_transferred_this_run,
								});
							}
							continue;
						}
					}
				}
				416 => {
					let parsed_range = resp
						.headers()
						.get("content-range")
						.and_then(|v| v.to_str().ok())
						.and_then(parse_content_range);
					if let Some(ParsedContentRange::Unsatisfied { total: Some(total) }) =
						parsed_range
						&& total > 0
						&& existing_offset == total
					{
						on_chunk(FileProgressSample {
							file_downloaded: total,
							file_total: total,
							resumed_from: existing_offset,
							delta_bytes: 0,
							host: &host,
							force_emit: true,
						});
						atomic_promote(&part_path, dest_path)?;
						return Ok(FileDownloadOutcome::Completed {
							final_size: total,
							resumed_from: existing_offset,
							bytes_transferred: total_transferred_this_run,
						});
					}
					let _ = fs::remove_file(&part_path);
					if !restarted_after_416 {
						restarted_after_416 = true;
						continue;
					}
					last_error = format!("HTTP 416 Range Not Satisfiable from {host}");
					continue 'mirrors;
				}
				429 | 500..=599 => {
					last_error = format!("HTTP {status} from {host}");
					attempt += 1;
					if attempt < MAX_RETRIES_PER_MIRROR
						&& sleep_with_cancel(retry_backoff_base * attempt as u32, cancel)
					{
						return Ok(FileDownloadOutcome::Paused {
							bytes_transferred: total_transferred_this_run,
						});
					}
					continue;
				}
				other => {
					last_error = format!("HTTP {other} from {host}");
					continue 'mirrors;
				}
			}
		}
	}

	Err(AssetDownloadError::DownloadFailed {
		label: label.to_string(),
		detail: last_error,
	})
}

enum StreamResult {
	Completed { final_size: u64 },
	Paused,
	Truncated(String),
}

fn stream_body_into_file(
	resp: ureq::http::Response<ureq::Body>,
	file: &mut File,
	transfer: &StreamTransfer<'_>,
	cancel: &AtomicBool,
	total_transferred_this_run: &mut u64,
	on_chunk: &mut impl FnMut(FileProgressSample<'_>),
) -> Result<StreamResult, AssetDownloadError> {
	let start_offset = transfer.start_offset;
	let resumed_from = transfer.resumed_from;
	let expected_total = transfer.expected_total;
	let estimated_bytes = transfer.estimated_bytes;
	let host = transfer.host;
	let mut reader = resp.into_body().into_reader();
	let mut buf = vec![0u8; STREAM_BUF_BYTES];
	let mut written_total = start_offset;
	let reported_total = expected_total.unwrap_or_else(|| estimated_bytes.max(start_offset));

	on_chunk(FileProgressSample {
		file_downloaded: written_total,
		file_total: reported_total,
		resumed_from,
		delta_bytes: 0,
		host,
		force_emit: true,
	});

	loop {
		if cancel.load(Ordering::Acquire) {
			return Ok(StreamResult::Paused);
		}
		match reader.read(&mut buf) {
			Ok(0) => break,
			Ok(n) => {
				file.write_all(&buf[..n])?;
				let n_u64 = n as u64;
				written_total += n_u64;
				*total_transferred_this_run += n_u64;
				let cur_total = expected_total.unwrap_or_else(|| reported_total.max(written_total));
				on_chunk(FileProgressSample {
					file_downloaded: written_total,
					file_total: cur_total,
					resumed_from,
					delta_bytes: n_u64,
					host,
					force_emit: false,
				});
			}
			Err(err) => {
				return Ok(StreamResult::Truncated(format!(
					"stream interrupted at {written_total} bytes from {host}: {err}"
				)));
			}
		}
	}

	if let Some(expected) = expected_total
		&& written_total != expected
	{
		return Ok(StreamResult::Truncated(format!(
			"short read from {host}: got {written_total} of {expected} bytes"
		)));
	}
	if written_total == 0 {
		return Ok(StreamResult::Truncated(format!(
			"empty response body from {host}"
		)));
	}

	on_chunk(FileProgressSample {
		file_downloaded: written_total,
		file_total: written_total,
		resumed_from,
		delta_bytes: 0,
		host,
		force_emit: true,
	});
	Ok(StreamResult::Completed {
		final_size: written_total,
	})
}

fn safe_zip_entry_basename(entry_name: &str) -> Option<&str> {
	if entry_name.contains('\0') {
		return None;
	}
	if entry_name.starts_with('/') || entry_name.starts_with('\\') || entry_name.contains(':') {
		return None;
	}
	if entry_name.ends_with('/') || entry_name.ends_with('\\') {
		return None;
	}
	let mut last: Option<&str> = None;
	for part in entry_name.split(['/', '\\']) {
		if part.is_empty() || part == "." || part == ".." {
			return None;
		}
		last = Some(part);
	}
	last
}

pub fn extract_filtered_zip(
	zip_path: &Path,
	dest_dir: &Path,
	rules: &[ZipFileRule],
	required_files: &[PathBuf],
	label: &str,
) -> Result<Vec<PathBuf>, AssetDownloadError> {
	fs::create_dir_all(dest_dir)?;
	let zip_file = File::open(zip_path).map_err(|e| AssetDownloadError::ExtractFailed {
		label: label.to_string(),
		detail: format!("failed opening archive '{}': {e}", zip_path.display()),
	})?;
	let mut archive = zip::ZipArchive::new(zip_file).map_err(|e| {
		AssetDownloadError::ExtractFailed {
			label: label.to_string(),
			detail: format!("invalid ZIP archive: {e}"),
		}
	})?;

	let mut extracted = Vec::new();
	let mut buf = vec![0u8; STREAM_BUF_BYTES];

	for idx in 0..archive.len() {
		let mut entry = archive
			.by_index(idx)
			.map_err(|e| AssetDownloadError::ExtractFailed {
				label: label.to_string(),
				detail: format!("corrupt ZIP entry #{idx}: {e}"),
			})?;
		if entry.is_dir() {
			continue;
		}
		let raw_name = entry.name().to_string();
		let Some(basename) = safe_zip_entry_basename(&raw_name) else {
			continue;
		};
		if !rules.iter().any(|r| r.matches(basename)) {
			continue;
		}
		let dest_path = dest_dir.join(basename);
		let tmp_path = tmp_path_for(&dest_path);
		let mut out = OpenOptions::new()
			.create(true)
			.write(true)
			.truncate(true)
			.open(&tmp_path)?;
		loop {
			let n = entry
				.read(&mut buf)
				.map_err(|e| AssetDownloadError::ExtractFailed {
					label: label.to_string(),
					detail: format!("failed reading '{basename}' from ZIP: {e}"),
				})?;
			if n == 0 {
				break;
			}
			out.write_all(&buf[..n])?;
		}
		out.flush()?;
		out.sync_data()?;
		drop(out);
		atomic_promote(&tmp_path, &dest_path)?;
		extracted.push(dest_path);
	}

	for req in required_files {
		if file_size_if_nonempty(req).is_none() {
			return Err(AssetDownloadError::ExtractFailed {
				label: label.to_string(),
				detail: format!(
					"expected file '{}' was not found after extracting archive",
					req.display()
				),
			});
		}
	}

	Ok(extracted)
}

struct SpeedTracker {
	ema_bps: f64,
	window_start: Instant,
	window_bytes: u64,
	last_emit: Option<Instant>,
}

impl SpeedTracker {
	fn new() -> Self {
		Self {
			ema_bps: 0.0,
			window_start: Instant::now(),
			window_bytes: 0,
			last_emit: None,
		}
	}

	fn record(&mut self, delta_bytes: u64, force_emit: bool) -> bool {
		self.window_bytes += delta_bytes;
		let now = Instant::now();
		let elapsed = now.duration_since(self.window_start);
		if elapsed >= Duration::from_millis(PROGRESS_THROTTLE_MS) {
			let inst = self.window_bytes as f64 / elapsed.as_secs_f64().max(0.001);
			self.ema_bps = if self.ema_bps <= 0.0 {
				inst
			} else {
				0.3 * inst + 0.7 * self.ema_bps
			};
			self.window_start = now;
			self.window_bytes = 0;
		}
		let should_emit = force_emit
			|| self
				.last_emit
				.is_none_or(|t| now.duration_since(t) >= Duration::from_millis(PROGRESS_THROTTLE_MS));
		if should_emit {
			self.last_emit = Some(now);
		}
		should_emit
	}

	fn eta_seconds(&self, remaining_bytes: u64) -> Option<u64> {
		if remaining_bytes == 0 {
			return Some(0);
		}
		if self.ema_bps > 1.0 {
			Some((remaining_bytes as f64 / self.ema_bps).ceil() as u64)
		} else {
			None
		}
	}
}

fn try_extract_cached_archive(
	archive_path: &Path,
	extract_dir: &Path,
	rules: &[ZipFileRule],
	required_paths: &[PathBuf],
	label: &str,
) -> bool {
	if file_size_if_nonempty(archive_path).is_none() {
		return false;
	}
	let extracted = extract_filtered_zip(archive_path, extract_dir, rules, required_paths, label).is_ok();
	let _ = fs::remove_file(archive_path);
	extracted
}

pub fn download_selected_assets(
	cfg: &ResolvedConfig,
	mirror: MirrorPreference,
	include_optional_ids: &[String],
	cancel: Arc<AtomicBool>,
	mut on_progress: impl FnMut(BootstrapProgress) + Send,
) -> Result<BootstrapOutcome, AssetDownloadError> {
	let optional_set: HashSet<&str> = include_optional_ids.iter().map(String::as_str).collect();
	let selected: Vec<&AssetGroupSpec> = ASSET_CATALOG
		.iter()
		.filter(|g| g.tier.is_core() || optional_set.contains(g.id))
		.collect();

	let mut group_states: Vec<GroupProgressState> = Vec::with_capacity(selected.len());
	let mut total_files = 0usize;
	let mut completed_files = 0usize;
	let mut overall_total_bytes = 0u64;
	let mut overall_downloaded_bytes = 0u64;

	for spec in &selected {
		match spec.payload {
			AssetPayloadSpec::Files(files) => {
				let mut g_done = 0u64;
				let mut g_total = 0u64;
				let mut all_ok = true;
				for f in files {
					total_files += 1;
					let dest = cfg.resolve_rel(f.rel_path);
					if let Some(len) = file_size_if_nonempty(&dest) {
						completed_files += 1;
						g_done += len;
						g_total += len;
					} else {
						all_ok = false;
						let part = file_size_if_nonempty(&part_path_for(&dest)).unwrap_or(0);
						g_done += part;
						g_total += f.estimated_bytes.max(part);
					}
				}
				overall_downloaded_bytes += g_done;
				overall_total_bytes += g_total;
				group_states.push(GroupProgressState {
					id: spec.id,
					display_name: spec.display_name,
					tier: spec.tier,
					status: if all_ok {
						GroupProgressStatus::AlreadyInstalled
					} else {
						GroupProgressStatus::Pending
					},
					completed_bytes: g_done,
					total_bytes: g_total,
				});
			}
			AssetPayloadSpec::Zip(zip) => {
				total_files += 1;
				let all_req = zip
					.required_files
					.iter()
					.all(|r| file_size_if_nonempty(&cfg.resolve_rel(r)).is_some());
				let (g_done, g_total, status) = if all_req {
					completed_files += 1;
					let sz: u64 = zip
						.required_files
						.iter()
						.filter_map(|r| file_size_if_nonempty(&cfg.resolve_rel(r)))
						.sum();
					(sz, sz, GroupProgressStatus::AlreadyInstalled)
				} else {
					let archive_path = cfg.resolve_rel(zip.archive_rel_path);
					let part = file_size_if_nonempty(&archive_path)
						.or_else(|| file_size_if_nonempty(&part_path_for(&archive_path)))
						.unwrap_or(0);
					(part, zip.estimated_bytes.max(part), GroupProgressStatus::Pending)
				};
				overall_downloaded_bytes += g_done;
				overall_total_bytes += g_total;
				group_states.push(GroupProgressState {
					id: spec.id,
					display_name: spec.display_name,
					tier: spec.tier,
					status,
					completed_bytes: g_done,
					total_bytes: g_total,
				});
			}
		}
	}

	if group_states
		.iter()
		.all(|g| g.status == GroupProgressStatus::AlreadyInstalled)
	{
		on_progress(BootstrapProgress {
			phase: BootstrapPhase::Completed,
			overall_downloaded_bytes,
			overall_total_bytes,
			current_group_id: None,
			current_file_label: String::new(),
			current_file_downloaded_bytes: 0,
			current_file_total_bytes: 0,
			resumed_from_bytes: 0,
			speed_bytes_per_sec: 0.0,
			eta_seconds: Some(0),
			active_source_host: String::new(),
			completed_files,
			total_files,
			groups: group_states,
			message: "All selected offline assets are already installed.".into(),
		});
		return Ok(BootstrapOutcome::Completed {
			downloaded_files: 0,
			skipped_files: completed_files,
			total_bytes_transferred: 0,
		});
	}

	on_progress(BootstrapProgress {
		phase: BootstrapPhase::ProbingMirrors,
		overall_downloaded_bytes,
		overall_total_bytes,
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
		groups: group_states.clone(),
		message: "Selecting fastest download mirrors...".into(),
	});

	if cancel.load(Ordering::Acquire) {
		return Ok(BootstrapOutcome::Paused {
			completed_files,
			total_files,
			total_bytes_transferred: 0,
		});
	}

	let mirror_order = resolve_mirror_order(mirror);
	let agent = build_download_agent();
	let mut tracker = SpeedTracker::new();
	let mut downloaded_files = 0usize;
	let skipped_files = completed_files;
	let mut total_bytes_transferred = 0u64;

	for (g_idx, spec) in selected.iter().enumerate() {
		if group_states[g_idx].status == GroupProgressStatus::AlreadyInstalled {
			continue;
		}
		if cancel.load(Ordering::Acquire) {
			group_states[g_idx].status = GroupProgressStatus::Paused;
			on_progress(BootstrapProgress {
				phase: BootstrapPhase::Paused,
				overall_downloaded_bytes,
				overall_total_bytes,
				current_group_id: Some(spec.id),
				current_file_label: spec.display_name.to_string(),
				current_file_downloaded_bytes: 0,
				current_file_total_bytes: 0,
				resumed_from_bytes: 0,
				speed_bytes_per_sec: tracker.ema_bps,
				eta_seconds: None,
				active_source_host: String::new(),
				completed_files,
				total_files,
				groups: group_states,
				message: "Download paused. Partial progress has been saved.".into(),
			});
			return Ok(BootstrapOutcome::Paused {
				completed_files,
				total_files,
				total_bytes_transferred,
			});
		}

		group_states[g_idx].status = GroupProgressStatus::Downloading;

		match spec.payload {
			AssetPayloadSpec::Files(files) => {
				for file_spec in files {
					let dest = cfg.resolve_rel(file_spec.rel_path);
					if file_size_if_nonempty(&dest).is_some() {
						continue;
					}
					let urls = build_candidate_urls(file_spec.source, mirror_order);
					let initial_part = file_size_if_nonempty(&part_path_for(&dest)).unwrap_or(0);
					let mut prev_file_done = initial_part;
					let mut prev_file_total = file_spec.estimated_bytes.max(initial_part);

					let res = download_file_with_mirrors(
						&agent,
						&FileDownloadRequest {
							label: file_spec.label,
							dest_path: &dest,
							estimated_bytes: file_spec.estimated_bytes,
							candidate_urls: &urls,
							retry_backoff_base: Duration::from_millis(600),
						},
						&cancel,
						|sample| {
							overall_downloaded_bytes = overall_downloaded_bytes
								.saturating_sub(prev_file_done)
								.saturating_add(sample.file_downloaded);
							overall_total_bytes = overall_total_bytes
								.saturating_sub(prev_file_total)
								.saturating_add(sample.file_total);
							group_states[g_idx].completed_bytes = group_states[g_idx]
								.completed_bytes
								.saturating_sub(prev_file_done)
								.saturating_add(sample.file_downloaded);
							group_states[g_idx].total_bytes = group_states[g_idx]
								.total_bytes
								.saturating_sub(prev_file_total)
								.saturating_add(sample.file_total);
							prev_file_done = sample.file_downloaded;
							prev_file_total = sample.file_total;

							if tracker.record(sample.delta_bytes, sample.force_emit) {
								let remaining = overall_total_bytes
									.saturating_sub(overall_downloaded_bytes);
								on_progress(BootstrapProgress {
									phase: BootstrapPhase::Downloading,
									overall_downloaded_bytes,
									overall_total_bytes,
									current_group_id: Some(spec.id),
									current_file_label: file_spec.label.to_string(),
									current_file_downloaded_bytes: sample.file_downloaded,
									current_file_total_bytes: sample.file_total,
									resumed_from_bytes: sample.resumed_from,
									speed_bytes_per_sec: tracker.ema_bps,
									eta_seconds: tracker.eta_seconds(remaining),
									active_source_host: sample.host.to_string(),
									completed_files,
									total_files,
									groups: group_states.clone(),
									message: format!("Downloading {}", file_spec.label),
								});
							}
						},
					);

					match res {
						Ok(FileDownloadOutcome::Completed {
							bytes_transferred, ..
						}) => {
							downloaded_files += 1;
							completed_files += 1;
							total_bytes_transferred += bytes_transferred;
						}
						Ok(FileDownloadOutcome::Paused { bytes_transferred }) => {
							total_bytes_transferred += bytes_transferred;
							group_states[g_idx].status = GroupProgressStatus::Paused;
							on_progress(BootstrapProgress {
								phase: BootstrapPhase::Paused,
								overall_downloaded_bytes,
								overall_total_bytes,
								current_group_id: Some(spec.id),
								current_file_label: file_spec.label.to_string(),
								current_file_downloaded_bytes: prev_file_done,
								current_file_total_bytes: prev_file_total,
								resumed_from_bytes: initial_part,
								speed_bytes_per_sec: tracker.ema_bps,
								eta_seconds: None,
								active_source_host: String::new(),
								completed_files,
								total_files,
								groups: group_states,
								message: "Download paused. Partial file preserved for resume.".into(),
							});
							return Ok(BootstrapOutcome::Paused {
								completed_files,
								total_files,
								total_bytes_transferred,
							});
						}
						Err(err) => {
							group_states[g_idx].status = GroupProgressStatus::Failed;
							on_progress(BootstrapProgress {
								phase: BootstrapPhase::Failed,
								overall_downloaded_bytes,
								overall_total_bytes,
								current_group_id: Some(spec.id),
								current_file_label: file_spec.label.to_string(),
								current_file_downloaded_bytes: prev_file_done,
								current_file_total_bytes: prev_file_total,
								resumed_from_bytes: initial_part,
								speed_bytes_per_sec: tracker.ema_bps,
								eta_seconds: None,
								active_source_host: String::new(),
								completed_files,
								total_files,
								groups: group_states,
								message: err.to_string(),
							});
							return Err(err);
						}
					}
				}
				group_states[g_idx].status = GroupProgressStatus::Completed;
			}
			AssetPayloadSpec::Zip(zip_spec) => {
				let archive_path = cfg.resolve_rel(zip_spec.archive_rel_path);
				let extract_dir = cfg.resolve_rel(zip_spec.extract_dir_rel);
				let required_paths: Vec<PathBuf> = zip_spec
					.required_files
					.iter()
					.map(|r| cfg.resolve_rel(r))
					.collect();

				if try_extract_cached_archive(
					&archive_path,
					&extract_dir,
					zip_spec.extract_rules,
					&required_paths,
					zip_spec.label,
				) {
					completed_files += 1;
					group_states[g_idx].status = GroupProgressStatus::Completed;
					continue;
				}

				on_progress(BootstrapProgress {
					phase: BootstrapPhase::ResolvingRelease,
					overall_downloaded_bytes,
					overall_total_bytes,
					current_group_id: Some(spec.id),
					current_file_label: zip_spec.label.to_string(),
					current_file_downloaded_bytes: 0,
					current_file_total_bytes: zip_spec.estimated_bytes,
					resumed_from_bytes: 0,
					speed_bytes_per_sec: tracker.ema_bps,
					eta_seconds: None,
					active_source_host: String::new(),
					completed_files,
					total_files,
					groups: group_states.clone(),
					message: format!("Resolving release URL for {}...", zip_spec.label),
				});

				let urls = build_candidate_urls(zip_spec.source, mirror_order);
				let initial_part =
					file_size_if_nonempty(&part_path_for(&archive_path)).unwrap_or(0);
				let mut prev_done = initial_part;
				let mut prev_total = zip_spec.estimated_bytes.max(initial_part);

				let res = download_file_with_mirrors(
					&agent,
					&FileDownloadRequest {
						label: zip_spec.label,
						dest_path: &archive_path,
						estimated_bytes: zip_spec.estimated_bytes,
						candidate_urls: &urls,
						retry_backoff_base: Duration::from_millis(600),
					},
					&cancel,
					|sample| {
						overall_downloaded_bytes = overall_downloaded_bytes
							.saturating_sub(prev_done)
							.saturating_add(sample.file_downloaded);
						overall_total_bytes = overall_total_bytes
							.saturating_sub(prev_total)
							.saturating_add(sample.file_total);
						group_states[g_idx].completed_bytes = sample.file_downloaded;
						group_states[g_idx].total_bytes = sample.file_total;
						prev_done = sample.file_downloaded;
						prev_total = sample.file_total;

						if tracker.record(sample.delta_bytes, sample.force_emit) {
							let remaining = overall_total_bytes
								.saturating_sub(overall_downloaded_bytes);
							on_progress(BootstrapProgress {
								phase: BootstrapPhase::Downloading,
								overall_downloaded_bytes,
								overall_total_bytes,
								current_group_id: Some(spec.id),
								current_file_label: zip_spec.label.to_string(),
								current_file_downloaded_bytes: sample.file_downloaded,
								current_file_total_bytes: sample.file_total,
								resumed_from_bytes: sample.resumed_from,
								speed_bytes_per_sec: tracker.ema_bps,
								eta_seconds: tracker.eta_seconds(remaining),
								active_source_host: sample.host.to_string(),
								completed_files,
								total_files,
								groups: group_states.clone(),
								message: format!("Downloading {}", zip_spec.label),
							});
						}
					},
				);

				match res {
					Ok(FileDownloadOutcome::Completed {
						bytes_transferred, ..
					}) => {
						total_bytes_transferred += bytes_transferred;
					}
					Ok(FileDownloadOutcome::Paused { bytes_transferred }) => {
						total_bytes_transferred += bytes_transferred;
						group_states[g_idx].status = GroupProgressStatus::Paused;
						on_progress(BootstrapProgress {
							phase: BootstrapPhase::Paused,
							overall_downloaded_bytes,
							overall_total_bytes,
							current_group_id: Some(spec.id),
							current_file_label: zip_spec.label.to_string(),
							current_file_downloaded_bytes: prev_done,
							current_file_total_bytes: prev_total,
							resumed_from_bytes: initial_part,
							speed_bytes_per_sec: tracker.ema_bps,
							eta_seconds: None,
							active_source_host: String::new(),
							completed_files,
							total_files,
							groups: group_states,
							message: "Download paused. Partial archive preserved for resume."
								.into(),
						});
						return Ok(BootstrapOutcome::Paused {
							completed_files,
							total_files,
							total_bytes_transferred,
						});
					}
					Err(err) => {
						group_states[g_idx].status = GroupProgressStatus::Failed;
						on_progress(BootstrapProgress {
							phase: BootstrapPhase::Failed,
							overall_downloaded_bytes,
							overall_total_bytes,
							current_group_id: Some(spec.id),
							current_file_label: zip_spec.label.to_string(),
							current_file_downloaded_bytes: prev_done,
							current_file_total_bytes: prev_total,
							resumed_from_bytes: initial_part,
							speed_bytes_per_sec: tracker.ema_bps,
							eta_seconds: None,
							active_source_host: String::new(),
							completed_files,
							total_files,
							groups: group_states,
							message: err.to_string(),
						});
						return Err(err);
					}
				}

				group_states[g_idx].status = GroupProgressStatus::Extracting;
				on_progress(BootstrapProgress {
					phase: BootstrapPhase::Extracting,
					overall_downloaded_bytes,
					overall_total_bytes,
					current_group_id: Some(spec.id),
					current_file_label: zip_spec.label.to_string(),
					current_file_downloaded_bytes: group_states[g_idx].completed_bytes,
					current_file_total_bytes: group_states[g_idx].total_bytes,
					resumed_from_bytes: 0,
					speed_bytes_per_sec: tracker.ema_bps,
					eta_seconds: tracker.eta_seconds(
						overall_total_bytes.saturating_sub(overall_downloaded_bytes),
					),
					active_source_host: String::new(),
					completed_files,
					total_files,
					groups: group_states.clone(),
					message: format!("Extracting {}...", zip_spec.label),
				});

				if let Err(err) = extract_filtered_zip(
					&archive_path,
					&extract_dir,
					zip_spec.extract_rules,
					&required_paths,
					zip_spec.label,
				) {
					group_states[g_idx].status = GroupProgressStatus::Failed;
					on_progress(BootstrapProgress {
						phase: BootstrapPhase::Failed,
						overall_downloaded_bytes,
						overall_total_bytes,
						current_group_id: Some(spec.id),
						current_file_label: zip_spec.label.to_string(),
						current_file_downloaded_bytes: group_states[g_idx].completed_bytes,
						current_file_total_bytes: group_states[g_idx].total_bytes,
						resumed_from_bytes: 0,
						speed_bytes_per_sec: tracker.ema_bps,
						eta_seconds: None,
						active_source_host: String::new(),
						completed_files,
						total_files,
						groups: group_states,
						message: err.to_string(),
					});
					return Err(err);
				}

				let _ = fs::remove_file(&archive_path);
				downloaded_files += 1;
				completed_files += 1;
				group_states[g_idx].status = GroupProgressStatus::Completed;
			}
		}
	}

	on_progress(BootstrapProgress {
		phase: BootstrapPhase::Completed,
		overall_downloaded_bytes,
		overall_total_bytes,
		current_group_id: None,
		current_file_label: String::new(),
		current_file_downloaded_bytes: 0,
		current_file_total_bytes: 0,
		resumed_from_bytes: 0,
		speed_bytes_per_sec: tracker.ema_bps,
		eta_seconds: Some(0),
		active_source_host: String::new(),
		completed_files,
		total_files,
		groups: group_states,
		message: "All selected offline assets installed and verified.".into(),
	});

	Ok(BootstrapOutcome::Completed {
		downloaded_files,
		skipped_files,
		total_bytes_transferred,
	})
}

#[cfg(test)]
mod tests {
	use super::*;
	use roarel_domain::config::AppConfig;
	use std::io::BufRead;
	use std::net::{TcpListener, TcpStream};
	use std::sync::atomic::AtomicUsize;

	struct TestTempDir(PathBuf);

	impl TestTempDir {
		fn new(tag: &str) -> Self {
			static COUNTER: AtomicUsize = AtomicUsize::new(0);
			let n = COUNTER.fetch_add(1, Ordering::Relaxed);
			let dir = std::env::temp_dir().join(format!(
				"roarel_assets_{tag}_{}_{}",
				std::process::id(),
				n
			));
			let _ = fs::remove_dir_all(&dir);
			fs::create_dir_all(&dir).unwrap();
			Self(dir)
		}

		fn path(&self) -> &Path {
			&self.0
		}
	}

	impl Drop for TestTempDir {
		fn drop(&mut self) {
			let _ = fs::remove_dir_all(&self.0);
		}
	}

	#[derive(Clone)]
	enum ServerMode {
		Normal,
		IgnoreRangeReturn200,
		DropAfterBytes(usize),
		RedirectTo(String),
		ThrottleChunked { chunk_size: usize, delay: Duration },
	}

	struct LocalHttpServer {
		base_url: String,
		received_ranges: Arc<std::sync::Mutex<Vec<Option<String>>>>,
		stop: Arc<AtomicBool>,
		handle: Option<std::thread::JoinHandle<()>>,
	}

	impl LocalHttpServer {
		fn start(payload: Vec<u8>, mode: ServerMode) -> Self {
			let listener = TcpListener::bind("127.0.0.1:0").unwrap();
			let addr = listener.local_addr().unwrap();
			listener.set_nonblocking(true).unwrap();

			let received_ranges = Arc::new(std::sync::Mutex::new(Vec::new()));
			let ranges_bg = Arc::clone(&received_ranges);
			let stop = Arc::new(AtomicBool::new(false));
			let stop_bg = Arc::clone(&stop);

			let handle = std::thread::spawn(move || {
				while !stop_bg.load(Ordering::Acquire) {
					match listener.accept() {
						Ok((stream, _)) => {
							let _ = stream.set_nonblocking(false);
							handle_test_connection(stream, &payload, &mode, &ranges_bg);
						}
						Err(ref e) if e.kind() == io::ErrorKind::WouldBlock => {
							std::thread::sleep(Duration::from_millis(5));
						}
						Err(_) => break,
					}
				}
			});

			Self {
				base_url: format!("http://127.0.0.1:{}", addr.port()),
				received_ranges,
				stop,
				handle: Some(handle),
			}
		}

		fn url(&self, path: &str) -> String {
			format!("{}{path}", self.base_url)
		}
	}

	impl Drop for LocalHttpServer {
		fn drop(&mut self) {
			self.stop.store(true, Ordering::Release);
			if let Some(h) = self.handle.take() {
				let _ = h.join();
			}
		}
	}

	fn handle_test_connection(
		mut stream: TcpStream,
		payload: &[u8],
		mode: &ServerMode,
		ranges_log: &Arc<std::sync::Mutex<Vec<Option<String>>>>,
	) {
		let mut reader = io::BufReader::new(stream.try_clone().unwrap());
		let mut request_line = String::new();
		if reader.read_line(&mut request_line).is_err() || request_line.is_empty() {
			return;
		}
		let mut range_header: Option<String> = None;
		loop {
			let mut line = String::new();
			if reader.read_line(&mut line).is_err() || line.trim().is_empty() {
				break;
			}
			if let Some((k, v)) = line.split_once(':')
				&& k.trim().eq_ignore_ascii_case("range")
			{
				range_header = Some(v.trim().to_string());
			}
		}
		ranges_log.lock().unwrap().push(range_header.clone());

		if let ServerMode::RedirectTo(target) = mode {
			let resp = format!(
				"HTTP/1.1 302 Found\r\nLocation: {target}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
			);
			let _ = stream.write_all(resp.as_bytes());
			return;
		}

		let total = payload.len();
		let parsed_start = range_header.as_deref().and_then(|r| {
			let rest = r.strip_prefix("bytes=")?;
			let (s, _) = rest.split_once('-')?;
			s.parse::<usize>().ok()
		});

		match mode {
			ServerMode::IgnoreRangeReturn200 => {
				let header = format!(
					"HTTP/1.1 200 OK\r\nContent-Length: {total}\r\nConnection: close\r\n\r\n"
				);
				let _ = stream.write_all(header.as_bytes());
				let _ = stream.write_all(payload);
			}
			ServerMode::DropAfterBytes(limit) => {
				let start = parsed_start.unwrap_or(0);
				if start >= total {
					let resp = format!(
						"HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{total}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
					);
					let _ = stream.write_all(resp.as_bytes());
					return;
				}
				let remain = total - start;
				let header = if parsed_start.is_some() {
					format!(
						"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{}/{total}\r\nContent-Length: {remain}\r\nConnection: close\r\n\r\n",
						total - 1
					)
				} else {
					format!(
						"HTTP/1.1 200 OK\r\nContent-Length: {total}\r\nConnection: close\r\n\r\n"
					)
				};
				let _ = stream.write_all(header.as_bytes());
				let send_len = (*limit).min(remain);
				let _ = stream.write_all(&payload[start..start + send_len]);
				let _ = stream.flush();
			}
			ServerMode::ThrottleChunked { chunk_size, delay } => {
				let start = parsed_start.unwrap_or(0);
				if start >= total {
					let resp = format!(
						"HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{total}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
					);
					let _ = stream.write_all(resp.as_bytes());
					return;
				}
				let remain = total - start;
				let header = if parsed_start.is_some() {
					format!(
						"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{}/{total}\r\nContent-Length: {remain}\r\nConnection: close\r\n\r\n",
						total - 1
					)
				} else {
					format!(
						"HTTP/1.1 200 OK\r\nContent-Length: {total}\r\nConnection: close\r\n\r\n"
					)
				};
				let _ = stream.write_all(header.as_bytes());
				for chunk in payload[start..].chunks(*chunk_size) {
					if stream.write_all(chunk).is_err() {
						break;
					}
					let _ = stream.flush();
					std::thread::sleep(*delay);
				}
			}
			ServerMode::Normal => {
				if let Some(start) = parsed_start {
					if start >= total {
						let resp = format!(
							"HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{total}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
						);
						let _ = stream.write_all(resp.as_bytes());
						return;
					}
					let remain = total - start;
					let header = format!(
						"HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{}/{total}\r\nContent-Length: {remain}\r\nConnection: close\r\n\r\n",
						total - 1
					);
					let _ = stream.write_all(header.as_bytes());
					let _ = stream.write_all(&payload[start..]);
				} else {
					let header = format!(
						"HTTP/1.1 200 OK\r\nContent-Length: {total}\r\nConnection: close\r\n\r\n"
					);
					let _ = stream.write_all(header.as_bytes());
					let _ = stream.write_all(payload);
				}
			}
			ServerMode::RedirectTo(_) => unreachable!(),
		}
	}

	fn make_test_payload(len: usize) -> Vec<u8> {
		(0..len).map(|i| ((i * 31 + 7) % 251) as u8).collect()
	}

	fn resolved_config_in(dir: &Path, profile: &str) -> ResolvedConfig {
		let toml = include_str!("../../../config.toml").replace(
			"active_profile = \"offline_rtx4080\"",
			&format!("active_profile = \"{profile}\""),
		);
		let raw = AppConfig::parse_str(&toml).unwrap();
		ResolvedConfig {
			root_dir: dir.to_path_buf(),
			raw,
		}
	}

	#[test]
	fn fresh_download_promotes_atomically_with_progress_and_no_stray_part() {
		let tmp = TestTempDir::new("fresh");
		let payload = make_test_payload(180_000);
		let server = LocalHttpServer::start(payload.clone(), ServerMode::Normal);
		let agent = build_download_agent();
		let dest = tmp.path().join("models/test/model.bin");
		let cancel = AtomicBool::new(false);
		let mut observed_updates = 0usize;
		let mut last_downloaded = 0u64;
		let mut seen_host = String::new();

		let urls = [server.url("/model.bin")];
		let outcome = download_file_with_mirrors(
			&agent,
			&FileDownloadRequest {
				label: "test-model",
				dest_path: &dest,
				estimated_bytes: payload.len() as u64,
				candidate_urls: &urls,
				retry_backoff_base: Duration::from_millis(10),
			},
			&cancel,
			|sample| {
				observed_updates += 1;
				last_downloaded = sample.file_downloaded;
				seen_host = sample.host.to_string();
			},
		)
		.expect("fresh download must succeed");

		assert_eq!(
			outcome,
			FileDownloadOutcome::Completed {
				final_size: payload.len() as u64,
				resumed_from: 0,
				bytes_transferred: payload.len() as u64,
			}
		);
		assert!(observed_updates >= 2);
		assert_eq!(last_downloaded, payload.len() as u64);
		assert_eq!(seen_host, "127.0.0.1");
		assert_eq!(fs::read(&dest).unwrap(), payload);
		assert!(!part_path_for(&dest).exists(), "stray .part must be gone");
	}

	#[test]
	fn range_resume_206_resumes_from_existing_part_offset() {
		let tmp = TestTempDir::new("resume_206");
		let payload = make_test_payload(200_000);
		let prefix_len = 75_000usize;
		let server = LocalHttpServer::start(payload.clone(), ServerMode::Normal);
		let agent = build_download_agent();
		let dest = tmp.path().join("models/test/resumed.bin");
		fs::create_dir_all(dest.parent().unwrap()).unwrap();
		fs::write(part_path_for(&dest), &payload[..prefix_len]).unwrap();

		let cancel = AtomicBool::new(false);
		let mut max_resumed_from = 0u64;
		let urls = [server.url("/resumed.bin")];
		let outcome = download_file_with_mirrors(
			&agent,
			&FileDownloadRequest {
				label: "resumed-model",
				dest_path: &dest,
				estimated_bytes: payload.len() as u64,
				candidate_urls: &urls,
				retry_backoff_base: Duration::from_millis(10),
			},
			&cancel,
			|sample| {
				max_resumed_from = max_resumed_from.max(sample.resumed_from);
			},
		)
		.expect("206 resume must succeed");

		assert_eq!(
			outcome,
			FileDownloadOutcome::Completed {
				final_size: payload.len() as u64,
				resumed_from: prefix_len as u64,
				bytes_transferred: (payload.len() - prefix_len) as u64,
			}
		);
		assert_eq!(max_resumed_from, prefix_len as u64);
		assert_eq!(fs::read(&dest).unwrap(), payload);
		assert!(!part_path_for(&dest).exists());
		assert_eq!(
			server.received_ranges.lock().unwrap().first().and_then(|r| r.as_deref()),
			Some("bytes=75000-")
		);

		let redirect_dest = tmp.path().join("models/test/resumed_redirect.bin");
		fs::write(part_path_for(&redirect_dest), &payload[..prefix_len]).unwrap();
		let redirector = LocalHttpServer::start(
			Vec::new(),
			ServerMode::RedirectTo(server.url("/resumed.bin")),
		);
		let redir_urls = [redirector.url("/redirect")];
		let redir_out = download_file_with_mirrors(
			&agent,
			&FileDownloadRequest {
				label: "resumed-redirect",
				dest_path: &redirect_dest,
				estimated_bytes: payload.len() as u64,
				candidate_urls: &redir_urls,
				retry_backoff_base: Duration::from_millis(10),
			},
			&cancel,
			|_| {},
		)
		.expect("redirected 206 resume must succeed");
		assert_eq!(
			redir_out,
			FileDownloadOutcome::Completed {
				final_size: payload.len() as u64,
				resumed_from: prefix_len as u64,
				bytes_transferred: (payload.len() - prefix_len) as u64,
			}
		);
		assert_eq!(fs::read(&redirect_dest).unwrap(), payload);
		assert_eq!(
			server.received_ranges.lock().unwrap().last().and_then(|r| r.as_deref()),
			Some("bytes=75000-")
		);
	}

	#[test]
	fn handles_416_already_complete_promotion_and_oversized_restart() {
		let tmp = TestTempDir::new("range_416");
		let payload = make_test_payload(64_000);
		let server = LocalHttpServer::start(payload.clone(), ServerMode::Normal);
		let agent = build_download_agent();
		let cancel = AtomicBool::new(false);

		let dest_complete = tmp.path().join("complete.bin");
		fs::write(part_path_for(&dest_complete), &payload).unwrap();
		let urls = [server.url("/file.bin")];
		let out_a = download_file_with_mirrors(
			&agent,
			&FileDownloadRequest {
				label: "complete",
				dest_path: &dest_complete,
				estimated_bytes: payload.len() as u64,
				candidate_urls: &urls,
				retry_backoff_base: Duration::from_millis(10),
			},
			&cancel,
			|_| {},
		)
		.expect("416 exact-size must promote");
		assert_eq!(
			out_a,
			FileDownloadOutcome::Completed {
				final_size: payload.len() as u64,
				resumed_from: payload.len() as u64,
				bytes_transferred: 0,
			}
		);
		assert_eq!(fs::read(&dest_complete).unwrap(), payload);
		assert!(!part_path_for(&dest_complete).exists());

		let dest_oversized = tmp.path().join("oversized.bin");
		let mut bloated = payload.clone();
		bloated.extend_from_slice(&[0xAA; 1024]);
		fs::write(part_path_for(&dest_oversized), &bloated).unwrap();
		let out_b = download_file_with_mirrors(
			&agent,
			&FileDownloadRequest {
				label: "oversized",
				dest_path: &dest_oversized,
				estimated_bytes: payload.len() as u64,
				candidate_urls: &urls,
				retry_backoff_base: Duration::from_millis(10),
			},
			&cancel,
			|_| {},
		)
		.expect("416 oversized must restart from 0");
		assert_eq!(
			out_b,
			FileDownloadOutcome::Completed {
				final_size: payload.len() as u64,
				resumed_from: 0,
				bytes_transferred: payload.len() as u64,
			}
		);
		assert_eq!(fs::read(&dest_oversized).unwrap(), payload);
		assert!(!part_path_for(&dest_oversized).exists());
	}

	#[test]
	fn falls_back_cleanly_when_server_ignores_range_with_200_ok() {
		let tmp = TestTempDir::new("ignore_range_200");
		let payload = make_test_payload(90_000);
		let server = LocalHttpServer::start(payload.clone(), ServerMode::IgnoreRangeReturn200);
		let agent = build_download_agent();
		let dest = tmp.path().join("fallback200.bin");
		fs::write(part_path_for(&dest), &payload[..20_000]).unwrap();
		let cancel = AtomicBool::new(false);

		let urls = [server.url("/file.bin")];
		let out = download_file_with_mirrors(
			&agent,
			&FileDownloadRequest {
				label: "fallback-200",
				dest_path: &dest,
				estimated_bytes: payload.len() as u64,
				candidate_urls: &urls,
				retry_backoff_base: Duration::from_millis(10),
			},
			&cancel,
			|_| {},
		)
		.expect("200 OK fallback must succeed");

		assert_eq!(
			out,
			FileDownloadOutcome::Completed {
				final_size: payload.len() as u64,
				resumed_from: 0,
				bytes_transferred: payload.len() as u64,
			}
		);
		assert_eq!(fs::read(&dest).unwrap(), payload);
		assert!(!part_path_for(&dest).exists());
	}

	#[test]
	fn mirror_failover_mid_stream_preserves_part_offset() {
		let tmp = TestTempDir::new("failover");
		let payload = make_test_payload(150_000);
		let flaky_mirror =
			LocalHttpServer::start(payload.clone(), ServerMode::DropAfterBytes(30_000));
		let healthy_mirror = LocalHttpServer::start(payload.clone(), ServerMode::Normal);
		let agent = build_download_agent();
		let dest = tmp.path().join("failover.bin");
		let cancel = AtomicBool::new(false);

		let urls = [
			flaky_mirror.url("/file.bin"),
			healthy_mirror.url("/file.bin"),
		];
		let out = download_file_with_mirrors(
			&agent,
			&FileDownloadRequest {
				label: "failover-model",
				dest_path: &dest,
				estimated_bytes: payload.len() as u64,
				candidate_urls: &urls,
				retry_backoff_base: Duration::from_millis(5),
			},
			&cancel,
			|_| {},
		)
		.expect("failover to healthy mirror must complete");

		assert_eq!(fs::read(&dest).unwrap(), payload);
		assert!(!part_path_for(&dest).exists());
		let mirror2_ranges = healthy_mirror.received_ranges.lock().unwrap();
		assert_eq!(
			mirror2_ranges.first().and_then(|r| r.as_deref()),
			Some("bytes=90000-"),
			"mirror 2 must resume from exact .part offset accumulated by mirror 1"
		);
		match out {
			FileDownloadOutcome::Completed {
				final_size,
				resumed_from,
				..
			} => {
				assert_eq!(final_size, payload.len() as u64);
				assert_eq!(resumed_from, 90_000);
			}
			other => panic!("expected Completed, got {other:?}"),
		}
	}

	#[test]
	fn pause_preserves_part_and_subsequent_resume_completes() {
		let tmp = TestTempDir::new("pause_resume");
		let payload = make_test_payload(256_000);
		let server = LocalHttpServer::start(
			payload.clone(),
			ServerMode::ThrottleChunked {
				chunk_size: 16_384,
				delay: Duration::from_millis(12),
			},
		);
		let agent = build_download_agent();
		let dest = tmp.path().join("pausable.bin");
		let cancel = Arc::new(AtomicBool::new(false));
		let cancel_trigger = Arc::clone(&cancel);

		let urls = [server.url("/pausable.bin")];
		let first = download_file_with_mirrors(
			&agent,
			&FileDownloadRequest {
				label: "pausable",
				dest_path: &dest,
				estimated_bytes: payload.len() as u64,
				candidate_urls: &urls,
				retry_backoff_base: Duration::from_millis(10),
			},
			&cancel,
			|sample| {
				if sample.file_downloaded >= 32_768 {
					cancel_trigger.store(true, Ordering::Release);
				}
			},
		)
		.expect("pause must return Ok(Paused)");

		assert!(matches!(first, FileDownloadOutcome::Paused { .. }));
		assert!(!dest.exists(), "paused file must not be promoted");
		let saved_part_len = file_size_if_nonempty(&part_path_for(&dest))
			.expect("paused download must keep .part on disk");
		assert!(saved_part_len >= 32_768 && saved_part_len < payload.len() as u64);

		cancel.store(false, Ordering::Release);
		let second = download_file_with_mirrors(
			&agent,
			&FileDownloadRequest {
				label: "pausable",
				dest_path: &dest,
				estimated_bytes: payload.len() as u64,
				candidate_urls: &urls,
				retry_backoff_base: Duration::from_millis(10),
			},
			&cancel,
			|_| {},
		)
		.expect("resume after pause must complete");

		assert_eq!(
			second,
			FileDownloadOutcome::Completed {
				final_size: payload.len() as u64,
				resumed_from: saved_part_len,
				bytes_transferred: payload.len() as u64 - saved_part_len,
			}
		);
		assert_eq!(fs::read(&dest).unwrap(), payload);
		assert!(!part_path_for(&dest).exists());
	}

	#[test]
	fn filtered_zip_extraction_extracts_ffmpeg_and_skips_ffprobe_and_zip_slip() {
		let tmp = TestTempDir::new("zip_extract");
		let zip_path = tmp.path().join("ffmpeg.zip");
		let dest_dir = tmp.path().join("runtime/bin");

		{
			let file = File::create(&zip_path).unwrap();
			let mut writer = zip::ZipWriter::new(file);
			let opts = zip::write::SimpleFileOptions::default();

			writer
				.start_file("ffmpeg-master-latest-win64-gpl/bin/ffmpeg.exe", opts)
				.unwrap();
			writer.write_all(b"MZ-FAKE-FFMPEG-BINARY").unwrap();

			writer
				.start_file("ffmpeg-master-latest-win64-gpl/bin/ffprobe.exe", opts)
				.unwrap();
			writer.write_all(b"MZ-SHOULD-BE-SKIPPED").unwrap();

			writer.start_file("../../evil/ffmpeg.exe", opts).unwrap();
			writer.write_all(b"EVIL-ZIP-SLIP").unwrap();

			writer.start_file("/abs/path/ffmpeg.exe", opts).unwrap();
			writer.write_all(b"EVIL-ABS-PATH").unwrap();

			writer.finish().unwrap();
		}

		let required = vec![dest_dir.join("ffmpeg.exe")];
		let extracted = extract_filtered_zip(
			&zip_path,
			&dest_dir,
			FFMPEG_EXTRACT_RULES,
			&required,
			"FFmpeg Test",
		)
		.expect("filtered zip extraction must succeed");

		assert_eq!(extracted, vec![dest_dir.join("ffmpeg.exe")]);
		assert_eq!(
			fs::read(dest_dir.join("ffmpeg.exe")).unwrap(),
			b"MZ-FAKE-FFMPEG-BINARY"
		);
		assert!(
			!dest_dir.join("ffprobe.exe").exists(),
			"ffprobe.exe must never be extracted"
		);
		assert!(
			!tmp.path().join("evil").exists(),
			"zip-slip target must never be created"
		);
	}

	#[test]
	fn inspect_bootstrap_inventory_handles_empty_mock_dev_and_partial_files() {
		let tmp = TestTempDir::new("inventory");

		let offline_cfg = resolved_config_in(tmp.path(), "offline_rtx4080");
		let empty_inv = inspect_bootstrap_inventory(&offline_cfg);
		assert!(!empty_inv.is_mock_profile);
		assert!(empty_inv.needs_core_setup);
		assert_eq!(empty_inv.core_installed_bytes, 0);
		assert_eq!(empty_inv.core_partial_bytes, 0);
		assert!(empty_inv
			.groups
			.iter()
			.all(|g| g.state == AssetInstallState::Missing));

		let mock_cfg = resolved_config_in(tmp.path(), "mock_dev");
		let mock_inv = inspect_bootstrap_inventory(&mock_cfg);
		assert!(mock_inv.is_mock_profile);
		assert!(!mock_inv.needs_core_setup);

		let swift_dest = offline_cfg.resolve_rel("models/prosody/swiftf0.onnx");
		fs::create_dir_all(swift_dest.parent().unwrap()).unwrap();
		fs::write(&swift_dest, vec![1u8; 2048]).unwrap();

		let llm_part = part_path_for(&offline_cfg.resolve_rel("models/llm/gemma-4-12B-it-Q4_0.gguf"));
		fs::create_dir_all(llm_part.parent().unwrap()).unwrap();
		fs::write(&llm_part, vec![2u8; 4096]).unwrap();

		let partial_inv = inspect_bootstrap_inventory(&offline_cfg);
		assert!(partial_inv.needs_core_setup);
		let swift = partial_inv
			.groups
			.iter()
			.find(|g| g.id == GROUP_MODEL_SWIFTF0)
			.unwrap();
		assert_eq!(swift.state, AssetInstallState::Installed);
		assert_eq!(swift.installed_bytes, 2048);

		let llm = partial_inv
			.groups
			.iter()
			.find(|g| g.id == GROUP_MODEL_LLM)
			.unwrap();
		assert_eq!(llm.state, AssetInstallState::Partial);
		assert_eq!(llm.partial_bytes, 4096);
		assert_eq!(partial_inv.core_partial_bytes, 4096);
	}

	#[test]
	fn human_formatters_and_content_range_parser() {
		assert_eq!(format_bytes_human(0), "0 KB");
		assert_eq!(format_bytes_human(512), "1 KB");
		assert_eq!(format_bytes_human(2_097_152), "2.0 MB");
		assert_eq!(format_bytes_human(1_073_741_824), "1.00 GB");

		assert_eq!(format_eta_human(45), "45s");
		assert_eq!(format_eta_human(125), "2m 05s");
		assert_eq!(format_eta_human(3720), "1h 2m");

		assert_eq!(
			parse_content_range("bytes 100-199/200"),
			Some(ParsedContentRange::Range {
				start: 100,
				end: 199,
				total: Some(200)
			})
		);
		assert_eq!(
			parse_content_range("bytes */1024"),
			Some(ParsedContentRange::Unsatisfied { total: Some(1024) })
		);
		assert_eq!(parse_content_range("bytes 200-100/300"), None);
	}
}
