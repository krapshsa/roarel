use crate::ProviderError;
use crate::assets::{COHERE_REQUIRED_FILES, KOKORO_REQUIRED_FILES};
use crate::cohere_asr::CohereTranscribeAsr;
use crate::g2p_en::EnglishLexicon;
use crate::kokoro_tts::KokoroOnnxTts;
use crate::llama_server::{LlamaServerConfig, LlamaServerGuard, LlamaServerLlm};
use crate::llama_tts::{LlamaServerTts, SpeakerRef};
use crate::mms_pronunciation::MmsPronunciationScorer;
use crate::mock::{
	MockAsr, MockLlm, MockTts, MockVad, SilenceGraceTurnDetector, StubPitchProvider,
	StubPronunciationProvider,
};
use crate::ort_init::init_ort_from_dll;
use crate::silero_vad::SileroVadOnnx;
use crate::smart_turn::SmartTurnV3Detector;
use crate::swift_f0::SwiftF0Pitch;
use crate::traits::{
	AsrProvider, LlmProvider, PitchProvider, PronunciationProvider, TtsProvider,
	TurnDetectorProvider, VadProvider,
};
use roarel_domain::config::{ResolvedConfig, TargetAccent};
use roarel_domain::models::LearnerProfile;
use std::path::Path;
use std::sync::{Arc, Mutex};
use tracing::warn;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledAssetInfo {
	pub role: String,
	pub name: String,
	pub accelerator: String,
	pub size_bytes: u64,
	pub installed: bool,
}

