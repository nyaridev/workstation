// LookSettings: the theme, the liquid background, and the system title bar instead of the app's own.

import { Icon, Panel, SectionTitle, Segmented, type SegmentedOption } from "iro-ui";
import { PaletteIcon } from "iro-ui/icons";
import type { Theme } from "../../../shared/types";
import { useSettings } from "../../app/SettingsProvider";
import { SettingRow, SwitchRow } from "./SettingRow";

// ── Constants ─────────────────────────────
const THEMES: SegmentedOption<Theme>[] = [
  { value: "system", label: "System" },
  { value: "light", label: "Light" },
  { value: "dark", label: "Dark" },
];

// ── Public API ────────────────────────────
/** The Look section of Settings. */
export function LookSettings() {
  const { settings, saveLook } = useSettings();
  const look = settings?.look;

  return (
    <Panel as="section" className="settings-section">
      <SectionTitle icon={<Icon icon={PaletteIcon} />}>Look</SectionTitle>
      <ul className="settings-list">
        <SettingRow label="Theme">
          <Segmented<Theme>
            aria-label="Theme"
            size="sm"
            options={THEMES}
            value={look?.theme ?? "system"}
            disabled={!look}
            onValueChange={(theme) => look && saveLook({ ...look, theme })}
          />
        </SettingRow>
        <SwitchRow
          label="Liquid background"
          checked={look?.liquidBackground ?? false}
          disabled={!look}
          onCheckedChange={(on) => look && saveLook({ ...look, liquidBackground: on })}
        />
        <SwitchRow
          label="Use the system title bar"
          hint="Applies after a restart."
          checked={look?.nativeFrame ?? false}
          disabled={!look}
          onCheckedChange={(on) => look && saveLook({ ...look, nativeFrame: on })}
        />
      </ul>
    </Panel>
  );
}
