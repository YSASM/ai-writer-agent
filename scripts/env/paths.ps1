# 统一开发环境根目录（本机约定，勿提交含密钥内容）
$script:EnvRoot = "D:\env"

# Rust / Cargo（rustup 安装目标）
$script:RustRoot = Join-Path $EnvRoot "rust"
$script:RustupHome = Join-Path $RustRoot "rustup"
$script:CargoHome = Join-Path $RustRoot "cargo"

# Node（nvm-windows + nodejs 符号链接 → 当前激活版本，如 v18.20.8）
$script:NvmHome = Join-Path $EnvRoot "nvm"
$script:NodejsLink = Join-Path $EnvRoot "nodejs"

function Set-DevEnvPaths {
    $env:RUSTUP_HOME = $RustupHome
    $env:CARGO_HOME = $CargoHome

  # nvm-windows（与 D:\env\nodejs 符号链接配合）
    if (Test-Path $NvmHome) {
        $env:NVM_HOME = $NvmHome
        $env:NVM_SYMLINK = $NodejsLink
    }

    $prepend = @()
    $cargoBin = Join-Path $CargoHome "bin"
    if (Test-Path $cargoBin) { $prepend += $cargoBin }
    if (Test-Path $NodejsLink) { $prepend += $NodejsLink }
    if (Test-Path $NvmHome) { $prepend += $NvmHome }

    foreach ($dir in ($prepend | Select-Object -Unique)) {
        $env:Path = "$dir;" + (($env:Path -split ';' | Where-Object { $_ -and $_ -ne $dir }) -join ';')
    }
}

function Show-DevEnvPaths {
    Write-Host "EnvRoot:     $EnvRoot"
    Write-Host "RUSTUP_HOME: $RustupHome"
    Write-Host "CARGO_HOME:  $CargoHome"
    if (Test-Path $NodejsLink) {
        $target = (Get-Item $NodejsLink -ErrorAction SilentlyContinue).Target
        if ($target) { Write-Host "nodejs link: $NodejsLink -> $target" }
        else { Write-Host "nodejs:      $NodejsLink" }
    }
    if ($env:NVM_HOME) { Write-Host "NVM_HOME:    $env:NVM_HOME" }

    if (Get-Command rustc -ErrorAction SilentlyContinue) {
        Write-Host "rustc:       $(rustc --version)"
    } else {
        Write-Host "rustc:       (not on PATH)"
    }
    if (Get-Command cargo -ErrorAction SilentlyContinue) {
        Write-Host "cargo:       $(cargo --version)"
    } else {
        Write-Host "cargo:       (not on PATH)"
    }
    if (Get-Command node -ErrorAction SilentlyContinue) {
        Write-Host "node:        $(node --version)"
        Write-Host "npm:         $(npm --version)"
    } else {
        Write-Host "node:        (not on PATH)"
    }
}
