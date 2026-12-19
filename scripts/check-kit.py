"""Validate the public distribution independently of any developer workstation."""
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
KIT = ROOT / "kit"


def check(path, text):
    problems = []
    private = r"(?i)(?:\b[A-Z]:[/\\](?:users|workstation)[/\\]|[/\\](?:users|home)[/\\][^<>/\s]+[/\\]|nyaridev|nari-games|ume-roblox|game-forge|foumacraft|shelst-hq|paradisesociety|(?<!\w)nari\b)"
    if re.search(private, text) or re.search(r"[\u200b-\u200f\u202a-\u202e\u2066-\u2069]", text):
        problems.append("remove private identifiers or invisible control characters")
    if any(p.startswith(".") or p == "AGENTS.md" for p in path.split("/")):
        problems.append("use neutral stored names")
    if re.search(r"(?im)^\s*(?:git clean\b|git push .*--force|Remove-Item\b|rm -rf\b)|then delete .{0,30}\.git", text):
        problems.append("replace destructive agent instructions")
    return problems


def main():
    if not check("example", "git clean -fd") or not check("example", "C:/Users/example/private"):
        raise AssertionError("safety checks failed to reject planted mistakes")
    errors = []
    files = [p for p in KIT.rglob("*") if p.is_file()]
    for path in files + [ROOT / "docs/workstation-file.md"]:
        name = path.relative_to(KIT).as_posix() if path in files else "_meta/docs/workstation-file.md"
        errors.extend(f"{name}: {reason}" for reason in check(name, path.read_text("utf-8")))
    for path in ("AGENTS.kit.md", "dot-workstation", "dot-agents/rules/safety.md"):
        if not (KIT / path).is_file():
            errors.append(f"restore {path}")
    for error in errors:
        print(error)
    print(f"Kit: {len(files)} stored files, {len(errors)} errors")
    return int(bool(errors))


if __name__ == "__main__":
    sys.exit(main())
