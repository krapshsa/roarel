param(
	[switch]$CheckOnly,
	[switch]$IncludeYtDlp,
	[ValidateSet("Vulkan", "Cuda")]
	[string]$Backend = "Vulkan",
	[switch]$ForceLlama
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
$RootDir = Split-Path -Parent $PSScriptRoot
$RuntimeBin = Join-Path $RootDir "runtime\bin"
$TempDir = Join-Path $RootDir "runtime\tmp"

$BackendDllName = if ($Backend -eq "Vulkan") { "ggml-vulkan.dll" } else { "ggml-cuda.dll" }
$ExpectedFiles = @(
	@{ Name = "onnxruntime.dll"; Path = (Join-Path $RuntimeBin "onnxruntime.dll"); RequiredIn = "CPU ONNX speech & acoustics" },
	@{ Name = "llama-server.exe"; Path = (Join-Path $RuntimeBin "llama-server.exe"); RequiredIn = "Offline $Backend LLM & Qwen3-TTS" },
	@{ Name = $BackendDllName; Path = (Join-Path $RuntimeBin $BackendDllName); RequiredIn = "Offline $Backend GPU runtime" },
	@{ Name = "ffmpeg.exe"; Path = (Join-Path $RuntimeBin "ffmpeg.exe"); RequiredIn = "Audio convert & warmup clips" },
	@{ Name = "ffprobe.exe"; Path = (Join-Path $RuntimeBin "ffprobe.exe"); RequiredIn = "Media duration probe" }
)

if ($IncludeYtDlp) {
	$ExpectedFiles += @{ Name = "yt-dlp.exe"; Path = (Join-Path $RuntimeBin "yt-dlp.exe"); RequiredIn = "Optional URL ingest" }
}

Write-Host "Runtime directory: $RuntimeBin (llama.cpp backend: $Backend)"
$Missing = @()
foreach ($item in $ExpectedFiles) {
	if (Test-Path $item.Path) {
		Write-Host ("[OK]      {0,-18} ({1})" -f $item.Name, $item.RequiredIn)
	} else {
		Write-Host ("[MISSING] {0,-18} ({1})" -f $item.Name, $item.RequiredIn)
		$Missing += $item
	}
}

if ($CheckOnly) {
	Write-Host ("Check complete. Missing count: {0}" -f $Missing.Count)
	exit 0
}

New-Item -ItemType Directory -Force -Path $RuntimeBin | Out-Null
New-Item -ItemType Directory -Force -Path $TempDir | Out-Null
Add-Type -AssemblyName System.IO.Compression.FileSystem

function Download-Fast($Url, $Dest) {
	Write-Host "Downloading $Url -> $Dest"
	& curl.exe -L --fail --retry 3 -C - --silent --show-error -o $Dest $Url
	if ($LASTEXITCODE -ne 0) {
		throw "curl failed downloading $Url (exit $LASTEXITCODE)"
	}
}

function Extract-ZipClean($ZipPath, $DestDir) {
	if (Test-Path $DestDir) { Remove-Item -Recurse -Force $DestDir }
	[System.IO.Compression.ZipFile]::ExtractToDirectory($ZipPath, $DestDir)
}

if (-not (Test-Path (Join-Path $RuntimeBin "onnxruntime.dll"))) {
	Write-Host "Fetching ONNX Runtime Windows x64 release..."
	$ortRelease = Invoke-RestMethod -Uri "https://api.github.com/repos/microsoft/onnxruntime/releases/latest" -Headers @{ "User-Agent" = "roarel" }
	$ortAsset = $ortRelease.assets | Where-Object { $_.name -match "^onnxruntime-win-x64-[0-9.]+\.zip$" } | Select-Object -First 1
	if (-not $ortAsset) { throw "Could not locate onnxruntime-win-x64 zip." }
	$ortZip = Join-Path $TempDir $ortAsset.name
	Download-Fast $ortAsset.browser_download_url $ortZip
	$extractDir = Join-Path $TempDir "ort"
	Extract-ZipClean $ortZip $extractDir
	Get-ChildItem -Path $extractDir -Recurse -Include "onnxruntime*.dll" | ForEach-Object {
		Copy-Item $_.FullName (Join-Path $RuntimeBin $_.Name) -Force
	}
	Write-Host "Installed onnxruntime.dll"
}

$llamaExe = Join-Path $RuntimeBin "llama-server.exe"
$hasBackendDll = if ($Backend -eq "Vulkan") {
	Test-Path (Join-Path $RuntimeBin "ggml-vulkan.dll")
} else {
	Test-Path (Join-Path $RuntimeBin "ggml-cuda.dll")
}

if ($ForceLlama -or -not (Test-Path $llamaExe) -or -not $hasBackendDll) {
	Write-Host "Fetching latest llama.cpp Windows $Backend release..."
	$releases = Invoke-RestMethod -Uri "https://api.github.com/repos/ggml-org/llama.cpp/releases?per_page=10" -Headers @{ "User-Agent" = "roarel" }
	if ($Backend -eq "Vulkan") {
		$release = $releases | Where-Object { $_.assets | Where-Object { $_.name -match "bin-win-vulkan-x64\.zip$" } } | Select-Object -First 1
		if (-not $release) { throw "Could not locate Windows Vulkan x64 zip in recent llama.cpp releases." }
		$asset = $release.assets | Where-Object { $_.name -match "bin-win-vulkan-x64\.zip$" } | Select-Object -First 1
		$llamaZip = Join-Path $TempDir $asset.name
		Download-Fast $asset.browser_download_url $llamaZip
		$extractDir = Join-Path $TempDir "llama-vulkan"
		Extract-ZipClean $llamaZip $extractDir
		Remove-Item -Force -ErrorAction SilentlyContinue (Join-Path $RuntimeBin "ggml-cuda.dll"), (Join-Path $RuntimeBin "cublas64_12.dll"), (Join-Path $RuntimeBin "cublasLt64_12.dll"), (Join-Path $RuntimeBin "cudart64_12.dll")
		Get-ChildItem -Path $extractDir -Recurse -Include "llama-server.exe","llama-server-impl.dll","llama-common.dll","llama.dll","mtmd.dll","ggml.dll","ggml-base.dll","ggml-vulkan.dll","ggml-cpu-*.dll","libomp.dll" | ForEach-Object {
			Copy-Item $_.FullName (Join-Path $RuntimeBin $_.Name) -Force
		}
		Write-Host "Installed llama-server.exe ($($release.tag_name)) with Vulkan backend (ggml-vulkan.dll)"
	} else {
		$release = $releases | Where-Object { $_.assets | Where-Object { $_.name -match "bin-win-cuda-12\.4-x64\.zip$" } } | Select-Object -First 1
		if (-not $release) { throw "Could not locate Windows CUDA 12.4 x64 zip in recent llama.cpp releases." }
		$asset = $release.assets | Where-Object { $_.name -match "bin-win-cuda-12\.4-x64\.zip$" -and $_.name -notmatch "cudart" } | Select-Object -First 1
		$llamaZip = Join-Path $TempDir $asset.name
		Download-Fast $asset.browser_download_url $llamaZip
		$extractDir = Join-Path $TempDir "llama-cuda"
		Extract-ZipClean $llamaZip $extractDir
		Remove-Item -Force -ErrorAction SilentlyContinue (Join-Path $RuntimeBin "ggml-vulkan.dll")
		Get-ChildItem -Path $extractDir -Recurse -Include "llama-server.exe","llama-server-impl.dll","llama-common.dll","llama.dll","mtmd.dll","ggml.dll","ggml-base.dll","ggml-cuda.dll","ggml-cpu-*.dll","libomp.dll" | ForEach-Object {
			Copy-Item $_.FullName (Join-Path $RuntimeBin $_.Name) -Force
		}
		$cudart = $release.assets | Where-Object { $_.name -match "cudart-llama-bin-win-cuda-12\.4-x64\.zip$" } | Select-Object -First 1
		if ($cudart) {
			$cudartZip = Join-Path $TempDir $cudart.name
			Download-Fast $cudart.browser_download_url $cudartZip
			$cudartDir = Join-Path $TempDir "cudart"
			Extract-ZipClean $cudartZip $cudartDir
			Get-ChildItem -Path $cudartDir -Recurse -Include "*.dll" | ForEach-Object {
				Copy-Item $_.FullName (Join-Path $RuntimeBin $_.Name) -Force
			}
		}
		Write-Host "Installed llama-server.exe ($($release.tag_name)) and CUDA 12.4 runtime DLLs"
	}
}

if (-not (Test-Path (Join-Path $RuntimeBin "ffmpeg.exe"))) {
	Write-Host "Fetching FFmpeg Windows x64 release from GitHub..."
	$ffZip = Join-Path $TempDir "ffmpeg-master-latest-win64-gpl.zip"
	Download-Fast "https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip" $ffZip
	$extractDir = Join-Path $TempDir "ffmpeg"
	Extract-ZipClean $ffZip $extractDir
	$foundFfmpeg = Get-ChildItem -Path $extractDir -Recurse -Filter "ffmpeg.exe" | Select-Object -First 1
	$foundFfprobe = Get-ChildItem -Path $extractDir -Recurse -Filter "ffprobe.exe" | Select-Object -First 1
	if ($foundFfmpeg) { Copy-Item $foundFfmpeg.FullName (Join-Path $RuntimeBin "ffmpeg.exe") -Force }
	if ($foundFfprobe) { Copy-Item $foundFfprobe.FullName (Join-Path $RuntimeBin "ffprobe.exe") -Force }
	Write-Host "Installed ffmpeg.exe and ffprobe.exe"
}

if ($IncludeYtDlp -and -not (Test-Path (Join-Path $RuntimeBin "yt-dlp.exe"))) {
	Download-Fast "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp.exe" (Join-Path $RuntimeBin "yt-dlp.exe")
}

Write-Host "Done. All portable runtime binaries installed under $RuntimeBin."
