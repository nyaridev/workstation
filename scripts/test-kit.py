"""Exercise setup, collisions, retained findings and invalid inputs in a fresh scratch tree."""
import json
from pathlib import Path
import runpy
import subprocess
import tempfile
import ast

ROOT = Path(__file__).resolve().parents[1]
sync = runpy.run_path(str(ROOT / "kit/_meta/scripts/sync-kit.py"))
work = Path(tempfile.mkdtemp(prefix="kit-test-"))
incoming = work / "incoming"
local = work / "local"


def ps(script, *args, ok=True):
    result = subprocess.run(["pwsh", "-NoProfile", "-File", str(script), *map(str, args)], capture_output=True)
    if (result.returncode == 0) != ok:
        raise AssertionError(result.stderr.decode(errors="replace") or "invalid input accepted")


def put(f, content):
    f.parent.mkdir(parents=True, exist_ok=True)
    f.write_text(content, encoding="utf-8")


setup = ROOT / "setup-kit.ps1"
ps(setup, "-Destination", incoming)
put(local / ".workstation", '{"version":1}\n')
put(local / "AGENTS.md", "personal instructions")
note = local / "games/godot/.agents/knowledge/local/notes.md"
legacy = note.parent.parent / "engine-facts.md"
put(note, "private finding")
put(legacy, "older finding")
rows = sync["plan"](incoming, local)
assert not (local / "README.md").exists()
assert any(r["relative"] == "AGENTS.md" and r["action"] == "review" for r in rows)
sync["apply"](rows, local)
assert note.read_text() == "private finding" and legacy.read_text() == "older finding"
assert (legacy.parent / "kit/engine-facts.md").is_file()
assert (local / "AGENTS.md").read_text() == "personal instructions"
assert not any(r["action"] == "add" for r in sync["plan"](incoming, local))
previous = work / "previous.json"
put(previous, json.dumps({"format": 1, "files": {"README.md": sync["digest"](b"previous")}}))
put(local / "README.md", "previous")
rows = sync["plan"](incoming, local, previous)
put(local / "README.md", "edited after preview")
sync["apply"](rows, local)
assert (local / "README.md").read_text() == "edited after preview"
put(local / "README.md", "previous")
rows = sync["plan"](incoming, local, previous)
sync["apply"](rows, local)
assert (local / "README.md").read_bytes() == (incoming / "README.md").read_bytes()
assert any(Path(r["backup"]).read_text() == "previous" for r in rows if "backup" in r)
ps(setup, "-Destination", local)
assert (local / "AGENTS.md").read_text() == "personal instructions"
script = incoming / "_meta/scripts/new-from-template.ps1"
ps(script, "-Template", "tool-python,workstation-file", "-Name", "demo", "-Title", 'A "test" & tool', "-Destination", "tools/demo")
tool = incoming / "tools/demo"
assert json.loads((tool / ".workstation").read_text("utf-8"))["name"] == 'A "test" & tool'
ast.parse((tool / "app/__init__.py").read_text("utf-8"))
assert "&" not in (tool / "run.bat").read_text()
for slug, dest in [("Upper", "bad"), ("ok", "../escape")]:
    ps(script, "-Template", "idea", "-Name", slug, "-Destination", dest, ok=False)
for bad in ("../escape", "/absolute", "a/.git/x", "a\\b", "C:/bad"):
    try:
        sync["checked"](local, bad)
    except ValueError:
        continue
    raise AssertionError(bad)
put(incoming / "AGENTS.md", "tampered")
try:
    sync["plan"](incoming, local)
except ValueError:
    pass
else:
    raise AssertionError("tampered source accepted")
print("Kit setup, repeat run, conflict, retention, update, backup and template checks passed")
