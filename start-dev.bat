@echo off
rem Builds and runs Workstation from this folder (needs Rust, rustup.rs). It shares its settings with an installed
rem Workstation and only one runs at a time, so one that's running, its tray icon included, is asked to quit first. A
rem copy started from here has to end before the build too: Windows keeps its file locked.
cd /d "%~dp0"

call :running
if errorlevel 1 goto start
if not exist target\debug\workstation.exe cargo build
if not exist target\debug\workstation.exe goto failed
echo Another Workstation is running. Asking it to quit...
target\debug\workstation.exe --pick=quit
for /l %%i in (1,1,10) do (
  call :running
  if errorlevel 1 goto start
  "%SystemRoot%\System32\ping.exe" -n 2 127.0.0.1 >nul
)
echo.
echo It's still running: quit it from its tray icon, then start this again.
pause
exit /b 1

:start
cargo run
if not errorlevel 1 exit /b 0

:failed
echo.
echo Workstation dev failed. See the messages above.
pause
exit /b 1

:running
"%SystemRoot%\System32\tasklist.exe" /fi "imagename eq workstation.exe" /nh 2>nul | "%SystemRoot%\System32\find.exe" /i "workstation.exe" >nul
exit /b
