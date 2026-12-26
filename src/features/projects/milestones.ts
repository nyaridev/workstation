// Milestones: where a project stands in its plans, for its row and the milestones panel. A project has one plan, or
// several tracks of milestones ("Server", "Rewrite") named by each milestone's `track`. A milestone can be split into
// steps; the counts are of the smallest pieces, so finishing a step moves the bar.

import type { Milestone, Step } from "../../../shared/types";

/** How many pieces of a plan are done: a milestone's steps, or the milestone itself when it has none. */
export interface Count {
  done: number;
  total: number;
}

/** A plan's progress: the milestone being worked on (the first not done), its place, and how much is done. */
export interface Progress extends Count {
  current: Milestone;
  /** The step of `current` being worked on; null when it isn't split. */
  step: Step | null;
  /** Of `current`, from 0. */
  index: number;
}

/** One plan of a project: its milestones in order and where it stands. */
export interface Track {
  /** Null for a project's single, unnamed plan. */
  name: string | null;
  milestones: Milestone[];
  /** Null once every milestone is done. */
  progress: Progress | null;
}

/** How much of a plan is done. */
export function countOf(milestones: Milestone[]): Count {
  const pieces = milestones.flatMap((m): Step[] => (m.steps.length > 0 ? m.steps : [m]));
  return { done: pieces.filter((p) => p.done).length, total: pieces.length };
}

/** Where a plan stands, or null when there's no plan or every milestone is done. */
export function progressOf(milestones: Milestone[]): Progress | null {
  const index = milestones.findIndex((m) => !m.done);
  const current = milestones[index];
  if (!current) return null;
  return { current, step: current.steps.find((s) => !s.done) ?? null, index, ...countOf(milestones) };
}

/** The project's milestones split by track, in the order each track first shows up. */
export function tracksOf(milestones: Milestone[]): Track[] {
  const byName = new Map<string | null, Milestone[]>();
  for (const m of milestones) byName.set(m.track, [...(byName.get(m.track) ?? []), m]);
  return [...byName].map(([name, list]) => ({ name, milestones: list, progress: progressOf(list) }));
}
