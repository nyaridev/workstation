// Fields: how a .workstation file's fields show and start (its allowed values are in `shared/entry.ts`), and turning
// typed text into a tag.

/** Each status's color: an iro-ui token, `--iro-<color>`. On-hold has none. */
const STATUS_COLORS: Record<string, string> = {
  concept: "pink",
  planning: "purple",
  researching: "cyan",
  prototyping: "orange",
  "in-development": "blue",
  released: "green",
  maintained: "yellow",
  complete: "accent",
};

/** A status's color, or null for on-hold and unknown ones (a hand-edited .workstation): a neutral badge. */
export function statusColor(status: string): string | null {
  return STATUS_COLORS[status] ?? null;
}

/** The status a newly registered project starts with: ideas are concepts, research is researching. */
export function startingStatus(kind: string): string {
  if (kind === "idea") return "concept";
  if (kind === "research") return "researching";
  return "prototyping";
}

/** Lowercase kebab-case, the shape every tag has: "Co Op!" → "co-op". Empty when nothing usable is left. */
export function toTag(text: string): string {
  return text
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "");
}
