"""Preview a trusted, freshly installed kit against an existing workstation (Python 3.11+)."""
import argparse
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import stat
import sys
import uuid

MANIFEST = "_meta/kit-v1.json"


def digest(data):
    return hashlib.sha256(data.replace(b"\r\n", b"\n")).hexdigest()


def plain(path):
    try:
        info = path.lstat()
    except FileNotFoundError:
        return
    if stat.S_ISLNK(info.st_mode) or getattr(info, "st_file_attributes", 0) & 1024:
        raise ValueError(f"linked path {path}")
    if not (stat.S_ISDIR(info.st_mode) or stat.S_ISREG(info.st_mode)):
        raise ValueError(f"special file {path}")


def checked(root, name):
    """Never cross a link or accept ambiguous portable path components."""
    path = root
    for part in name.split("/"):
        if (not part or part in {".", ".."} or part.endswith((" ", ".")) or "\\" in part or ":" in part
                or part.casefold() in {".git", ".ssh", ".aws"} or part.casefold().startswith(".env")):
            raise ValueError(f"invalid kit path {name}")
        path /= part
        plain(path)
    return path


def manifest(path):
    plain(path)
    data = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(data, dict) or type(data.get("format")) is not int or data["format"] != 1 or not isinstance(data.get("files"), dict):
        raise ValueError("use a supported kit manifest")
    return data["files"]


def create(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("xb") as file:
        file.write(data)


def plan(source, root, previous=None):
    plain(source)
    plain(root)
    if source == root or source in root.parents or root in source.parents:
        raise ValueError("stage the kit separately, outside the destination")
    if not checked(root, ".workstation").is_file():
        raise ValueError("select an existing workstation root")
    marker = json.loads((root / ".workstation").read_text("utf-8-sig"))
    if marker != {"version": 1} or type(marker["version"]) is not int:
        raise ValueError("expected a version 1 workstation marker")
    incoming = manifest(checked(source, MANIFEST))
    prior = manifest(previous) if previous else {}
    rows = []
    targets = set()
    for name, expected in sorted(incoming.items()):
        src = checked(source, name)
        if digest(src.read_bytes()) != expected:
            raise ValueError(f"stage a clean copy of {name}")
        paths = [name]
        # Update existing engine references too. Never create an unused engine.
        if name.startswith("_meta/templates/engine-"):
            engine, _, tail = name.removeprefix("_meta/templates/engine-").partition("/")
            if engine and tail:
                try:
                    if checked(root, f"games/{engine}").is_dir():
                        paths.append(f"games/{engine}/{tail}")
                except (ValueError, OSError):
                    paths.append(f"games/{engine}/{tail}")
        for rel in paths:
            if rel.casefold() in targets:
                raise ValueError(f"duplicate target {rel}")
            targets.add(rel.casefold())
            row = {"source": str(src), "target": str(root / rel), "relative": rel, "incoming": expected}
            rows.append(row)
            try:
                dst = checked(root, rel)
                if "/knowledge/" in rel.casefold() and "/knowledge/kit/" not in rel:
                    row.update(action="keep", reason="local knowledge")
                elif not dst.exists():
                    row.update(action="add", reason="missing")
                elif not dst.is_file():
                    row.update(action="review", reason="expected a file")
                else:
                    current = digest(dst.read_bytes())
                    row["current"] = current
                    if current == expected:
                        row.update(action="same", reason="already current")
                    elif rel == ".workstation" or rel.startswith("_meta/templates/user-home/"):
                        row.update(action="review", reason="protected settings or marker")
                    elif current == prior.get(name):
                        row.update(action="update", reason="matches trusted previous kit")
                    else:
                        row.update(action="review", reason="local edits or no verified baseline")
            except (OSError, ValueError) as error:
                row.update(action="review", reason=str(error))
    for name in sorted(prior.keys() - incoming.keys()):
        rows.append(dict(action="keep", relative=name, target=str(root / name), reason="retired upstream"))
    return rows


def apply(rows, root):
    stamp = datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ") + "-" + uuid.uuid4().hex
    for row in rows:
        if row["action"] not in {"add", "update"}:
            continue
        try:
            dst = checked(root, row["relative"])
            data = Path(row["source"]).read_bytes()
            if digest(data) != row["incoming"]:
                raise ValueError("incoming file changed since preview")
            if row["action"] == "update":
                # Keep the actual original, even if an editor changed it after preview.
                old = dst.read_bytes()
                if digest(old) != row["current"]:
                    raise ValueError("local file changed since preview")
                backup = checked(root, f"_meta/kit-backups/{stamp}/" + row["relative"])
                backup.parent.mkdir(parents=True, exist_ok=True)
                dst.rename(backup)
                row["backup"] = str(backup)
                if backup.read_bytes() != old:
                    raise ValueError("concurrent edit retained in backup; restore it before merging")
            create(dst, data)
            row["action"] = "written"
        except (OSError, ValueError) as error:
            row.update(action="review", reason=str(error))
            if "backup" in row and not dst.exists():
                try:
                    create(dst, Path(row["backup"]).read_bytes())
                except OSError:
                    row["reason"] += " (recover from backup)"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path, help="trusted fresh setup in a separate folder")
    parser.add_argument("destination", type=Path)
    parser.add_argument("--previous", type=Path, help="manifest from a trusted previous distribution")
    parser.add_argument("--apply", action="store_true", help="add missing files and update verified originals")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    for path in (args.source, args.destination):
        plain(path)
    root = args.destination.resolve(strict=True)
    rows = plan(args.source.resolve(strict=True), root, args.previous)
    if args.apply:
        apply(rows, root)
    counts = {action: sum(r["action"] == action for r in rows) for action in
              ("same", "add", "update", "written", "review", "keep")}
    changed = [r for r in rows if r["action"] != "same"]
    if args.json:
        print(json.dumps({"summary": counts, "files": changed}, ensure_ascii=True))
    else:
        for row in changed:
            print(row["action"], row["target"], row["reason"], row.get("source", ""), row.get("backup", ""))
        print(" ".join(f"{key}={value}" for key, value in counts.items()))
    return 2 if counts["review"] else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (ValueError, OSError, KeyError) as exc:
        sys.exit(f"Sync stopped: {exc}")
