// ProjectFilters: the bar above the list. One line holds the search and a square Filters button whose menu has the
// order (name or last edited), tags, status, owner, stack, "has changes", "needs attention" and "milestones in
// progress" (lit while a filter is set); the kind chips go under it, then the filters in use as removable chips, only
// when there are any. Chips fold in and out, so what's beside and below them moves along.

import {
  Button,
  Checkbox,
  Chip,
  Field,
  Icon,
  IconButton,
  MultiSelect,
  Popover,
  Segmented,
  Select,
  TextField,
} from "iro-ui";
import { SearchIcon, SlidersIcon } from "iro-ui/icons";
import { useState } from "react";
import { Unfold } from "../../app/Unfold";
import { FoldingChip } from "./FoldingChip";
import { ANY, type Filters, NO_FILTERS, type SortBy } from "./filter";

interface Props {
  filters: Filters;
  /** The kind groups with how many projects each holds under the other filters. */
  groups: { label: string; count: number }[];
  tags: [tag: string, count: number][];
  statuses: string[];
  owners: string[];
  stacks: string[];
  onChange: (filters: Filters) => void;
}

/** Every filter control; a project must pass all of them. */
export function ProjectFilters(props: Props) {
  const { filters, groups, tags, statuses, owners, stacks, onChange } = props;
  const set = (change: Partial<Filters>) => onChange({ ...filters, ...change });
  const toggleTag = (tag: string) =>
    set({ tags: filters.tags.includes(tag) ? filters.tags.filter((t) => t !== tag) : [...filters.tags, tag] });
  const pickers = [
    { label: "Status", any: "Any status", value: filters.status, values: statuses, key: "status" },
    { label: "Owner", any: "Any owner", value: filters.owner, values: owners, key: "owner" },
    { label: "Stack", any: "Any stack", value: filters.stack, values: stacks, key: "stack" },
  ] as const;
  const kinds = [{ label: ANY, count: groups.reduce((sum, g) => sum + g.count, 0) }, ...groups];
  // The menu's filters, each a removable chip under the kinds while it's set.
  const menu = [
    ...pickers.map((p) => ({
      key: p.key,
      name: p.label,
      label: p.value === ANY ? null : `${p.label}: ${p.value}`,
      off: { [p.key]: ANY },
    })),
    ...(
      [
        ["changed", "Has changes"],
        ["flagged", "Needs attention"],
        ["planned", "Milestones in progress"],
      ] as const
    ).map(([key, name]) => ({ key, name, label: filters[key] ? name : null, off: { [key]: false } })),
  ];
  // Every tag picked so far, so an unticked one can fold away.
  const [seenTags, setSeenTags] = useState(filters.tags);
  const newTags = filters.tags.filter((tag) => !seenTags.includes(tag));
  if (newTags.length > 0) setSeenTags([...seenTags, ...newTags]);
  const inMenu = menu.filter((f) => f.label !== null).length + filters.tags.length;

  return (
    <div className="filters">
      <div className="filters-line">
        <TextField
          type="search"
          size="sm"
          className="search"
          aria-label="Search projects"
          placeholder="Search name, description, path, stack, notes…"
          start={<Icon icon={SearchIcon} />}
          value={filters.query}
          onChange={(e) => set({ query: e.target.value })}
        />
        <Popover
          align="end"
          className="filters-menu"
          title="Filters"
          trigger={
            <IconButton
              size="sm"
              className="filters-button"
              icon={<Icon icon={SlidersIcon} />}
              label={inMenu > 0 ? `Filters (${inMenu} set)` : "Filters"}
              active={inMenu > 0}
            />
          }
        >
          <Field label="Sort by">
            <Segmented<SortBy>
              size="sm"
              full
              aria-label="Sort by"
              options={[
                { value: "name", label: "Name" },
                { value: "edited", label: "Last edited" },
              ]}
              value={filters.sort}
              onValueChange={(sort) => set({ sort })}
            />
          </Field>
          <Field label="Tags">
            <MultiSelect
              size="sm"
              className="picker"
              placeholder="Any tag"
              emptyText="No tag matches."
              options={tags.map(([tag, count]) => ({ value: tag, label: tag, hint: String(count) }))}
              value={filters.tags}
              onValueChange={(picked) => set({ tags: picked })}
            />
          </Field>
          {pickers.map((p) => (
            <Field key={p.key} label={p.label}>
              <Select
                size="sm"
                className="picker"
                options={[{ value: ANY, label: p.any }, ...p.values.map((value) => ({ value, label: value }))]}
                value={p.value}
                onValueChange={(value) => set({ [p.key]: value ?? ANY })}
              />
            </Field>
          ))}
          <div className="filters-menu-checks">
            <Checkbox label="Has changes" checked={filters.changed} onCheckedChange={(changed) => set({ changed })} />
            <Checkbox
              label="Needs attention"
              checked={filters.flagged}
              onCheckedChange={(flagged) => set({ flagged })}
            />
            <Checkbox
              label="Milestones in progress"
              checked={filters.planned}
              onCheckedChange={(planned) => set({ planned })}
            />
          </div>
        </Popover>
      </div>
      <fieldset className="kinds">
        <legend className="sr-only">Kind</legend>
        {kinds.map((kind) => (
          // A kind the other filters leave nothing of folds away, unless it's the one picked.
          <Unfold
            key={kind.label}
            as="span"
            axis="width"
            open={kind.count > 0 || kind.label === ANY || kind.label === filters.group}
          >
            <Chip selected={filters.group === kind.label} count={kind.count} onClick={() => set({ group: kind.label })}>
              {kind.label || "All"}
            </Chip>
          </Unfold>
        ))}
      </fieldset>
      <Unfold open={inMenu > 0}>
        <ul className="chips" aria-label="Filters in use">
          {menu.map((f) => (
            <FoldingChip
              key={f.key}
              label={f.label}
              removeLabel={`Remove ${f.label ?? f.name}`}
              onRemove={() => set(f.off)}
            />
          ))}
          {seenTags.map((tag) => (
            <FoldingChip
              key={`#${tag}`}
              appear
              label={filters.tags.includes(tag) ? `#${tag}` : null}
              removeLabel={`Stop filtering by ${tag}`}
              onRemove={() => toggleTag(tag)}
            />
          ))}
          <li>
            <Button size="sm" variant="ghost" onClick={() => onChange({ ...NO_FILTERS, sort: filters.sort })}>
              Clear filters
            </Button>
          </li>
        </ul>
      </Unfold>
    </div>
  );
}
