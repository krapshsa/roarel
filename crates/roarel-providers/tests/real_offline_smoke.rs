use roarel_domain::config::{AppConfig, TargetAccent};
use roarel_domain::models::{LearnerProfile, SampleRateHz};
use roarel_domain::prosody::{
	build_prosody_summary, detect_lexical_stress_mismatches, normalize_f0_to_semitones,
};
use roarel_providers::cohere_asr::CohereTranscribeAsr;
use roarel_providers::g2p_en::EnglishLexicon;
use roarel_providers::llama_tts::EMBEDDED_WARMUP_WAV;
use roarel_providers::mms_pronunciation::MmsPronunciationScorer;
use roarel_providers::ort_init::init_ort_from_dll;
use roarel_providers::silero_vad::SileroVadOnnx;
use roarel_providers::swift_f0::SwiftF0Pitch;
use roarel_providers::traits::{
	AsrMode, AsrProvider, PitchProvider, PronunciationProvider, TtsAudioChunk, TtsProvider,
	TurnDetectorProvider, VadProvider,
};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::mpsc;
use tokio_util::sync::CancellationToken;

fn decode_pcm16_wav_mono(wav: &[u8]) -> (Vec<i16>, u32) {
	assert!(wav.len() >= 44 && &wav[0..4] == b"RIFF" && &wav[8..12] == b"WAVE");
	let mut sr = 24_000u32;
	let mut channels = 1usize;
	let mut offset = 12usize;
	let mut data_slice: Option<&[u8]> = None;
	while offset + 8 <= wav.len() {
		let id = &wav[offset..offset + 4];
		let sz = u32::from_le_bytes(wav[offset + 4..offset + 8].try_into().unwrap()) as usize;
		let body_start = offset + 8;
		let body_end = (body_start + sz).min(wav.len());
		if id == b"fmt " && body_end - body_start >= 16 {
			channels = u16::from_le_bytes(wav[body_start + 2..body_start + 4].try_into().unwrap())
				as usize;
			sr = u32::from_le_bytes(wav[body_start + 4..body_start + 8].try_into().unwrap());
		} else if id == b"data" {
			data_slice = Some(&wav[body_start..body_end]);
			break;
		}
		offset = body_end + (sz & 1);
	}
	let raw = data_slice.expect("WAV must contain data chunk");
	let (pairs, _) = raw.as_chunks::<2>();
	let mut samples = Vec::with_capacity(pairs.len() / channels.max(1));
	for frame in pairs.chunks_exact(channels.max(1)) {
		samples.push(i16::from_le_bytes(frame[0]));
	}
	(samples, sr)
}

#[tokio::test]
#[ignore = "inspect ONNX graph inputs/outputs"]
async fn inspect_cohere_onnx_io() {
	let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
	let cfg = AppConfig::load_from_file(&root.join("config.toml")).unwrap();
	let env = init_ort_from_dll(&cfg.onnxruntime_dll_path()).unwrap();
	for rel in [
		"models/asr/cohere-transcribe-2.0-nano/encoder_model.onnx",
		"models/asr/cohere-transcribe-2.0-nano/decoder_model_merged.onnx",
		"models/vad/smart-turn-v3.2-cpu.onnx",
	] {
		let s = ort::session::Session::builder(&env)
			.unwrap()
			.commit_from_file(cfg.resolve_rel(rel))
			.unwrap();
		println!("=== {rel} ===");
		println!("INPUTS ({}):", s.inputs().len());
		for inp in s.inputs().iter().take(12) {
			println!("  IN  {} : {:?}", inp.name(), inp.dtype());
		}
		println!("OUTPUTS ({}):", s.outputs().len());
		for out in s.outputs().iter().take(6) {
			println!("  OUT {} : {:?}", out.name(), out.dtype());
		}
	}
}

