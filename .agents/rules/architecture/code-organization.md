# Code organization

## File size

- `pnpm check` warns over 1000 lines and fails over 1200. Between the two, split when there's a clear seam, or say why
  you kept it whole. Split along responsibilities, updating every import in the same step.
- Before adding to a file over 1000 lines, split it first or put the new code in its own file.

## One job per file

- Each file does one thing and its name says what. `electron/main/index.ts` and `src/main.tsx` only wire things up.
- One React component per file, named after it (`ProjectList.tsx`).
- Modules are `camelCase.ts`, components `PascalCase.tsx`, tests `<file>.test.ts` beside their file.

## Section order

1. Header comment: 1–3 lines on what the file is for.
2. Imports.
3. Types, then constants, then state (module-level; rare).
4. Private helpers.
5. Public API, each item with a one-line doc comment.

Sections are marked with `// ── Name ───────` dividers. Skip the ones a file doesn't need; files under about 40 lines may
skip dividers altogether.

```ts
// Workstations: the user's list of workstations, saved in the app's data folder.

import { join } from "node:path";

// ── Constants ─────────────────────────────
const LIST = "workstations.json";

// ── Public API ────────────────────────────
/** The saved list, empty when there's none yet. */
export function load(config: string): Listing {
```

## Comments and naming

- Comment why, not what, in one short line. No commented-out code, no stray `console.log`.
- The same thing has the same name on both sides: `Workstation`, `Project`, `root`, `kind`.
