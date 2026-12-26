@echo off
rem Builds and runs Workstation from this folder (needs Rust, rustup.rs). Quit an installed Workstation first: both use the
rem same settings, so only one runs at a time.
cd /d "%~dp0"

cargo run
if not errorlevel 1 exit /b 0

echo.
echo Workstation dev failed. See the messages above.
pause
exit /b 1
