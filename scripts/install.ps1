#Requires -Version 5.1
# jvm — Java Version Manager
# Cloud installer for Windows (PowerShell)
#
# Downloads a pre-built binary from GitHub Releases — no Rust required.
#
# Usage:
#   irm https://raw.githubusercontent.com/Adrian-ror/jvm/main/scripts/install.ps1 | iex
#
# Environment variables:
#   JVM_INSTALL_DIR   Override install directory  (default: %USERPROFILE%\.jvm\bin)
#   JVM_VERSION       Install a specific version  (default: latest)
#   JVM_SKIP_TEST     Skip post-install check     (default: false)
#

Set-StrictMode -Version Latest
$ErrorActionPreference   = "Stop"
$ProgressPreference      = "SilentlyContinue"   # Speeds up Invoke-WebRequest / Invoke-RestMethod

# ── Configuration ─────────────────────────────────────────────────────────────

$GitHubRepo = "Adrian-ror/jvm"
$BinName    = "jvm.exe"
$InstallDir = if ($env:JVM_INSTALL_DIR) { $env:JVM_INSTALL_DIR }
              else { Join-Path $env:USERPROFILE ".jvm" "bin" }
$Version    = if ($env:JVM_VERSION)     { $env:JVM_VERSION }     else { "" }
$SkipTest   = $env:JVM_SKIP_TEST -eq "true"

# ── Helpers ───────────────────────────────────────────────────────────────────

function Write-Info    { param($m) Write-Host "-> $m" -ForegroundColor Cyan }
function Write-Ok      { param($m) Write-Host "   [OK] $m" -ForegroundColor Green }
function Write-Warn    { param($m) Write-Host "   [!!] $m" -ForegroundColor Yellow }
function Write-Fail    { param($m) Write-Host "   [X]  $m" -ForegroundColor Red; exit 1 }

# ── Detect architecture ───────────────────────────────────────────────────────

Write-Info "Detecting platform..."

$Arch = switch ($env:PROCESSOR_ARCHITECTURE) {
    "AMD64" { "x86_64" }
    "ARM64" { "aarch64" }
    default { Write-Fail "Unsupported architecture: $($env:PROCESSOR_ARCHITECTURE)" }
}

$Target = "${Arch}-pc-windows-msvc"
Write-Ok "Windows / $Arch -> $Target"

# ── Resolve version ───────────────────────────────────────────────────────────

if ([string]::IsNullOrEmpty($Version)) {
    Write-Info "Fetching latest release from GitHub..."
    $rel = Invoke-RestMethod "https://api.github.com/repos/$GitHubRepo/releases/latest"
    $Version = $rel.tag_name
    if ([string]::IsNullOrEmpty($Version)) {
        Write-Fail "Could not determine latest version. Set JVM_VERSION=v0.1.0 to override."
    }
}

Write-Ok "Version: $Version"

# ── Download ──────────────────────────────────────────────────────────────────

$Archive = "jvm-$Version-$Target.zip"
$BaseUrl = "https://github.com/$GitHubRepo/releases/download/$Version"

Write-Info "Downloading $Archive..."

$TmpDir = Join-Path ([System.IO.Path]::GetTempPath()) ([System.Guid]::NewGuid().ToString())
New-Item -ItemType Directory -Path $TmpDir | Out-Null

try {
    Invoke-WebRequest "$BaseUrl/$Archive" -OutFile "$TmpDir\$Archive" -UseBasicParsing

    # ── Verify checksum ───────────────────────────────────────────────────────

    try {
        Invoke-WebRequest "$BaseUrl/$Archive.sha256" -OutFile "$TmpDir\$Archive.sha256" -UseBasicParsing
        Write-Info "Verifying SHA-256 checksum..."
        $expected = ((Get-Content "$TmpDir\$Archive.sha256" -Raw).Trim().Split()[0]).ToUpper()
        $actual   = (Get-FileHash "$TmpDir\$Archive" -Algorithm SHA256).Hash.ToUpper()
        if ($expected -ne $actual) {
            Write-Fail "Checksum mismatch! Expected $expected but got $actual"
        }
        Write-Ok "Checksum OK"
    } catch {
        Write-Warn "No checksum file found -- skipping verification"
    }

    # ── Extract ───────────────────────────────────────────────────────────────

    Expand-Archive "$TmpDir\$Archive" -DestinationPath $TmpDir -Force
    $BinSrc = Join-Path $TmpDir $BinName
    if (-not (Test-Path $BinSrc)) {
        Write-Fail "Binary not found in archive (expected: $BinName)"
    }

    # ── Install ───────────────────────────────────────────────────────────────

    Write-Info "Installing to $InstallDir..."
    if (-not (Test-Path $InstallDir)) {
        New-Item -ItemType Directory -Path $InstallDir -Force | Out-Null
    }
    Copy-Item $BinSrc (Join-Path $InstallDir $BinName) -Force
    Write-Ok "Installed: $InstallDir\$BinName"

    # ── Configure PATH ────────────────────────────────────────────────────────

    $userPath = [Environment]::GetEnvironmentVariable("PATH", "User")
    if ($null -eq $userPath) { $userPath = "" }

    if ($userPath -like "*$InstallDir*") {
        Write-Ok "Already in PATH"
    } else {
        [Environment]::SetEnvironmentVariable("PATH", "$userPath;$InstallDir", "User")
        $env:PATH = "$env:PATH;$InstallDir"
        Write-Ok "Added to user PATH"
    }

    # ── Verify ────────────────────────────────────────────────────────────────

    if (-not $SkipTest) {
        try {
            $ver = & "$InstallDir\$BinName" --version 2>&1
            Write-Ok $ver
        } catch {
            Write-Warn "Could not verify installation. Open a new terminal and run: jvm --version"
        }
    }

    # ── Summary ───────────────────────────────────────────────────────────────

    Write-Host ""
    Write-Host "  jvm $Version installed successfully!" -ForegroundColor Green
    Write-Host ""
    Write-Host "  Restart your terminal, then:"
    Write-Host "    jvm ls-remote     # List available JDK versions"
    Write-Host "    jvm install 21    # Install JDK 21"
    Write-Host "    jvm use 21        # Switch to JDK 21"
    Write-Host ""

} finally {
    Remove-Item $TmpDir -Recurse -Force -ErrorAction SilentlyContinue
}
