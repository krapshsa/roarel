param(
	[switch]$Release
)

$ErrorActionPreference = "Stop"
$RootDir = Split-Path -Parent $PSScriptRoot
Push-Location $RootDir
try {
	$RuntimeBin = Join-Path $RootDir "runtime\bin"
	if (Test-Path $RuntimeBin) {
		$env:PATH = "$RuntimeBin;$env:PATH"
		$env:ORT_DYLIB_PATH = Join-Path $RuntimeBin "onnxruntime.dll"
	}
	if ($Release) {
		cargo run --release -p roarel
	} else {
		cargo run -p roarel
	}
} finally {
	Pop-Location
}
