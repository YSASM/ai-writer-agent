# 用 nvm 切换 Node 并刷新当前会话 PATH
# 用法: . .\scripts\env\use-node.ps1 22
#       . .\scripts\env\use-node.ps1       # 默认 22

param(
    [string]$Version = "22"
)

. "$PSScriptRoot\paths.ps1"

if (-not (Test-Path $NvmHome)) {
    Write-Error "NVM not found at $NvmHome"
}

$env:NVM_HOME = $NvmHome
$env:NVM_SYMLINK = $NodejsLink
$env:Path = "$NvmHome;$NodejsLink;" + (($env:Path -split ';' | Where-Object { $_ -and $_ -ne $NvmHome -and $_ -ne $NodejsLink }) -join ';')

$nvm = Join-Path $NvmHome "nvm.exe"
if (-not (Test-Path $nvm)) {
    Write-Error "nvm.exe not found at $nvm"
}

& $nvm use $Version
if ($LASTEXITCODE -ne 0) {
    Write-Host "Installing Node $Version..."
    & $nvm install $Version
    & $nvm use $Version
}

Set-DevEnvPaths
Write-Host "Active: $(node -v) / npm $(npm -v)"
if (Test-Path $NodejsLink) {
    $t = (Get-Item $NodejsLink).Target
    if ($t) { Write-Host "nodejs -> $t" }
}
