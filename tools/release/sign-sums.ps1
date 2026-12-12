<#
.SYNOPSIS
  Generates SHA256SUMS.txt and signs it as SHA256SUMS.txt.sig for GitHub Releases.
.DESCRIPTION
  Master Download Manager's auto-updater verifies every release against
  crates/tools/keys/mdm-release.asc. Before publishing your own release:
    1. Generate or pick an OpenPGP key: gpg --quick-generate-key "Master Download Manager" default default never
    2. Export its ASCII-armored public key:
       gpg --armor --export "Master Download Manager" | Set-Content -Encoding Ascii crates\tools\keys\mdm-release.asc
    3. Rebuild the release binaries, then run this script in the dist folder:
       .\tools\release\sign-sums.ps1 -DistDir target\dist -Key "Master Download Manager"
#>
param(
  [string]$DistDir = "target\dist",
  [string]$Key = ""
)

$ErrorActionPreference = "Stop"
if (-not (Test-Path $DistDir)) { throw "Distribution directory not found: $DistDir" }
if (-not (Get-Command gpg -ErrorAction SilentlyContinue)) { throw "gpg is required on PATH to sign SHA256SUMS.txt" }

$files = Get-ChildItem -Path $DistDir -File | Where-Object { $_.Name -notin @("SHA256SUMS.txt", "SHA256SUMS.txt.sig") }
if (-not $files) { throw "No release artifacts found in $DistDir" }

$sumsPath = Join-Path $DistDir "SHA256SUMS.txt"
$lines = foreach ($f in $files | Sort-Object Name) {
  $h = (Get-FileHash -Path $f.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
  "$h  $($f.Name)"
}
[IO.File]::WriteAllLines($sumsPath, $lines, (New-Object Text.UTF8Encoding $false))

$sigPath = "$sumsPath.sig"
$gpgArgs = @("--batch", "--yes", "--armor", "--detach-sign", "--output", $sigPath)
if ($Key) { $gpgArgs += @("--local-user", $Key) }
$gpgArgs += $sumsPath
& gpg @gpgArgs
if ($LASTEXITCODE -ne 0) { throw "gpg detached signing failed" }

Write-Host "Generated $sumsPath and $sigPath"
