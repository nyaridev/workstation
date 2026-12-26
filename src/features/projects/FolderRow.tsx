// FolderRow: an important folder inside an expanded project (a game home's `game/` or `docs/`), on the project rows'
// columns: its name (its path as a tooltip) and whether it's a repo, its git badges, its path, and Pull (for a repo that tracks an upstream) and Open folder buttons,
// as an iro-ui ListItem. A repo folder's row opens its git overview;
// a right click offers the same actions.

import { ContextMenu, Icon, IconButton, ListItem, type MenuEntry, Tooltip } from "iro-ui";
import { ArrowDownIcon, FolderIcon, FolderOpenIcon } from "iro-ui/icons";
import { useState } from "react";
import type { Folder, GitStatus } from "../../../shared/types";
import { GitBadges } from "./GitBadges";

interface Props {
  folder: Folder;
  git: GitStatus | undefined;
  onOpen: (path: string) => void;
  /** Pulls this repo; settles when it's done. */
  onPull: () => Promise<void>;
  /** Opens this repo's remote page in the browser. */
  onOpenPage: () => void;
  onHistory: () => void;
}

/** One line per folder, lighter than a project row. */
export function FolderRow({ folder, git, onOpen, onPull, onOpenPage, onHistory }: Props) {
  const [pulling, setPulling] = useState(false);
  const hasHistory = folder.repo && git !== undefined;
  // Only when the remote has commits this copy lacks (as of the last fetch).
  const canPull = (git?.behind ?? 0) > 0;
  const pull = async () => {
    setPulling(true);
    await onPull();
    setPulling(false);
  };
  const menu: MenuEntry[] = [
    ...(hasHistory ? [{ label: "Git overview", onSelect: onHistory }] : []),
    ...(canPull ? [{ label: "Pull from the remote", onSelect: () => void pull(), disabled: pulling }] : []),
    { label: "Open folder", onSelect: () => onOpen(folder.path) },
    ...(git?.owner ? [{ label: "Open in browser", onSelect: onOpenPage }] : []),
  ];

  return (
    <li className="folder-row">
      <ContextMenu items={menu}>
        <ListItem
          stretched
          start={<Icon icon={FolderIcon} />}
          title={
            <span className="row-cells">
              <span className="row-cell">
                <Tooltip content={<code>{folder.path}</code>}>
                  <span className="row-name">{folder.name}</span>
                </Tooltip>
                <span className="muted small">{folder.repo ? "repo" : "folder"}</span>
              </span>
              <span className="row-cell" />
              <span className="row-cell">
                <GitBadges git={git} />
              </span>
              <span className="row-cell row-remote">
                <code>{folder.path}</code>
              </span>
            </span>
          }
          onClick={hasHistory ? onHistory : undefined}
          actions={
            <>
              {canPull && (
                <IconButton
                  size="sm"
                  icon={<Icon icon={ArrowDownIcon} />}
                  label="Pull from the remote"
                  loading={pulling}
                  onClick={() => void pull()}
                />
              )}
              <IconButton
                size="sm"
                icon={<Icon icon={FolderOpenIcon} />}
                label="Open folder"
                onClick={() => onOpen(folder.path)}
              />
            </>
          }
        />
      </ContextMenu>
    </li>
  );
}
