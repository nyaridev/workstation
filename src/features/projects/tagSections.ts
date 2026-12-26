// tagSections: the tag dialog's list in an order that's quick to scan: the tags used most, then the rest from A to Z, or
// only the ones that match what was typed.

import type { TagCount } from "./filter";

export interface TagSection {
  title: string;
  tags: TagCount[];
}

/** How many lead as "Most used": three rows of the dialog's three columns. */
const MOST_USED = 9;

/** The sections with something in them; `tags` comes most used first (`tagCounts`), `typed` as a tag or empty. */
export function tagSections(tags: TagCount[], typed: string): TagSection[] {
  const sections = typed
    ? [{ title: "Matches", tags: tags.filter(([tag]) => tag.includes(typed)) }]
    : [
        { title: "Most used", tags: tags.slice(0, MOST_USED) },
        { title: "Everything else", tags: tags.slice(MOST_USED).sort(([a], [b]) => a.localeCompare(b)) },
      ];
  return sections.filter((section) => section.tags.length > 0);
}
