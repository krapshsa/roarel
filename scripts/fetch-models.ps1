param(
	[switch]$CheckOnly,
	[switch]$SkipLlm,
	[switch]$SkipVulkanTts
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
$RootDir = Split-Path -Parent $PSScriptRoot
$ModelsDir = Join-Path $RootDir "models"

$Downloads = @(
	@{
		Name = "Cohere Transcribe 2.0 Nano tokenizer"
		RelPath = "asr\cohere-transcribe-2.0-nano\tokenizer.json"
		Url = "https://huggingface.co/onnx-community/cohere-transcribe-2.0-nano-ONNX/resolve/main/tokenizer.json"
	},
	@{
		Name = "Cohere Transcribe 2.0 Nano encoder graph"
		RelPath = "asr\cohere-transcribe-2.0-nano\encoder_model.onnx"
		Url = "https://huggingface.co/onnx-community/cohere-transcribe-2.0-nano-ONNX/resolve/main/onnx/encoder_model.onnx"
	},
	@{
		Name = "Cohere Transcribe 2.0 Nano encoder data 0"
		RelPath = "asr\cohere-transcribe-2.0-nano\encoder_model.onnx_data"
		Url = "https://huggingface.co/onnx-community/cohere-transcribe-2.0-nano-ONNX/resolve/main/onnx/encoder_model.onnx_data"
	},
	@{
		Name = "Cohere Transcribe 2.0 Nano encoder data 1"
		RelPath = "asr\cohere-transcribe-2.0-nano\encoder_model.onnx_data_1"
		Url = "https://huggingface.co/onnx-community/cohere-transcribe-2.0-nano-ONNX/resolve/main/onnx/encoder_model.onnx_data_1"
	},
	@{
		Name = "Cohere Transcribe 2.0 Nano decoder graph"
		RelPath = "asr\cohere-transcribe-2.0-nano\decoder_model_merged.onnx"
		Url = "https://huggingface.co/onnx-community/cohere-transcribe-2.0-nano-ONNX/resolve/main/onnx/decoder_model_merged.onnx"
	},
	@{
		Name = "Cohere Transcribe 2.0 Nano decoder data"
		RelPath = "asr\cohere-transcribe-2.0-nano\decoder_model_merged.onnx_data"
		Url = "https://huggingface.co/onnx-community/cohere-transcribe-2.0-nano-ONNX/resolve/main/onnx/decoder_model_merged.onnx_data"
	},
	@{
		Name = "Kokoro-82M v1.0 FP16 ONNX (Natural)"
		RelPath = "tts\kokoro\model_fp16.onnx"
		Url = "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/main/onnx/model_fp16.onnx"
	},
	@{
		Name = "Kokoro voice af_heart (US Female Warm)"
		RelPath = "tts\kokoro\voices\af_heart.bin"
		Url = "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/main/voices/af_heart.bin"
	},
	@{
		Name = "Kokoro voice af_bella (US Female Clear)"
		RelPath = "tts\kokoro\voices\af_bella.bin"
		Url = "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/main/voices/af_bella.bin"
	},
	@{
		Name = "Kokoro voice am_michael (US Male Natural)"
		RelPath = "tts\kokoro\voices\am_michael.bin"
		Url = "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/main/voices/am_michael.bin"
	},
	@{
		Name = "Kokoro voice am_fenrir (US Male Calm)"
		RelPath = "tts\kokoro\voices\am_fenrir.bin"
		Url = "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/main/voices/am_fenrir.bin"
	},
	@{
		Name = "Kokoro voice bf_emma (UK Female RP)"
		RelPath = "tts\kokoro\voices\bf_emma.bin"
		Url = "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/main/voices/bf_emma.bin"
	},
	@{
		Name = "Kokoro voice bm_george (UK Male RP)"
		RelPath = "tts\kokoro\voices\bm_george.bin"
		Url = "https://huggingface.co/onnx-community/Kokoro-82M-v1.0-ONNX/resolve/main/voices/bm_george.bin"
	},
	@{
		Name = "Silero VAD v5 ONNX"
		RelPath = "vad\silero_vad.onnx"
		Url = "https://raw.githubusercontent.com/snakers4/silero-vad/master/src/silero_vad/data/silero_vad.onnx"
	},
	@{
		Name = "MMS-300M Forced Aligner INT8 ONNX"
		RelPath = "pronunciation\mms-300m-fa-int8.onnx"
		Url = "https://huggingface.co/romara-labs/mms-300m-1130-forced-aligner-ONNX/resolve/main/model.q8.onnx"
	},
	@{
		Name = "MMS-300M Forced Aligner vocab"
		RelPath = "pronunciation\mms-vocab.json"
		Url = "https://huggingface.co/romara-labs/mms-300m-1130-forced-aligner-ONNX/resolve/main/vocab.json"
	},
	@{
		Name = "CMUdict English Phonetic Dictionary"
		RelPath = "pronunciation\cmudict.dict"
		Url = "https://raw.githubusercontent.com/cmusphinx/cmudict/master/cmudict.dict"
	},
	@{
		Name = "SwiftF0 ONNX"
		RelPath = "prosody\swiftf0.onnx"
		Url = "https://huggingface.co/FredrikKarlssonSpeech/swift-f0-onnx/resolve/main/onnx/model.onnx"
	},
	@{
		Name = "Smart Turn v3.2 CPU ONNX"
		RelPath = "vad\smart-turn-v3.2-cpu.onnx"
		Url = "https://huggingface.co/pipecat-ai/smart-turn-v3/resolve/main/smart-turn-v3.2-cpu.onnx"
	}
)

if (-not $SkipVulkanTts) {
	$Downloads += @(
		@{
			Name = "Qwen3-TTS 12Hz 1.7B Base Q4_K_M GGUF"
			RelPath = "tts\qwen3-tts\Qwen3-TTS-12Hz-1.7B-Base-Q4_K_M.gguf"
			Url = "https://huggingface.co/ggml-org/Qwen3-TTS-12Hz-1.7B-Base-GGUF/resolve/main/Qwen3-TTS-12Hz-1.7B-Base-Q4_K_M.gguf"
		},
		@{
			Name = "Qwen3-TTS 12Hz 1.7B Base mmproj Q8_0"
			RelPath = "tts\qwen3-tts\mmproj-Qwen3-TTS-12Hz-1.7B-Base-Q8_0.gguf"
			Url = "https://huggingface.co/ggml-org/Qwen3-TTS-12Hz-1.7B-Base-GGUF/resolve/main/mmproj-Qwen3-TTS-12Hz-1.7B-Base-Q8_0.gguf"
		}
	)
}

if (-not $SkipLlm) {
	$Downloads += @(
		@{
			Name = "Gemma 4 12B Instruct Q4_0 GGUF"
			RelPath = "llm\gemma-4-12B-it-Q4_0.gguf"
			Url = "https://huggingface.co/ggml-org/gemma-4-12B-it-GGUF/resolve/main/gemma-4-12B-it-Q4_0.gguf"
		},
		@{
			Name = "Gemma 4 12B Audio/Vision mmproj Q8_0"
			RelPath = "llm\mmproj-gemma-4-12B-it-Q8_0.gguf"
			Url = "https://huggingface.co/ggml-org/gemma-4-12B-it-GGUF/resolve/main/mmproj-gemma-4-12B-it-Q8_0.gguf"
		}
	)
}

Write-Host "Models directory: $ModelsDir"
$Missing = @()
foreach ($m in $Downloads) {
	$full = Join-Path $ModelsDir $m.RelPath
	if ((Test-Path $full) -and ((Get-Item $full).Length -gt 0)) {
		$mb = [math]::Round((Get-Item $full).Length / 1MB, 1)
		Write-Host ("[OK]      {0,-42} ({1,7} MB) -> models\{2}" -f $m.Name, $mb, $m.RelPath)
	} else {
		Write-Host ("[MISSING] {0,-42} -> models\{1}" -f $m.Name, $m.RelPath)
		$Missing += $m
	}
}

if ($CheckOnly) {
	Write-Host ("Check complete. Missing files: {0}" -f $Missing.Count)
	exit 0
}

foreach ($m in $Missing) {
	$dest = Join-Path $ModelsDir $m.RelPath
	$parent = Split-Path -Parent $dest
	New-Item -ItemType Directory -Force -Path $parent | Out-Null
	Write-Host "Downloading $($m.Name)..."
	& curl.exe -L --fail --retry 3 -C - --silent --show-error -o $dest $m.Url
	if ($LASTEXITCODE -ne 0) {
		throw "curl failed downloading $($m.Url) (exit $LASTEXITCODE)"
	}
	$mb = [math]::Round((Get-Item $dest).Length / 1MB, 1)
	Write-Host ("  Saved {0} ({1} MB)" -f $m.RelPath, $mb)
}

Write-Host "All offline models downloaded and verified under $ModelsDir."
