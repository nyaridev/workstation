// SettingsView: Settings in tabs, each section a card: Workstations (the saved ones, opening, adding,
// setting up and removing them) and App (the look, starting and closing, and About: the build and its updates).

import { Icon, type TabItem, Tabs } from "iro-ui";
import { FoldersIcon, InfoIcon } from "iro-ui/icons";
import { useEffect, useState } from "react";
import type { AppInfo } from "../../../shared/types";
import { backend } from "../../lib/backend";
import { AboutSettings } from "./AboutSettings";
import { LookSettings } from "./LookSettings";
import { StartSettings } from "./StartSettings";
import { WorkstationSettings } from "./WorkstationSettings";
import "./settings.css";

// ── Types ─────────────────────────────────
type Tab = "workstations" | "app";

// ── Private helpers ───────────────────────
// The App tab: its sections, and which system they talk about.
function AppSettings() {
  const [info, setInfo] = useState<AppInfo | null>(null);
  useEffect(() => void backend.appInfo().then(setInfo), []);
  return (
    <>
      <LookSettings />
      <StartSettings info={info} />
      <AboutSettings info={info} />
    </>
  );
}

// ── Constants ─────────────────────────────
/** Each tab and its sections. */
const TABS: TabItem<Tab>[] = [
  {
    value: "workstations",
    label: "Workstations",
    icon: <Icon icon={FoldersIcon} />,
    content: <WorkstationSettings />,
  },
  {
    value: "app",
    label: "App",
    icon: <Icon icon={InfoIcon} />,
    content: <AppSettings />,
  },
];

// ── Public API ────────────────────────────
/** Settings. */
export function SettingsView() {
  const [tab, setTab] = useState<Tab>("workstations");
  return (
    <div className="settings-page">
      <div className="settings">
        <Tabs aria-label="Settings" tabs={TABS} value={tab} onValueChange={setTab} />
      </div>
    </div>
  );
}
