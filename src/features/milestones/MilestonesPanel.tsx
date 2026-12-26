// MilestonesPanel: a project's plans in a side sheet, from the `milestones` in its .workstation. A project with several
// tracks gets a tab for each. A plan shows what's being worked on with its progress, then every milestone in order
// (PlanSteps). Reads only.

import { Panel, ProgressBar, SectionTitle, Sheet, Tabs } from "iro-ui";
import { useState } from "react";
import type { Project } from "../../../shared/types";
import { useSettings } from "../../app/SettingsProvider";
import { useLast } from "../../app/useLast";
import { countOf, type Track, tracksOf } from "../projects/milestones";
import { PlanSteps } from "./PlanSteps";
import "./milestones.css";

interface Props {
  /** The project to show; null closes the panel. */
  project: Project | null;
  /** The track to show first (the row line that was clicked); otherwise the first still in progress. */
  track: string | null;
  onClose: () => void;
}

// A tab value for a track; the unnamed plan of a single-plan project never has tabs.
const keyOf = (track: Track) => track.name ?? "";

// One plan: where it stands, then its milestones.
function Plan({ track }: { track: Track }) {
  const { milestones, progress } = track;
  const { done, total } = countOf(milestones);
  const working = progress && (progress.step ?? progress.current);
  return (
    <div className="plan">
      <Panel className="plan-now">
        <span className="plan-label">{progress ? "Working on" : "Finished"}</span>
        <span className="plan-current">{working ? working.name : "Every milestone is done"}</span>
        {working?.description && <span className="plan-description">{working.description}</span>}
        {progress?.step && <span className="plan-label">Part of {progress.current.name}</span>}
        <span className="plan-progress">
          <ProgressBar
            size="sm"
            tone={progress ? "accent" : "success"}
            value={done / total}
            label={`${track.name ?? "Milestones"} done`}
          />
          <span className="plan-count">
            {done} of {total} done
          </span>
        </span>
      </Panel>
      <section aria-labelledby="plan-steps">
        <SectionTitle id="plan-steps">Milestones</SectionTitle>
        <PlanSteps milestones={milestones} progress={progress} />
      </section>
    </div>
  );
}

// The panel's inside, made anew each time it opens, so it starts on the track that was clicked.
function Plans({ project, track }: { project: Project; track: string | null }) {
  const tracks = tracksOf(project.milestones);
  const first = tracks.find((t) => t.name === track) ?? tracks.find((t) => t.progress) ?? tracks[0];
  const [tab, setTab] = useState(first ? keyOf(first) : "");
  if (tracks.length < 2) return first && <Plan track={first} />;
  return (
    <Tabs
      aria-label="Plans"
      value={tab}
      onValueChange={setTab}
      tabs={tracks.map((t) => {
        const { done, total } = countOf(t.milestones);
        return {
          value: keyOf(t),
          label: t.name ?? "Other",
          badge: (
            <span className="plan-tab-count">
              {done}/{total}
            </span>
          ),
          content: <Plan track={t} />,
        };
      })}
    />
  );
}

/** Opens from the right; Escape, the close button or a click beside it closes it. */
export function MilestonesPanel({ project, track, onClose }: Props) {
  const { settings, savePanelWidth } = useSettings();
  const shown = useLast(project);

  return (
    <Sheet
      open={project !== null}
      onOpenChange={(open) => !open && onClose()}
      title={shown?.name}
      closeLabel="Close the milestones"
      resizable
      defaultWidth={settings?.panelWidths.milestones}
      onWidthChange={(width) => savePanelWidth("milestones", width)}
      className="milestones"
    >
      {shown && <Plans key={shown.path} project={shown} track={track} />}
    </Sheet>
  );
}
