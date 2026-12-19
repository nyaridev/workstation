# Commits and releases

A repo's own rules come first: its commit lint, `CONTRIBUTING.md`, `AGENTS.md` and release skill. In someone else's
repo with nothing written down, match its recent commits and releases. Everywhere else:

- **Branch:** respect the current branch and repository policy. Ask before switching or creating a branch.
- **Commit subject:** `area: what changes`, such as `tray: open the menu toward the screen's middle`. Leave the area
  out when the change covers the whole repo. Lowercase unless it's a name (`README`, `GitHub`), no period, about 50
  characters and never over 72. One change per commit.
- **Commit body,** when the subject isn't enough: a line or two on why, then a `-` bullet per change, wrapped at 72.
- **Versions** are `MAJOR.MINOR.PATCH`: patch for fixes only, minor for anything new or changed, major when users have
  to do something. Start at 0.1.0; the first version people use is 1.0.0.
- **Tags** are `v<version>`, annotated, on the commit `release v<version>`. Never move or reuse one: the next patch
  fixes a bad release. **The release title** is the tag and nothing else.
- **Release notes** are one sentence on what the version brings, then `### 🔴 Before you update` (prerequisites and risks), `### 🟢 New`, `### 🟡 Changed` and `### 🔵 Fixed`, only the ones with something in them. No other emoji.
  When one thing changed, the sentence is enough.
- **Release bullets** name the tool or part in bold, then say what was done: `**Scraper:** Fixed missing links`,
  `**Export:** Added a PDF option`. One line per change, no period. Never a verb with nothing in front of it, like
  `Comes with …` or `Adds …`.
- **Never in release notes:** step-by-step install or update procedures, file names, what didn't change, or work users can't see. Install
  steps live in the README: check they're there.
- **Any text a user reads** says what they see, in the words on their screen, and stays short. No class names, ports or
  selling words.

# Writing docs

- **Agent-facing files** (`AGENTS.md`, `.agents/`) hold only what an agent can't get by reading the code: what the
  project is for, where new things go, the commands, the conventions and why. Leave out low-level detail (file
  contents, signatures, what a config or the tree already says): agents read the code for it. Group by task under
  headings an agent can scan, and state each fact once.
- **READMEs:**
  1. Write for a first-time reader who knows the product and not this system.
  2. Open so the reader knows within ten seconds whether to stay. A technical page opens with a TL;DR bullet list
     (one complete sentence of 25 words or fewer per bullet), then one concrete example with real names and numbers.
  3. Lead with the point. Cut preamble, recap, and hedging stacks.
  4. Explain flows in order, with numbered steps or short paragraphs. Never compress a multi-step flow into one
     sentence.
