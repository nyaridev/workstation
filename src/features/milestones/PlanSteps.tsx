// PlanSteps: every milestone of a plan in order: done ones checked, the current one flagged, the rest numbered. A
// milestone split into steps shows how many are done and folds out to them; finished ones start folded.

import { Badge, Icon, ListItem } from "iro-ui";
import { CheckCircleIcon, FlagIcon } from "iro-ui/icons";
import { type ReactNode, useState } from "react";
import type { Milestone, Step } from "../../../shared/types";
import { Unfold } from "../../app/Unfold";
import type { Progress } from "../projects/milestones";

type State = "done" | "current" | "waiting";

interface LineProps {
  item: Step;
  state: State;
  /** What a waiting one shows where the others have their icon. */
  mark: ReactNode;
  meta?: ReactNode;
  expanded?: boolean;
  onClick?: () => void;
}

// One milestone or step.
function Line({ item, state, mark, ...row }: LineProps) {
  const icon = state === "done" ? CheckCircleIcon : state === "current" ? FlagIcon : null;
  return (
    <ListItem
      wrap
      data-state={state}
      start={icon ? <Icon icon={icon} /> : mark}
      title={item.name}
      description={item.description}
      {...row}
    />
  );
}

const now = <Badge tone="accent">now</Badge>;

// A milestone, with its steps under it when it has some.
function MilestoneItem({ milestone, state, number }: { milestone: Milestone; state: State; number: number }) {
  const { steps } = milestone;
  const [open, setOpen] = useState(state !== "done");
  const mark = <span className="plan-number">{number}</span>;
  if (steps.length === 0) return <Line item={milestone} state={state} mark={mark} meta={state === "current" && now} />;

  const at = state === "current" ? steps.findIndex((s) => !s.done) : -1;
  return (
    <>
      <Line
        item={milestone}
        state={state}
        mark={mark}
        meta={`${steps.filter((s) => s.done).length} of ${steps.length}`}
        expanded={open}
        onClick={() => setOpen(!open)}
      />
      <Unfold open={open}>
        <ol className="plan-substeps">
          {steps.map((step, i) => (
            // biome-ignore lint/suspicious/noArrayIndexKey: two steps may share a name; their place is theirs
            <li key={i}>
              <Line
                item={step}
                state={step.done ? "done" : i === at ? "current" : "waiting"}
                mark={<span className="plan-dot" />}
                meta={i === at && now}
              />
            </li>
          ))}
        </ol>
      </Unfold>
    </>
  );
}

/** The plan's milestones; `progress` says which one is current. */
export function PlanSteps({ milestones, progress }: { milestones: Milestone[]; progress: Progress | null }) {
  return (
    <ol className="plan-steps">
      {milestones.map((m, i) => (
        // biome-ignore lint/suspicious/noArrayIndexKey: two milestones may share a name; their place is theirs
        <li key={i}>
          <MilestoneItem
            milestone={m}
            number={i + 1}
            state={m.done ? "done" : i === progress?.index ? "current" : "waiting"}
          />
        </li>
      ))}
    </ol>
  );
}
