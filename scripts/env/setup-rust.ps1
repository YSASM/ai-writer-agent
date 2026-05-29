# 将 Rust 安装到 D:\env\rust（RUSTUP_HOME + CARGO_HOME）
# 用法（PowerShell 管理员不必；需可写 D:\env）:
#   Set-ExecutionPolicy -Scope CurrentUser RemoteSigned -Force
#   .\scripts\env\setup-rust.ps1

$ErrorActionPreference = "Stop"
. "$PSScriptRoot\paths.ps1"

New-Item -ItemType Directory -Force -Path $RustRoot, $RustupHome, $CargoHome | Out-Null

Set-DevEnvPaths

$rustupInit = Join-Path $env:TEMP "rustup-init.exe"
if (-not (Test-Path $rustupInit)) {
    Write-Host "Downloading rustup-init..."
    Invoke-WebRequest -Uri "https://win.rustup.rs/x86_64" -OutFile $rustupInit -UseBasicParsing
}

Write-Host "Installing Rust to:"
Write-Host "  RUSTUP_HOME=$RustupHome"
Write-Host "  CARGO_HOME=$CargoHome"

& $rustupInit -y --default-toolchain stable --no-modify-path

Set-DevEnvPaths
rustup default stable
rustup component add rustfmt clippy

Write-Host ""
Write-Host "Rust installed. Add to User PATH (run once):"
Write-Host "  .\scripts\env\install-path-user.ps1"
Show-DevEnvPaths
