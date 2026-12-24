# Roarel

An offline Windows desktop English speaking coach built with Rust and GPUI. Practice General American (`en-US`) or British RP (`en-GB`) conversation with local native-audio LLM replies, streaming neural TTS, word-level pronunciation scoring, and spaced repetition.

## Features

- **Offline speaking loop.** Talk using Toggle-to-Talk, Push-to-Talk, or Hands-Free mode (`Silero VAD v5` and `Smart Turn v3.2`) with pure-Rust WebRTC AEC3 and instant barge-in. Combines `Cohere Transcribe 2.0 Nano` (CPU ONNX), `Gemma 4 12B` native audio on Vulkan `llama-server`, and `Qwen3-TTS` streaming voice cloning with `Kokoro-82M` fallback.
- **Pronunciation and prosody diagnostics.** Scores each turn asynchronously with `Meta MMS-300M` forced alignment, CTC GOP over `CMUdict`, and `SwiftF0` pitch analysis (WPM, pauses, lexical stress, nPVI rhythm, and DTW shadowing curves). Click any word to replay your audio slice, play a native model, open the 3D tongue guide, or run a retry drill.
- **Guided drills and review.** Includes sentence backchaining, 0.85x chorusing, HVPT multi-voice minimal pairs, 4/3/2 + AE fluency sprints, FSRS-5 spaced repetition, and 3-minute warmup cards built from local media or text files with portable FFmpeg.
- **Portable desktop workspace.** Supports three UI languages (`繁體中文`, `简体中文`, `English`), local SQLite WAL history and learner memory, live model and runtime inventory, and GitHub Releases updates in official builds.

## Usage

Download `roarel-windows-x64.zip` from GitHub Releases and extract it to a writable folder. Fetch the portable runtime binaries and local model weights once, then run `roarel.exe`.

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\fetch-runtime.ps1
powershell -ExecutionPolicy Bypass -File .\scripts\fetch-models.ps1
```

All binaries, models, and session data stay next to the executable in a portable layout. Copy the whole folder to back up or move your setup:

```text
roarel/
├── roarel.exe
├── config.toml          # Active profile, learner defaults, and relative paths
├── runtime/bin/         # Vulkan llama-server, ONNX Runtime, and FFmpeg
├── models/              # Local GGUF and ONNX weights
└── data/                # SQLite database (roarel.db) and turn WAV recordings
```

## Build from source

Building requires Rust (MSVC toolchain), Visual Studio C++ Build Tools, and the Windows 10 or 11 SDK.

```powershell
# Run offline workspace tests (no model weights required)
cargo test --offline --workspace

# Build and launch the desktop app
.\scripts\run.ps1 -Release

# Package a portable release ZIP
.\scripts\package-portable.ps1 -OfficialRelease   # Outputs dist\roarel-windows-x64.zip
```

## Documentation

- [Architecture guide](ARCHITECTURE.md) covers the dual-path pipeline, hardware budget, SQLite schema, and domain types.
