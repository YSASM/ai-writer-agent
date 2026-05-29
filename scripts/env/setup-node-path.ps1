# 将 D:\env\nodejs（nvm 当前版本）与 nvm 写入用户 PATH / NVM 变量
$ErrorActionPreference = "Stop"
. "$PSScriptRoot\paths.ps1"

if (-not (Test-Path $NodejsLink)) {
    Write-Error "Missing $NodejsLink — run nvm use <version> first."
}

[Environment]::SetEnvironmentVariable("NVM_HOME", $NvmHome, "User")
[Environment]::SetEnvironmentVariable("NVM_SYMLINK", $NodejsLink, "User")

$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
$parts = $userPath -split ';' | Where-Object { $_ }
$toAdd = @($NodejsLink, $NvmHome) | Where-Object { Test-Path $_ }

foreach ($p in $toAdd) {
    if ($parts -notcontains $p) {
        $parts = @($p) + $parts
        Write-Host "Added to PATH: $p"
    }
}

[Environment]::SetEnvironmentVariable("Path", ($parts -join ';').TrimEnd(';'), "User")
Write-Host "NVM_HOME=$NvmHome"
Write-Host "NVM_SYMLINK=$NodejsLink"
Write-Host "Open a new terminal, then: node -v"
