// ThemedRoot: iro-ui's root in the clean style, light or dark as Settings says, or as the system does.

import { IroRoot } from "iro-ui";
import { type ReactNode, useSyncExternalStore } from "react";
import { useSettings } from "./SettingsProvider";

// ── Constants ─────────────────────────────
// In the app this already follows the setting, since the main process sets the theme of the whole window. So the first
// frame is right before the settings arrive.
const DARK = window.matchMedia("(prefers-color-scheme: dark)");

// ── Private helpers ───────────────────────
function onChange(notify: () => void) {
  DARK.addEventListener("change", notify);
  return () => DARK.removeEventListener("change", notify);
}

// ── Public API ────────────────────────────
/** The style's root; a changed theme applies at once. */
export function ThemedRoot({ children }: { children: ReactNode }) {
  const systemDark = useSyncExternalStore(onChange, () => DARK.matches);
  const theme = useSettings().settings?.look.theme ?? "system";
  const dark = theme === "system" ? systemDark : theme === "dark";
  return (
    <IroRoot styleName="clean" theme={dark ? "dark" : "light"} className="root">
      {children}
    </IroRoot>
  );
}
