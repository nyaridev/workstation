// HistoryPanel: a repo's git overview in a side sheet; its header opens the repo's folder and page. Reads only; it never
// fetches.

import { Icon, IconButton, Sheet } from "iro-ui";
import { ExternalLinkIcon, FolderOpenIcon } from "iro-ui/icons";
import { useSettings } from "../../app/SettingsProvider";
import { useLast } from "../../app/useLast";
import { Overview } from "./Overview";
import "./history.css";

interface Props {
  root: string;
  /** The repo to show, by its path in the workstation (a project, or a repo folder inside one); null closes the panel. */
  repo: { path: string; name: string } | null;
  /** Whether the repo at a path has a remote page. */
  hasPage: (path: string) => boolean;
  onOpenPage: (path: string) => void;
  onOpenFolder: (path: string) => void;
  onClose: () => void;
}

/** Slides in from the right; Escape, the close button or a click beside it closes it. */
export function HistoryPanel({ root, repo, hasPage, onOpenPage, onOpenFolder, onClose }: Props) {
  const { settings, savePanelWidth } = useSettings();
  // Always here, so the sheet can slide both ways.
  const shown = useLast(repo);

  return (
    <Sheet
      open={repo !== null}
      onOpenChange={(open) => !open && onClose()}
      title={shown?.name}
      closeLabel="Close the git overview"
      resizable
      defaultWidth={settings?.panelWidths.history}
      onWidthChange={(width) => savePanelWidth("history", width)}
      actions={
        shown && (
          <>
            <IconButton
              size="sm"
              icon={<Icon icon={FolderOpenIcon} />}
              label="Open folder"
              onClick={() => onOpenFolder(shown.path)}
            />
            {hasPage(shown.path) && (
              <IconButton
                size="sm"
                icon={<Icon icon={ExternalLinkIcon} />}
                label="Open in browser"
                onClick={() => onOpenPage(shown.path)}
              />
            )}
          </>
        )
      }
      className="history"
    >
      {shown && <Overview key={shown.path} root={root} path={shown.path} />}
    </Sheet>
  );
}
