"""Exercise setup, collisions, retained findings and invalid inputs in a fresh scratch tree."""
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import ast

ROOT = Path(__file__).resolve().parents[1]
sync = runpy.run_path(str(ROOT / "kit/_meta/scripts/sync-kit.py"))
work = Path(tempfile.mkdtemp(prefix="kit-test-")).resolve(strict=True)
incoming = work / "incoming"
local = work / "local"


def ps(script, *args, ok=True):
    result = subprocess.run(["pwsh", "-NoProfile", "-File", str(script), *map(str, args)], capture_output=True)
    if (result.returncode == 0) != ok:
        raise AssertionError(result.stderr.decode(errors="replace") or "invalid input accepted")
    return result.stdout


def put(f, content):
    f.parent.mkdir(parents=True, exist_ok=True)
    f.write_text(content, encoding="utf-8")


setup = ROOT / "setup-kit.ps1"
ps(setup, "-Destination", incoming)
subprocess.run([sys.executable, "-B", str(incoming / "_meta/scripts/block-pasted-code.py"), "--selftest"], check=True)
project = work / "project"
put(project / ".workstation", '{"name":"Local project"}')
ps(setup, "-Destination", project, ok=False)
assert list(project.iterdir()) == [project / ".workstation"]
outside = work / "outside"
outside.mkdir()
linked = work / "linked"
linked.mkdir()
link = linked / ".agents"
if os.name == "nt":
    subprocess.run(["pwsh", "-NoProfile", "-Command",
                    "New-Item -ItemType Junction -Path $env:TEST_LINK -Target $env:TEST_TARGET | Out-Null"],
                   env={**os.environ, "TEST_LINK": str(link), "TEST_TARGET": str(outside)}, check=True)
else:
    link.symlink_to(outside, target_is_directory=True)
ps(setup, "-Destination", linked, ok=False)
assert not any(outside.iterdir()) and not (linked / "README.md").exists()
put(linked / ".workstation", '{"version":true}')
try:
    sync["plan"](incoming, linked)
except ValueError:
    pass
else:
    raise AssertionError("boolean marker accepted")
put(linked / ".workstation", '{"version":1}')
assert any(r["action"] == "review" and "linked path" in r["reason"] for r in sync["plan"](incoming, linked))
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
scan = incoming / "_meta/scripts/scan-projects.ps1"
assert json.loads(ps(scan, "-Json"))["Invalid"]
record = json.loads((tool / ".workstation").read_text("utf-8"))
record.update(kind="tool", description="Sample", owner="sample-owner", milestones=[{"name": "First"}])
put(tool / ".workstation", json.dumps(record))
report = json.loads(ps(scan, "-Json", "-Details"))
assert not report["Invalid"] and not report["NoFile"], report
assert report["Projects"][0]["Owner"] == "sample-owner" and report["Projects"][0]["Dirty"] is None
assert report["DetailsRequested"] and not report["GitRequested"] and not report["Repositories"]
game = incoming / "games/sample/forest"
put(game / ".workstation", json.dumps({**record, "name": "Forest", "kind": "game", "owner": None}))
put(game / "game/README.md", "uncommitted")
put(game / "wiki/README.md", "uncommitted")
for repo in (game / "game", game / "wiki"):
    subprocess.run(["git", "init", "-q", str(repo)], check=True)
put(game / "worktree/.git", "gitdir: unavailable")
report = json.loads(ps(scan, "-Category", "games", "-Json", "-GitStatus"))
assert report["GitRequested"] and not report["DetailsRequested"] and len(report["Projects"]) == 1
by_path = {row["Path"]: row for row in report["Repositories"]}
assert len(by_path) == 3 and by_path["games/sample/forest/worktree/"]["GitIssue"]
for name in ("game", "wiki"):
    status = by_path[f"games/sample/forest/{name}/"]
    assert status["Dirty"] == 1 and status["Unpushed"] is None, status
ps(scan, "-Category", "not-a-category", ok=False)
plain = record["milestones"]
steps = [{"name": "First a", "done": True}, {"name": "First b", "done": False}]
for change, problem in [
    ({}, None),
    ({"done": True}, "disagrees with its steps"),
    ({"steps": steps + [{"done": True}]}, "step without a name"),
    ({"steps": steps + steps[:1]}, "two steps named"),
    ({"steps": "later"}, "steps must be an array"),
    ({"steps": [{"name": "First a", "steps": []}]}, "steps of its own"),
]:
    record["milestones"] = [{"name": "First", "done": False, "steps": steps, **change}]
    put(tool / ".workstation", json.dumps(record))
    found = [e for e in json.loads(ps(scan, "-Json"))["Invalid"] if "milestone" in e]
    assert (not found) if problem is None else any(problem in e for e in found), (change, found)
record["milestones"] = plain * 2
put(tool / ".workstation", json.dumps(record))
assert any("duplicate milestone" in e for e in json.loads(ps(scan, "-Json"))["Invalid"])
for slug, dest in [("Upper", "bad"), ("ok", "../escape")]:
    ps(script, "-Template", "idea", "-Name", slug, "-Destination", dest, ok=False)
for bad in ("../escape", "/absolute", "a/.git/x", "a\\b", "C:/bad"):
    try:
        sync["checked"](local, bad)
    except ValueError:
        continue
    raise AssertionError(bad)
