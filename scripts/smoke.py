"""Smoke test: runs the real app on a made-up workstation and checks what unit tests can't: the window opens, a second
start brings back the running copy, closing keeps it in the tray or ends it as the settings say, and starting at sign-in
stays out of the way. It runs on a desktop of its own, so nothing shows on the screen or takes the focus, and never
touches the user's settings. Windows only.

Usage: python -B scripts/smoke.py [path to workstation.exe]   (default: the debug build)
"""

import ctypes
import json
import os
import subprocess
import sys
import tempfile
import time
from ctypes import wintypes
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
USER32 = ctypes.WinDLL("user32", use_last_error=True)
KERNEL32 = ctypes.WinDLL("kernel32", use_last_error=True)
DESKTOP = f"workstation-smoke-{os.getpid()}"
GENERIC_ALL = 0x10000000
WM_CLOSE = 0x0010

USER32.CreateDesktopW.restype = wintypes.HANDLE
USER32.CreateDesktopW.argtypes = [wintypes.LPCWSTR, wintypes.LPVOID, wintypes.LPVOID, wintypes.DWORD, wintypes.DWORD,
                                  wintypes.LPVOID]
EACH_WINDOW = ctypes.WINFUNCTYPE(wintypes.BOOL, wintypes.HWND, wintypes.LPARAM)
USER32.EnumDesktopWindows.argtypes = [wintypes.HANDLE, EACH_WINDOW, wintypes.LPARAM]
USER32.SetThreadDesktop.argtypes = [wintypes.HANDLE]
USER32.PostMessageW.argtypes = [wintypes.HWND, wintypes.UINT, wintypes.WPARAM, wintypes.LPARAM]


# ── The hidden desktop ────────────────────
class StartupInfo(ctypes.Structure):
    _fields_ = [("cb", wintypes.DWORD), ("lpReserved", wintypes.LPWSTR), ("lpDesktop", wintypes.LPWSTR),
                ("lpTitle", wintypes.LPWSTR), ("dwX", wintypes.DWORD), ("dwY", wintypes.DWORD),
                ("dwXSize", wintypes.DWORD), ("dwYSize", wintypes.DWORD), ("dwXCountChars", wintypes.DWORD),
                ("dwYCountChars", wintypes.DWORD), ("dwFillAttribute", wintypes.DWORD), ("dwFlags", wintypes.DWORD),
                ("wShowWindow", wintypes.WORD), ("cbReserved2", wintypes.WORD), ("lpReserved2", wintypes.LPVOID),
                ("hStdInput", wintypes.HANDLE), ("hStdOutput", wintypes.HANDLE), ("hStdError", wintypes.HANDLE)]


class ProcessInfo(ctypes.Structure):
    _fields_ = [("hProcess", wintypes.HANDLE), ("hThread", wintypes.HANDLE), ("pid", wintypes.DWORD),
                ("tid", wintypes.DWORD)]


class Run:
    """One start of the app, on the hidden desktop."""

    def __init__(self, exe, *args):
        info, self.process = StartupInfo(), ProcessInfo()
        info.cb, info.lpDesktop = ctypes.sizeof(info), DESKTOP
        line = ctypes.create_unicode_buffer(subprocess.list2cmdline([str(exe), *map(str, args)]))
        if not KERNEL32.CreateProcessW(None, line, None, None, False, 0, None, None, ctypes.byref(info),
                                       ctypes.byref(self.process)):
            raise ctypes.WinError(ctypes.get_last_error())

    def exited(self, seconds=0.0):
        handle = wintypes.HANDLE(self.process.hProcess)
        return KERNEL32.WaitForSingleObject(handle, int(seconds * 1000)) == 0

    def end(self):
        """Ends this run, and only this one."""
        if not self.exited():
            KERNEL32.TerminateProcess(wintypes.HANDLE(self.process.hProcess), 1)

    def window(self):
        """Its main window while it's shown."""
        found = []

        def each(window, _):
            pid = wintypes.DWORD()
            USER32.GetWindowThreadProcessId(window, ctypes.byref(pid))
            title = ctypes.create_unicode_buffer(64)
            USER32.GetWindowTextW(window, title, 64)
            if pid.value == self.process.pid and title.value == "Workstation" and USER32.IsWindowVisible(window):
                found.append(window)
            return True

        USER32.EnumDesktopWindows(HIDDEN, EACH_WINDOW(each), 0)
        return found[0] if found else None


