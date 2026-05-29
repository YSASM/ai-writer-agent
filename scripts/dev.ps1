# 本地开发入口：加载 D:\env Rust + MSVC，再执行传入命令
# 用法: .\scripts\dev.ps1 check
#       .\scripts\dev.ps1 tauri-dev
#       .\scripts\dev.ps1 npm-install

param(
    [Parameter(Position = 0)]
    [ValidateSet("check", "npm-install", "tauri-dev", "tauri-build", "verify", "drafting-regression")]
    [string]$Action = "verify"
)

$Root = Split-Path $PSScriptRoot -Parent
Set-Location $Root
. "$PSScriptRoot\env\activate-dev.ps1"

function Find-Node {
    $candidates = @(
        "D:\env\nodejs\node.exe",
        "$env:ProgramFiles\nodejs\node.exe"
    )
    foreach ($c in $candidates) {
        if (Test-Path $c) { return $c }
    }
    if (Get-Command node -ErrorAction SilentlyContinue) {
        return (Get-Command node).Source
    }
    return $null
}

switch ($Action) {
    "verify" {
        & "$PSScriptRoot\env\verify-dev.ps1"
    }
    "check" {
        Set-Location "$Root\src-tauri"
        cargo check
    }
    "npm-install" {
        $node = Find-Node
        if (-not $node) { throw "Node not found. Install Node.js or add to PATH." }
        $npm = Join-Path (Split-Path $node) "npm.cmd"
        & $npm install
    }
    "tauri-dev" {
        $node = Find-Node
        if (-not $node) { throw "Node not found. Install Node.js first." }
        $npm = Join-Path (Split-Path $node) "npm.cmd"
        if (-not (Test-Path "$Root\node_modules")) { & $npm install }
        & $npm exec tauri dev
    }
    "tauri-build" {
        $node = Find-Node
        if (-not $node) { throw "Node not found. Install Node.js first." }
        $npm = Join-Path (Split-Path $node) "npm.cmd"
        if (-not (Test-Path "$Root\node_modules")) { & $npm install }
        & $npm exec tauri build
    }
    "drafting-regression" {
        & "$PSScriptRoot\drafting-regression.ps1" -Mode all
    }
}
