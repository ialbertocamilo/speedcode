@echo off
setlocal enabledelayedexpansion

REM Download rustup
powershell -Command "(New-Object System.Net.WebClient).DownloadFile('https://static.rust-lang.org/rustup/dist/x86_64-pc-windows-msvc/rustup-init.exe', '%TEMP%\rustup-init.exe')"

REM Install Rust
%TEMP%\rustup-init.exe --default-host x86_64-pc-windows-msvc --default-toolchain stable -y

REM Clean up
del %TEMP%\rustup-init.exe

REM Verify installation
rustc --version
cargo --version

echo Rust installation complete!
pause
