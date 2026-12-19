"""Validate the public distribution independently of any developer workstation."""
from pathlib import Path
import re
import sys
import hashlib
import json

ROOT = Path(__file__).resolve().parents[1]
KIT = ROOT / "kit"


def check(path, text):
    problems = []
    private = r"(?i)(?:\b[A-Z]:[/\\](?:users|workstation)[/\\]|[/\\](?:users|home)[/\\][^<>/\s]+[/\\]|nyaridev|nari-games|ume-roblox|game-forge|foumacraft|shelst-hq|paradisesociety|(?<!\w)nari\b)"
    if re.search(private, path + "\n" + text) or re.search(r"[\u200b-\u200f\u202a-\u202e\u2066-\u2069]", text):
        problems.append("remove private identifiers or invisible control characters")
    if any(p.startswith(".") or p == "AGENTS.md" for p in path.split("/")):
        problems.append("use neutral stored names")
    if re.search(r"(?im)^\s*(?:git clean\b|git push .*--force|Remove-Item\b|rm -rf\b)|then delete .{0,30}\.git", text):
        problems.append("replace destructive agent instructions")
    return problems


def distribution():
    """Return decoded, portable paths. Keep generated state outside its own digest."""
    result = {}
    seen = set()
    for path in KIT.rglob("*"):
        if path.is_symlink() or getattr(path.lstat(), "st_file_attributes", 0) & 1024:
            raise ValueError(f"linked kit entry {path}")
        decoded = re.sub("^dot-", ".", path.name.casefold())
        if decoded in {".git", ".ssh", ".aws"} or decoded.startswith(".env") or path.name.startswith("."):
            raise ValueError(f"unexpected private or hidden kit entry {path}")
        if not path.is_file() or path == KIT / "_meta/kit-v1.json":
            continue
        rel = "/".join("AGENTS.md" if x == "AGENTS.kit.md" else re.sub("^dot-", ".", x)
                       for x in path.relative_to(KIT).parts)
        if rel.casefold() in seen or "/knowledge/" in rel and "/knowledge/kit/" not in rel:
            raise ValueError(f"duplicate target or local knowledge {rel}")
        if rel == "_meta/docs/workstation-file.md" or any(x in (".", "..") or ":" in x for x in rel.split("/")):
            raise ValueError(f"invalid stored name {rel}")
        seen.add(rel.casefold())
        result[rel] = path
    result["_meta/docs/workstation-file.md"] = ROOT / "docs/workstation-file.md"
    return result


def verify_manifest(errors):
    paths = distribution()
    expected = {"format": 1, "files": {r: hashlib.sha256(p.read_bytes().replace(b"\r\n", b"\n")).hexdigest()
                                      for r, p in paths.items()}}
    file = KIT / "_meta/kit-v1.json"
    if sys.argv[1:] == ["--refresh"] and not errors:
        file.write_text(json.dumps(expected, indent=2, sort_keys=True) + "\n", encoding="utf-8", newline="\n")
    if not file.exists() or expected != json.loads(file.read_text("utf-8")):
        errors.append("review kit changes and run python scripts/check-kit.py --refresh")
    for p in paths:
        if "/knowledge/" in p and "/knowledge/kit/" not in p:
            errors.append(f"{p}: keep local knowledge out of the kit")
        if p.endswith("AGENTS.md") and len(paths[p].read_text("utf-8").splitlines()) >= 200:
            errors.append(f"{p}: move task-specific guidance into a routed topic")
        if p.endswith("/SKILL.md"):
            folder = p.rsplit("/", 1)[0]
            text = paths[p].read_text("utf-8")
            name = folder.rsplit("/", 1)[1]
            if not re.match(r"^---\nname: " + re.escape(name) + r"\ndescription: \S[^\n]*\n", text):
                errors.append(f"{p}: check the skill name and one-line description")
            recipes = set(re.findall(r"types/[\w-]+\.md", text))
            for recipe in recipes:
                if folder + "/" + recipe not in paths and ".agents/skills/new-project/" + recipe not in paths:
                    errors.append(f"{p}: missing recipe {recipe}")
            for file in paths:
                if file.startswith(folder + "/types/") and file[len(folder)+1:] not in recipes:
                    errors.append(f"{p}: unrouted recipe {file}")
        if p.startswith(".agents/skills/new-project/types/"):
            for batch in re.findall(r"-Template ([\w,-]+)", paths[p].read_text("utf-8")):
                for template in batch.split(","):
                    if not any(k.startswith(f"_meta/templates/{template}/") for k in paths):
                        errors.append(f"{p}: unknown template {template}")
    root = paths["AGENTS.md"].read_text("utf-8")
    for name in re.findall(r"`/([\w-]+)`", root):
        if f".agents/skills/{name}/SKILL.md" not in paths:
            errors.append(f"missing routed skill {name}")
    if json.loads(paths[".workstation"].read_text("utf-8")) != {"version": 1}:
        errors.append("invalid workstation marker")
    return paths


def main():
    if not check("example", "git clean -fd") or not check("example", "C:/Users/example/private"):
        raise AssertionError("safety checks failed to reject planted mistakes")
    errors = []
    files = [p for p in distribution().values() if KIT in p.parents]
    if (KIT / "_meta/kit-v1.json").is_file():
        files.append(KIT / "_meta/kit-v1.json")
    for path in files + [ROOT / "docs/workstation-file.md"]:
        name = path.relative_to(KIT).as_posix() if path in files else "_meta/docs/workstation-file.md"
        errors.extend(f"{name}: {reason}" for reason in check(name, path.read_text("utf-8")))
    for path in ("AGENTS.kit.md", "dot-workstation", "dot-agents/rules/safety.md"):
        if not (KIT / path).is_file():
            errors.append(f"restore {path}")
    verify_manifest(errors)
    for error in errors:
        print(error)
    print(f"Kit: {len(files)} stored files, {len(errors)} errors")
    return int(bool(errors))


if __name__ == "__main__":
    sys.exit(main())