#[tokio::test]
#[ignore = "requires downloaded ./runtime/bin/onnxruntime.dll and ./models/ weights"]
async fn real_offline_onnx_speech_stack_smoke_test() {
	let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("..")
		.join("..");
	let cfg = AppConfig::load_from_file(&root.join("config.toml")).unwrap();
	let env = init_ort_from_dll(&cfg.onnxruntime_dll_path()).expect("load onnxruntime.dll");
	let lexicon = Arc::new(
		EnglishLexicon::load_cmudict(&cfg.resolve_rel("models/pronunciation/cmudict.dict"))
			.expect("load cmudict"),
	);
	println!("CMUdict loaded: {} entries", lexicon.len());

	let (pcm_i16, sr) = decode_pcm16_wav_mono(EMBEDDED_WARMUP_WAV);
	let pcm_f32: Vec<f32> = pcm_i16.iter().map(|&s| s as f32 / 32768.0).collect();
	assert!(
		pcm_i16.len() > sr as usize,
		"embedded warmup WAV must contain >1s speech, got {} samples @ {sr} Hz",
		pcm_i16.len()
	);

	let t1 = Instant::now();
	let asr = CohereTranscribeAsr::load(
		&cfg.resolve_rel("models/asr/cohere-transcribe-2.0-nano"),
		env.clone(),
		8,
	)
	.expect("load Cohere Transcribe 2.0 Nano");
	let clean = asr
		.transcribe(&pcm_i16, SampleRateHz(sr), AsrMode::Clean)
		.await
		.expect("Cohere clean transcribe");
	println!("Cohere Clean ASR ({:?}): \"{}\"", t1.elapsed(), clean.text);
	let lower = clean.text.to_lowercase();
	assert!(
		lower.contains("coffee") || lower.contains("week") || lower.contains("chat"),
		"Cohere ASR must accurately recognize embedded English warmup WAV, got: {}",
		clean.text
	);

	let t2 = Instant::now();
	let scorer = MmsPronunciationScorer::load(
		&cfg.resolve_rel("models/pronunciation/mms-300m-fa-int8.onnx"),
		&cfg.resolve_rel("models/pronunciation/mms-vocab.json"),
		Arc::clone(&lexicon),
		env.clone(),
		4,
	)
	.expect("load MMS-300M Forced Aligner");
	let words = scorer
		.score_words(&pcm_i16, SampleRateHz(sr), &clean.text, TargetAccent::GeneralAmerican)
		.await
		.expect("MMS score_words");
	println!("MMS Forced Alignment + GOP ({:?}): {} words", t2.elapsed(), words.len());
	for w in &words {
		println!(
			"  {:12} {:4}..{:4} ms  score={:.2}  ({:?})",
			w.word, w.start_ms.0, w.end_ms.0, w.pronunciation_score, w.traffic_light
		);
	}
	assert!(!words.is_empty());

	let t3 = Instant::now();
	let pitch = SwiftF0Pitch::load(&cfg.resolve_rel("models/prosody/swiftf0.onnx"), env.clone())
		.expect("load SwiftF0");
	let f0 = pitch
		.extract_f0_hz(&pcm_i16, SampleRateHz(sr))
		.await
		.expect("SwiftF0 extract");
	let duration_ms = ((pcm_i16.len() as u64) * 1000 / sr as u64) as u32;
	let (_, pitch_semitones) = normalize_f0_to_semitones(&f0);
	let stress_mismatches =
		detect_lexical_stress_mismatches(&words, &pcm_i16, sr, &pitch_semitones);
	let summary = build_prosody_summary(&words, duration_ms, &f0, stress_mismatches);
	println!(
		"SwiftF0 + Prosody ({:?}): median_f0={:?} Hz, WPM={:.1}, Artic={:.1}, MLR={:.1}, ending={:?}, nPVI={:.1}, stress_mismatches={}",
		t3.elapsed(),
		summary.median_f0_hz,
		summary.wpm,
		summary.articulation_rate_wpm,
		summary.mean_length_of_run,
		summary.ending_contour,
		summary.npvi_rhythm,
		summary.stress_mismatches.len()
	);
	assert!(summary.median_f0_hz.is_some(), "SwiftF0 must detect voiced F0");
	assert!(summary.mean_length_of_run > 1.0, "CAF MLR must be positive on fluent speech");

	let t4 = Instant::now();
	let smart_turn = roarel_providers::smart_turn::SmartTurnV3Detector::load(
		&cfg.resolve_rel("models/vad/smart-turn-v3.2-cpu.onnx"),
		env.clone(),
	)
	.expect("load Smart Turn v3.2");
	let out_len_16k = ((pcm_f32.len() as u64) * 16_000 / sr as u64) as usize;
	let mut speech_16k = Vec::with_capacity(out_len_16k);
	let step = sr as f64 / 16_000.0;
	for i in 0..out_len_16k {
		let src = ((i as f64) * step).floor() as usize;
		speech_16k.push(pcm_f32[src.min(pcm_f32.len() - 1)]);
	}
	let eot_prob = smart_turn
		.end_of_turn_probability(&speech_16k)
		.expect("Smart Turn inference");
	println!(
		"Smart Turn v3.2 ({:?}): end_of_turn_prob={:.3}",
		t4.elapsed(),
		eot_prob
	);
	assert!((0.0..=1.0).contains(&eot_prob));

	let t5 = Instant::now();
	let mut vad = SileroVadOnnx::load(&cfg.resolve_rel("models/vad/silero_vad.onnx"), env.clone())
		.expect("load Silero VAD v5");
	let silence = vec![0.0f32; 512];
	let p_silence = vad.speech_probability(&silence).expect("Silero VAD silence");
	vad.reset();
	let mut max_speech_p = 0.0f32;
	for chunk in speech_16k.as_chunks::<512>().0 {
		let p = vad.speech_probability(chunk).expect("Silero VAD speech");
		max_speech_p = max_speech_p.max(p);
	}
	println!(
		"Silero VAD v5 ({:?}): silence={:.3}, peak_speech={:.3}",
		t5.elapsed(),
		p_silence,
		max_speech_p
	);
	assert!(p_silence < 0.25, "Silero VAD must score silence low: {p_silence}");
	assert!(max_speech_p > 0.50, "Silero VAD must detect real speech: {max_speech_p}");
}

