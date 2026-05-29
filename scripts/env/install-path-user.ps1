# 把 Cargo bin 写入当前用户 PATH（持久化）
$ErrorActionPreference = "Stop"
. "$PSScriptRoot\paths.ps1"

$cargoBin = Join-Path $CargoHome "bin"
if (-not (Test-Path $cargoBin)) {
    Write-Error "Cargo bin not found at $cargoBin — run setup-rust.ps1 first."
}

$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
$parts = $userPath -split ';' | Where-Object { $_ -and $_ -ne $cargoBin }

[Environment]::SetEnvironmentVariable("Path", ($cargoBin + ';' + ($parts -join ';')).TrimEnd(';'), "User")
[Environment]::SetEnvironmentVariable("RUSTUP_HOME", $RustupHome, "User")
[Environment]::SetEnvironmentVariable("CARGO_HOME", $CargoHome, "User")

Write-Host "User environment updated:"
Write-Host "  RUSTUP_HOME=$RustupHome"
Write-Host "  CARGO_HOME=$CargoHome"
Write-Host "  PATH includes $cargoBin"
Write-Host "Open a new terminal for changes to take effect."
