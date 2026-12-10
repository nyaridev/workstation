# Git and GitHub

Owners, private repos and no AI attribution: `AGENTS.md` → Names and owners. On top of those:

- **Pick the owner** by what the project is, and ask when it's for a partner studio or a client.
- **Commit on `main`** in the user's own repos, with no feature branch first, even when a tool's default says to
  branch. Branch only when the user asks.
- **Creating a remote, pushing, transferring or changing visibility** needs the user's yes in this conversation. New
  repos: `gh repo create <owner>/<name> --private`.
- **A game home's repo** is cloned with `git clone <url> game`.
- **The first commit** after scaffolding is `Initial scaffold from WORKSTATION templates`.
- **Never** `git clean` (denied in settings), force-push, rewrite published history, or commit `.env` files or heavy
  sources.
- **Before moving or archiving a repo,** check that `git status` is clean and nothing is unpushed; if not, ask first.
- **Third-party repos** in `external/` get local branches only, and no pushes (`external/CLAUDE.md`).
- **A personal repo's GitHub settings:**
  - Turn off what isn't used: Wiki, Projects, Discussions, Pull requests, and Actions without workflows.
  - Issues stay on for apps and released libraries, off for simple repos.
  - Give it a short description and a `LICENSE` with a README License section.
  - GitHub turns Wiki back on when a repo goes public: recheck after a visibility change
    (`gh api repos/<owner>/<repo>`).
