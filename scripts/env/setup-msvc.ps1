# 加载 MSVC 链接环境（需已安装「使用 C++ 的桌面开发」）
# 用法: . .\scripts\env\setup-msvc.ps1

$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
if (-not (Test-Path $vswhere)) {
    Write-Warning "vswhere not found. Install Visual Studio Build Tools with C++ desktop workload."
    return
}

# 先尝试带 VC 组件过滤；若无结果则取最新任意 VS/Build Tools
$installPath = & $vswhere -latest -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null
if (-not $installPath) {
    $installPath = & $vswhere -latest -products * -property installationPath 2>$null
}
if (-not $installPath) {
    $candidates = @(
        "D:\ide\Microsoft Visual Studio\18\BuildTools",
        "D:\ide\Microsoft Visual Studio\18\Community",
        "D:\ide\Microsoft Visual Studio\2022\BuildTools",
        "C:\Program Files\Microsoft Visual Studio\2022\BuildTools",
        "C:\Program Files\Microsoft Visual Studio\2022\Community",
        "C:\Program Files\Microsoft Visual Studio\2022\Professional",
        "C:\Program Files\Microsoft Visual Studio\2022\Enterprise",
        "C:\Program Files\Microsoft Visual Studio\18\Community"
    )
    foreach ($c in $candidates) {
        if (Test-Path (Join-Path $c "VC\Auxiliary\Build\vcvars64.bat")) {
            $installPath = $c
            break
        }
    }
}
if (-not $installPath) {
    Write-Warning "No VS/Build Tools found. Install 'Desktop development with C++' and reopen terminal."
    return
}

$vcvars = Join-Path $installPath "VC\Auxiliary\Build\vcvars64.bat"
if (-not (Test-Path $vcvars)) {
    Write-Warning "vcvars64.bat not found at $vcvars"
    return
}

$cmd = if ($env:ComSpec) { $env:ComSpec } else { "$env:SystemRoot\System32\cmd.exe" }
& $cmd /c "`"$vcvars`" >nul 2>&1 && set" | ForEach-Object {
    if ($_ -match '^([^=]+)=(.*)$') {
        Set-Item -Path "env:$($matches[1])" -Value $matches[2]
    }
}

Write-Host "MSVC environment loaded from: $installPath"
if ($env:LIB) {
    Write-Host "LIB: (set, $($env:LIB.Split(';').Count) entries)"
} else {
    Write-Warning "LIB not set — install Windows SDK (C++ desktop workload)"
}
if (Get-Command link -ErrorAction SilentlyContinue) {
    Write-Host "link: $(link 2>&1 | Select-Object -First 1)"
} else {
    Write-Warning "link.exe still not on PATH"
}

# 提示：若 cargo 报 kernel32.lib，请在「Developer PowerShell for VS」中编译，或确认安装了 Windows SDK