def until(what, job, seconds=20.0):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        found = job()
        if found:
            return found
        time.sleep(0.05)
    raise AssertionError(f"no {what} within {seconds:.0f} s")


# ── A made-up workstation ─────────────────
def write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value), encoding="utf-8")


def made_up(folder, close_to_tray=True):
    """A data folder and a workstation with one project; returns the data folder."""
    data, root = folder / "data", folder / "ws"
    write(root / ".workstation", {"version": 1})
    write(root / "tools/rename/.workstation", {
        "name": "Rename", "kind": "tool", "stack": [], "owner": None, "status": "released",
        "description": "Renames files.", "tags": ["cli"],
    })
    write(data / "workstations.json", {"workstations": [{"name": "Smoke", "root": str(root)}], "open": str(root)})
    write(data / "settings.json", {"preferences": {
        "checkForUpdates": False, "startWithSystem": False, "closeToTray": close_to_tray}})
    return data


# ── Checks ────────────────────────────────
def check_window_and_copies(exe, folder):
    data = made_up(folder)
    first = Run(exe, "--data-dir", data)
    try:
        window = until("window", first.window)
        # A second start hands over and ends.
        second = Run(exe, "--data-dir", data)
        assert second.exited(15), "a second start keeps running"
        assert not first.exited(), "a second start ended the first"
        # Closing keeps it running, and a second start brings the window back.
        USER32.PostMessageW(window, WM_CLOSE, 0, 0)
        until("closed window", lambda: not first.window())
        assert not first.exited(1), "closing ended the app, though it closes to the tray"
        assert Run(exe, "--data-dir", data).exited(15)
        until("window after a second start", first.window)
    finally:
        first.end()


def check_close_ends(exe, folder):
    data = made_up(folder, close_to_tray=False)
    run = Run(exe, "--data-dir", data)
    try:
        USER32.PostMessageW(until("window", run.window), WM_CLOSE, 0, 0)
        assert run.exited(10), "closing leaves the app running, though it doesn't close to the tray"
    finally:
        run.end()


def check_sign_in(exe, folder):
    data = made_up(folder)
    hidden = Run(exe, "--data-dir", data, "--minimized")
    try:
        assert not hidden.exited(3), "the app ended when it started at sign-in"
        # Windows of a desktop without a taskbar can't hold a tray icon, so it waits minimized there.
        window = hidden.window()
        assert window is None or USER32.IsIconic(window), "starting at sign-in opened the window"
        assert Run(exe, "--data-dir", data).exited(15)
        window = until("window after a second start", hidden.window)
        until("restored window", lambda: not USER32.IsIconic(window))
    finally:
        hidden.end()


# ── Main ──────────────────────────────────
if sys.platform != "win32":
    sys.exit("The smoke test runs on Windows only.")
program = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else ROOT / "target/debug/workstation.exe"
if not program.exists():
    sys.exit(f"{program} isn't there: run `cargo build` first.")
HIDDEN = USER32.CreateDesktopW(DESKTOP, None, None, 0, GENERIC_ALL, None)
if not HIDDEN:
    raise ctypes.WinError(ctypes.get_last_error())

failures = 0
CHECKS = [check_window_and_copies, check_close_ends, check_sign_in]
for check in CHECKS:
    try:
        with tempfile.TemporaryDirectory(prefix="workstation-smoke-", ignore_cleanup_errors=True) as folder:
            check(program, Path(folder))
    except AssertionError as error:
        failures += 1
        print(f"{check.__name__}: {error}")
print(f"smoke: {len(CHECKS) - failures} of {len(CHECKS)} checks passed")
sys.exit(1 if failures else 0)
