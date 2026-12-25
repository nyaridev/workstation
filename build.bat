@echo off
rem Builds the Windows installer into release\ for a local try. Only the release workflow signs updates; macOS and Linux
rem are built on GitHub: push a v* tag (.github/workflows/release.yml).
setlocal
cd /d "%~dp0"

call pnpm install --frozen-lockfile || goto :fail
call pnpm package || goto :fail

echo.
echo Built in release\:
dir /b release\*-setup.exe
exit /b 0

:fail
echo Build failed.
pause
exit /b 1
