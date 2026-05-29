@echo off
set RUSTUP_HOME=D:\env\rust\rustup
set CARGO_HOME=D:\env\rust\cargo
call "D:\ide\Microsoft Visual Studio\18\BuildTools\VC\Auxiliary\Build\vcvars64.bat"
cd /d "%~dp0..\src-tauri"
cargo check %*
