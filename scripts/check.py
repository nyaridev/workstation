"""Check: everything that must pass before a task is done. Prints only what fails, then one line. The parts that don't wait
for each other run at the same time.

Usage: python -B scripts/check.py          (GitHub adds --locked, which refuses a changed Cargo.lock)
"""

import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# A source file longer than WARN lines is reported; past FAIL it has to be split (code-organization.md).
WARN, FAIL = 1000, 1200
CARGO = sys.argv[1:]


def run(name, *command):
    """A command's failure as text, or nothing."""
    done = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, encoding="utf-8", errors="replace")
    return f"── {name}\n{(done.stdout + done.stderr).strip()}" if done.returncode else None


def sizes():
    long = []
    for path in sorted(ROOT.glob("crates/**/*.rs")):
        lines = len(path.read_text(encoding="utf-8").splitlines())
        if lines > WARN:
            print(f"long: {path.relative_to(ROOT).as_posix()} has {lines} lines (over {WARN})")
        if lines > FAIL:
            long.append(f"{path.relative_to(ROOT).as_posix()}: {lines} lines (max {FAIL}), split it")
    return "── sizes\n" + "\n".join(long) if long else None


def rust():
    """One after the other: cargo lets one build run at a time."""
    steps = [("lint", "clippy", "--all-targets", *CARGO, "--", "-D", "warnings"),
             ("installed build", "clippy", "--features", "installed", *CARGO, "--", "-D", "warnings"),
             ("tests", "test", "--quiet", *CARGO)]
    return "\n".join(filter(None, (run(name, "cargo", *step) for name, *step in steps))) or None


# Compilers print characters the Windows console's own encoding lacks.
sys.stdout.reconfigure(encoding="utf-8", errors="replace")
start = time.monotonic()
JOBS = [
    sizes,
    rust,
    lambda: run("format", "cargo", "fmt", "--all", "--check"),
    lambda: run("signing", "node", "--test", "scripts/test-sign-release.mjs"),
    lambda: run("kit", sys.executable, "-B", "scripts/check-kit.py"),
    lambda: run("kit setup", sys.executable, "-B", "scripts/test-kit.py"),
]
with ThreadPoolExecutor(len(JOBS)) as pool:
    failures = [failure for failure in pool.map(lambda job: job(), JOBS) if failure]
for failure in failures:
    print(failure, end="\n\n")
print(f"check: {'failed' if failures else 'passed'} in {time.monotonic() - start:.0f} s")
sys.exit(1 if failures else 0)
