# 在完整 MSVC + Windows SDK 环境中运行 cargo（解决 kernel32.lib 找不到）
$vcvars = "D:\ide\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat"
if (-not (Test-Path $vcvars)) {
    . "$PSScriptRoot\env\setup-msvc.ps1"
    $vcvars = "D:\ide\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat"
}
if (-not (Test-Path $vcvars)) {
    Write-Error "vcvars64.bat not found"
}
$env:RUSTUP_HOME = "D:\env\rust\rustup"
$env:CARGO_HOME = "D:\env\rust\cargo"
$root = Split-Path $PSScriptRoot -Parent
$arg = $args -join " "
if (-not $arg) { $arg = "check" }
$cmd = if ($env:ComSpec) { $env:ComSpec } else { "$env:SystemRoot\System32\cmd.exe" }
& $cmd /c "`"$vcvars`" && cd /d `"$root\src-tauri`" && cargo $arg"
