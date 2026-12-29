"""Tries the Windows installer before it's built for real: installs a stand-in, updates it, installs it over a Tauri
version's and uninstalls it, under a name, id and folders of its own, so an installed Workstation and the Start menu stay
as they are. Nothing shows. It needs NSIS; build.bat runs it.

Usage: python -B scripts/test-installer.py <makensis.exe>
"""

import ctypes
import os
import subprocess
import sys
import tempfile
import time
import winreg
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NAME = f"WorkstationInstallerTest{os.getpid()}"
ID = f"com.example.{NAME.lower()}"
UNINSTALL = r"Software\Microsoft\Windows\CurrentVersion\Uninstall"
# The Tauri versions' entry had the app's name, this installer's has its id.
OWN_KEY, TAURI_KEY = rf"{UNINSTALL}\{ID}", rf"{UNINSTALL}\{NAME}"
# A program that opens no window and leaves a file when it ran.
STAND_IN = """Unicode true
Name "stand-in"
OutFile "{out}"
RequestExecutionLevel user
SilentInstall silent
Section
  FileOpen $0 "{mark}" w
  FileClose $0
SectionEnd
"""
# SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX, which what it starts takes over: a crash opens no window.
ctypes.windll.kernel32.SetErrorMode(0x0001 | 0x0002)


def version():
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER, OWN_KEY) as opened:
            return winreg.QueryValueEx(opened, "DisplayVersion")[0]
    except FileNotFoundError:
        return None


def nsis(makensis, *args):
    subprocess.run([makensis, "/V2", "/INPUTCHARSET", "UTF8", *args], check=True)


def stand_in(makensis, folder, name):
    """A program, and the file it leaves when it ran."""
    script, out, mark = (folder / f"{name}.{kind}" for kind in ("nsi", "exe", "ran"))
    script.write_text(STAND_IN.format(out=out, mark=mark), encoding="utf-8")
    nsis(makensis, script)
    return out, mark


def setup(makensis, folder, number, program):
    out = folder / f"setup-{number}.exe"
    names = {"VERSION": number, "NAME": NAME, "ID": ID, "ENTRY": ID, "PROGRAM": program, "OUTPUT": out,
             "MENU": folder / "menu"}
    nsis(makensis, *(f"/D{name}={to}" for name, to in names.items()), ROOT / "build/installer.nsi")
    return out


def tauri(folder, uninstaller):
    """What a Tauri version leaves on a PC, as far as the installer looks at it."""
    old = folder / "tauri"
    old.mkdir()
    (old / "uninstall.exe").write_bytes(uninstaller.read_bytes())
    with winreg.CreateKey(winreg.HKEY_CURRENT_USER, TAURI_KEY) as key:
        winreg.SetValueEx(key, "MainBinaryName", 0, winreg.REG_SZ, "workstation.exe")
        winreg.SetValueEx(key, "InstallLocation", 0, winreg.REG_SZ, f'"{old}"')
    return old


def run(what, *command):
    # As one line: NSIS takes the folder after /D= to the end, without quotes.
    code = subprocess.run(" ".join(map(str, command)), timeout=60).returncode
    assert code == 0, f"{what} ended with {code & 0xFFFFFFFF:#x}"


def installed(what, number, shortcut):
    assert version() == number, f"{what} didn't note its version"
    assert shortcut.exists(), f"{what} made no Start shortcut"
    # Windows gives the running app the id of the Start shortcut to it; icons pinned since the Tauri versions have it.
    assert ID.encode("utf-16-le") in shortcut.read_bytes(), f"{what} left the Start shortcut without the app's id"


def check(makensis, folder):
    home, shortcut = folder / "home", folder / "menu" / f"{NAME}.lnk"
    shortcut.parent.mkdir()
    program, started = stand_in(makensis, folder, "program")
    uninstaller, removed = stand_in(makensis, folder, "uninstaller")
    first, second = (setup(makensis, folder, number, program) for number in ("1.0.0", "1.0.1"))
    try:
        run("a first install", f'"{first}"', "/S", f"/D={home}")
        installed("a first install", "1.0.0", shortcut)
        assert not started.exists(), "a silent install started the app"

        run("an update", f'"{second}"', "/S", "/UPDATE", f"/D={home}")
        installed("an update", "1.0.1", shortcut)
        # Its last step, which nothing waits for.
        end = time.monotonic() + 10
        while not started.exists():
            assert time.monotonic() < end, "an update didn't start the new version"
            time.sleep(0.05)

        old = tauri(folder, uninstaller)
        run("an install over a Tauri version", f'"{first}"', "/S", f"/D={home}")
        installed("an install over a Tauri version", "1.0.0", shortcut)
        assert removed.exists() and not old.exists(), "the Tauri version is still there"

        # `_?=` keeps it from going on as a copy of itself, which nothing could wait for.
        run("uninstalling", f'"{home / "uninstall.exe"}"', "/S", f"_?={home}")
        assert not shortcut.exists(), "uninstalling left the Start shortcut"
        assert not (home / f"{NAME}.exe").exists(), "uninstalling left the program"
        assert version() is None, "uninstalling left its entry"
    finally:
        for key in (OWN_KEY, TAURI_KEY):
            try:
                winreg.DeleteKey(winreg.HKEY_CURRENT_USER, key)
            except FileNotFoundError:
                pass


with tempfile.TemporaryDirectory(prefix="workstation-installer-", ignore_cleanup_errors=True) as made:
    try:
        # Without short names, which the comparisons need.
        check(sys.argv[1], Path(made).resolve())
    except AssertionError as error:
        sys.exit(f"installer: {error}")
print("installer: it installs, updates, replaces a Tauri version and uninstalls")