#[tokio::test]
#[ignore = "requires downloaded ./runtime/bin/llama-server.exe and configured offline LLM GGUF"]
async fn real_offline_llama_server_smoke_test() {
	use roarel_domain::feedback_parser::{coach_json_schema, parse_coach_llm_output};
	use roarel_providers::llama_server::{LlamaServerConfig, LlamaServerGuard, LlamaServerLlm};
	use roarel_providers::traits::{ChatMessage, LlmProvider, LlmRequest};

	let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
	let cfg = AppConfig::load_from_file(&root.join("config.toml")).unwrap();
	let profile = cfg.active_profile();
	let model_rel = profile.llm_model_path.as_deref().unwrap();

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
		port: 18089,
		ctx_size: profile.llm_ctx_size,
		gpu_layers: profile.llm_gpu_layers,
		kv_cache_quant: profile.llm_kv_cache_quant.clone(),
		parallel_slots: profile.llm_parallel_slots,
		flash_attn: true,
		cache_reuse: Some(256),
		tts_lang: None,
	};

	let t0 = Instant::now();
	let guard = LlamaServerGuard::spawn(&server_cfg).expect("spawn llama-server");
	guard
		.wait_until_healthy(90)
		.await
		.expect("llama-server healthy");
	println!("llama-server healthy in {:?}", t0.elapsed());

	let native_audio = profile.llm_native_audio_input && mmproj_path.is_some();
	let t_warm = Instant::now();
	LlamaServerGuard::warmup_llm_url(
		guard.base_url(),
		if native_audio {
			Some(EMBEDDED_WARMUP_WAV)
		} else {
			None
		},
	)
	.await
	.expect("warmup_llm_url");
	println!("Vulkan LLM warmup finished in {:?}", t_warm.elapsed());
	let llm = LlamaServerLlm::new(guard.base_url()).with_native_audio(native_audio);

	let t1 = Instant::now();
	let (tx, mut rx) = mpsc::channel::<String>(64);
	let handle = tokio::spawn(async move {
		let mut count = 0usize;
		while rx.recv().await.is_some() {
			count += 1;
		}
		count
	});
	let reply = llm
		.stream_chat(
			LlmRequest {
				messages: vec![
					ChatMessage {
						role: "system".into(),
						content: "You are an American English speaking partner. Reply in 2 short sentences and ask one question.".into(),
					},
					ChatMessage {
						role: "user".into(),
						content: "I think I very like working remotely.".into(),
					},
				],
				thinking: false,
				json_schema: None,
				max_tokens: 90,
				temperature: 0.7,
				input_audio_wav: None,
			},
			tx,
			CancellationToken::new(),
		)
		.await
		.expect("Fast Path stream_chat");
	let chunks = handle.await.unwrap();
	println!("Fast Path LLM ({:?}, {chunks} chunks): {reply}", t1.elapsed());
	assert!(!reply.trim().is_empty());

	if native_audio {
		let wav_bytes = EMBEDDED_WARMUP_WAV.to_vec();
		let t_audio = Instant::now();
		let (tx_a, mut rx_a) = mpsc::channel::<String>(64);
		let drain_a = tokio::spawn(async move {
			let mut n = 0usize;
			while rx_a.recv().await.is_some() {
				n += 1;
			}
			n
		});
		let audio_reply = llm
			.stream_chat(
				LlmRequest {
					messages: vec![
						ChatMessage {
							role: "system".into(),
							content: "You are a warm American English speaking partner. Reply in 1-2 short spoken sentences.".into(),
						},
						ChatMessage {
							role: "user".into(),
							content: "Reply naturally to what I just said.".into(),
						},
					],
					thinking: false,
					json_schema: None,
					max_tokens: 90,
					temperature: 0.7,
					input_audio_wav: Some(wav_bytes),
				},
				tx_a,
				CancellationToken::new(),
			)
			.await
			.expect("Native audio stream_chat");
		let a_chunks = drain_a.await.unwrap();
		println!(
			"Native Audio Fast Path ({:?}, {a_chunks} chunks): {audio_reply}",
			t_audio.elapsed()
		);
		let lower_audio = audio_reply.to_lowercase();
		assert!(
			lower_audio.contains("coffee")
				|| lower_audio.contains("week")
				|| lower_audio.contains("chat"),
			"native audio reply must reflect spoken content of embedded warmup WAV, got: {audio_reply}"
		);
	}

	let t2 = Instant::now();
	let raw_json = llm
		.complete_json(
			LlmRequest {
				messages: vec![
					ChatMessage {
						role: "system".into(),
						content: "You are a precision English speaking coach for a Traditional Chinese (zh-TW) learner practicing ENGLISH.\n\
						 STRICT LANGUAGE RULES:\n\
						 - grammar_corrected, native_casual, native_workplace, collocations_to_save: ENGLISH ONLY, ZERO Chinese characters.\n\
						 - grammar_explanation_zh, chinglish_note_zh, accent_coaching_zh: concise Traditional Chinese (1-2 sentences each).".into(),
					},
					ChatMessage {
						role: "user".into(),
						content: "Learner's verbatim English utterance:\n\
						 \"I have no job right now. I quit. I was a software engineer two years ago, and I have been in software engineering for decades.\"\n\
						 Acoustic: WPM: 125.0 [natural conversational pace (110-165 WPM)], EndingIntonation: Falling, Rhythm_nPVI: 62.0 [natural English stress-timed rhythm (45-75)]\n\
						 Return strict JSON with ENGLISH ONLY for grammar_corrected, native_casual, native_workplace, and collocations_to_save.".into(),
					},
				],
				thinking: false,
				json_schema: Some(coach_json_schema()),
				max_tokens: 1200,
				temperature: 0.2,
				input_audio_wav: None,
			},
			CancellationToken::new(),
		)
		.await
		.expect("Slow Path complete_json");
	let parsed = parse_coach_llm_output(&raw_json).expect("valid English-target coach JSON");
	println!(
		"Slow Path Coach JSON ({:?}):\n  corrected=\"{}\"\n  casual=\"{}\"\n  workplace=\"{}\"\n  explanation_zh=\"{}\"",
		t2.elapsed(),
		parsed.grammar_corrected,
		parsed.native_casual,
		parsed.native_workplace,
		parsed.grammar_explanation_zh
	);
	assert!(!parsed.grammar_corrected.is_empty());
	assert!(!roarel_domain::feedback_parser::contains_cjk(&parsed.grammar_corrected));
	assert!(!roarel_domain::feedback_parser::contains_cjk(&parsed.native_casual));
	assert!(!roarel_domain::feedback_parser::contains_cjk(&parsed.native_workplace));
	drop(guard);
}

