// TagDialog: edits a registered project's tags. The project's own ones are chips at the top; under them one field finds a
// tag or adds a new one, over a list of every tag in use to tick. Save writes them to its .workstation, Cancel leaves
// them.

import { Button, Checkbox, Dialog, Icon, Notice, ScrollArea, SectionTitle, TextField } from "iro-ui";
import { PlusIcon, SearchIcon } from "iro-ui/icons";
import { useLayoutEffect, useRef, useState } from "react";
import type { Project } from "../../../shared/types";
import { FoldingChip } from "./FoldingChip";
import { toTag } from "./fields";
import type { TagCount } from "./filter";
import { tagSections } from "./tagSections";
import { useSaveTags } from "./useSaveTags";

interface Props {
  root: string;
  project: Project;
  /** Every tag in use with how many projects have it, most used first. */
  inUse: TagCount[];
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onSaved: () => void;
}

interface EditorProps {
  tags: string[];
  inUse: TagCount[];
  error: string | null;
  onChange: (tags: string[]) => void;
}

// The dialog's inside. It's made each time the dialog opens, so the field starts empty and only then is the list drawn.
function Editor({ tags, inUse, error, onChange }: EditorProps) {
  const [text, setText] = useState("");
  // Every tag that was on since it opened, so a removed one can fold away, and a new one stays in the list unticked.
  const [seen, setSeen] = useState(tags);
  // Ready to type in at once; the dialog itself would start on the first chip's ×.
  const field = useRef<HTMLInputElement>(null);
  useLayoutEffect(() => field.current?.focus(), []);
  const typed = toTag(text);
  const known = new Set(inUse.map(([tag]) => tag));
  const all = [...inUse, ...seen.filter((tag) => !known.has(tag)).map((tag): TagCount => [tag, 0])];
  const isNew = typed !== "" && !all.some(([tag]) => tag === typed);

  const remove = (tag: string) => onChange(tags.filter((t) => t !== tag));
  const add = (tag: string) => {
    if (!seen.includes(tag)) setSeen([...seen, tag]);
    if (!tags.includes(tag)) onChange([...tags, tag]);
  };
  const addTyped = () => {
    if (!typed) return;
    add(typed);
    setText("");
  };

  return (
    <div className="tag-editor">
      <div className="tag-own">
        <ul className="chips" aria-label="Tags of this project">
          {seen.map((tag) => (
            <FoldingChip
              key={tag}
              appear
              label={tags.includes(tag) ? `#${tag}` : null}
              removeLabel={`Remove ${tag}`}
              onRemove={() => remove(tag)}
            />
          ))}
        </ul>
        {tags.length === 0 && <span className="muted small">No tags yet</span>}
      </div>
      <TextField
        ref={field}
        aria-label="Find or add a tag"
        placeholder="Find or add a tag"
        start={<Icon icon={SearchIcon} />}
        value={text}
        onChange={(e) => setText(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === "Enter") addTyped();
        }}
      />
      {error && (
        <Notice tone="danger" role="alert" className="selectable">
          {error}
        </Notice>
      )}
      <ScrollArea fade className="tag-list" aria-label="Tags in use">
        {isNew && (
          <Button size="sm" variant="ghost" icon={<Icon icon={PlusIcon} />} className="tag-new" onClick={addTyped}>
            Add #{typed}
          </Button>
        )}
        {tagSections(all, typed).map((section) => (
          <section key={section.title} aria-label={section.title}>
            <SectionTitle>{section.title}</SectionTitle>
            <div className="tag-grid">
              {section.tags.map(([tag, count]) => (
                <Checkbox
                  key={tag}
                  checked={tags.includes(tag)}
                  onCheckedChange={(on) => (on ? add(tag) : remove(tag))}
                  label={
                    <span className="tag-choice">
                      <span className="tag-choice-name">{tag}</span>
                      {count > 0 && <span className="tag-choice-count">{count}</span>}
                    </span>
                  }
                />
              ))}
            </div>
          </section>
        ))}
      </ScrollArea>
    </div>
  );
}

/** The dialog; opened by the row's tag icon or menu. */
export function TagDialog({ root, project, inUse, open, onOpenChange, onSaved }: Props) {
  const [tags, setTags] = useState(project.tags);
  const { save, saving, error, forgetError } = useSaveTags(root, project.path, onSaved);
  // Each opening starts from the project's tags, whatever a cancelled one left.
  const [wasOpen, setWasOpen] = useState(open);
  if (open !== wasOpen) {
    setWasOpen(open);
    if (open) {
      setTags(project.tags);
      forgetError();
    }
  }

  return (
    <Dialog
      title={`Tags of ${project.name}`}
      width="38rem"
      open={open}
      onOpenChange={onOpenChange}
      footer={
        <>
          <Button variant="ghost" onClick={() => onOpenChange(false)}>
            Cancel
          </Button>
          <Button
            variant="primary"
            loading={saving}
            onClick={async () => {
              if (await save(tags)) onOpenChange(false);
            }}
          >
            Save tags
          </Button>
        </>
      }
    >
      <Editor tags={tags} inUse={inUse} error={error} onChange={setTags} />
    </Dialog>
  );
}
