// ProjectList: the projects of the open workstation, grouped by kind, with search, tag and status filters.

import { Button, EmptyState, Icon, Notice, Spinner, toast } from "iro-ui";
import { SearchIcon } from "iro-ui/icons";
import { useCallback, useEffect, useMemo, useState } from "react";
import { STATUSES } from "../../../shared/entry";
import type { Project } from "../../../shared/types";
import { NoticeBanner } from "../../app/NoticeBanner";
import { useSettings } from "../../app/SettingsProvider";
import { Unfold } from "../../app/Unfold";
import { backend } from "../../lib/backend";
import { HistoryPanel } from "../history/HistoryPanel";
import { MilestonesPanel } from "../milestones/MilestonesPanel";
import {
  ANY,
  type Filters,
  filterProjects,
  groupProjects,
  NO_FILTERS,
  nestProjects,
  registryFlag,
  restoreFilters,
  sortProjects,
  tagCounts,
  valuesInUse,
} from "./filter";
import { ProjectFilters } from "./ProjectFilters";
import { ProjectGroup } from "./ProjectGroup";
import { ProjectRow } from "./ProjectRow";
import { useGitStatus } from "./useGitStatus";
import { useLastEdited } from "./useLastEdited";
import { useProjects } from "./useProjects";
import "./projects.css";

interface Props {
  root: string;
  /** This workstation's filters from the last time, as saved (`restoreFilters` checks them). */
  saved: unknown;
}

// The status picker lists statuses from first idea to done; unknown ones go last.
const statusOrder = (status: string) => {
  const at = (STATUSES as readonly string[]).indexOf(status);
  return at < 0 ? STATUSES.length : at;
};

