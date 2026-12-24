[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [string]$ZipPath,
    [switch]$AllowCurrentUser
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

if (-not (Test-Path -LiteralPath $ZipPath)) {
    throw "Package archive not found: $ZipPath"
}

$ExpectedEntries = @(
    "roarel.exe",
    "msvcp140.dll",
    "msvcp140_1.dll",
    "vcruntime140.dll",
    "vcruntime140_1.dll",
    "config.toml",
    "README.md",
    "scripts/fetch-runtime.ps1",
    "scripts/fetch-models.ps1",
    "data/"
)

$BinaryExtensions = @(".exe", ".dll")

$SecretPatterns = @(
    @{ Name = "PRIVATE KEY"; Regex = '-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----' },
    @{ Name = "sk- token"; Regex = '(?<![A-Za-z0-9_-])sk-[A-Za-z0-9_-]{20,}' },
    @{ Name = "ghp_ token"; Regex = '(?<![A-Za-z0-9_])ghp_[A-Za-z0-9]{20,}' },
    @{ Name = "github_pat_ token"; Regex = '(?<![A-Za-z0-9_])github_pat_[A-Za-z0-9_]{20,}' },
    @{ Name = "hf_ token"; Regex = '(?<![A-Za-z0-9_])hf_[A-Za-z0-9]{20,}' },
    @{ Name = "AWS access key"; Regex = '(?<![A-Za-z0-9])(?:AKIA|ASIA)[0-9A-Z]{16}(?![A-Za-z0-9])' },
    @{ Name = "Google API key (AIza)"; Regex = '(?<![A-Za-z0-9_-])AIza[0-9A-Za-z_-]{35}' },
    @{ Name = "Slack token (xox)"; Regex = '(?<![A-Za-z0-9_-])xox[baprs]-[0-9A-Za-z-]{10,}' },
    @{ Name = "URL credentials"; Regex = 'https?://[A-Za-z0-9._%+-]+:[A-Za-z0-9._~!$&''()*+,;=%-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}' }
)

$UserPathPatterns = @(
    @{ Name = "Windows user profile path"; Regex = '(?i)[A-Za-z]:[\\/]+Users[\\/]+([^\\/\r\n"''<>|\s]+)' },
    @{ Name = "Windows legacy profile path"; Regex = '(?i)[A-Za-z]:[\\/]+Documents and Settings[\\/]+([^\\/\r\n"''<>|\s]+)' },
    @{ Name = "Unix/macOS home path"; Regex = '(?<![A-Za-z0-9._-])/(?:Users|home)/([^/\r\n"''<>|\s]+)' }
)

function Read-ZipEntryBytes {
    param([Parameter(Mandatory = $true)][System.IO.Compression.ZipArchiveEntry]$Entry)
    $stream = $Entry.Open()
    $ms = [System.IO.MemoryStream]::new()
    try {
        $stream.CopyTo($ms)
        return $ms.ToArray()
    } finally {
        $ms.Dispose()
        $stream.Dispose()
    }
}

function Assert-ValidPeHeader {
    param(
        [Parameter(Mandatory = $true)][string]$EntryName,
        [Parameter(Mandatory = $true)][byte[]]$Bytes
    )

    if ($Bytes.Length -lt 64) {
        throw "PE entry '$EntryName' is too small ($($Bytes.Length) bytes)"
    }
    if ($Bytes[0] -ne 0x4D -or $Bytes[1] -ne 0x5A) {
        throw "PE entry '$EntryName' does not start with a valid 'MZ' header"
    }

    $peOffset = [System.BitConverter]::ToUInt32($Bytes, 0x3C)
    if ($peOffset -gt ($Bytes.Length - 4)) {
        throw "PE entry '$EntryName' has an out-of-range PE header offset ($peOffset)"
    }
    if ($Bytes[$peOffset] -ne 0x50 -or $Bytes[$peOffset + 1] -ne 0x45 -or $Bytes[$peOffset + 2] -ne 0x00 -or $Bytes[$peOffset + 3] -ne 0x00) {
        throw "PE entry '$EntryName' is missing a valid 'PE\0\0' signature at offset $peOffset"
    }
}

Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem

$resolvedZip = (Resolve-Path -LiteralPath $ZipPath).Path
$zip = [System.IO.Compression.ZipFile]::OpenRead($resolvedZip)
$failures = [System.Collections.Generic.List[string]]::new()

try {
    $seenExact = [System.Collections.Generic.HashSet[string]]::new([System.StringComparer]::Ordinal)
    $seenCaseInsensitive = [System.Collections.Generic.HashSet[string]]::new([System.StringComparer]::OrdinalIgnoreCase)
    $actualEntries = [System.Collections.Generic.List[string]]::new()

    foreach ($entry in $zip.Entries) {
        $name = $entry.FullName
        $actualEntries.Add($name)

        if (-not $seenExact.Add($name)) {
            $failures.Add("Duplicate ZIP entry: '$name'")
        } elseif (-not $seenCaseInsensitive.Add($name)) {
            $failures.Add("Case-insensitive duplicate ZIP entry: '$name'")
        }
    }

    $expectedSet = [System.Collections.Generic.HashSet[string]]::new([System.StringComparer]::Ordinal)
    foreach ($expected in $ExpectedEntries) {
        $null = $expectedSet.Add($expected)
    }

    foreach ($expected in $ExpectedEntries) {
        if (-not $seenExact.Contains($expected)) {
            $failures.Add("Missing expected ZIP entry: '$expected'")
        }
    }
    foreach ($actual in $actualEntries) {
        if (-not $expectedSet.Contains($actual)) {
            $failures.Add("Unexpected extra ZIP entry: '$actual'")
        }
    }

    $currentUser = $env:USERNAME
    $currentProfile = $env:USERPROFILE

    foreach ($entry in $zip.Entries) {
        $name = $entry.FullName

        if ($name.EndsWith("/")) {
            if ($entry.Length -ne 0) {
                $failures.Add("Directory entry '$name' must be empty (length=$($entry.Length))")
            }
            continue
        }

        if ($entry.Length -eq 0) {
            $failures.Add("File entry '$name' is empty (0 bytes)")
            continue
        }

        $bytes = Read-ZipEntryBytes -Entry $entry
        $ext = [System.IO.Path]::GetExtension($name).ToLowerInvariant()
        $isBinary = $BinaryExtensions -contains $ext

        if ($isBinary) {
            try {
                Assert-ValidPeHeader -EntryName $name -Bytes $bytes
            } catch {
                $failures.Add($_.Exception.Message)
            }

            $asciiText = [System.Text.Encoding]::ASCII.GetString($bytes)
            foreach ($pattern in $SecretPatterns) {
                if ([regex]::IsMatch($asciiText, $pattern.Regex)) {
                    $failures.Add("Potential secret ($($pattern.Name)) detected in binary entry '$name'")
                }
            }
        } else {
            $text = [System.Text.Encoding]::UTF8.GetString($bytes)

            foreach ($pattern in $SecretPatterns) {
                if ([regex]::IsMatch($text, $pattern.Regex)) {
                    $failures.Add("Potential secret ($($pattern.Name)) detected in entry '$name'")
                }
            }

            foreach ($pattern in $UserPathPatterns) {
                $matches = [regex]::Matches($text, $pattern.Regex)
                foreach ($m in $matches) {
                    $matchedUser = $m.Groups[1].Value
                    if ($AllowCurrentUser -and $currentUser -and $matchedUser.Equals($currentUser, [System.StringComparison]::OrdinalIgnoreCase)) {
                        continue
                    }
                    $failures.Add("Leaked local user profile path ($($pattern.Name)) detected in entry '$name': $($m.Value)")
                }
            }

            if (-not $AllowCurrentUser -and $currentProfile) {
                $profileForward = $currentProfile -replace "\\", "/"
                if ($text.IndexOf($currentProfile, [System.StringComparison]::OrdinalIgnoreCase) -ge 0 -or
                    $text.IndexOf($profileForward, [System.StringComparison]::OrdinalIgnoreCase) -ge 0) {
                    $failures.Add("Leaked current user profile path detected in entry '$name'")
                }
            }
        }
    }
} finally {
    $zip.Dispose()
}

if ($failures.Count -gt 0) {
    $message = "Windows package verification FAILED for '$resolvedZip':`n - " + ($failures -join "`n - ")
    throw $message
}

Write-Host "Verified Windows portable package ($($ExpectedEntries.Count) entries, PE headers valid, no leaked paths or secrets): $resolvedZip"
