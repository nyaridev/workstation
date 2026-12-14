# Commands

Run commands so they never stop for an approval prompt. The user settings ask before every delete and push; most other
prompts come from command shapes the permission check can't read.

- Read, search and edit with the Read, Grep, Glob, Edit and Write tools, not `cat`, `grep`, `sed` or `awk` in a shell.
- One plain command per call. No `cd … &&` chains: use absolute paths, `git -C <path> …` and
  `pwsh -NoProfile -File <script> [-Root <path>]`.
- No `$(…)` substitution, `xargs`, `eval` or interpreter heredocs (`python -`, `node -e`). Write a script with Write
  into the session scratchpad and run it as a file (`python -I <file> <args>`, `lune run <file>`).
- Never `rm`, `rmdir`, `Remove-Item` or `del`: scratch files stay in the scratchpad, and what a project no longer uses
  moves to its `_dump/` (`safety.md`).
- Brief every session or subagent you start with these points.
