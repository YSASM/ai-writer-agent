# 在当前 PowerShell 会话启用 D:\env 下的 Rust（及后续工具）
# 用法: . .\scripts\env\activate-dev.ps1

. "$PSScriptRoot\paths.ps1"
Set-DevEnvPaths
. "$PSScriptRoot\setup-msvc.ps1"
Show-DevEnvPaths
