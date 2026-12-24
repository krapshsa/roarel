[CmdletBinding()]
param(
    [string]$OutDir = "dist",
    [string]$ZipName = "roarel-windows-x64.zip",
    [switch]$SkipBuild,
    [switch]$Offline,
    [switch]$SkipVerify,
    [switch]$Locked,
    [switch]$OfficialRelease
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$OutDirPath = if ([System.IO.Path]::IsPathRooted($OutDir)) {
    $OutDir
} else {
    Join-Path $RepoRoot $OutDir
}

$RequiredCrtDlls = @(
    "msvcp140.dll",
    "msvcp140_1.dll",
    "vcruntime140.dll",
    "vcruntime140_1.dll"
)

function Get-VsInstallPaths {
    $paths = [System.Collections.Generic.List[string]]::new()
    $seen = [System.Collections.Generic.HashSet[string]]::new([System.StringComparer]::OrdinalIgnoreCase)

    $vswhereCandidates = @(
        (Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer\vswhere.exe"),
        (Join-Path $env:ProgramFiles "Microsoft Visual Studio\Installer\vswhere.exe")
    ) | Where-Object { $_ -and (Test-Path -LiteralPath $_) }

    foreach ($vswhere in $vswhereCandidates) {
        $found = & $vswhere -all -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -sort -property installationPath 2>$null
        foreach ($line in $found) {
            $trimmed = $line.Trim()
            if ($trimmed -and (Test-Path -LiteralPath $trimmed) -and $seen.Add($trimmed)) {
                $paths.Add($trimmed)
            }
        }
    }

    $vsRoots = @(
        (Join-Path $env:ProgramFiles "Microsoft Visual Studio"),
        (Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio")
    ) | Where-Object { $_ -and (Test-Path -LiteralPath $_) }

    foreach ($root in $vsRoots) {
        $yearDirs = Get-ChildItem -Path $root -Directory -ErrorAction SilentlyContinue | Sort-Object Name -Descending
        foreach ($yearDir in $yearDirs) {
            $editionDirs = Get-ChildItem -Path $yearDir.FullName -Directory -ErrorAction SilentlyContinue
            foreach ($editionDir in $editionDirs) {
                if ($seen.Add($editionDir.FullName)) {
                    $paths.Add($editionDir.FullName)
                }
            }
        }
    }

    return $paths.ToArray()
}

function Import-MsvcEnvironmentIfNeeded {
    if (Get-Command cl.exe -ErrorAction SilentlyContinue) {
        return
    }

    $vcvarsPath = $null
    foreach ($installPath in (Get-VsInstallPaths)) {
        $candidate = Join-Path $installPath "VC\Auxiliary\Build\vcvars64.bat"
        if (Test-Path -LiteralPath $candidate) {
            $vcvarsPath = $candidate
            break
        }
    }

    if (-not $vcvarsPath) {
        throw "cl.exe is not on PATH and vcvars64.bat could not be located. Install Visual Studio C++ x64 build tools."
    }

    Write-Host "Loading MSVC x64 environment from $vcvarsPath"
    $envDump = & cmd.exe /d /s /c "call `"$vcvarsPath`" >nul 2>&1 && set"
    if ($LASTEXITCODE -ne 0) {
        throw "Failed to initialize MSVC environment via $vcvarsPath (exit $LASTEXITCODE)"
    }

    foreach ($entry in $envDump) {
        $eqIdx = $entry.IndexOf("=")
        if ($eqIdx -gt 0) {
            $name = $entry.Substring(0, $eqIdx)
            $value = $entry.Substring($eqIdx + 1)
            [System.Environment]::SetEnvironmentVariable($name, $value, "Process")
        }
    }

    if (-not (Get-Command cl.exe -ErrorAction SilentlyContinue)) {
        throw "vcvars64.bat completed but cl.exe is still not available on PATH."
    }
}

function Find-MsvcCrtDirectory {
    $candidateDirs = [System.Collections.Generic.List[string]]::new()
    $seen = [System.Collections.Generic.HashSet[string]]::new([System.StringComparer]::OrdinalIgnoreCase)

    $addCrtMatches = {
        param([string]$BaseRedistDir)
        if (-not $BaseRedistDir -or -not (Test-Path -LiteralPath $BaseRedistDir)) {
            return
        }
        $x64Dir = Join-Path $BaseRedistDir "x64"
        if (Test-Path -LiteralPath $x64Dir) {
            $crtDirs = Get-ChildItem -Path $x64Dir -Directory -Filter "Microsoft.VC*.CRT" -ErrorAction SilentlyContinue |
                Sort-Object Name -Descending
            foreach ($dir in $crtDirs) {
                if ($seen.Add($dir.FullName)) {
                    $candidateDirs.Add($dir.FullName)
                }
            }
        }
    }

    if ($env:VCToolsRedistDir) {
        & $addCrtMatches $env:VCToolsRedistDir
    }

    foreach ($installPath in (Get-VsInstallPaths)) {
        $redistRoot = Join-Path $installPath "VC\Redist\MSVC"
        if (Test-Path -LiteralPath $redistRoot) {
            $versionDirs = Get-ChildItem -Path $redistRoot -Directory -ErrorAction SilentlyContinue |
                Sort-Object Name -Descending
            foreach ($verDir in $versionDirs) {
                & $addCrtMatches $verDir.FullName
            }
        }
    }

    foreach ($dir in $candidateDirs) {
        $allPresent = $true
        foreach ($dll in $RequiredCrtDlls) {
            if (-not (Test-Path -LiteralPath (Join-Path $dir $dll))) {
                $allPresent = $false
                break
            }
        }
        if ($allPresent) {
            return $dir
        }
    }

    throw "Could not locate an MSVC x64 CRT redistributable directory containing all required DLLs: $($RequiredCrtDlls -join ', ')"
}

function Assert-EmbeddedWindowsIcon {
    param([Parameter(Mandatory = $true)][string]$ExePath)

    if (-not ("RoarelPortableIconVerifier" -as [type])) {
        Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;

public static class RoarelPortableIconVerifier {
    [DllImport("shell32.dll", CharSet = CharSet.Unicode)]
    public static extern uint ExtractIconExW(
        string lpszFile,
        int nIconIndex,
        IntPtr[] phiconLarge,
        IntPtr[] phiconSmall,
        uint nIcons
    );

    public static uint GetIconCount(string path) {
        return ExtractIconExW(path, -1, null, null, 0);
    }
}
"@
    }

    $iconCount = [RoarelPortableIconVerifier]::GetIconCount($ExePath)
    if ($iconCount -eq [uint32]::MaxValue -or $iconCount -lt 1) {
        throw "Embedded Windows icon check failed for '$ExePath': ExtractIconExW returned $iconCount (expected >= 1)"
    }
    Write-Host "Verified embedded Windows icon in roarel.exe (icon count: $iconCount)."
}

if (-not $SkipBuild) {
    Import-MsvcEnvironmentIfNeeded

    $cargoArgs = [System.Collections.Generic.List[string]]::new()
    $cargoArgs.Add("build")
    $cargoArgs.Add("--release")
    $cargoArgs.Add("-p")
    $cargoArgs.Add("roarel")
    $cargoArgs.Add("--bin")
    $cargoArgs.Add("roarel")
    if ($OfficialRelease) {
        $cargoArgs.Add("--features")
        $cargoArgs.Add("official-release")
    }
    if ($Locked) {
        $cargoArgs.Add("--locked")
    }
    if ($Offline) {
        $cargoArgs.Add("--offline")
    }

    Write-Host "Running: cargo $($cargoArgs -join ' ')"
    Push-Location $RepoRoot
    try {
        & cargo @cargoArgs
        if ($LASTEXITCODE -ne 0) {
            throw "cargo build failed with exit code $LASTEXITCODE"
        }
    } finally {
        Pop-Location
    }
}

$targetDir = if ($env:CARGO_TARGET_DIR) {
    if ([System.IO.Path]::IsPathRooted($env:CARGO_TARGET_DIR)) {
        $env:CARGO_TARGET_DIR
    } else {
        Join-Path $RepoRoot $env:CARGO_TARGET_DIR
    }
} else {
    Join-Path $RepoRoot "target"
}

$exePath = Join-Path $targetDir "release\roarel.exe"
if (-not (Test-Path -LiteralPath $exePath)) {
    throw "Release binary not found at $exePath"
}

if (-not $SkipVerify) {
    Assert-EmbeddedWindowsIcon -ExePath $exePath
}

$crtDir = Find-MsvcCrtDirectory
Write-Host "Using MSVC x64 CRT DLLs from: $crtDir"

$stageFiles = @(
    @{ Source = $exePath; Entry = "roarel.exe" },
    @{ Source = (Join-Path $crtDir "msvcp140.dll"); Entry = "msvcp140.dll" },
    @{ Source = (Join-Path $crtDir "msvcp140_1.dll"); Entry = "msvcp140_1.dll" },
    @{ Source = (Join-Path $crtDir "vcruntime140.dll"); Entry = "vcruntime140.dll" },
    @{ Source = (Join-Path $crtDir "vcruntime140_1.dll"); Entry = "vcruntime140_1.dll" },
    @{ Source = (Join-Path $RepoRoot "config.toml"); Entry = "config.toml" },
    @{ Source = (Join-Path $RepoRoot "README.md"); Entry = "README.md" },
    @{ Source = (Join-Path $RepoRoot "scripts\fetch-runtime.ps1"); Entry = "scripts/fetch-runtime.ps1" },
    @{ Source = (Join-Path $RepoRoot "scripts\fetch-models.ps1"); Entry = "scripts/fetch-models.ps1" }
)

foreach ($item in $stageFiles) {
    if (-not (Test-Path -LiteralPath $item.Source)) {
        throw "Required package source file not found: $($item.Source)"
    }
}

New-Item -ItemType Directory -Force -Path $OutDirPath | Out-Null
$zipPath = Join-Path $OutDirPath $ZipName

$tempStageDir = Join-Path ([System.IO.Path]::GetTempPath()) ("roarel-stage-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Force -Path $tempStageDir | Out-Null

Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem

try {
    foreach ($item in $stageFiles) {
        $relWinPath = $item.Entry -replace "/", "\"
        $destPath = Join-Path $tempStageDir $relWinPath
        $destParent = Split-Path -Parent $destPath
        if (-not (Test-Path -LiteralPath $destParent)) {
            New-Item -ItemType Directory -Force -Path $destParent | Out-Null
        }
        Copy-Item -LiteralPath $item.Source -Destination $destPath -Force
    }
    New-Item -ItemType Directory -Force -Path (Join-Path $tempStageDir "data") | Out-Null

    if (Test-Path -LiteralPath $zipPath) {
        Remove-Item -LiteralPath $zipPath -Force
    }

    $zip = [System.IO.Compression.ZipFile]::Open($zipPath, [System.IO.Compression.ZipArchiveMode]::Create)
    try {
        foreach ($item in $stageFiles) {
            $relWinPath = $item.Entry -replace "/", "\"
            $stagedFile = Join-Path $tempStageDir $relWinPath
            $null = [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
                $zip,
                $stagedFile,
                $item.Entry,
                [System.IO.Compression.CompressionLevel]::Optimal
            )
        }
        $null = $zip.CreateEntry("data/")
    } finally {
        $zip.Dispose()
    }
} finally {
    if (Test-Path -LiteralPath $tempStageDir) {
        Remove-Item -LiteralPath $tempStageDir -Recurse -Force -ErrorAction SilentlyContinue
    }
}

$zipSizeMb = [math]::Round((Get-Item -LiteralPath $zipPath).Length / 1MB, 2)
Write-Host "Created portable package: $zipPath ($zipSizeMb MB)"

if (-not $SkipVerify) {
    $verifyScript = Join-Path $PSScriptRoot "verify-windows-package.ps1"
    if (-not (Test-Path -LiteralPath $verifyScript)) {
        throw "Verification script not found at $verifyScript"
    }
    & $verifyScript -ZipPath $zipPath
}
