# Git and GitHub

On top of `AGENTS.md` → Hard rules and Names and owners, and `~/.agents/WRITING.md` → Commits and releases:

- **Pick the owner** by what the project is, and ask when it's for a partner studio or a client.
- **New repos are private:** `gh repo create <owner>/<name> --private`, after the user's yes.
- **A game home's repo** is cloned with `git clone <url> game`.
- For a new repository's first scaffold commit use `scaffold from the WORKSTATION templates`.
  Existing histories follow their own commit conventions. Never duplicate a generator's commit.
- **Never** force-push or rewrite published history: other clones and releases point at it. Never run `git clean`.
  Enforce these safeguards with local runtime settings where supported.
- **Before moving or archiving a repo,** check that `git status` is clean and nothing is unpushed; if not, ask first.
- **Third-party repos** in `external/` get local branches only, and no pushes (`external/AGENTS.md`).
- **A personal repo's GitHub settings:**
  - Review unused features and the issue tracker with the owner. Change settings only with approval.
  - Give it a short description and a license approved for the project. Document the license in the README.
  - Recheck repository settings after a visibility change.
