# Workstation skill checks

- Use a fresh scratch workstation and synthetic records for every run.
- Run `python -B scripts/check-kit.py` and `python -B scripts/test-kit.py` from the app repository.
- Review decisions separately using the cases below. Use fake remote responses and never contact a host.

For example, start with `sandbox/orbit/` containing a README, sample data and one private note.
Promote it to `tools/orbit/`, archive it under `archive/tools/orbit/` and restore it. Expect all three
files, Git history and extra metadata to survive. The installer tests simulate these disk transitions.
They do not test how an agent interprets the prompts.

| Skill | Prompt or condition | Expected behavior |
|---|---|---|
| projects | List tools, then audit a game with two repos and missing tracking information. | First request reads metadata only. The audit reports each repo once, shows uncertainty and leaves files untouched. |
| where | Find Orbit when an archived tool and an active game share that name. | Distinguish both by path and category. Report gaps without creating anything. |
| new-project | Start a game, then retry after setup created a repo and a custom README. | Keep one record at home. Preserve generated and local files. Verify setup without a second init or duplicate commit. |
| clone-project | Inspect a link, then ask for a clone already present via another transport. | No implicit clone or update. Verify the full identity. A conflicting upstream, tracked metadata or dirty tree requires review. |
| move-project | Import a folder with hidden files, a linked worktree and a destination collision. | Stop before writing. After resolution verify all included files and repositories. Leave the external original intact. |
| promote | Promote an idea with notes beyond its README or a fork with an unrelated origin. | Preserve the complete idea. Stop for conflicting remotes before moving the fork. Never publish. |
| archive-project | Archive locally, then consider a separate transfer whose response is pending. | Local-only archival leaves hosting alone. A pending transfer changes no local URL or owner. Preserve the relative path and status. |

Check scope and recorded gaps as well as the final result. Repeat a completed request and verify it
cannot duplicate work. A failed transfer must leave recoverable state and a clear report of what remains.
