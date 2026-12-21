#Requires -Version 5.1
<#
.SYNOPSIS
    Installs Bael CLI (`bael.exe`) and Desktop App (`bael-desktop.exe`) on Windows 11.
.PARAMETER Profile
    Cargo build profile: 'release' (default) or 'debug'.
.PARAMETER InstallDir
    Target installation directory (default: $env:LOCALAPPDATA\Bael\bin).
#>
param(
    [ValidateSet("release", "debug")]
    [string]$Profile = "release",
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA "Bael\bin")
)

$ErrorActionPreference = "Stop"

$RepoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
$CargoFlag = if ($Profile -eq "release") { @("--release") } else { @() }

New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null

$CliBin = Join-Path $RepoRoot "target\$Profile\bael.exe"
if (-not (Test-Path $CliBin)) {
    Write-Host "==> Building bael CLI ($Profile)..." -ForegroundColor Cyan
    Push-Location $RepoRoot
    try {
        cargo build -p bael-cli @CargoFlag
        if ($LASTEXITCODE -ne 0) { throw "cargo build -p bael-cli failed" }
    } finally {
        Pop-Location
    }
}
Copy-Item -Force $CliBin (Join-Path $InstallDir "bael.exe")
Write-Host "    Installed CLI -> $(Join-Path $InstallDir 'bael.exe')" -ForegroundColor Green

$DesktopBin = Join-Path $RepoRoot "apps\bael-desktop\src-tauri\target\$Profile\bael-desktop.exe"
if (-not (Test-Path $DesktopBin)) {
    Write-Host "==> Building bael-desktop frontend & Tauri binary ($Profile)..." -ForegroundColor Cyan
    Push-Location (Join-Path $RepoRoot "apps\bael-desktop")
    try {
        pnpm install --frozen-lockfile
        if ($LASTEXITCODE -ne 0) { throw "pnpm install failed" }
        pnpm build
        if ($LASTEXITCODE -ne 0) { throw "pnpm build failed" }
    } finally {
        Pop-Location
    }
    Push-Location (Join-Path $RepoRoot "apps\bael-desktop\src-tauri")
    try {
        cargo build @CargoFlag
        if ($LASTEXITCODE -ne 0) { throw "cargo build for bael-desktop failed" }
    } finally {
        Pop-Location
    }
}
Copy-Item -Force $DesktopBin (Join-Path $InstallDir "bael-desktop.exe")
Write-Host "    Installed Desktop -> $(Join-Path $InstallDir 'bael-desktop.exe')" -ForegroundColor Green

# Add InstallDir to User PATH if absent
$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
$Segments = if ($UserPath) { $UserPath.Split(";", [System.StringSplitOptions]::RemoveEmptyEntries) } else { @() }
if ($Segments -notcontains $InstallDir) {
    $NewPath = ($Segments + $InstallDir) -join ";"
    [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
    Write-Host "==> Added $InstallDir to User PATH (restart terminal to pick up)." -ForegroundColor Yellow
}

# Create Start Menu shortcut
$StartMenuDir = Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs"
$ShortcutPath = Join-Path $StartMenuDir "Bael.lnk"
$WshShell = New-Object -ComObject WScript.Shell
$Shortcut = $WshShell.CreateShortcut($ShortcutPath)
$Shortcut.TargetPath = Join-Path $InstallDir "bael-desktop.exe"
$Shortcut.WorkingDirectory = $InstallDir
$Shortcut.Description = "Bael — Engineering Workbench & Context Engine"
$Shortcut.Save()

Write-Host "==> Done! Launch Bael from the Windows 11 Start Menu or run 'bael' in terminal." -ForegroundColor Green
