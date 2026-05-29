# 一键检查开发环境
$ErrorActionPreference = "Continue"
. "$PSScriptRoot\paths.ps1"
Set-DevEnvPaths
. "$PSScriptRoot\setup-msvc.ps1"

Write-Host "`n=== Rust ===" -ForegroundColor Cyan
if (Get-Command rustc -ErrorAction SilentlyContinue) { rustc --version } else { Write-Host "MISSING rustc" -ForegroundColor Red }
if (Get-Command cargo -ErrorAction SilentlyContinue) { cargo --version } else { Write-Host "MISSING cargo" -ForegroundColor Red }

Write-Host "`n=== MSVC (for Tauri on Windows) ===" -ForegroundColor Cyan
if (Get-Command link -ErrorAction SilentlyContinue) {
    Write-Host "link.exe: OK"
} else {
    Write-Host "link.exe: MISSING — install C++ desktop workload, then: . .\scripts\env\setup-msvc.ps1" -ForegroundColor Red
}

Write-Host "`n=== Node (nvm @ D:\env) ===" -ForegroundColor Cyan
$nodeExe = Join-Path $NodejsLink "node.exe"
if (Test-Path $nodeExe) {
    Write-Host "nodejs link: $NodejsLink"
    $item = Get-Item $NodejsLink -ErrorAction SilentlyContinue
    if ($item.Target) { Write-Host "  -> $($item.Target)" }
}
if (Get-Command node -ErrorAction SilentlyContinue) {
    node --version
    npm --version
} elseif (Test-Path $nodeExe) {
    Write-Host "node exists but not on PATH — run: .\scripts\env\setup-node-path.ps1" -ForegroundColor Yellow
    & $nodeExe --version
} else {
    Write-Host "MISSING node — nvm use <ver> then ensure D:\env\nodejs exists" -ForegroundColor Red
}

Write-Host "`n=== WebView2 ===" -ForegroundColor Cyan
$wv2 = "HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
if (Test-Path $wv2) { Write-Host "WebView2: likely installed" } else { Write-Host "WebView2: check / install Evergreen runtime" -ForegroundColor Yellow }

Write-Host ""
