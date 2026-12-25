// App: the header: the mark and name (Home); the view tabs in the middle once there are two; the Settings button and
// the window buttons. Under it the notices, then the selected view, on the backdrop. Until a workstation is listed, the
// first-run screen takes the views' place. The header is also the title bar, following the window's frame. A view
// stays mounted once opened, hidden while another shows. The workstation state lives here and reaches the views through
// `WorkstationsContext`.

import { AlertDialog, Icon, IconButton, Notice, Spinner, Tabs, Tooltip } from "iro-ui";
import { useEffect, useState } from "react";
import icon from "../../assets/brand/icon.svg";
import type { AppInfo } from "../../shared/types";
import { backend } from "../lib/backend";
import { AppBackdrop } from "./AppBackdrop";
import { FirstRun } from "./FirstRun";
import { SettingsProvider } from "./SettingsProvider";
import { StatusBanner } from "./StatusBanner";
import { UpdateBanner } from "./UpdateBanner";
import { useUpdate } from "./useUpdate";
import { useWorkstationState, WorkstationsContext } from "./useWorkstations";
import { HEADER_VIEWS, MAIN_VIEWS } from "./views";
import { WindowControls } from "./WindowControls";

// ── Constants ─────────────────────────────
const ALL_VIEWS = [...MAIN_VIEWS, ...HEADER_VIEWS];
const TABS = MAIN_VIEWS.map(({ id, label, icon }) => ({ value: id, label, icon: <Icon icon={icon} /> }));

// ── Public API ────────────────────────────
/** The whole window. */
export function App() {
  const workstations = useWorkstationState();
  const { listing, error, notice, offerSetup, pendingSetup, add, setup, confirmSetup, cancelSetup } = workstations;
  const [info, setInfo] = useState<AppInfo | null>(null);
  const update = useUpdate();
  const [view, setView] = useState(MAIN_VIEWS[0].id);
  const [opened, setOpened] = useState<string[]>([]);
  useEffect(() => void backend.appInfo().then(setInfo), []);
  useEffect(() => setOpened((all) => (all.includes(view) ? all : [...all, view])), [view]);

  const banner = <StatusBanner error={error} notice={notice} offerSetup={offerSetup} onSetup={setup} />;
  const current = listing?.workstations.find((w) => w.root === listing.open) ?? listing?.workstations[0];
  // Native until the answer comes, so a system-framed window never shows a second set of buttons.
  const frame = info?.frame ?? "native";

  return (
    <SettingsProvider>
      <WorkstationsContext value={workstations}>
        <div className="app">
          <AppBackdrop />
          <header className="header" data-frame={frame}>
            <div className="header-start">
              {/* The name and mark open Home, as a site's logo does. */}
              <Tooltip content="Home">
                <button type="button" className="brand brand-home" onClick={() => setView(MAIN_VIEWS[0].id)}>
                  <img className="brand-icon" src={icon} alt="" draggable={false} />
                  <span className="brand-name">Workstation</span>
                </button>
              </Tooltip>
            </div>
            {current && TABS.length > 1 && (
              <Tabs variant="nav" aria-label="Views" tabs={TABS} value={view} onValueChange={setView} />
            )}
            <div className="header-end">
              {current &&
                HEADER_VIEWS.map(({ id, label, icon }) => (
                  <IconButton
                    key={id}
                    icon={<Icon icon={icon} />}
                    label={label}
                    active={view === id}
                    aria-current={view === id ? "page" : undefined}
                    // A second click goes back to the first main view.
                    onClick={() => setView(view === id ? MAIN_VIEWS[0].id : id)}
                  />
                ))}
              {frame === "custom" && <WindowControls />}
            </div>
          </header>
          {!listing ? (
            <main className="center">
              {error ? (
                <Notice tone="danger" role="alert" className="selectable">
                  {error}
                </Notice>
              ) : (
                <Spinner label="Loading" />
              )}
            </main>
          ) : !current ? (
            <FirstRun banner={banner} onAdd={add} onSetup={() => setup()} />
          ) : (
            <>
              {banner}
              <UpdateBanner status={update} />
              <div className="views">
                {ALL_VIEWS.filter(({ id }) => id === view || opened.includes(id)).map(({ id, label, Page }) => (
                  <main key={id} className="view" aria-label={label} hidden={id !== view}>
                    <Page workstation={current} />
                  </main>
                ))}
              </div>
            </>
          )}
          <AlertDialog
            open={pendingSetup !== null}
            onOpenChange={(isOpen) => !isOpen && cancelSetup()}
            title={`Set up a workstation in ${pendingSetup ?? "this folder"}?`}
            description="This adds the starter folders, rules and the .workstation file that marks it. Files already there are kept as they are."
            confirmLabel="Set it up"
            tone="accent"
            onConfirm={confirmSetup}
          />
        </div>
      </WorkstationsContext>
    </SettingsProvider>
  );
}