#[tokio::test]
#[ignore = "requires Vulkan llama-server and Qwen3-TTS GGUF weights"]
async fn real_offline_vulkan_qwen3_tts_smoke_test() {
	use roarel_providers::llama_server::{LlamaServerConfig, LlamaServerGuard};
	use roarel_providers::llama_tts::LlamaServerTts;

	let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
	let cfg = AppConfig::load_from_file(&root.join("config.toml")).unwrap();
	let env = init_ort_from_dll(&cfg.onnxruntime_dll_path()).expect("load onnxruntime.dll");

	let tts_cfg = LlamaServerConfig {
		bin_path: cfg.llama_server_path(),
		model_path: cfg.resolve_rel("models/tts/qwen3-tts/Qwen3-TTS-12Hz-1.7B-Base-Q4_K_M.gguf"),
		mmproj_path: Some(cfg.resolve_rel("models/tts/qwen3-tts/mmproj-Qwen3-TTS-12Hz-1.7B-Base-Q8_0.gguf")),
		no_mmproj_offload: false,
		device: Some("Vulkan0".into()),
		host: "127.0.0.1".into(),
		port: 18085,
		ctx_size: 2048,
		gpu_layers: 99,
		kv_cache_quant: String::new(),
		parallel_slots: Some(1),
		flash_attn: false,
		cache_reuse: None,
		tts_lang: Some("en".into()),
	};

	let t_load = Instant::now();
	let guard = LlamaServerGuard::spawn(&tts_cfg).expect("spawn Vulkan Qwen3-TTS server");
	guard
		.wait_until_healthy(90)
		.await
		.expect("Vulkan Qwen3-TTS healthy");
	println!("Vulkan Qwen3-TTS healthy in {:?}", t_load.elapsed());

	let tts = LlamaServerTts::new(guard.base_url(), cfg.root_dir.clone(), None, None);

	{
		let (tx, mut rx) = mpsc::channel::<TtsAudioChunk>(32);
		let drain = tokio::spawn(async move {
			while rx.recv().await.is_some() {}
		});
		tts.synthesize_stream("Hi, ready to practice?", &LearnerProfile::default(), tx, CancellationToken::new())
			.await
			.expect("warmup synth");
		let _ = drain.await;
	}

	let test_line = "Oh nice, I really like working remotely too! Do you usually work from home every day?";
	let mut last_pcm = Vec::new();
	let mut last_sr = 24_000u32;
	for trial in 1..=3 {
		let (tx, mut rx) = mpsc::channel::<TtsAudioChunk>(32);
		let t0 = Instant::now();
		let collector = tokio::spawn(async move {
			let mut first_ms = None;
			let mut samples = Vec::new();
			let mut sr = 24_000u32;
			while let Some(chunk) = rx.recv().await {
				if first_ms.is_none() {
					first_ms = Some(t0.elapsed().as_millis());
				}
				sr = chunk.sample_rate.0;
				samples.extend_from_slice(&chunk.samples_f32);
			}
			(first_ms.unwrap_or(0), samples, sr)
		});
		tts.synthesize_stream(test_line, &LearnerProfile::default(), tx, CancellationToken::new())
			.await
			.expect("Qwen3-TTS trial synth");
		let (ttfa_ms, samples, sr) = collector.await.unwrap();
		let total_ms = t0.elapsed().as_millis();
		let dur_s = samples.len() as f32 / sr as f32;
		let rms = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32).sqrt();
		println!(
			"Trial {trial} Qwen3-TTS US ICL: TTFA={ttfa_ms} ms, total={total_ms} ms, audio={dur_s:.2}s, RTF={:.2}, rms={rms:.4}",
			(total_ms as f32 / 1000.0) / dur_s.max(0.01)
		);
		assert!(dur_s > 2.0, "must synthesize >2s of speech, got {dur_s:.2}s");
		assert!(rms > 0.02, "synthesized speech must not be silent, rms={rms:.4}");
		last_pcm = samples;
		last_sr = sr;
	}

	let pcm_i16: Vec<i16> = last_pcm
		.iter()
		.map(|&s| (s.clamp(-1.0, 1.0) * 32767.0).round() as i16)
		.collect();
	let asr = CohereTranscribeAsr::load(
		&cfg.resolve_rel("models/asr/cohere-transcribe-2.0-nano"),
		env.clone(),
		8,
	)
	.expect("load Cohere ASR");
	let roundtrip = asr
		.transcribe(&pcm_i16, SampleRateHz(last_sr), AsrMode::Clean)
		.await
		.expect("Cohere ASR roundtrip on Qwen3-TTS");
	println!("Qwen3-TTS -> Cohere ASR roundtrip: \"{}\"", roundtrip.text);
	let lower = roundtrip.text.to_lowercase();
	assert!(
		lower.contains("remote") && lower.contains("home"),
		"Qwen3-TTS audio must be clearly intelligible to Cohere ASR, got: {}",
		roundtrip.text
	);

	let uk_prof = LearnerProfile {
		target_accent: TargetAccent::BritishRp,
		..Default::default()
	};
	let (tx_uk, mut rx_uk) = mpsc::channel::<TtsAudioChunk>(32);
	let uk_drain = tokio::spawn(async move {
		let mut n = 0usize;
		while let Some(c) = rx_uk.recv().await {
			n += c.samples_f32.len();
		}
		n
	});
	tts.synthesize_stream("Brilliant, let's grab a quick coffee after the meeting.", &uk_prof, tx_uk, CancellationToken::new())
		.await
		.expect("Qwen3-TTS UK synth");
	let uk_samples = uk_drain.await.unwrap();
	assert!(uk_samples > 24_000, "UK Qwen3-TTS must produce >1s speech");

	let slow_prof = LearnerProfile {
		speech_rate: 0.85,
		..Default::default()
	};
	let (tx_slow, mut rx_slow) = mpsc::channel::<TtsAudioChunk>(32);
	let slow_drain = tokio::spawn(async move {
		let mut samples = Vec::new();
		while let Some(c) = rx_slow.recv().await {
			samples.extend_from_slice(&c.samples_f32);
		}
		samples
	});
	tts.synthesize_stream("Working remotely.", &slow_prof, tx_slow, CancellationToken::new())
		.await
		.expect("0.85x WSOLA Qwen3-TTS speed must succeed");
	let slow_samples = slow_drain.await.unwrap();
	assert!(slow_samples.len() > 8_000);
	assert!(slow_samples.iter().all(|s| s.is_finite()));
	drop(guard);
}
