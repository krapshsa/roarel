param(
	[switch]$CheckOnly,
	[switch]$IncludeFfmpeg,
	[ValidateSet("Vulkan", "Cuda")]
	[string]$Backend = "Vulkan",
	[ValidateSet("Auto", "FastMirror", "Official")]
	[string]$Mirror = "Auto",
	[switch]$ForceLlama
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
$RootDir = Split-Path -Parent $PSScriptRoot
$RuntimeBin = Join-Path $RootDir "runtime\bin"
$TempDir = Join-Path $RootDir "runtime\tmp"
$UserAgent = "roarel-bootstrap/0.1"

$OrtFallbackUrl = "https://github.com/microsoft/onnxruntime/releases/download/v1.24.2/onnxruntime-win-x64-1.24.2.zip"
$LlamaVulkanFallbackUrl = "https://github.com/ggml-org/llama.cpp/releases/download/b8123/llama-b8123-bin-win-vulkan-x64.zip"
$LlamaCudaFallbackUrl = "https://github.com/ggml-org/llama.cpp/releases/download/b8123/llama-b8123-bin-win-cuda-12.4-x64.zip"
$LlamaCudartFallbackUrl = "https://github.com/ggml-org/llama.cpp/releases/download/b8123/cudart-llama-bin-win-cuda-12.4-x64.zip"
$FfmpegUrl = "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip"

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

function Resolve-GitHubFastMirror([string]$MirrorMode) {
	if ($MirrorMode -eq "Official") {
		Write-Host "Mirror mode: Official (GitHub direct first, gh-proxy failover)"
		return $false
	}
	if ($MirrorMode -eq "FastMirror") {
		Write-Host "Mirror mode: FastMirror (gh-proxy first, GitHub direct failover)"
		return $true
	}
	Write-Host "Probing GitHub mirror latency (3s timeout)..."
	$officialMs = Test-UrlLatency "https://github.com"
	$proxyMs = Test-UrlLatency "https://gh-proxy.com/https://github.com"
	$officialLabel = if ($null -ne $officialMs) { "${officialMs} ms" } else { "unreachable" }
	$proxyLabel = if ($null -ne $proxyMs) { "${proxyMs} ms" } else { "unreachable" }
	$preferFast = ($null -ne $proxyMs) -and (($null -eq $officialMs) -or ($proxyMs -le $officialMs))
	$selected = if ($preferFast) { "gh-proxy.com" } else { "github.com" }
	Write-Host ("Mirror probe: github.com={0}, gh-proxy.com={1} -> using {2}" -f $officialLabel, $proxyLabel, $selected)
	return $preferFast
}

function Get-GitHubCandidateUrls([string[]]$DirectUrls, [bool]$PreferFast) {
	$candidates = New-Object System.Collections.Generic.List[string]
	foreach ($direct in $DirectUrls) {
		if ([string]::IsNullOrWhiteSpace($direct)) {
			continue
		}
		$proxy = "https://gh-proxy.com/$direct"
		$pair = if ($PreferFast) { @($proxy, $direct) } else { @($direct, $proxy) }
		foreach ($u in $pair) {
			if (-not $candidates.Contains($u)) {
				$candidates.Add($u)
			}
		}
	}
	return $candidates.ToArray()
}

function Download-Resumable([string[]]$CandidateUrls, [string]$Dest, [string]$Label, [int]$StepIndex, [int]$StepTotal) {
	$parent = Split-Path -Parent $Dest
	New-Item -ItemType Directory -Force -Path $parent | Out-Null
	if (Test-FileNonEmpty $Dest) {
		$existingSize = Format-Size (Get-Item $Dest).Length
		Write-Host ("[{0}/{1}] Using cached archive for {2} ({3})" -f $StepIndex, $StepTotal, $Label, $existingSize)
		return
	}

	$partPath = "$Dest.part"
	$errors = New-Object System.Collections.Generic.List[string]

	for ($i = 0; $i -lt $CandidateUrls.Length; $i++) {
		$url = $CandidateUrls[$i]
		$uriHost = ([System.Uri]$url).Host
		$partBytes = if (Test-FileNonEmpty $partPath) { (Get-Item $partPath).Length } else { 0 }
		if ($partBytes -gt 0) {
			Write-Host ("[{0}/{1}] {2} via {3} (resuming from {4})" -f $StepIndex, $StepTotal, $Label, $uriHost, (Format-Size $partBytes))
		} else {
			Write-Host ("[{0}/{1}] {2} via {3}" -f $StepIndex, $StepTotal, $Label, $uriHost)
		}

		& curl.exe -L --fail --retry 3 -C - --progress-bar -A $UserAgent -o $partPath $url
		if ($LASTEXITCODE -eq 0 -and (Test-FileNonEmpty $partPath)) {
			Move-Item -Path $partPath -Destination $Dest -Force
			$finalSize = Format-Size (Get-Item $Dest).Length
			Write-Host ("  Saved {0} ({1})" -f (Split-Path -Leaf $Dest), $finalSize)
			return
		}

		$errMsg = "$uriHost (curl exit $LASTEXITCODE)"
		$errors.Add($errMsg)
		if ($i -lt ($CandidateUrls.Length - 1)) {
			Write-Warning ("Download failed on {0}; failing over to next mirror with .part preserved." -f $errMsg)
		}
	}

	throw ("Failed to download {0} after trying all routes ({1}). Partial file preserved at {2}." -f $Label, ($errors -join ", "), $partPath)
}

function Extract-ZipClean([string]$ZipPath, [string]$DestDir) {
	if (Test-Path $DestDir) {
		Remove-Item -Recurse -Force $DestDir
	}
	[System.IO.Compression.ZipFile]::ExtractToDirectory($ZipPath, $DestDir)
}

function Resolve-OrtReleaseUrl() {
	try {
		$rel = Invoke-RestMethod -Uri "https://api.github.com/repos/microsoft/onnxruntime/releases/latest" -Headers @{ "User-Agent" = $UserAgent } -TimeoutSec 12
		$asset = $rel.assets | Where-Object { $_.name -match "^onnxruntime-win-x64-[0-9.]+\.zip$" } | Select-Object -First 1
		if ($asset -and $asset.browser_download_url) {
			return @{ Name = $asset.name; Url = $asset.browser_download_url; Tag = $rel.tag_name }
		}
	} catch {
		Write-Warning ("GitHub release lookup for ONNX Runtime failed ({0}); using pinned fallback." -f $_.Exception.Message)
	}
	return @{ Name = (Split-Path -Leaf $OrtFallbackUrl); Url = $OrtFallbackUrl; Tag = "v1.24.2" }
}

function Resolve-LlamaReleaseInfo([string]$TargetBackend) {
	try {
		$releases = Invoke-RestMethod -Uri "https://api.github.com/repos/ggml-org/llama.cpp/releases?per_page=10" -Headers @{ "User-Agent" = $UserAgent } -TimeoutSec 12
		if ($TargetBackend -eq "Vulkan") {
			$rel = $releases | Where-Object { $_.assets | Where-Object { $_.name -match "bin-win-vulkan-x64\.zip$" } } | Select-Object -First 1
			if ($rel) {
				$asset = $rel.assets | Where-Object { $_.name -match "bin-win-vulkan-x64\.zip$" } | Select-Object -First 1
				if ($asset -and $asset.browser_download_url) {
					return @{ Name = $asset.name; Url = $asset.browser_download_url; Tag = $rel.tag_name; CudartName = $null; CudartUrl = $null }
				}
			}
		} else {
			$rel = $releases | Where-Object { $_.assets | Where-Object { $_.name -match "bin-win-cuda-12\.4-x64\.zip$" -and $_.name -notmatch "cudart" } } | Select-Object -First 1
			if ($rel) {
				$asset = $rel.assets | Where-Object { $_.name -match "bin-win-cuda-12\.4-x64\.zip$" -and $_.name -notmatch "cudart" } | Select-Object -First 1
				$cudart = $rel.assets | Where-Object { $_.name -match "cudart-llama-bin-win-cuda-12\.4-x64\.zip$" } | Select-Object -First 1
				if ($asset -and $asset.browser_download_url) {
					return @{
						Name = $asset.name
						Url = $asset.browser_download_url
						Tag = $rel.tag_name
						CudartName = if ($cudart) { $cudart.name } else { $null }
						CudartUrl = if ($cudart) { $cudart.browser_download_url } else { $null }
					}
				}
			}
		}
	} catch {
		Write-Warning ("GitHub release lookup for llama.cpp failed ({0}); using pinned fallback." -f $_.Exception.Message)
	}

	if ($TargetBackend -eq "Vulkan") {
		return @{ Name = (Split-Path -Leaf $LlamaVulkanFallbackUrl); Url = $LlamaVulkanFallbackUrl; Tag = "b8123"; CudartName = $null; CudartUrl = $null }
	}
	return @{
		Name = (Split-Path -Leaf $LlamaCudaFallbackUrl)
		Url = $LlamaCudaFallbackUrl
		Tag = "b8123"
		CudartName = (Split-Path -Leaf $LlamaCudartFallbackUrl)
		CudartUrl = $LlamaCudartFallbackUrl
	}
}

$BackendDllName = if ($Backend -eq "Vulkan") { "ggml-vulkan.dll" } else { "ggml-cuda.dll" }
$ExpectedFiles = @(
	@{ Name = "onnxruntime.dll"; Path = (Join-Path $RuntimeBin "onnxruntime.dll"); RequiredIn = "CPU ONNX speech & acoustics" },
	@{ Name = "llama-server.exe"; Path = (Join-Path $RuntimeBin "llama-server.exe"); RequiredIn = "Offline $Backend LLM & Qwen3-TTS" },
	@{ Name = $BackendDllName; Path = (Join-Path $RuntimeBin $BackendDllName); RequiredIn = "Offline $Backend GPU runtime" },
	@{ Name = "mtmd.dll"; Path = (Join-Path $RuntimeBin "mtmd.dll"); RequiredIn = "Offline $Backend multimodal runtime" }
)

if ($IncludeFfmpeg) {
	$ExpectedFiles += @{ Name = "ffmpeg.exe"; Path = (Join-Path $RuntimeBin "ffmpeg.exe"); RequiredIn = "Optional non-WAV media warmups" }
}

Write-Host "Runtime directory: $RuntimeBin (llama.cpp backend: $Backend, mirror: $Mirror)"
$Missing = @()
foreach ($item in $ExpectedFiles) {
	if (Test-FileNonEmpty $item.Path) {
		$sizeStr = Format-Size (Get-Item $item.Path).Length
		Write-Host ("[OK]      {0,-18} ({1,9}) ({2})" -f $item.Name, $sizeStr, $item.RequiredIn)
	} else {
		Write-Host ("[MISSING] {0,-18} ({1})" -f $item.Name, $item.RequiredIn)
		$Missing += $item
	}
}

if ($CheckOnly) {
	Write-Host ("Check complete. Missing count: {0}" -f $Missing.Count)
	exit 0
}

$NeedOrt = -not (Test-FileNonEmpty (Join-Path $RuntimeBin "onnxruntime.dll"))
$NeedLlama = $ForceLlama -or
	(-not (Test-FileNonEmpty (Join-Path $RuntimeBin "llama-server.exe"))) -or
	(-not (Test-FileNonEmpty (Join-Path $RuntimeBin $BackendDllName))) -or
	(-not (Test-FileNonEmpty (Join-Path $RuntimeBin "mtmd.dll")))
$NeedFfmpeg = $IncludeFfmpeg -and (-not (Test-FileNonEmpty (Join-Path $RuntimeBin "ffmpeg.exe")))

if (-not $NeedOrt -and -not $NeedLlama -and -not $NeedFfmpeg) {
	Write-Host "All selected portable runtime binaries are already installed under $RuntimeBin."
	exit 0
}

New-Item -ItemType Directory -Force -Path $RuntimeBin | Out-Null
New-Item -ItemType Directory -Force -Path $TempDir | Out-Null
Add-Type -AssemblyName System.IO.Compression.FileSystem

$PreferFast = Resolve-GitHubFastMirror $Mirror

$OrtInfo = if ($NeedOrt) { Resolve-OrtReleaseUrl } else { $null }
$LlamaInfo = if ($NeedLlama) { Resolve-LlamaReleaseInfo $Backend } else { $null }

$TotalSteps = 0
if ($NeedOrt) { $TotalSteps += 1 }
if ($NeedLlama) {
	$TotalSteps += 1
	if ($Backend -eq "Cuda" -and $LlamaInfo.CudartUrl) { $TotalSteps += 1 }
}
if ($NeedFfmpeg) { $TotalSteps += 1 }

$StepIndex = 0

if ($NeedOrt) {
	$StepIndex += 1
	$ortZip = Join-Path $TempDir $OrtInfo.Name
	$ortUrls = Get-GitHubCandidateUrls @($OrtInfo.Url, $OrtFallbackUrl) $PreferFast
	Download-Resumable $ortUrls $ortZip "ONNX Runtime ($($OrtInfo.Tag))" $StepIndex $TotalSteps
	$extractDir = Join-Path $TempDir "ort"
	Extract-ZipClean $ortZip $extractDir
	Get-ChildItem -Path $extractDir -Recurse -Include "onnxruntime*.dll" | ForEach-Object {
		Copy-Item $_.FullName (Join-Path $RuntimeBin $_.Name) -Force
	}
	Remove-Item -Recurse -Force $extractDir
	if (Test-FileNonEmpty (Join-Path $RuntimeBin "onnxruntime.dll")) {
		Remove-Item -Force -ErrorAction SilentlyContinue $ortZip
	}
	Write-Host "Installed onnxruntime.dll"
}

if ($NeedLlama) {
	$StepIndex += 1
	$llamaZip = Join-Path $TempDir $LlamaInfo.Name
	$fallbackUrl = if ($Backend -eq "Vulkan") { $LlamaVulkanFallbackUrl } else { $LlamaCudaFallbackUrl }
	$llamaUrls = Get-GitHubCandidateUrls @($LlamaInfo.Url, $fallbackUrl) $PreferFast
	Download-Resumable $llamaUrls $llamaZip "llama.cpp $Backend ($($LlamaInfo.Tag))" $StepIndex $TotalSteps

	if ($Backend -eq "Vulkan") {
		$extractDir = Join-Path $TempDir "llama-vulkan"
		Extract-ZipClean $llamaZip $extractDir
		Remove-Item -Force -ErrorAction SilentlyContinue (Join-Path $RuntimeBin "ggml-cuda.dll"), (Join-Path $RuntimeBin "cublas64_12.dll"), (Join-Path $RuntimeBin "cublasLt64_12.dll"), (Join-Path $RuntimeBin "cudart64_12.dll")
		Get-ChildItem -Path $extractDir -Recurse -Include "llama-server.exe","llama-server-impl.dll","llama-common.dll","llama.dll","mtmd.dll","ggml.dll","ggml-base.dll","ggml-vulkan.dll","ggml-cpu-*.dll","libomp.dll" | ForEach-Object {
			Copy-Item $_.FullName (Join-Path $RuntimeBin $_.Name) -Force
		}
		Remove-Item -Recurse -Force $extractDir
		if ((Test-FileNonEmpty (Join-Path $RuntimeBin "llama-server.exe")) -and (Test-FileNonEmpty (Join-Path $RuntimeBin "ggml-vulkan.dll")) -and (Test-FileNonEmpty (Join-Path $RuntimeBin "mtmd.dll"))) {
			Remove-Item -Force -ErrorAction SilentlyContinue $llamaZip
		}
		Write-Host "Installed llama-server.exe ($($LlamaInfo.Tag)) with Vulkan backend (ggml-vulkan.dll)"
	} else {
		$extractDir = Join-Path $TempDir "llama-cuda"
		Extract-ZipClean $llamaZip $extractDir
		Remove-Item -Force -ErrorAction SilentlyContinue (Join-Path $RuntimeBin "ggml-vulkan.dll")
		Get-ChildItem -Path $extractDir -Recurse -Include "llama-server.exe","llama-server-impl.dll","llama-common.dll","llama.dll","mtmd.dll","ggml.dll","ggml-base.dll","ggml-cuda.dll","ggml-cpu-*.dll","libomp.dll" | ForEach-Object {
			Copy-Item $_.FullName (Join-Path $RuntimeBin $_.Name) -Force
		}
		Remove-Item -Recurse -Force $extractDir
		if ((Test-FileNonEmpty (Join-Path $RuntimeBin "llama-server.exe")) -and (Test-FileNonEmpty (Join-Path $RuntimeBin "ggml-cuda.dll")) -and (Test-FileNonEmpty (Join-Path $RuntimeBin "mtmd.dll"))) {
			Remove-Item -Force -ErrorAction SilentlyContinue $llamaZip
		}
		if ($LlamaInfo.CudartUrl) {
			$StepIndex += 1
			$cudartZip = Join-Path $TempDir $LlamaInfo.CudartName
			$cudartUrls = Get-GitHubCandidateUrls @($LlamaInfo.CudartUrl, $LlamaCudartFallbackUrl) $PreferFast
			Download-Resumable $cudartUrls $cudartZip "llama.cpp CUDA 12.4 runtime DLLs ($($LlamaInfo.Tag))" $StepIndex $TotalSteps
			$cudartDir = Join-Path $TempDir "cudart"
			Extract-ZipClean $cudartZip $cudartDir
			Get-ChildItem -Path $cudartDir -Recurse -Include "*.dll" | ForEach-Object {
				Copy-Item $_.FullName (Join-Path $RuntimeBin $_.Name) -Force
			}
			Remove-Item -Recurse -Force $cudartDir
			Remove-Item -Force -ErrorAction SilentlyContinue $cudartZip
		}
		Write-Host "Installed llama-server.exe ($($LlamaInfo.Tag)) and CUDA 12.4 runtime DLLs"
	}
}

if ($NeedFfmpeg) {
	$StepIndex += 1
	$ffZip = Join-Path $TempDir "ffmpeg-master-latest-win64-gpl.zip"
	$ffUrls = Get-GitHubCandidateUrls @($FfmpegUrl) $PreferFast
	Download-Resumable $ffUrls $ffZip "FFmpeg Win64 GPL (optional)" $StepIndex $TotalSteps
	$extractDir = Join-Path $TempDir "ffmpeg"
	Extract-ZipClean $ffZip $extractDir
	$foundFfmpeg = Get-ChildItem -Path $extractDir -Recurse -Filter "ffmpeg.exe" | Select-Object -First 1
	if (-not $foundFfmpeg) {
		throw "Could not find ffmpeg.exe inside $ffZip."
	}
	Copy-Item $foundFfmpeg.FullName (Join-Path $RuntimeBin "ffmpeg.exe") -Force
	Remove-Item -Recurse -Force $extractDir
	if (Test-FileNonEmpty (Join-Path $RuntimeBin "ffmpeg.exe")) {
		Remove-Item -Force -ErrorAction SilentlyContinue $ffZip
	}
	Write-Host "Installed ffmpeg.exe"
}

Write-Host "Done. All selected portable runtime binaries installed under $RuntimeBin."
