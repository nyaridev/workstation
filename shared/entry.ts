// Entry rules: the kinds, statuses and tags a .workstation file may hold (`docs/workstation-file.md`). The window offers
// them and the core checks them again before it writes.

/** Every allowed `kind`, in the order the list groups them. */
export const KINDS = [
  "game",
  "mod",
  "emulator",
  "app",
  "tool",
  "framework",
  "suite",
  "asset-pack",
  "research",
  "idea",
  "external",
] as const;

/** Every allowed `status`, from first idea to done. */
export const STATUSES = [
  "concept",
  "planning",
  "researching",
  "prototyping",
  "in-development",
  "released",
  "maintained",
  "complete",
  "on-hold",
] as const;

/** Whether `text` is a proper tag: lowercase kebab-case (`co-op`). */
export function isTag(text: string): boolean {
  return /^[a-z0-9]+(-[a-z0-9]+)*$/.test(text);
}
