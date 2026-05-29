# Drafting regression script
# Covers: qianmian / mengyou / duanzan qingxing
#
# Usage:
#   .\scripts\drafting-regression.ps1 -Mode preflight
#   .\scripts\drafting-regression.ps1 -Mode checklist
#   .\scripts\drafting-regression.ps1 -Mode all
#
# Optional:
#   .\scripts\drafting-regression.ps1 -Mode all -StartTauri

param(
    [Parameter(Position = 0)]
    [ValidateSet("preflight", "checklist", "all")]
    [string]$Mode = "all",

    [switch]$StartTauri
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

$Root = Split-Path $PSScriptRoot -Parent
Set-Location $Root

function Step([string]$Text) {
    Write-Host ""
    Write-Host ("==> " + $Text) -ForegroundColor Cyan
}

function Run-Checked([string]$Name, [scriptblock]$Cmd) {
    Step $Name
    & $Cmd
    if ($LASTEXITCODE -ne 0) {
        throw "Failed: $Name"
    }
}

function Run-Preflight {
    Step "Activate dev environment"
    . "$PSScriptRoot\env\activate-dev.ps1"

    Run-Checked "Cargo check" { & "$PSScriptRoot\dev.ps1" check }
    Run-Checked "Frontend build" { npm.cmd run build }
}

function Show-Checklist {
    Step "Drafting flow manual checklist"
    $items = @(
        "[ ] 1. Open a novel already in drafting phase",
        "[ ] 2. Select an empty chapter and click qianmian",
        "      Expect: 'auto drafting chXX (N chars)' then 'chXX done'",
        "[ ] 3. Click duanzan qingxing during qianmian",
        "      Expect: stop works, toast is shown, no stuck stream",
        "[ ] 4. Click mengyou",
        "      Expect: starts from first empty chapter, skips chapters with content",
        "[ ] 5. Observe task state during mengyou",
        "      Expect: current_chapter_id keeps updating and moves chapter by chapter",
        "[ ] 6. Click duanzan qingxing during mengyou",
        "      Expect: auto run cancelled, status back to idle, no stuck busy state",
        "[ ] 7. Double click chapter to open editor",
        "      Expect: no blank page, fallback template shown for empty chapter, save works",
        "[ ] 8. Inject an error (offline/no key) and retry",
        "      Expect: brain-overload retry appears, toast appears, `.awa/logs` has command-tagged error"
    )
    foreach ($it in $items) {
        Write-Host $it
    }
}

if ($Mode -eq "preflight" -or $Mode -eq "all") {
    Run-Preflight
}

if ($StartTauri) {
    Step "Starting tauri dev (new window)"
    Start-Process powershell -ArgumentList @(
        "-NoExit",
        "-ExecutionPolicy", "Bypass",
        "-Command",
        "cd '$Root'; .\scripts\dev.ps1 tauri-dev"
    ) | Out-Null
}

if ($Mode -eq "checklist" -or $Mode -eq "all") {
    Show-Checklist
}

Step "Regression script finished"