impl InstalledAssetInfo {
	pub fn format_size(&self) -> String {
		if !self.installed {
			return "—".to_string();
		}
		if self.size_bytes >= 1_073_741_824 {
			format!("{:.2} GB", self.size_bytes as f64 / 1_073_741_824.0)
		} else if self.size_bytes >= 1_048_576 {
			format!("{:.1} MB", self.size_bytes as f64 / 1_048_576.0)
		} else {
			format!("{} KB", (self.size_bytes / 1024).max(1))
		}
	}
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledRuntimeInfo {
	pub profile_name: String,
	pub accelerators: Vec<InstalledAssetInfo>,
	pub models: Vec<InstalledAssetInfo>,
	pub total_models_bytes: u64,
	pub active_summary: String,
}

impl InstalledRuntimeInfo {
	pub fn format_total_models_size(&self) -> String {
		format!(
			"{:.2} GB",
			self.total_models_bytes as f64 / 1_073_741_824.0
		)
	}
}

fn path_size_bytes(path: &Path) -> (bool, u64) {
	let Ok(meta) = std::fs::metadata(path) else {
		return (false, 0);
	};
	if meta.is_file() {
		return (true, meta.len());
	}
	if meta.is_dir() {
		let mut sum = 0u64;
		let mut stack = vec![path.to_path_buf()];
		while let Some(dir) = stack.pop() {
			if let Ok(entries) = std::fs::read_dir(&dir) {
				for entry in entries.flatten() {
					let p = entry.path();
					if let Ok(m) = entry.metadata() {
						if m.is_file() {
							sum += m.len();
						} else if m.is_dir() {
							stack.push(p);
						}
					}
				}
			}
		}
		return (sum > 0, sum);
	}
	(false, 0)
}

fn file_size_nonempty(path: &Path) -> (bool, u64) {
	let Ok(meta) = std::fs::metadata(path) else {
		return (false, 0);
	};
	if meta.is_file() && meta.len() > 0 {
		(true, meta.len())
	} else {
		(false, 0)
	}
}

fn check_required_dir_files(dir: &Path, required: &[&str]) -> (bool, u64) {
	let mut all_ok = !required.is_empty();
	let mut total = 0u64;
	for rel in required {
		let (ok, sz) = file_size_nonempty(&dir.join(rel));
		if ok {
			total += sz;
		} else {
			all_ok = false;
		}
	}
	(all_ok, total)
}

fn check_required_rel_paths(cfg: &ResolvedConfig, rel_paths: &[Option<&str>]) -> (bool, u64) {
	let mut all_ok = false;
	let mut total = 0u64;
	let mut checked = 0usize;
	for rel in rel_paths.iter().flatten() {
		if rel.trim().is_empty() {
			continue;
		}
		checked += 1;
		let (ok, sz) = path_size_bytes(&cfg.resolve_rel(rel));
		if ok {
			all_ok = if checked == 1 { true } else { all_ok };
			total += sz;
		} else {
			all_ok = false;
		}
	}
	(checked > 0 && all_ok, total)
}

fn filename_stem(rel: &str) -> String {
	Path::new(rel)
		.file_name()
		.and_then(|s| s.to_str())
		.unwrap_or(rel)
		.to_string()
}

pub fn inspect_installed_runtime(cfg: &ResolvedConfig) -> InstalledRuntimeInfo {
	let profile = cfg.active_profile();
	let bin_dir = cfg
		.llama_server_path()
		.parent()
		.map(Path::to_path_buf)
		.unwrap_or_else(|| cfg.resolve_rel("runtime/bin"));

	let vulkan_dll = bin_dir.join("ggml-vulkan.dll");
	let cuda_dll = bin_dir.join("ggml-cuda.dll");
	let (vk_ok, vk_sz) = path_size_bytes(&vulkan_dll);
	let (cu_ok, cu_sz) = path_size_bytes(&cuda_dll);
	let (srv_ok, srv_sz) = path_size_bytes(&cfg.llama_server_path());
	let (mtmd_ok, mtmd_sz) = path_size_bytes(&bin_dir.join("mtmd.dll"));
	let (ort_ok, ort_sz) = path_size_bytes(&cfg.onnxruntime_dll_path());
	let (ff_ok, ff_sz) = path_size_bytes(&cfg.ffmpeg_path());

	let gpu_dev = profile
		.llm_device
		.as_deref()
		.filter(|s| !s.trim().is_empty())
		.unwrap_or("GPU");

	let gpu_accel = if vk_ok {
		InstalledAssetInfo {
			role: "GPU Acceleration".into(),
			name: format!("llama.cpp Vulkan ({gpu_dev} · ggml-vulkan.dll + mtmd.dll)"),
			accelerator: format!("Vulkan ({gpu_dev})"),
			size_bytes: vk_sz + srv_sz + mtmd_sz,
			installed: srv_ok && vk_ok && mtmd_ok,
		}
	} else if cu_ok {
		InstalledAssetInfo {
			role: "GPU Acceleration".into(),
			name: "llama.cpp CUDA (ggml-cuda.dll)".into(),
			accelerator: "CUDA".into(),
			size_bytes: cu_sz + srv_sz + mtmd_sz,
			installed: srv_ok && cu_ok && mtmd_ok,
		}
	} else {
		InstalledAssetInfo {
			role: "GPU Acceleration".into(),
			name: "llama-server.exe (Missing ggml-vulkan.dll)".into(),
			accelerator: "Not Installed".into(),
			size_bytes: srv_sz,
			installed: false,
		}
	};

	let accelerators = vec![
		gpu_accel,
		InstalledAssetInfo {
			role: "CPU Speech Runtime".into(),
			name: "ONNX Runtime (onnxruntime.dll)".into(),
			accelerator: "CPU Multi-Thread".into(),
			size_bytes: ort_sz,
			installed: ort_ok,
		},
		InstalledAssetInfo {
			role: "Echo Cancellation".into(),
			name: "WebRTC AEC3 + Sinc Resampler (Built-in Rust)".into(),
			accelerator: "CPU Native".into(),
			size_bytes: 0,
			installed: true,
		},
		InstalledAssetInfo {
			role: "Optional · Media Toolkit".into(),
			name: "FFmpeg (Portable · Non-WAV Media)".into(),
			accelerator: if ff_ok {
				"CPU".into()
			} else {
				"Optional".into()
			},
			size_bytes: ff_sz,
			installed: ff_ok,
		},
	];

	let mut models = Vec::new();
	let build_model = |role: &str, rel_paths: &[Option<&str>], label: String, accel: String| {
		let (installed, total) = check_required_rel_paths(cfg, rel_paths);
		InstalledAssetInfo {
			role: role.to_string(),
			name: label,
			accelerator: accel,
			size_bytes: total,
			installed,
		}
	};

	if profile.llm_backend == "llama_server_local" {
		let llm_name = profile
			.llm_model_path
			.as_deref()
			.map(filename_stem)
			.unwrap_or_else(|| "LLM GGUF".into());
		let label = if profile.llm_mmproj_path.is_some() {
			format!("{llm_name} + Audio mmproj")
		} else {
			llm_name
		};
		let accel = if profile.llm_native_audio_input {
			format!("{gpu_dev} (LLM) + CPU (Audio mmproj)")
		} else {
			gpu_dev.to_string()
		};
		models.push(build_model(
			"LLM Brain & Coach",
			&[
				profile.llm_model_path.as_deref(),
				profile.llm_mmproj_path.as_deref(),
			],
			label,
			accel,
		));
	}

	if profile.tts_backend == "llama_server_tts"
		|| profile
			.tts_server_model_path
			.as_deref()
			.is_some_and(|s| !s.trim().is_empty())
	{
		let tts_name = profile
			.tts_server_model_path
			.as_deref()
			.map(filename_stem)
			.unwrap_or_else(|| "Qwen3-TTS GGUF".into());
		let tts_dev = profile
			.tts_server_device
			.as_deref()
			.or(profile.llm_device.as_deref())
			.unwrap_or("Vulkan0");
		let (installed, size_bytes) = check_required_rel_paths(
			cfg,
			&[
				profile.tts_server_model_path.as_deref(),
				profile.tts_server_mmproj_path.as_deref(),
			],
		);
		models.push(InstalledAssetInfo {
			role: if installed {
				"Conversational TTS".into()
			} else {
				"Optional · Conversational TTS".into()
			},
			name: format!("{tts_name} + Codec mmproj"),
			accelerator: if installed {
				format!("{tts_dev} (Streaming ICL)")
			} else {
				"Optional · Fallback: Kokoro".into()
			},
			size_bytes,
			installed,
		});
	}

	if let Some(kokoro_rel) = profile.tts_model_path.as_deref() {
		let (installed, size_bytes) =
			check_required_dir_files(&cfg.resolve_rel(kokoro_rel), KOKORO_REQUIRED_FILES);
		models.push(InstalledAssetInfo {
			role: if profile.tts_backend == "llama_server_tts" {
				"Word & Drill TTS".into()
			} else {
				"Primary TTS".into()
			},
			name: "Kokoro-82M FP16 ONNX + 6 Voices".into(),
			accelerator: "ONNX CPU".into(),
			size_bytes,
			installed,
		});
	}

	if profile.asr_backend != "mock" {
		let (installed, size_bytes) = profile
			.asr_model_path
			.as_deref()
			.map(|rel| check_required_dir_files(&cfg.resolve_rel(rel), COHERE_REQUIRED_FILES))
			.unwrap_or((false, 0));
		models.push(InstalledAssetInfo {
			role: "Speech Recognition (ASR)".into(),
			name: "Cohere Transcribe 2.0 Nano ONNX".into(),
			accelerator: "ONNX CPU".into(),
			size_bytes,
			installed,
		});
	}

	if profile.aligner_backend != "stub" {
		models.push(build_model(
			"Pronunciation & GOP",
			&[
				profile.aligner_model_path.as_deref(),
				profile.gop_model_path.as_deref(),
				profile.cmudict_path.as_deref(),
			],
			"Meta MMS-300M FA INT8 + CMUdict".into(),
			"ONNX CPU".into(),
		));
	}

	if profile.pitch_backend != "stub" {
		models.push(build_model(
			"Pitch & Intonation",
			&[profile.pitch_model_path.as_deref()],
			"SwiftF0 ONNX".into(),
			"ONNX CPU".into(),
		));
	}

	if profile.vad_backend != "mock" {
		models.push(build_model(
			"Voice Activity (VAD)",
			&[profile.vad_model_path.as_deref()],
			"Silero VAD v5 ONNX".into(),
			"ONNX CPU".into(),
		));
	}

	if profile.turn_detector_backend != "silence_grace" {
		models.push(build_model(
			"End-of-Turn Detector",
			&[profile.turn_detector_model_path.as_deref()],
			"Smart Turn v3.2 ONNX".into(),
			"ONNX CPU".into(),
		));
	}

	let total_models_bytes: u64 = models.iter().map(|m| m.size_bytes).sum();
	let installed_count = models.iter().filter(|m| m.installed).count();
	let accel_tag = if vk_ok {
		format!("Vulkan ({gpu_dev})")
	} else if cu_ok {
		"CUDA".to_string()
	} else {
		"CPU".to_string()
	};
	let active_summary = if cfg.raw.active_profile == "mock_dev" {
		"mock_dev (No local models)".to_string()
	} else {
		format!(
			"{accel_tag} · {installed_count}/{} models ({:.1} GB)",
			models.len(),
			total_models_bytes as f64 / 1_073_741_824.0
		)
	};

	InstalledRuntimeInfo {
		profile_name: cfg.raw.active_profile.clone(),
		accelerators,
		models,
		total_models_bytes,
		active_summary,
	}
}

pub struct ProviderBundle {
	pub vad: Arc<Mutex<dyn VadProvider>>,
	pub turn_detector: Arc<dyn TurnDetectorProvider>,
	pub asr: Arc<dyn AsrProvider>,
	pub llm: Arc<dyn LlmProvider>,
	pub tts: Arc<dyn TtsProvider>,
	pub word_tts: Arc<dyn TtsProvider>,
	pub pitch: Arc<dyn PitchProvider>,
	pub pronunciation: Arc<dyn PronunciationProvider>,
	pub lexicon: Arc<EnglishLexicon>,
	pub llama_guard: Option<LlamaServerGuard>,
	pub tts_guard: Mutex<Option<LlamaServerGuard>>,
}

impl ProviderBundle {
	pub fn tts_base_url(&self) -> Option<String> {
		self.tts_guard
			.lock()
			.ok()
			.and_then(|g| g.as_ref().map(|s| s.base_url().to_string()))
	}

