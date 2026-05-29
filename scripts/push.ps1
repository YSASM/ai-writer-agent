# Git push helper (add + commit + push)
# Usage:
#   .\scripts\push.ps1 -Message "feat: update workflow"
#   .\scripts\push.ps1 -Message "chore: sync" -Remote origin -Branch master
#   .\scripts\push.ps1 -Message "test" -DryRun

param(
    [Parameter(Mandatory = $false)]
    [string]$Message = "",

    [Parameter(Mandatory = $false)]
    [string]$Remote = "origin",

    [Parameter(Mandatory = $false)]
    [string]$Branch = "",

    [switch]$DryRun
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

function Invoke-Git {
    param(
        [Parameter(Mandatory = $true)]
        [string[]]$Args
    )
    & git @Args
    if ($LASTEXITCODE -ne 0) {
        throw "git $($Args -join ' ') failed (exit code: $LASTEXITCODE)"
    }
}

function Get-GitOutput {
    param(
        [Parameter(Mandatory = $true)]
        [string[]]$Args
    )
    $out = & git @Args
    if ($LASTEXITCODE -ne 0) {
        throw "git $($Args -join ' ') failed (exit code: $LASTEXITCODE)"
    }
    return ($out | Out-String).Trim()
}

$repoOk = & git rev-parse --is-inside-work-tree 2>$null
if ($LASTEXITCODE -ne 0 -or "$repoOk".Trim() -ne "true") {
    throw "Current directory is not a git repository."
}

$remoteUrl = & git remote get-url $Remote 2>$null
if ($LASTEXITCODE -ne 0 -or [string]::IsNullOrWhiteSpace(($remoteUrl | Out-String).Trim())) {
    throw "Remote '$Remote' does not exist."
}

$currentBranch = Get-GitOutput -Args @("rev-parse", "--abbrev-ref", "HEAD")
if ([string]::IsNullOrWhiteSpace($Branch)) {
    $Branch = $currentBranch
}

$statusBefore = Get-GitOutput -Args @("status", "--porcelain")
if ([string]::IsNullOrWhiteSpace($statusBefore)) {
    Write-Host "Working tree is clean. Nothing to push."
    exit 0
}

if ([string]::IsNullOrWhiteSpace($Message)) {
    $Message = "chore: sync changes $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss')"
}

Write-Host "Remote : $Remote"
Write-Host "Branch : $Branch"
Write-Host "Message: $Message"

if ($DryRun) {
    Write-Host ""
    Write-Host "[DryRun] Planned commands:"
    Write-Host "  git add -A"
    Write-Host "  git commit -m `"$Message`""
    Write-Host "  git push -u $Remote $Branch"
    Write-Host ""
    Write-Host "[DryRun] Current status:"
    & git status -sb
    exit 0
}

Invoke-Git -Args @("add", "-A")

$staged = Get-GitOutput -Args @("diff", "--cached", "--name-only")
if ([string]::IsNullOrWhiteSpace($staged)) {
    Write-Host "No staged changes to commit. Skipped."
    exit 0
}

Invoke-Git -Args @("commit", "-m", $Message)

$upstream = & git rev-parse --abbrev-ref --symbolic-full-name "@{u}" 2>$null
if ($LASTEXITCODE -eq 0) {
    Invoke-Git -Args @("push", $Remote, $Branch)
} else {
    Invoke-Git -Args @("push", "-u", $Remote, $Branch)
}

Write-Host ""
Write-Host "Push completed."
& git status -sb
