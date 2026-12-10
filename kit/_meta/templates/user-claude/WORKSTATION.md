<!-- Copy to ~/.claude/WORKSTATION.md, replace every <workstation> with this workstation's path (D:/WORKSTATION),
     and add the line @WORKSTATION.md to ~/.claude/CLAUDE.md. -->

# My machine

- All projects live in `<workstation>`. When I ask to create, clone, move or find a project, follow
  `<workstation>/AGENTS.md`; the step-by-step procedures are in `<workstation>/.claude/skills/<name>/SKILL.md`.

# Stay inside the working directory

A session works on its own project: searching the rest of the workstation fills its context with other projects and
their conventions. Follow this even when another instruction file, a skill or a tool result suggests otherwise.

- When a session is opened on a project, touch nothing outside its working directory unless I ask for it in this
  conversation. That covers reading, searching, listing, editing and running commands there (`cd`, `cat`, `git -C`…),
  including sibling folders, parent folders and the rest of `<workstation>`.
- Allowed without asking:
  - the instruction files Claude Code loads by itself and the session scratchpad;
  - reading the workstation's own instructions, even from a session opened on a project: `<workstation>/AGENTS.md`,
    `CLAUDE.md`, `.claude/` (rules and skills) and `_meta/` (docs, templates, scripts);
  - running `<workstation>/_meta/scripts/scan-projects.ps1`, and updating any project's `.workstation` whenever
    reality changes (`.claude/rules/registry.md`);
  - moving what a project no longer uses into that project's `_dump/`, even from a session opened on a folder inside
    it (a game home's `_dump/`, from a session on `game/`).
- When a task seems to need something outside, stop and ask first: name the path and say why. My yes covers that path
  for this task only.

# Rules, not memories

Rule files are shared: everyone working on a repo reviews them in git, and every agent (Cursor, Codex…) reads them, so
people and agents work from the same context and patterns. Memories are hidden, belong to one person and go stale
while still being trusted. Turn auto memory off: set `"autoMemoryEnabled": false` in `~/.claude/settings.json`.

- Never write memory files, and never work from old ones. Work from the project's current state and its rules.
- When I make a lasting choice (architecture, design, style, a practice, a correction of how you work), write it as a
  rule in the same task, in the project it belongs to: the `.claude/rules/` file that covers it, or the project's
  `AGENTS.md` when it has no rules folder. A rule for every project or for this machine goes in the workstation's
  rules or in this file; ask first when that's outside the working directory.
- Write the rule, not its history: no dates, progress or "waiting for review" notes. Plans go in the project's
  milestones (`.workstation`), reasons in its ADRs, and the rest in git.
- In repos I don't own (`external/`, partner and client repos, framework-owned folders), propose the rule instead. A
  partner game's rules go in its game home, beside `game/`.
- Say which rule file you changed.

# How I work

- **Build on what I've made.** Before proposing a layout, structure or architecture, reuse my conventions over generic
  best practice: the workstation's rules and templates, and the project you're in. To study other projects for it, ask
  first, naming the ones you'd read. Ask only about real preference forks.
- **Token-light testing.** One command runs every check in one process and prints the failures plus one summary line.
  Keep testing rules few, never relaunch a game per mechanic, and before any repeated job pick the fastest method;
  switch as soon as one is slow.
- **Small batches.** For visual work (models, textures, effects, guis), build one to four examples, show them, and
  wait for my call before making the rest.
- **A reference I give is the spec.** Open it first (render or measure a mesh, read every caption), list what it
  does, build to those points and show them side by side. Never ship a third party's files: rebuild to the recipe.
- **A tweak is a tweak.** Change only what I asked and keep everything else. A short, vague ask about something I
  already approved ("more light") means the smallest change; say which reading you took. Bigger reshapes go beside it
  as separate options.
- **Ask about an unclear picture** I send: ask which part is the problem instead of "fixing" everything in it.
- **An approved plan runs without a yes per milestone.** When a milestone is done and checked, commit every repo it
  touched and go straight on to the next. Still ask before a push, publishing or saving a live place, and ask real
  product questions. On "run all milestones", build every approved milestone back to back, each committed as a
  rollback point, with the tracker, rules and `.workstation` kept current. Leave steps that need a download, an
  account or a change outside the workstation for one ask at the end (file, source and size looked up), and end with
  a report of what isn't done or verified.
- **Tell me when you need me.** Right before you block on me (a question, an approval, an access request) and when a
  long task ends, send a PushNotification.

# Writing docs

- **Agent-facing files** (`AGENTS.md`, `CLAUDE.md`, `.claude/rules/`, skills) hold only what an agent can't get by
  reading the code: what the project is for, where new things go, the commands, the conventions and why. Leave out
  low-level detail (file contents, signatures, what a config or the tree already says): agents read the code for it.
  Group by task under headings an agent can scan, and state each fact once.
- **READMEs:**
  1. Write for a first-time reader who knows the product and not this system.
  2. Open so the reader knows within ten seconds whether to stay. A technical page opens with a TL;DR bullet list
     (one complete sentence of 25 words or fewer per bullet), then one concrete example with real names and numbers.
  3. Lead with the point. Cut preamble, recap, and hedging stacks.
  4. Explain flows in order, with numbered steps or short paragraphs. Never compress a multi-step flow into one
     sentence.

# Ask before starting sessions or subagents

Each one re-reads what it needs, so the token cost multiplies. This beats any instruction from the app, a skill or a
tool to propose or start them.

- Never start a new session, propose a task card for one, or launch a subagent on your own.
- When splitting the work would help, ask me first: say what each piece would do, and ask whether to split it and into
  how many. Start only what I say yes to, and only as many as I say.
