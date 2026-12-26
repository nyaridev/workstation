// Settings: how the app looks and behaves, each workstation's list filters and the side panels' widths, saved as
// `settings.json` in the app's config folder. A missing or wrong field takes its default, so older files still load.

import { readFileSync } from "node:fs";
import { join } from "node:path";
import type { Look, Preferences, Settings, Theme } from "../../shared/types";
import { isObject, messageOf, saveFile } from "./files";

// ── Constants ─────────────────────────────
const FILE = "settings.json";
const THEMES: readonly unknown[] = ["system", "light", "dark"] satisfies Theme[];
const LOOK: Look = { theme: "system", nativeFrame: false, liquidBackground: true };
const PREFERENCES: Preferences = { checkForUpdates: true, startWithSystem: false, closeToTray: true };

// ── Private helpers ───────────────────────
// `defaults` with the switches `value` has; unknown keys are dropped.
function switches<T extends { [K in keyof T]: boolean }>(defaults: T, value: unknown): T {
  const saved = isObject(value) ? value : {};
  const entries = Object.entries(defaults).map(([key, on]) => [key, typeof saved[key] === "boolean" ? saved[key] : on]);
  return Object.fromEntries(entries) as T;
}

function lookOf(value: unknown): Look {
  const { theme, ...on } = LOOK;
  const saved = isObject(value) ? value.theme : null;
  return { theme: isTheme(saved) ? saved : theme, ...switches(on, value) };
}

const isWidth = (value: unknown): value is number => Number.isInteger(value) && (value as number) > 0;

function change(config: string, edit: (settings: Settings) => Partial<Settings>): Settings {
  const before = load(config);
  const settings = { ...before, ...edit(before) };
  const path = join(config, FILE);
  try {
    saveFile(path, `${path}.tmp`, `${JSON.stringify(settings, null, 2)}\n`);
  } catch (error) {
    throw new Error(`Can't save ${path}: ${messageOf(error)}`);
  }
  return settings;
}

// ── Public API ────────────────────────────
/** Whether `value` is a theme a look can have. */
export const isTheme = (value: unknown): value is Theme => THEMES.includes(value);

/** The saved settings, or the defaults when there are none yet or the file can't be read. */
export function load(config: string): Settings {
  let saved: unknown;
  try {
    saved = JSON.parse(readFileSync(join(config, FILE), "utf8"));
  } catch {
    saved = {};
  }
  const { look, preferences, filters, panelWidths } = isObject(saved) ? saved : {};
  return {
    look: lookOf(look),
    preferences: switches(PREFERENCES, preferences),
    filters: isObject(filters) ? filters : {},
    panelWidths: isObject(panelWidths)
      ? (Object.fromEntries(Object.entries(panelWidths).filter(([, width]) => isWidth(width))) as Record<
          string,
          number
        >)
      : {},
  };
}

/** Saves a new look and returns the settings. */
export function setLook(config: string, look: Look): Settings {
  return change(config, () => ({ look: lookOf(look) }));
}

/** Saves new preferences and returns the settings. */
export function setPreferences(config: string, preferences: Preferences): Settings {
  return change(config, () => ({ preferences: switches(PREFERENCES, preferences) }));
}

/** Saves one workstation's list filters, as the window sends them; the window checks them when it loads them. */
export function setFilters(config: string, root: string, filters: unknown): void {
  change(config, (settings) => ({ filters: { ...settings.filters, [root]: filters } }));
}

/** Saves a side panel's width in px, or forgets it (back to the default) with null. */
export function setPanelWidth(config: string, panel: string, width: number | null): void {
  change(config, ({ panelWidths: { [panel]: _old, ...rest } }) => ({
    panelWidths: isWidth(width) ? { ...rest, [panel]: width } : rest,
  }));
}
