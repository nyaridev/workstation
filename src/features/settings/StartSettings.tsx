// StartSettings: whether the app starts with the system, and whether closing its window quits it or keeps it in the tray.

import { Icon, Panel, SectionTitle } from "iro-ui";
import { AppWindowIcon } from "iro-ui/icons";
import type { AppInfo, Preferences } from "../../../shared/types";
import { useSettings } from "../../app/SettingsProvider";
import { SwitchRow } from "./SettingRow";

/** The Starting and closing section of Settings. */
export function StartSettings({ info }: { info: AppInfo | null }) {
  const { settings, savePreferences } = useSettings();
  const preferences = settings?.preferences;
  const toTray = preferences?.closeToTray ?? false;
  const mac = info?.os === "macos";

  /** Saves one switch; a start entry the system refuses comes back as the save's error toast. */
  const save = (change: Partial<Preferences>) => preferences && savePreferences({ ...preferences, ...change });

  return (
    <Panel as="section" className="settings-section">
      <SectionTitle icon={<Icon icon={AppWindowIcon} />}>Starting and closing</SectionTitle>
      <ul className="settings-list">
        <SwitchRow
          label={info?.os === "windows" ? "Start with Windows" : "Open at login"}
          hint={toTray ? `Opens in the ${mac ? "menu bar" : "tray"}.` : "Opens minimized."}
          checked={preferences?.startWithSystem ?? false}
          disabled={!preferences}
          onCheckedChange={(startWithSystem) => save({ startWithSystem })}
        />
        <SwitchRow
          label={mac ? "Close to the menu bar" : "Close to tray"}
          hint={`Closing the window keeps Workstation running. Quit from the ${mac ? "menu bar" : "tray"} icon's menu.`}
          checked={toTray}
          disabled={!preferences}
          onCheckedChange={(closeToTray) => save({ closeToTray })}
        />
      </ul>
    </Panel>
  );
}
