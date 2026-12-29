@echo off
rem Builds the Windows installer into release\, for a local try and for the release workflow, which signs it. macOS and
rem Linux are built on GitHub: push a v* tag (.github/workflows/release.yml). Needs Rust, Python and NSIS
rem (nsis.sourceforge.io).
setlocal
cd /d "%~dp0"

set "NSIS=%ProgramFiles(x86)%\NSIS\makensis.exe"
if not exist "%NSIS%" (
  echo NSIS isn't installed: get it from nsis.sourceforge.io, then run this again.
  goto :fail
)
python -B scripts\test-installer.py "%NSIS%" || goto :fail
for /f "tokens=2 delims== " %%v in ('findstr /b /c:"version = " Cargo.toml') do set "VERSION=%%~v"

cargo build --locked --release --features installed || goto :fail
if not exist release mkdir release
"%NSIS%" /V2 /INPUTCHARSET UTF8 "/DVERSION=%VERSION%" "/DPROGRAM=%CD%\target\release\workstation.exe" ^
  "/DOUTPUT=%CD%\release\Workstation-%VERSION%-setup.exe" build\installer.nsi || goto :fail

echo.
echo Built release\Workstation-%VERSION%-setup.exe
exit /b 0

:fail
echo Build failed.
if not defined CI pause
exit /b 1
