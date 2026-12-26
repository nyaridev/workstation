// ProjectGroup: one kind of project as a card: its title with how many show, then a row for each. Every project keeps its
// row; the ones the filters leave out fold away, and the whole card does once none is left.

import { Icon, Panel, SectionTitle } from "iro-ui";
import type { ReactNode } from "react";
import type { Project } from "../../../shared/types";
import { Unfold } from "../../app/Unfold";
import { useLast } from "../../app/useLast";
import type { Group } from "./filter";
import { groupIcon } from "./groupIcons";

interface Props {
  group: Group;
  /** Whether the filters let a project through. */
  isShown: (project: Project) => boolean;
  /** Draws a project's row. */
  row: (project: Project) => ReactNode;
}

/** The card of one group. */
export function ProjectGroup({ group, isShown, row }: Props) {
  const count = group.projects.filter(isShown).length;
  // It keeps its last count while it folds away, instead of flashing 0.
  const lastCount = useLast(count || null);
  const id = `group-${group.label}`;

  return (
    <Unfold open={count > 0}>
      <Panel as="section" padded={false} className="group" aria-labelledby={id}>
        <SectionTitle level={2} id={id} className="group-title" icon={<Icon icon={groupIcon(group.label)} />}>
          <span className="group-name">
            {group.label}
            <span className="group-count">{lastCount}</span>
          </span>
        </SectionTitle>
        <ul className="rows">
          {group.projects.map((project) => (
            <Unfold key={project.path} as="li" open={isShown(project)}>
              {row(project)}
            </Unfold>
          ))}
        </ul>
      </Panel>
    </Unfold>
  );
}