# Simulate a sandbox promotion, archive and restore using our own scratch tree only.
experiment = incoming / "sandbox/orbit"
active = incoming / "tools/orbit"
archived = incoming / "archive/tools/orbit"
put(experiment / "README.md", "original notes")
put(experiment / ".agents/knowledge/local/notes.md", "keep this finding")
put(experiment / "data/sample.txt", "original sample")
subprocess.run(["git", "init", "-q", str(experiment)], check=True)


def relocate_scratch(source, target):
    root = incoming.resolve(strict=True)
    if root not in source.resolve(strict=True).parents or root not in target.resolve().parents or target.exists():
        raise ValueError("unexpected scratch path")
    target.parent.mkdir(parents=True, exist_ok=True)
    if target.parent.resolve(strict=True) != target.parent.absolute():
        raise ValueError("unexpected linked parent")
    source.rename(target)


relocate_scratch(experiment, active)
ps(script, "-Template", "repo-base,workstation-file", "-Destination", "tools/orbit", "-Name", "orbit", "-Merge")
project_data = json.loads((active / ".workstation").read_text("utf-8"))
project_data.update(kind="tool", description="Orbit", status="on-hold", extra={"preserve": 1})
put(active / ".workstation", json.dumps(project_data))
for source, target, category in ((active, archived, "archive"), (archived, active, "tools")):
    relocate_scratch(source, target)
    report = json.loads(ps(scan, "-Json", "-Category", category))
    location = target.relative_to(incoming).as_posix() + "/"
    matches = [p for p in report["Projects"] if p["Path"] == location]
    assert len(matches) == 1 and matches[0]["Status"] == "on-hold" and not source.exists()
    assert matches[0]["Kind"] == ("archived tool" if category == "archive" else "tool")
    assert json.loads((target / ".workstation").read_text("utf-8")) == project_data
    assert (target / ".agents/knowledge/local/notes.md").read_text() == "keep this finding"
    assert (target / "README.md").read_text() == "original notes"
    assert (target / "data/sample.txt").read_text() == "original sample" and (target / ".git").is_dir()

# Run the recipe combinations without invoking engines or installing dependencies.
batch = work / "recipes.ps1"
put(batch, r"""
param([string]$Root)
$ErrorActionPreference = 'Stop'
$scaffold = Join-Path $Root '_meta/scripts/new-from-template.ps1'
$cases = [ordered]@{
    'apps/web/example' = 'repo-base'
    'tools/example' = 'repo-base,tool-python'
    'games/sample/example' = 'game-home'
    'games/godot/example' = 'game-home,game-godot,godot-project'
    'games/roblox/example' = 'game-home,game-roblox'
    'mods/example' = 'mod-home'
    'mods/example/plugin' = 'repo-base,mod'
    'emulators/example' = 'emulator-home'
    'frameworks/example' = 'suite'
    'frameworks/example/member' = 'repo-base'
    'assets/packs/example' = 'asset-set'
    'research/2026-01-example' = 'research'
    'ideas/example' = 'idea'
}
foreach ($path in $cases.Keys) {
    $target = Join-Path $Root $path
    $argsForRecipe = @{Template=$cases[$path]; Name='example'; Destination=$path; Engine='Sample'}
    & $scaffold @argsForRecipe -DryRun
    if (Test-Path -LiteralPath $target) { throw "Preview wrote $path" }
    & $scaffold @argsForRecipe
    if ($path -ne 'mods/example/plugin') {
        & $scaffold -Template workstation-file -Name example -Destination $path -Merge
    }
}
""")
ps(batch, incoming)
for relative in ("games/godot/example", "games/roblox/example", "mods/example", "frameworks/example",
                 "frameworks/example/member", "ideas/example", "tools/example", "emulators/example"):
    assert json.loads((incoming / relative / ".workstation").read_text("utf-8"))["name"] == "Example"
for relative in ("games/godot/example/game", "games/roblox/example/game", "mods/example/plugin"):
    assert not (incoming / relative / ".workstation").exists()
assert (incoming / "games/godot/example/game/project.godot").is_file()
assert "Godot" in (incoming / "games/godot/example/AGENTS.md").read_text("utf-8")
assert "Roblox" in (incoming / "games/roblox/example/AGENTS.md").read_text("utf-8")
assert (incoming / "tools/example/main.py").is_file()
assert (incoming / "mods/example/plugin/.gitignore").is_file()
app = incoming / "apps/web/example"
put(app / "README.md", "local findings")
put(app / ".workstation", '{"notes":"keep me","custom":true}')
args = ("-Template", "repo-base,workstation-file", "-Name", "example", "-Destination", "apps/web/example")
ps(script, *args, ok=False)
ps(script, *args, "-Merge")
assert (app / "README.md").read_text() == "local findings"
assert json.loads((app / ".workstation").read_text()) == {"notes": "keep me", "custom": True}
put(incoming / "AGENTS.md", "tampered")
try:
    sync["plan"](incoming, local)
except ValueError:
    pass
else:
    raise AssertionError("tampered source accepted")
print("Kit setup, links, registry, repeat run, conflict, retention, update, backup, template and transition checks passed")
