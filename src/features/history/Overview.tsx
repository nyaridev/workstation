// Overview: the inside of the git overview panel: branch and upstream, what's unpushed or behind, the uncommitted files
// with their diffs, and the commits with the unpushed ones marked, both a page at a time (useGitOverview).

import { Accordion, Badge, Button, Icon, Notice, SectionTitle, Spinner, Timeline, Tooltip } from "iro-ui";
import { BranchIcon, RefreshIcon } from "iro-ui/icons";
import { useEffect, useState } from "react";
import { ChangeDiff } from "./ChangeDiff";
import { ago, changeLabel } from "./format";
import { PAGE, useGitOverview } from "./useGitOverview";

/** How long it waits for every part, so the panel fills once instead of jumping; after that a big repo shows what it
 *  has. */
const WAIT_MS = 700;

// The "Load more" button's text for `left` more items.
const moreLabel = (left: number) => (left > PAGE ? `Load ${PAGE} more (${left} left)` : `Load the last ${left}`);

/** The repo at `path`, read when it's made. */
export function Overview({ root, path }: { root: string; path: string }) {
  const git = useGitOverview(root, path);
  const { diffs, commits, shown, loadingCommits, error, refresh, moreFiles, moreCommits } = git;
  const [late, setLate] = useState(false);
  useEffect(() => {
    const timer = setTimeout(() => setLate(true), WAIT_MS);
    return () => clearTimeout(timer);
  }, []);
  const complete = commits !== null && (git.overview?.changes.length === 0 || diffs.size > 0);
  const overview = complete || late ? git.overview : null;

  return (
    <>
      <div className="history-head">
        <code className="muted small selectable path-end">
          <bdi>{path}</bdi>
        </code>
        <Button size="sm" variant="ghost" icon={<Icon icon={RefreshIcon} />} onClick={refresh}>
          Refresh
        </Button>
      </div>

      {error && (
        <Notice tone="danger" role="alert" className="selectable">
          {error}
        </Notice>
      )}
      {!overview && !error && <Spinner label="Reading the repo" className="history-wait" />}
      {overview && (
        <div className="history-body">
          <section aria-label="Branch" className="badges">
            <Badge className="mono" icon={<Icon icon={BranchIcon} size={12} />}>
              {overview.branch}
            </Badge>
            <span className="muted small">
              {overview.upstream ? `tracks ${overview.upstream}` : "tracks no remote branch"}
            </span>
            {overview.unpushed > 0 && <Badge tone="info">{overview.unpushed} unpushed</Badge>}
            {(overview.behind ?? 0) > 0 && <Badge tone="accent">{overview.behind} behind (as of the last fetch)</Badge>}
          </section>

          {/* Each section shows only when it has something in it. */}
          {overview.changes.length > 0 && (
            <section aria-labelledby="history-changes">
              <SectionTitle id="history-changes">Uncommitted ({overview.changes.length})</SectionTitle>
              <Accordion
                multiple
                className="changes"
                items={overview.changes.slice(0, shown).map((change) => {
                  const diff = diffs.get(change.path);
                  return {
                    value: change.path,
                    title: (
                      <span className="change-title">
                        <span className="change-code">{changeLabel(change.code)}</span>
                        <code className="change-path path-end">
                          <bdi>{change.path}</bdi>
                        </code>
                        {diff?.added != null && (
                          <span className="change-count">
                            <span className="count-add">+{diff.added}</span>{" "}
                            <span className="count-del">−{diff.removed}</span>
                          </span>
                        )}
                      </span>
                    ),
                    content: <ChangeDiff code={change.code} diff={diff} />,
                  };
                })}
              />
              {overview.changes.length > shown && (
                <Button size="sm" variant="ghost" className="load-more" onClick={moreFiles}>
                  {moreLabel(overview.changes.length - shown)}
                </Button>
              )}
            </section>
          )}

          {overview.commits > 0 && (
            <section aria-labelledby="history-commits">
              <SectionTitle id="history-commits">Commits ({overview.commits})</SectionTitle>
              {!commits && <Spinner label="Reading the commits" />}
              <Timeline
                items={(commits ?? []).map((commit) => ({
                  id: commit.hash,
                  title: (
                    <>
                      {commit.subject} {commit.unpushed && <Badge tone="info">unpushed</Badge>}
                    </>
                  ),
                  time: (
                    <Tooltip content={new Date(commit.date).toLocaleString()}>
                      <time dateTime={commit.date}>{ago(commit.date)}</time>
                    </Tooltip>
                  ),
                  description: (
                    <>
                      <code>{commit.short}</code> · {commit.author}
                    </>
                  ),
                  tone: commit.unpushed ? "info" : "neutral",
                }))}
              />
              {commits && overview.commits > commits.length && (
                <Button size="sm" variant="ghost" className="load-more" loading={loadingCommits} onClick={moreCommits}>
                  {moreLabel(overview.commits - commits.length)}
                </Button>
              )}
            </section>
          )}
        </div>
      )}
    </>
  );
}
