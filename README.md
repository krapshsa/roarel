# Roarel

An offline Windows desktop English speaking coach built with Rust and GPUI. Practice General American (`en-US`) or British RP (`en-GB`) conversation with local native-audio LLM replies, streaming neural TTS, word-level pronunciation scoring, and spaced repetition.

## Features

- **Offline speaking loop.** Speak in Toggle-to-Talk, Push-to-Talk, or Hands-Free mode with `Silero VAD v5`, `Smart Turn v3.2`, pure-Rust WebRTC AEC3, and instant barge-in. `Cohere Transcribe 2.0 Nano` runs CPU ONNX transcription, and `Gemma 4 12B` handles native-audio replies on Vulkan `llama-server`. `Qwen3-TTS 1.7B` handles expressive streaming voice synthesis, 4 built-in US and UK voices, custom voice cloning, and pitch-preserving speech rate control.
- **Pronunciation and prosody diagnostics.** Each turn runs asynchronous scoring with `Meta MMS-300M` forced alignment, CTC GOP over `CMUdict`, and `SwiftF0` pitch analysis for WPM, pauses, lexical stress, nPVI rhythm, and DTW shadowing curves. Click any word to replay your audio slice, play a native model, open the 3D tongue guide, or run a retry drill.
- **Guided drills and review.** Practice with sentence backchaining, 0.85x chorusing, HVPT multi-voice minimal pairs, 4/3/2 + AE fluency sprints, FSRS-5 spaced repetition, and 3-minute warmup cards built from local media or text files with portable `FFmpeg`.
- **Portable desktop workspace.** Switch between three UI languages (`繁體中文`, `简体中文`, and `English`). Session history and learner memory stay in local SQLite WAL storage alongside live model inventory and GitHub Releases updates for official builds.

## Usage

Download `roarel-windows-x64.zip` from GitHub Releases, extract it to a writable folder, and run `roarel.exe`.

On the first launch of a fresh portable package, Roarel opens the built-in **Setup** screen. **Setup** downloads all required runtime binaries (`llama-server`, `ONNX Runtime`, and `FFmpeg`) and all offline models, about 11.4 GB total. The model bundle contains `Qwen3-TTS 1.7B`, `Cohere Transcribe 2.0 Nano`, `Gemma 4 12B`, `MMS-300M`, `SwiftF0`, `Silero VAD`, and `Smart Turn`. Downloads use fast mirror auto-selection, HTTP Range resume, and live progress, then Roarel loads the engines automatically.

To download runtime binaries and models from the command line instead, run these PowerShell scripts:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\fetch-runtime.ps1
powershell -ExecutionPolicy Bypass -File .\scripts\fetch-models.ps1
```

Both scripts accept `-Mirror Auto`, `-Mirror FastMirror`, or `-Mirror Official` to choose download routing, and `-CheckOnly` to inspect installed and partial files. `fetch-runtime.ps1` installs `onnxruntime.dll`, `llama-server.exe`, `ggml-vulkan.dll` (or `ggml-cuda.dll` with `-Backend Cuda`), `mtmd.dll`, and `ffmpeg.exe`. `fetch-models.ps1` downloads all 16 required model files and accepts `-SkipLlm` to omit `Gemma 4 12B`.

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
