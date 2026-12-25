@echo off
rem Runs Workstation in its own window with hot reload (needs Node 22+ and pnpm). Quit an installed Workstation first:
rem both use the same settings, so only one runs at a time.
cd /d "%~dp0"

if not exist node_modules (
    call pnpm install
    if errorlevel 1 goto :fail
)
call pnpm start
if errorlevel 1 goto :fail
exit /b 0

:fail
echo.
echo Workstation dev failed. See the messages above.
pause
exit /b 1
