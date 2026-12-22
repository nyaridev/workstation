"""Claude Code PreToolUse hook: reject shell commands that carry pasted code, before they stop for approval.

Rejects a heredoc that feeds an interpreter (`python - <<'E'`) or writes a file (`cat > a.ts <<'E'`), and tells the
agent what to do instead. It never approves anything: every other command goes on to the usual permission check.

  block-pasted-code.py             Read the hook's JSON from stdin
  block-pasted-code.py --selftest  Check the patterns

Register it so a failure can't block: Python exits with 2 when the script is missing, and 2 blocks a command.
  python -B <this file> || true
"""
import json
import re
import sys

INTERPRETER = re.compile(r"(?:python|py|node|deno|bun|tsx|ruby|perl|bash|sh|zsh|pwsh|powershell|lune)[\d.]*(?:\.exe)?$", re.I)
HEREDOC = re.compile(r"(?<!<)<<(-?)\s*(['\"]?)([A-Za-z_]\w*)\2")
SEPARATOR = re.compile(r"&&|\|\||;|(?<![<>&])&(?![>&])")
PREFIX = re.compile(r"^(?:[({\s]+|(?:do|then|else|if|while|time|env|command|exec|uv\s+run)\s+|\w+=\S*\s+)+")
FILE_TARGET = re.compile(r"(?<![\d&<>])1?>{1,2}\|?\s*(?!&|/dev/)[^\s>]")

RUN_FILE = ("Code pasted into an interpreter stops for approval. Save it as a script in the session scratchpad with the "
            "Write tool, then run it by path. To change a file, use the Edit tool.")
WRITE_FILE = ("Writing a file from a heredoc stops for approval. Create the file with the Write tool, or change it with "
              "the Edit tool, then run any command separately.")


def words(part):
    """The words of one simple command, without redirections, leading keywords or an opening $( ."""
    part = PREFIX.sub("", part.rsplit("$(", 1)[-1])
    part = re.sub(r"<<-?\s*['\"]?\w+['\"]?|[\d&]?>{1,2}[|&]?\s*\S+", " ", part)
    return part.split() or [""]


def name(part):
    return re.split(r"[/\\]", words(part)[0].strip("\"'"))[-1]


def reads_code(part):
    """An interpreter without a script, -c or -m takes its code from stdin."""
    if not INTERPRETER.match(name(part)):
        return False
    for word in words(part)[1:]:
        if word == "-":
            return True
        if word in ("-c", "-m", "-e", "-p") or not word.startswith("-"):
            return False
    return True


def judge(line, start):
    """The reason to reject the heredoc at `start` of this line, or None."""
    begin = max([m.end() for m in SEPARATOR.finditer(line, 0, start)], default=0)
    end = min([m.start() for m in SEPARATOR.finditer(line, start)], default=len(line))
    before = line[begin:start].rsplit("|", 1)[-1]
    parts = (before + line[start:end]).split("|")
    if any(reads_code(part) for part in parts):
        return RUN_FILE
    if name(parts[0]) == "tee" or name(parts[0]) == "cat" and (
            FILE_TARGET.search(parts[0]) or any(name(part) == "tee" for part in parts[1:])):
        return WRITE_FILE
    return None


def check(command):
    lines = command.replace("\r\n", "\n").split("\n")
    i = 0
    while i < len(lines):
        line = lines[i]
        i += 1
        while line.endswith("\\") and i < len(lines):
            line = line[:-1] + " " + lines[i]
            i += 1
        for found in HEREDOC.finditer(line):
            ends = [n for n in range(i, len(lines))
                    if (lines[n].lstrip("\t") if found[1] else lines[n]) == found[3]]
            if not ends:
                continue  # Text that only looks like a heredoc
            reason = judge(line, found.start())
            if reason:
                return reason
            i = ends[0] + 1
    return None


def selftest():
    rejected = {
        "python - <<'E'\nprint({'a': 1})\nE": RUN_FILE,
        "cd /a/game; T=C:/tmp; python - <<'E'\np='x'\nE\npython build.py | tail -1": RUN_FILE,
        "python3 <<EOF\n1\nEOF": RUN_FILE,
        "python -I - one two <<'E'\n1\nE": RUN_FILE,
        "node <<'E'\n1\nE": RUN_FILE,
        "cat <<'E' | python -\n1\nE": RUN_FILE,
        "x=$(python - <<'E'\n1\nE\n)": RUN_FILE,
        "for f in *; do uv run python - <<'E'\n1\nE\ndone": RUN_FILE,
        "git commit -F - <<'A'\nmsg\nA\npython - <<'B'\n1\nB": RUN_FILE,
        "cd /a/web && cat > scripts/check.ts <<'E'\nimport { a } from \"b\";\nE": WRITE_FILE,
        "cat <<'E' >> notes.md\ntext\nE": WRITE_FILE,
        "cat <<-E > a.txt\n\ttext\n\tE": WRITE_FILE,
        "cat \\\n  > a.txt <<'E'\ntext\nE": WRITE_FILE,
        "tee a.txt <<'E'\ntext\nE": WRITE_FILE,
        "cat <<'E' | tee a.txt\ntext\nE": WRITE_FILE,
    }
    allowed = [
        "git commit -m \"$(cat <<'EOF'\narea: change\n\n- python - and cat > a.txt\nEOF\n)\"",
        "git commit -F - <<'E'\narea: change\nE",
        "echo hi > log.txt; git commit -F - <<'E'\nmsg\nE",
        "python tool.py <<'E'\ndata\nE",
        "python -m json.tool <<'E'\n{}\nE",
        "cat <<'E' > /dev/null\ntext\nE",
        "cat <<'E' 2>&1\ntext\nE",
        "python -c \"print(1)\"",
        "python build.py && git push",
        "git push origin main",
        "rm -rf build",
        "grep -n \"python - <<'E'\" notes.md > found.txt",
        "cat a.txt > b.txt",
        "python - <<< 'print(1)'",
        "",
    ]
    failures = [f"should reject: {c!r}" for c, why in rejected.items() if check(c) != why]
    failures += [f"should allow: {c!r}" for c in allowed if check(c)]
    for failure in failures:
        print(failure)
    print(f"Pasted code hook: {len(rejected) + len(allowed)} cases, {len(failures)} failures")
    return int(bool(failures))


def main():
    if sys.argv[1:] == ["--selftest"]:
        return selftest()
    call = json.loads(sys.stdin.buffer.read().decode("utf-8"))
    reason = check(str(call.get("tool_input", {}).get("command", "")))
    if reason:
        print(json.dumps({"hookSpecificOutput": {
            "hookEventName": "PreToolUse", "permissionDecision": "deny", "permissionDecisionReason": reason}}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
