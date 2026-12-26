// AboutSettings: which build is running and on which system, and its own updates from GitHub: where they stand, Check
// now, Update and restart, and whether it checks by itself.

import { Button, Icon, Panel, ProgressBar, SectionTitle } from "iro-ui";
import { ArrowUpCircleIcon, InfoIcon, RefreshIcon } from "iro-ui/icons";
import { useState } from "react";
import type { AppInfo, UpdateStatus } from "../../../shared/types";
import { useSettings } from "../../app/SettingsProvider";
import { useUpdate } from "../../app/useUpdate";
import { backend } from "../../lib/backend";
import { ago } from "../history/format";
import { SettingRow, SwitchRow } from "./SettingRow";

// ── Constants ─────────────────────────────
const SYSTEMS: Record<string, string> = { windows: "Windows", macos: "macOS", linux: "Linux" };

// ── Private helpers ───────────────────────
/** One line on where updates stand. */
function updateLine(status: UpdateStatus): string {
  if (!status.canUpdate) return "Development builds don't update.";
  if (status.step === "checking") return "Checking for updates";
  if (status.step === "downloading") return `Downloading Workstation ${status.latest ?? ""}`;
  if (status.step === "installing") return "Installing; Workstation restarts";
  if (status.error) return status.error;
  if (status.latest) return `Workstation ${status.latest} is out.`;
  return status.checkedAt
    ? `Up to date. Checked ${ago(new Date(status.checkedAt * 1000).toISOString())}.`
    : "Not checked yet.";
}

// ── Public API ────────────────────────────
/** The About section of Settings. */
export function AboutSettings({ info }: { info: AppInfo | null }) {
  const { settings, savePreferences } = useSettings();
  const status = useUpdate();
  const [installError, setInstallError] = useState<string | null>(null);
  const preferences = settings?.preferences;
  const busy = status?.step != null;
  const failed = Boolean(status?.error || installError);
  const version = status?.current ?? info?.version;

  async function install() {
    setInstallError(null);
    await backend.installUpdate().catch((error) => setInstallError(String(error)));
  }

  return (
    <Panel as="section" className="settings-section">
      <SectionTitle icon={<Icon icon={InfoIcon} />}>About</SectionTitle>
      <ul className="settings-list">
        <SettingRow
          label={`Workstation ${version ?? ""}${info ? ` for ${SYSTEMS[info.os] ?? info.os}` : ""}`}
          hint={
            status && (
              <>
                <span
                  className={failed ? "settings-update-line selectable" : "settings-update-line"}
                  data-tone={failed ? "danger" : undefined}
                >
                  {installError ?? updateLine(status)}
                </span>
                {status.step === "downloading" && (
                  <ProgressBar value={status.progress} label="Downloading the update" />
                )}
              </>
            )
          }
        >
          {status?.canUpdate && (
            <>
              <Button
                size="sm"
                icon={<Icon icon={RefreshIcon} />}
                loading={status.step === "checking"}
                disabled={busy}
                onClick={() => void backend.checkForUpdate()}
              >
                Check now
              </Button>
              {status.latest && (
                <Button
                  size="sm"
                  variant="primary"
                  icon={<Icon icon={ArrowUpCircleIcon} />}
                  loading={status.step === "downloading" || status.step === "installing"}
                  disabled={busy}
                  onClick={() => void install()}
                >
                  {status.byHand ? "Download" : "Update and restart"}
                </Button>
              )}
            </>
          )}
        </SettingRow>
        <SwitchRow
          label="Check for updates"
          hint="At start and every 6 hours."
          checked={preferences?.checkForUpdates ?? false}
          disabled={!preferences}
          onCheckedChange={(checkForUpdates) => preferences && savePreferences({ ...preferences, checkForUpdates })}
        />
      </ul>
    </Panel>
  );
}