/** Scans `root` and lists its projects. */
export function ProjectList({ root, saved }: Props) {
  const { scan, error, reload } = useProjects(root);
  const git = useGitStatus(root, scan?.projects);
  const { saveFilters } = useSettings();
  const [filters, setFilters] = useState<Filters>(() => restoreFilters(saved));
  // Everything but the search is saved for the next start, once per change.
  const { query: _search, ...kept } = filters;
  const keptKey = JSON.stringify(kept);
  // biome-ignore lint/correctness/useExhaustiveDependencies: keptKey stands for `kept`; saveFilters changes every render
  useEffect(() => saveFilters(root, JSON.parse(keptKey)), [root, keptKey]);
  const [openError, setOpenError] = useState<string | null>(null);
  // The repo whose git overview is open.
  const [history, setHistory] = useState<{ path: string; name: string } | null>(null);
  const showHistory = useCallback((path: string, name: string) => setHistory({ path, name }), []);
  const closeHistory = useCallback(() => setHistory(null), []);
  // The project whose milestones are open, by path, so a rescan shows its newest plan.
  const [milestonesOf, setMilestonesOf] = useState<{ path: string; track: string | null } | null>(null);

  const projects = useMemo(() => scan?.projects ?? [], [scan]);
  const planned = projects.find((p) => p.path === milestonesOf?.path);
  // A suite's repos are listed inside the suite's row, not on their own.
  const { top, inside } = useMemo(() => nestProjects(projects), [projects]);
  const edited = useLastEdited(root, top, filters.sort === "edited");
  const shown = useMemo(() => filterProjects(top, filters, git, inside), [top, filters, git, inside]);
  const isShown = useMemo(() => {
    const paths = new Set(shown.map((p) => p.path));
    return (project: Project) => paths.has(project.path);
  }, [shown]);
  // Every project, whatever the filters: the ones they leave out fold away (ProjectGroup).
  const groups = useMemo(() => groupProjects(sortProjects(top, filters.sort, edited)), [top, filters.sort, edited]);
  // The kind tabs count what the other filters let through, so each tab says what clicking it shows.
  const kinds = useMemo(() => {
    const through = groupProjects(filterProjects(top, { ...filters, group: ANY }, git, inside));
    return groups.map(({ label }) => ({
      label,
      count: through.find((g) => g.label === label)?.projects.length ?? 0,
    }));
  }, [top, groups, inside, filters, git]);
  const counts = useMemo(() => tagCounts(projects), [projects]);
  const flagged = projects.filter((p) => registryFlag(p) !== null).length;

  // Pulls a repo by fast-forward, says how it went, then rescans so its badges catch up.
  const pull = (path: string, name: string) =>
    backend.gitPull(root, path).then(
      (pulled) => {
        toast({
          tone: "success",
          title:
            pulled === 0 ? `${name} is up to date` : `Pulled ${pulled} commit${pulled === 1 ? "" : "s"} into ${name}`,
        });
        reload();
      },
      (error) => {
        toast({ tone: "error", title: `Couldn't pull ${name}`, description: String(error) });
      },
    );

  const openPage = (path: string) =>
    void backend
      .openRepoPage(root, path)
      .catch((error) => toast({ tone: "error", title: "Couldn't open the repo's page", description: String(error) }));

  const open = (path: string) =>
    backend.openFolder(root, path).then(
      () => setOpenError(null),
      (e) => setOpenError(String(e)),
    );

  if (error)
    return (
      <div className="center">
        <Notice tone="danger" role="alert" className="selectable">
          {error}
        </Notice>
      </div>
    );
  if (!scan)
    return (
      <div className="center">
        <Spinner label="Scanning" />
      </div>
    );

  const list = (
    <>
      <ProjectFilters
        filters={filters}
        groups={kinds}
        tags={counts}
        statuses={valuesInUse(projects, (p) => [p.status]).sort((a, b) => statusOrder(a) - statusOrder(b))}
        owners={valuesInUse(projects, (p) => [p.owner])}
        stacks={valuesInUse(projects, (p) => p.stack)}
        onChange={setFilters}
      />
      <div className="project-scroll">
        <Unfold open={shown.length === 0}>
          <EmptyState
            icon={<Icon icon={SearchIcon} />}
            title={projects.length === 0 ? "No projects here yet." : "No project matches these filters."}
            action={
              projects.length > 0 && (
                <Button onClick={() => setFilters({ ...NO_FILTERS, sort: filters.sort })}>Clear filters</Button>
              )
            }
          />
        </Unfold>
        {groups.map((group) => (
          <ProjectGroup
            key={group.label}
            group={group}
            isShown={isShown}
            row={(project) => (
              <ProjectRow
                root={root}
                project={project}
                inside={inside}
                git={git}
                tagsInUse={counts}
                onOpen={open}
                onPull={pull}
                onOpenPage={openPage}
                onHistory={showHistory}
                onMilestones={(project, track = null) => setMilestonesOf({ path: project.path, track })}
                onSaved={reload}
              />
            )}
          />
        ))}
      </div>
    </>
  );

  return (
    <div className="projects">
      {[...scan.errors, openError].filter(Boolean).map((message) => (
        <NoticeBanner key={message} tone="danger" role="alert">
          <span className="selectable">{message}</span>
        </NoticeBanner>
      ))}
      {flagged > 0 && (
        <NoticeBanner
          tone="warning"
          actions={
            // Always a button, so the banner keeps its height when it switches.
            <Button size="sm" onClick={() => setFilters({ ...filters, flagged: !filters.flagged })}>
              {filters.flagged ? "Show all" : "Show them"}
            </Button>
          }
        >
          {flagged} project{flagged === 1 ? " is" : "s are"} missing .workstation.
        </NoticeBanner>
      )}
      {list}
      <MilestonesPanel
        project={planned ?? null}
        track={milestonesOf?.track ?? null}
        onClose={() => setMilestonesOf(null)}
      />
      <HistoryPanel
        root={root}
        repo={history}
        hasPage={(path) => Boolean(git[path]?.owner)}
        onOpenPage={openPage}
        onOpenFolder={open}
        onClose={closeHistory}
      />
    </div>
  );
}
