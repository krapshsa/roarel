param(
	[switch]$CheckOnly,
	[switch]$SkipLlm,
	[switch]$IncludeQwenTts,
	[switch]$SkipVulkanTts,
	[ValidateSet("Auto", "FastMirror", "Official")]
	[string]$Mirror = "Auto"
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
$RootDir = Split-Path -Parent $PSScriptRoot
$ModelsDir = Join-Path $RootDir "models"
$UserAgent = "roarel-bootstrap/0.1"

function Test-FileNonEmpty([string]$Path) {
	return (Test-Path $Path) -and ((Get-Item $Path).Length -gt 0)
}

function Format-Size([long]$Bytes) {
	if ($Bytes -ge 1GB) {
		return ("{0:N2} GB" -f ($Bytes / 1GB))
	}
	if ($Bytes -ge 1MB) {
		return ("{0:N1} MB" -f ($Bytes / 1MB))
	}
	if ($Bytes -le 0) {
		return "0 KB"
	}
	return ("{0:N0} KB" -f [math]::Max(1, [math]::Floor($Bytes / 1KB)))
}

function Test-UrlLatency([string]$Url) {
	$sw = [System.Diagnostics.Stopwatch]::StartNew()
	$codeText = & curl.exe -I -s -o NUL --connect-timeout 3 --max-time 3 -A $UserAgent -w "%{http_code}" $Url
	$exitCode = $LASTEXITCODE
	$sw.Stop()
	if ($exitCode -ne 0) {
		return $null
	}
	$status = 0
	if ([int]::TryParse(($codeText | Select-Object -First 1), [ref]$status) -and $status -ge 200 -and $status -lt 400) {
		return [int]$sw.ElapsedMilliseconds
	}
	return $null
}

function Resolve-MirrorOrders([string]$MirrorMode) {
	if ($MirrorMode -eq "Official") {
		Write-Host "Mirror mode: Official (huggingface.co and raw.githubusercontent.com first, mirror failover)"
		return @{
			HfOrder = @("Official", "FastMirror")
			GhRawOrder = @("Official", "JsDelivr", "GhProxy")
		}
	}
	if ($MirrorMode -eq "FastMirror") {
		Write-Host "Mirror mode: FastMirror (hf-mirror.com and jsDelivr/gh-proxy first, official failover)"
		return @{
			HfOrder = @("FastMirror", "Official")
			GhRawOrder = @("JsDelivr", "GhProxy", "Official")
		}
	}

	Write-Host "Probing model mirror latency (3s timeout)..."
	$hfFastMs = Test-UrlLatency "https://hf-mirror.com/FredrikKarlssonSpeech/swift-f0-onnx/resolve/main/onnx/model.onnx"
	$hfOfficialMs = Test-UrlLatency "https://huggingface.co/FredrikKarlssonSpeech/swift-f0-onnx/resolve/main/onnx/model.onnx"
	$hfFastFirst = ($null -ne $hfFastMs) -and (($null -eq $hfOfficialMs) -or ($hfFastMs -le $hfOfficialMs))
	$hfOrder = if ($hfFastFirst) { @("FastMirror", "Official") } else { @("Official", "FastMirror") }

	$ghProbes = @(
		@{ Key = "JsDelivr"; Label = "cdn.jsdelivr.net"; Ms = (Test-UrlLatency "https://cdn.jsdelivr.net/gh/snakers4/silero-vad@master/src/silero_vad/data/silero_vad.onnx") },
		@{ Key = "GhProxy"; Label = "gh-proxy.com"; Ms = (Test-UrlLatency "https://gh-proxy.com/https://raw.githubusercontent.com/snakers4/silero-vad/master/src/silero_vad/data/silero_vad.onnx") },
		@{ Key = "Official"; Label = "raw.githubusercontent.com"; Ms = (Test-UrlLatency "https://raw.githubusercontent.com/snakers4/silero-vad/master/src/silero_vad/data/silero_vad.onnx") }
	)
	$reachable = @($ghProbes | Where-Object { $null -ne $_.Ms } | Sort-Object -Property Ms)
	$unreachable = @($ghProbes | Where-Object { $null -eq $_.Ms })
	$ghRawOrder = if ($reachable.Count -gt 0) {
		@($reachable | ForEach-Object { $_.Key }) + @($unreachable | ForEach-Object { $_.Key })
	} else {
		@("Official", "JsDelivr", "GhProxy")
	}

	$hfFastStr = if ($null -ne $hfFastMs) { "${hfFastMs} ms" } else { "unreachable" }
	$hfOffStr = if ($null -ne $hfOfficialMs) { "${hfOfficialMs} ms" } else { "unreachable" }
	$ghSummary = ($ghProbes | ForEach-Object {
		$msText = if ($null -ne $_.Ms) { "$($_.Ms) ms" } else { "unreachable" }
		"$($_.Label)=$msText"
	}) -join ", "

	Write-Host ("HF probe: hf-mirror.com={0}, huggingface.co={1} -> order: {2}" -f $hfFastStr, $hfOffStr, ($hfOrder -join " > "))
	Write-Host ("GitHub raw probe: {0} -> order: {1}" -f $ghSummary, ($ghRawOrder -join " > "))

	return @{
		HfOrder = $hfOrder
		GhRawOrder = $ghRawOrder
	}
}

function Get-CandidateUrls($ModelSpec, $Orders) {
	$urls = New-Object System.Collections.Generic.List[string]
	if ($ModelSpec.Kind -eq "HuggingFace") {
		foreach ($route in $Orders.HfOrder) {
			if ($route -eq "FastMirror") {
				$urls.Add("https://hf-mirror.com/$($ModelSpec.Repo)/resolve/main/$($ModelSpec.RemotePath)")
			} else {
				$urls.Add("https://huggingface.co/$($ModelSpec.Repo)/resolve/main/$($ModelSpec.RemotePath)")
			}
		}
	} elseif ($ModelSpec.Kind -eq "GitHubRaw") {
		foreach ($route in $Orders.GhRawOrder) {
			if ($route -eq "JsDelivr") {
				$urls.Add("https://cdn.jsdelivr.net/gh/$($ModelSpec.Owner)/$($ModelSpec.Repo)@$($ModelSpec.Branch)/$($ModelSpec.RemotePath)")
			} elseif ($route -eq "GhProxy") {
				$urls.Add("https://gh-proxy.com/https://raw.githubusercontent.com/$($ModelSpec.Owner)/$($ModelSpec.Repo)/$($ModelSpec.Branch)/$($ModelSpec.RemotePath)")
			} else {
				$urls.Add("https://raw.githubusercontent.com/$($ModelSpec.Owner)/$($ModelSpec.Repo)/$($ModelSpec.Branch)/$($ModelSpec.RemotePath)")
			}
		}
	} else {
		throw "Unknown model source kind: $($ModelSpec.Kind)"
	}
	return $urls.ToArray()
}

function Download-ModelResumable([string[]]$CandidateUrls, [string]$Dest, $ModelSpec, [int]$Index, [int]$Total) {
	$parent = Split-Path -Parent $Dest
	New-Item -ItemType Directory -Force -Path $parent | Out-Null

	$partPath = "$Dest.part"
	$errors = New-Object System.Collections.Generic.List[string]

	for ($i = 0; $i -lt $CandidateUrls.Length; $i++) {
		$url = $CandidateUrls[$i]
		$uriHost = ([System.Uri]$url).Host
		$partBytes = if (Test-FileNonEmpty $partPath) { (Get-Item $partPath).Length } else { 0 }
		if ($partBytes -gt 0) {
			Write-Host ("[{0}/{1}] {2} -> models\{3} via {4} (resuming from {5}, {6} bytes)" -f $Index, $Total, $ModelSpec.Name, $ModelSpec.RelPath, $uriHost, (Format-Size $partBytes), $partBytes)
		} else {
			Write-Host ("[{0}/{1}] {2} -> models\{3} via {4}" -f $Index, $Total, $ModelSpec.Name, $ModelSpec.RelPath, $uriHost)
		}

		& curl.exe -L --fail --retry 3 -C - --progress-bar -A $UserAgent -o $partPath $url
		if ($LASTEXITCODE -eq 0 -and (Test-FileNonEmpty $partPath)) {
			Move-Item -Path $partPath -Destination $Dest -Force
			$finalSize = Format-Size (Get-Item $Dest).Length
			Write-Host ("  Saved models\{0} ({1})" -f $ModelSpec.RelPath, $finalSize)
			return
		}

		$errMsg = "$uriHost (curl exit $LASTEXITCODE)"
		$errors.Add($errMsg)
		if ($i -lt ($CandidateUrls.Length - 1)) {
			Write-Warning ("Download failed on {0}; failing over to next mirror with .part offset preserved." -f $errMsg)
		}
	}

	throw ("Failed to download {0} after trying all mirrors ({1}). Partial file preserved at {2}." -f $ModelSpec.Name, ($errors -join ", "), $partPath)
}

$Downloads = @(
	@{
		Name = "SwiftF0 ONNX"
		RelPath = "prosody\swiftf0.onnx"
		Kind = "HuggingFace"
		Repo = "FredrikKarlssonSpeech/swift-f0-onnx"
		RemotePath = "onnx/model.onnx"
	},
	@{
		Name = "Silero VAD v5 ONNX"
		RelPath = "vad\silero_vad.onnx"
		Kind = "GitHubRaw"
		Owner = "snakers4"
		Repo = "silero-vad"
		Branch = "master"
		RemotePath = "src/silero_vad/data/silero_vad.onnx"
	},
	@{
		Name = "Smart Turn v3.2 CPU ONNX"
		RelPath = "vad\smart-turn-v3.2-cpu.onnx"
		Kind = "HuggingFace"
		Repo = "pipecat-ai/smart-turn-v3"
		RemotePath = "smart-turn-v3.2-cpu.onnx"
	},
	@{
		Name = "Kokoro voice af_heart (US Female Warm)"
		RelPath = "tts\kokoro\voices\af_heart.bin"
		Kind = "HuggingFace"
		Repo = "onnx-community/Kokoro-82M-v1.0-ONNX"
		RemotePath = "voices/af_heart.bin"
	},
	@{
		Name = "Kokoro voice af_bella (US Female Clear)"
		RelPath = "tts\kokoro\voices\af_bella.bin"
		Kind = "HuggingFace"
		Repo = "onnx-community/Kokoro-82M-v1.0-ONNX"
		RemotePath = "voices/af_bella.bin"
	},
	@{
		Name = "Kokoro voice am_michael (US Male Natural)"
		RelPath = "tts\kokoro\voices\am_michael.bin"
		Kind = "HuggingFace"
		Repo = "onnx-community/Kokoro-82M-v1.0-ONNX"
		RemotePath = "voices/am_michael.bin"
	},
	@{
		Name = "Kokoro voice am_fenrir (US Male Calm)"
		RelPath = "tts\kokoro\voices\am_fenrir.bin"
		Kind = "HuggingFace"
		Repo = "onnx-community/Kokoro-82M-v1.0-ONNX"
		RemotePath = "voices/am_fenrir.bin"
	},
	@{
		Name = "Kokoro voice bf_emma (UK Female RP)"
		RelPath = "tts\kokoro\voices\bf_emma.bin"
		Kind = "HuggingFace"
		Repo = "onnx-community/Kokoro-82M-v1.0-ONNX"
		RemotePath = "voices/bf_emma.bin"
	},
	@{
		Name = "Kokoro voice bm_george (UK Male RP)"
		RelPath = "tts\kokoro\voices\bm_george.bin"
		Kind = "HuggingFace"
		Repo = "onnx-community/Kokoro-82M-v1.0-ONNX"
		RemotePath = "voices/bm_george.bin"
	},
	@{
		Name = "Kokoro-82M v1.0 FP16 ONNX"
		RelPath = "tts\kokoro\model_fp16.onnx"
		Kind = "HuggingFace"
		Repo = "onnx-community/Kokoro-82M-v1.0-ONNX"
		RemotePath = "onnx/model_fp16.onnx"
	},
	@{
		Name = "MMS-300M Forced Aligner vocab"
		RelPath = "pronunciation\mms-vocab.json"
		Kind = "HuggingFace"
		Repo = "romara-labs/mms-300m-1130-forced-aligner-ONNX"
		RemotePath = "vocab.json"
	},
	@{
		Name = "CMUdict English Phonetic Dictionary"
		RelPath = "pronunciation\cmudict.dict"
		Kind = "GitHubRaw"
		Owner = "cmusphinx"
		Repo = "cmudict"
		Branch = "master"
		RemotePath = "cmudict.dict"
	},
	@{
		Name = "MMS-300M Forced Aligner INT8 ONNX"
		RelPath = "pronunciation\mms-300m-fa-int8.onnx"
		Kind = "HuggingFace"
		Repo = "romara-labs/mms-300m-1130-forced-aligner-ONNX"
		RemotePath = "model.q8.onnx"
	},
	@{
		Name = "Cohere Transcribe 2.0 Nano decoder graph"
		RelPath = "asr\cohere-transcribe-2.0-nano\decoder_model_merged.onnx"
		Kind = "HuggingFace"
		Repo = "onnx-community/cohere-transcribe-2.0-nano-ONNX"
		RemotePath = "onnx/decoder_model_merged.onnx"
	},
	@{
		Name = "Cohere Transcribe 2.0 Nano encoder graph"
		RelPath = "asr\cohere-transcribe-2.0-nano\encoder_model.onnx"
		Kind = "HuggingFace"
		Repo = "onnx-community/cohere-transcribe-2.0-nano-ONNX"
		RemotePath = "onnx/encoder_model.onnx"
	},
	@{
		Name = "Cohere Transcribe 2.0 Nano tokenizer"
		RelPath = "asr\cohere-transcribe-2.0-nano\tokenizer.json"
		Kind = "HuggingFace"
		Repo = "onnx-community/cohere-transcribe-2.0-nano-ONNX"
		RemotePath = "tokenizer.json"
	},
	@{
		Name = "Cohere Transcribe 2.0 Nano decoder data"
		RelPath = "asr\cohere-transcribe-2.0-nano\decoder_model_merged.onnx_data"
		Kind = "HuggingFace"
		Repo = "onnx-community/cohere-transcribe-2.0-nano-ONNX"
		RemotePath = "onnx/decoder_model_merged.onnx_data"
	},
	@{
		Name = "Cohere Transcribe 2.0 Nano encoder data 1"
		RelPath = "asr\cohere-transcribe-2.0-nano\encoder_model.onnx_data_1"
		Kind = "HuggingFace"
		Repo = "onnx-community/cohere-transcribe-2.0-nano-ONNX"
		RemotePath = "onnx/encoder_model.onnx_data_1"
	},
	@{
		Name = "Cohere Transcribe 2.0 Nano encoder data 0"
		RelPath = "asr\cohere-transcribe-2.0-nano\encoder_model.onnx_data"
		Kind = "HuggingFace"
		Repo = "onnx-community/cohere-transcribe-2.0-nano-ONNX"
		RemotePath = "onnx/encoder_model.onnx_data"
	}
)

if (-not $SkipLlm) {
	$Downloads += @(
		@{
			Name = "Gemma 4 12B Audio/Vision mmproj Q8_0"
			RelPath = "llm\mmproj-gemma-4-12B-it-Q8_0.gguf"
			Kind = "HuggingFace"
			Repo = "ggml-org/gemma-4-12B-it-GGUF"
			RemotePath = "mmproj-gemma-4-12B-it-Q8_0.gguf"
		},
		@{
			Name = "Gemma 4 12B Instruct Q4_0 GGUF"
			RelPath = "llm\gemma-4-12B-it-Q4_0.gguf"
			Kind = "HuggingFace"
			Repo = "ggml-org/gemma-4-12B-it-GGUF"
			RemotePath = "gemma-4-12B-it-Q4_0.gguf"
		}
	)
}

if ($IncludeQwenTts -and (-not $SkipVulkanTts)) {
	$Downloads += @(
		@{
			Name = "Qwen3-TTS 12Hz 1.7B Base mmproj Q8_0"
			RelPath = "tts\qwen3-tts\mmproj-Qwen3-TTS-12Hz-1.7B-Base-Q8_0.gguf"
			Kind = "HuggingFace"
			Repo = "ggml-org/Qwen3-TTS-12Hz-1.7B-Base-GGUF"
			RemotePath = "mmproj-Qwen3-TTS-12Hz-1.7B-Base-Q8_0.gguf"
		},
		@{
			Name = "Qwen3-TTS 12Hz 1.7B Base Q4_K_M GGUF"
			RelPath = "tts\qwen3-tts\Qwen3-TTS-12Hz-1.7B-Base-Q4_K_M.gguf"
			Kind = "HuggingFace"
			Repo = "ggml-org/Qwen3-TTS-12Hz-1.7B-Base-GGUF"
			RemotePath = "Qwen3-TTS-12Hz-1.7B-Base-Q4_K_M.gguf"
		}
	)
}

Write-Host "Models directory: $ModelsDir (mirror: $Mirror, qwen3-tts: $(if ($IncludeQwenTts -and (-not $SkipVulkanTts)) { 'included' } else { 'optional' }))"
$Missing = @()
$PartialCount = 0
foreach ($m in $Downloads) {
	$full = Join-Path $ModelsDir $m.RelPath
	$part = "$full.part"
	if (Test-FileNonEmpty $full) {
		$sizeStr = Format-Size (Get-Item $full).Length
		Write-Host ("[OK]      {0,-42} ({1,10}) -> models\{2}" -f $m.Name, $sizeStr, $m.RelPath)
	} elseif (Test-FileNonEmpty $part) {
		$partSizeStr = Format-Size (Get-Item $part).Length
		Write-Host ("[PARTIAL] {0,-42} ({1,10} in .part) -> models\{2}" -f $m.Name, $partSizeStr, $m.RelPath)
		$Missing += $m
		$PartialCount += 1
	} else {
		Write-Host ("[MISSING] {0,-42} -> models\{1}" -f $m.Name, $m.RelPath)
		$Missing += $m
	}
}

if ($CheckOnly) {
	Write-Host ("Check complete. Missing files: {0} (partial: {1})" -f $Missing.Count, $PartialCount)
	exit 0
}

if ($Missing.Count -eq 0) {
	Write-Host "All selected offline models are already downloaded under $ModelsDir."
	exit 0
}

$Orders = Resolve-MirrorOrders $Mirror
$Total = $Missing.Count
$Index = 0
foreach ($m in $Missing) {
	$Index += 1
	$dest = Join-Path $ModelsDir $m.RelPath
	$candidates = Get-CandidateUrls $m $Orders
	Download-ModelResumable $candidates $dest $m $Index $Total
}

Write-Host "All selected offline models downloaded and verified under $ModelsDir."
