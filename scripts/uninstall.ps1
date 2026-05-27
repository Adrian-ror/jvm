#Requires -Version 5.1
# jvm — Java Version Manager
# Windows PowerShell uninstaller
#
# Usage:
#   .\scripts\uninstall.ps1
#   # or
#   pwsh -NoProfile -Command "& {$(curl -fsSL https://raw.githubusercontent.com/yourname/jvm/main/scripts/uninstall.ps1)}"
#
Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$JvmHome = Join-Path $env:USERPROFILE ".jvm"

# ── Confirmation ──────────────────────────────────────────────────────────────
Write-Host "→ Uninstalling jvm…" -ForegroundColor Cyan
Write-Host ""
Write-Host "This will remove:"
Write-Host "  • $JvmHome (all JDK installations and configurations)" -ForegroundColor Red
Write-Host "  • jvm command from PATH" -ForegroundColor Red
Write-Host ""

$Confirm = Read-Host "Are you sure? (yes/no)"

if ($Confirm -ne "yes") {
  Write-Host "Uninstall cancelled." -ForegroundColor Yellow
  exit 0
}

# ── Remove jvm directory ──────────────────────────────────────────────────────
if (Test-Path $JvmHome) {
  Write-Host "→ Removing $JvmHome…" -ForegroundColor Cyan
  Remove-Item -Path $JvmHome -Recurse -Force -ErrorAction SilentlyContinue
  Write-Host "  ✓ Removed jvm directory" -ForegroundColor Green
} else {
  Write-Host "  ⚠ jvm directory not found at $JvmHome" -ForegroundColor Yellow
}

# ── Clean User PATH ───────────────────────────────────────────────────────────
Write-Host "→ Cleaning PATH…" -ForegroundColor Cyan
try {
  $PathKey = "HKCU:\Environment"
  $CurrentPath = [Environment]::GetEnvironmentVariable("PATH", "User")
  
  if ($CurrentPath -match [regex]::Escape("$JvmHome\bin")) {
    $NewPath = $CurrentPath -replace [regex]::Escape("$JvmHome\bin;?"), ""
    $NewPath = $NewPath -replace ";;", ";"  # Clean up double semicolons
    $NewPath = $NewPath -replace ";$", ""   # Remove trailing semicolon
    
    [Environment]::SetEnvironmentVariable("PATH", $NewPath, "User")
    Write-Host "  ✓ Removed jvm from PATH" -ForegroundColor Green
  } else {
    Write-Host "  ⚠ jvm not found in PATH" -ForegroundColor Yellow
  }
} catch {
  Write-Host "  ⚠ Could not modify PATH: $_" -ForegroundColor Yellow
}

# ── Clean PowerShell Profile ──────────────────────────────────────────────────
$ProfilePath = $PROFILE.CurrentUserAllHosts
if (Test-Path $ProfilePath) {
  Write-Host "→ Cleaning PowerShell profile…" -ForegroundColor Cyan
  if ((Get-Content $ProfilePath -Raw) -match "jvm") {
    $Content = Get-Content $ProfilePath -Raw
    $Content = $Content -replace "# jvm integration.*?(?=\r?\n[^\n]*\r?\n|$)", ""
    $Content = $Content -replace "(\[System\.Environment\]::GetEnvironmentVariable\('PATH'.*?jvm.*?\n)", ""
    Set-Content -Path $ProfilePath -Value $Content -Force
    Write-Host "  ✓ Removed jvm integration from PowerShell profile" -ForegroundColor Green
  }
}

# ── Summary ───────────────────────────────────────────────────────────────────
Write-Host ""
Write-Host "✓ jvm has been successfully uninstalled!" -ForegroundColor Green
Write-Host ""
Write-Host "Note: You may need to restart PowerShell or reopen your terminal for PATH changes to take effect." -ForegroundColor Gray
