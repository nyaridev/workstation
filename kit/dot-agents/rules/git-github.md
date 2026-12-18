# Git and GitHub

On top of `AGENTS.md` → Hard rules and Names and owners, and `~/.agents/WORKSTATION.md` → Commits and releases:

- **Pick the owner** by what the project is, and ask when it's for a partner studio or a client.
- **Commit on `main`** even when a tool's default says to branch first. Branch only when the user asks.
- **New repos are private:** `gh repo create <owner>/<name> --private`, after the user's yes.
- **A game home's repo** is cloned with `git clone <url> game`.
- **The first commit** after scaffolding is `scaffold from the WORKSTATION templates`.
- **Never** force-push or rewrite published history. `git clean` is denied in the settings, because it deletes files
  git can't bring back.
- **Before moving or archiving a repo,** check that `git status` is clean and nothing is unpushed; if not, ask first.
- **Third-party repos** in `external/` get local branches only, and no pushes (`external/AGENTS.md`).
- **A personal repo's GitHub settings:**
  - Turn off what isn't used: Wiki, Projects, Discussions, Pull requests, and Actions without workflows.
  - Issues stay on for apps and released libraries, off for simple repos.
  - Give it a short description and a `LICENSE` with a README License section.
  - GitHub turns Wiki back on when a repo goes public: recheck after a visibility change
    (`gh api repos/<owner>/<repo>`).
