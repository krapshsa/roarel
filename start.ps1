param(
	[switch]$Rebuild
)

$ErrorActionPreference = "Stop"
$RootDir = $PSScriptRoot
Push-Location $RootDir
try {
	$RuntimeBin = Join-Path $RootDir "runtime\bin"
	if (Test-Path $RuntimeBin) {
		$env:PATH = "$RuntimeBin;$env:PATH"
		$env:ORT_DYLIB_PATH = Join-Path $RuntimeBin "onnxruntime.dll"
	}

	$PortableExe = Join-Path $RootDir "roarel.exe"
	$TargetExe = Join-Path $RootDir "target\release\roarel.exe"
	if (-not $Rebuild -and (Test-Path $PortableExe)) {
		$AppExe = $PortableExe
	} else {
		$AppExe = $TargetExe
		if ($Rebuild -or -not (Test-Path $AppExe)) {
			Write-Host "Building release binary..."
			cargo build --offline --release -p roarel
			if ($LASTEXITCODE -ne 0) {
				throw "Release build failed with exit code $LASTEXITCODE"
			}
		}
	}

	Start-Process -FilePath $AppExe -WorkingDirectory $RootDir
} finally {
	Pop-Location
}