	pub fn shutdown_tts_server(&self) {
		self.tts.disable_primary();
		if let Ok(mut guard) = self.tts_guard.lock() {
			guard.take();
		}
	}

	pub fn build_from_config(cfg: &ResolvedConfig) -> Result<Self, ProviderError> {
		let profile = cfg.active_profile();

		let (llm, llama_guard): (Arc<dyn LlmProvider>, Option<LlamaServerGuard>) =
			match profile.llm_backend.as_str() {
				"mock" => (Arc::new(MockLlm), None),
				"llama_server_local" => {
					let model_rel = profile.llm_model_path.as_deref().ok_or_else(|| {
						ProviderError::MissingAsset {
							path: "llm_model_path".into(),
							hint: "Set llm_model_path in config.toml".into(),
						}
					})?;
					let mmproj_path = profile
						.llm_mmproj_path
						.as_deref()
						.filter(|s| !s.trim().is_empty())
						.map(|rel| cfg.resolve_rel(rel));
					let server_cfg = LlamaServerConfig {
						bin_path: cfg.llama_server_path(),
						model_path: cfg.resolve_rel(model_rel),
						mmproj_path: mmproj_path.clone(),
						no_mmproj_offload: mmproj_path.is_some(),
						device: profile.llm_device.clone(),
						host: profile.llm_host.clone(),
						port: profile.llm_port,
						ctx_size: profile.llm_ctx_size,
						gpu_layers: profile.llm_gpu_layers,
						kv_cache_quant: profile.llm_kv_cache_quant.clone(),
						parallel_slots: profile.llm_parallel_slots,
						flash_attn: true,
						cache_reuse: Some(256),
						tts_lang: None,
					};
					let guard = LlamaServerGuard::spawn(&server_cfg)?;
					let native_audio = profile.llm_native_audio_input && mmproj_path.is_some();
					let llm = Arc::new(
						LlamaServerLlm::new(guard.base_url()).with_native_audio(native_audio),
					);
					(llm, Some(guard))
				}
				other => {
					return Err(ProviderError::Runtime(format!(
						"unsupported llm_backend '{other}'"
					)));
				}
			};

		let mut early_tts_guard: Option<LlamaServerGuard> = None;
		if profile.tts_backend == "llama_server_tts" {
			let tts_model_path = profile
				.tts_server_model_path
				.as_deref()
				.map(|rel| cfg.resolve_rel(rel));
			let tts_mmproj_path = profile
				.tts_server_mmproj_path
				.as_deref()
				.filter(|s| !s.trim().is_empty())
				.map(|rel| cfg.resolve_rel(rel));
			if let Some(model_path) = tts_model_path.filter(|p| p.exists()) {
				let tts_cfg = LlamaServerConfig {
					bin_path: cfg.llama_server_path(),
					model_path,
					mmproj_path: tts_mmproj_path,
					no_mmproj_offload: false,
					device: profile
						.tts_server_device
						.clone()
						.or_else(|| profile.llm_device.clone()),
					host: profile.llm_host.clone(),
					port: profile.tts_server_port,
					ctx_size: 2048,
					gpu_layers: profile.llm_gpu_layers,
					kv_cache_quant: String::new(),
					parallel_slots: Some(1),
					flash_attn: false,
					cache_reuse: None,
					tts_lang: Some("en".to_string()),
				};
				match LlamaServerGuard::spawn(&tts_cfg) {
					Ok(guard) => {
						early_tts_guard = Some(guard);
					}
					Err(err) => {
						warn!(
							error = %err,
							"failed to spawn llama-server TTS; will fall back to Kokoro ONNX"
						);
					}
				}
			}
		}

		let needs_ort = profile.asr_backend != "mock"
			|| profile.tts_backend != "mock"
			|| profile.aligner_backend != "stub"
			|| profile.pitch_backend != "stub"
			|| profile.turn_detector_backend == "smart_turn_v3_onnx"
			|| profile.vad_backend == "silero_vad_v5_onnx";

		let ort_env = if needs_ort {
			Some(init_ort_from_dll(&cfg.onnxruntime_dll_path())?)
		} else {
			None
		};

		let lexicon = if let Some(rel) = &profile.cmudict_path {
			let p = cfg.resolve_rel(rel);
			if p.exists() {
				Arc::new(EnglishLexicon::load_cmudict(&p)?)
			} else {
				Arc::new(EnglishLexicon::default())
			}
		} else {
			Arc::new(EnglishLexicon::default())
		};

		let asr: Arc<dyn AsrProvider> = match profile.asr_backend.as_str() {
			"mock" => Arc::new(MockAsr),
			"cohere_transcribe_2_nano_onnx" => {
				let rel = profile
					.asr_model_path
					.as_deref()
					.unwrap_or("models/asr/cohere-transcribe-2.0-nano");
				let env = ort_env.clone().expect("ort env initialized");
				Arc::new(CohereTranscribeAsr::load(&cfg.resolve_rel(rel), env, 8)?)
			}
			other => {
				return Err(ProviderError::Runtime(format!(
					"unsupported asr_backend '{other}'"
				)));
			}
		};

		let (tts, word_tts, tts_guard): (
			Arc<dyn TtsProvider>,
			Arc<dyn TtsProvider>,
			Option<LlamaServerGuard>,
		) = match profile.tts_backend.as_str() {
			"mock" => {
				let mock: Arc<dyn TtsProvider> = Arc::new(MockTts);
				(Arc::clone(&mock), mock, None)
			}
			"kokoro_onnx" => {
				let rel = profile
					.tts_model_path
					.as_deref()
					.unwrap_or("models/tts/kokoro");
				let env = ort_env.clone().expect("ort env initialized");
				let kokoro: Arc<dyn TtsProvider> = Arc::new(KokoroOnnxTts::load(
					&cfg.resolve_rel(rel),
					Arc::clone(&lexicon),
					env,
					4,
				)?);
				(Arc::clone(&kokoro), kokoro, None)
			}
			"llama_server_tts" => {
				let kokoro_concrete: Option<Arc<KokoroOnnxTts>> =
					if let Some(rel) = profile.tts_model_path.as_deref() {
						let dir = cfg.resolve_rel(rel);
						if dir.exists()
							&& let Some(env) = ort_env.clone()
						{
							KokoroOnnxTts::load(&dir, Arc::clone(&lexicon), env, 4)
								.ok()
								.map(Arc::new)
						} else {
							None
						}
					} else {
						None
					};
				let kokoro_fallback: Option<Arc<dyn TtsProvider>> = kokoro_concrete
					.as_ref()
					.map(|k| Arc::clone(k) as Arc<dyn TtsProvider>);

				if let Some(guard) = early_tts_guard {
					let load_or_bootstrap_speaker =
						|rel_opt: Option<&str>,
						 text_opt: Option<&String>,
						 accent: TargetAccent,
						 voice_id: &str|
						 -> Option<SpeakerRef> {
							let rel = rel_opt?.trim();
							if rel.is_empty() {
								return None;
							}
							let path = cfg.resolve_rel(rel);
							if !path.exists()
								&& let (Some(kokoro), Some(ref_text)) =
									(kokoro_concrete.as_ref(), text_opt)
							{
								let ref_prof = LearnerProfile {
									target_accent: accent,
									voice_id: Some(voice_id.to_string()),
									..Default::default()
								};
								if let Err(err) =
									kokoro.synthesize_to_wav_file_sync(ref_text, &ref_prof, &path)
								{
									warn!(
										path = %path.display(),
										error = %err,
										"failed to bootstrap Qwen3-TTS speaker reference WAV"
									);
								}
							}
							match SpeakerRef::load_wav(&path, text_opt.cloned()) {
								Ok(spk) => Some(spk),
								Err(err) => {
									warn!(
										path = %path.display(),
										error = %err,
										"failed to load Qwen3-TTS speaker reference WAV"
									);
									None
								}
							}
						};
					let spk_us = load_or_bootstrap_speaker(
						profile.tts_speaker_us_wav.as_deref(),
						profile.tts_speaker_us_text.as_ref(),
						TargetAccent::GeneralAmerican,
						"af_heart",
					);
					let spk_uk = load_or_bootstrap_speaker(
						profile.tts_speaker_uk_wav.as_deref(),
						profile.tts_speaker_uk_text.as_ref(),
						TargetAccent::BritishRp,
						"bf_emma",
					);
					let primary: Arc<dyn TtsProvider> = Arc::new(LlamaServerTts::new(
						guard.base_url(),
						cfg.root_dir.clone(),
						spk_us,
						spk_uk,
						kokoro_fallback.clone(),
					));
					let word = kokoro_fallback.unwrap_or_else(|| Arc::clone(&primary));
					(primary, word, Some(guard))
				} else if let Some(fb) = kokoro_fallback {
					warn!("llama-server TTS unavailable; falling back to Kokoro ONNX");
					(Arc::clone(&fb), fb, None)
				} else {
					return Err(ProviderError::MissingAsset {
						path: profile
							.tts_server_model_path
							.clone()
							.unwrap_or_else(|| "tts_server_model_path".into()),
						hint: "Run scripts/fetch-models.ps1 to download Qwen3-TTS or Kokoro weights."
							.into(),
					});
				}
			}
			other => {
				return Err(ProviderError::Runtime(format!(
					"unsupported tts_backend '{other}'"
				)));
			}
		};

		let pronunciation: Arc<dyn PronunciationProvider> = match profile.aligner_backend.as_str() {
			"stub" => Arc::new(StubPronunciationProvider),
			"mms_300m_fa_onnx" => {
				let model_rel = profile
					.aligner_model_path
					.as_deref()
					.unwrap_or("models/pronunciation/mms-300m-fa-int8.onnx");
				let vocab_rel = profile
					.gop_model_path
					.as_deref()
					.unwrap_or("models/pronunciation/mms-vocab.json");
				let env = ort_env.clone().expect("ort env initialized");
				Arc::new(MmsPronunciationScorer::load(
					&cfg.resolve_rel(model_rel),
					&cfg.resolve_rel(vocab_rel),
					Arc::clone(&lexicon),
					env,
					4,
				)?)
			}
			other => {
				return Err(ProviderError::Runtime(format!(
					"unsupported aligner_backend '{other}'"
				)));
			}
		};

		let pitch: Arc<dyn PitchProvider> = match profile.pitch_backend.as_str() {
			"stub" => Arc::new(StubPitchProvider),
			"swiftf0_onnx" => {
				let rel = profile
					.pitch_model_path
					.as_deref()
					.unwrap_or("models/prosody/swiftf0.onnx");
				let env = ort_env.clone().expect("ort env initialized");
				Arc::new(SwiftF0Pitch::load(&cfg.resolve_rel(rel), env)?)
			}
			other => {
				return Err(ProviderError::Runtime(format!(
					"unsupported pitch_backend '{other}'"
				)));
			}
		};

		let turn_detector: Arc<dyn TurnDetectorProvider> =
			match profile.turn_detector_backend.as_str() {
				"silence_grace" => Arc::new(SilenceGraceTurnDetector),
				"smart_turn_v3_onnx" => {
					let rel = profile
						.turn_detector_model_path
						.as_deref()
						.unwrap_or("models/vad/smart-turn-v3.2-cpu.onnx");
					let env = ort_env.clone().expect("ort env initialized");
					Arc::new(SmartTurnV3Detector::load(&cfg.resolve_rel(rel), env)?)
				}
				other => {
					return Err(ProviderError::Runtime(format!(
						"unsupported turn_detector_backend '{other}'"
					)));
				}
			};

		let vad: Arc<Mutex<dyn VadProvider>> = match profile.vad_backend.as_str() {
			"mock" | "energy_aec3" => Arc::new(Mutex::new(MockVad::default())),
			"silero_vad_v5_onnx" => {
				let rel = profile
					.vad_model_path
					.as_deref()
					.unwrap_or("models/vad/silero_vad.onnx");
				let env = ort_env.expect("ort env initialized");
				Arc::new(Mutex::new(SileroVadOnnx::load(&cfg.resolve_rel(rel), env)?))
			}
			other => {
				return Err(ProviderError::Runtime(format!(
					"unsupported vad_backend '{other}'"
				)));
			}
		};

		Ok(Self {
			vad,
			turn_detector,
			asr,
			llm,
			tts,
			word_tts,
			pitch,
			pronunciation,
			lexicon,
			llama_guard,
			tts_guard: Mutex::new(tts_guard),
		})
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use roarel_domain::config::AppConfig;
	use std::path::PathBuf;

	#[test]
	fn inspects_repo_runtime_and_models_cleanly() {
		let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
			.join("..")
			.join("..");
		let cfg = AppConfig::load_from_file(&root.join("config.toml")).unwrap();
		let info = inspect_installed_runtime(&cfg);
		assert_eq!(info.profile_name, "offline_rtx4080");
		assert_eq!(info.accelerators.len(), 4);
		assert!(info.models.len() >= 7);
		assert!(!info.active_summary.is_empty());
		let ffmpeg = info
			.accelerators
			.iter()
			.find(|a| a.role == "Optional · Media Toolkit")
			.expect("FFmpeg must be listed as Optional · Media Toolkit");
		assert!(!ffmpeg.name.to_ascii_lowercase().contains("ffprobe"));
	}

	#[test]
	fn checks_all_required_files_for_cohere_and_kokoro_and_marks_missing_qwen3_optional() {
		let dir = std::env::temp_dir().join(format!(
			"roarel_registry_strict_{}",
			std::process::id()
		));
		let _ = std::fs::remove_dir_all(&dir);
		std::fs::create_dir_all(&dir).unwrap();

		let raw = AppConfig::parse_str(include_str!("../../../config.toml")).unwrap();
		let cfg = ResolvedConfig {
			root_dir: dir.clone(),
			raw,
		};

		// Populate only partial Cohere (1 of 6 files) and partial Kokoro (model without voices).
		let cohere_dir = cfg.resolve_rel("models/asr/cohere-transcribe-2.0-nano");
		std::fs::create_dir_all(&cohere_dir).unwrap();
		std::fs::write(cohere_dir.join("tokenizer.json"), b"{}").unwrap();

		let kokoro_dir = cfg.resolve_rel("models/tts/kokoro");
		std::fs::create_dir_all(&kokoro_dir).unwrap();
		std::fs::write(kokoro_dir.join("model_fp16.onnx"), b"onnx").unwrap();

		let partial = inspect_installed_runtime(&cfg);
		let cohere = partial
			.models
			.iter()
			.find(|m| m.role == "Speech Recognition (ASR)")
			.unwrap();
		assert!(!cohere.installed, "partial Cohere dir must not count as installed");

		let kokoro = partial
			.models
			.iter()
			.find(|m| m.name.contains("Kokoro"))
			.unwrap();
		assert!(!kokoro.installed, "Kokoro without voices must not count as installed");

		let qwen = partial
			.models
			.iter()
			.find(|m| m.name.contains("Qwen3-TTS"))
			.expect("Qwen3-TTS must remain visible when configured");
		assert!(!qwen.installed);
		assert!(qwen.role.contains("Optional"));

		// Now populate all required Cohere and Kokoro files.
		for rel in COHERE_REQUIRED_FILES {
			let p = cohere_dir.join(rel);
			std::fs::create_dir_all(p.parent().unwrap()).unwrap();
			std::fs::write(&p, b"data").unwrap();
		}
		for rel in KOKORO_REQUIRED_FILES {
			let p = kokoro_dir.join(rel);
			std::fs::create_dir_all(p.parent().unwrap()).unwrap();
			std::fs::write(&p, b"data").unwrap();
		}

		let complete = inspect_installed_runtime(&cfg);
		assert!(complete
			.models
			.iter()
			.find(|m| m.role == "Speech Recognition (ASR)")
			.unwrap()
			.installed);
		assert!(complete
			.models
			.iter()
			.find(|m| m.name.contains("Kokoro"))
			.unwrap()
			.installed);

		let _ = std::fs::remove_dir_all(&dir);
	}
}
