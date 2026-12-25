// Files: reading JSON with an error that says where it's wrong, and saving a file so a crash never leaves half of one.

import { mkdirSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";

// ── Private helpers ───────────────────────
function errorOf(text: string): string {
  try {
    JSON.parse(text);
    return "";
  } catch (error) {
    return (error as Error).message;
  }
}

// Where `text` stops being JSON. The engine names the position of some errors only: an unexpected character is found as
// the shortest start of the text that already has it, since every longer one fails the same way.
function placeOf(text: string, message: string): number {
  const known = /at position (\d+)/.exec(message);
  if (known) return Number(known[1]);
  if (!message.startsWith("Unexpected token")) return text.length;
  let [good, bad] = [0, text.length];
  while (bad - good > 1) {
    const middle = Math.floor((good + bad) / 2);
    if (errorOf(text.slice(0, middle)).startsWith("Unexpected token")) bad = middle;
    else good = middle;
  }
  return good;
}

// ── Public API ────────────────────────────
/** The text of any thrown value. */
export function messageOf(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

/** The error's system code (`ENOENT`), if it has one. */
export function codeOf(error: unknown): string | undefined {
  return (error as NodeJS.ErrnoException | undefined)?.code;
}

/** `JSON.parse` whose error is one short line with the line and column. */
export function parseJson(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch (error) {
    const { message } = error as Error;
    const before = text.slice(0, placeOf(text, message)).split("\n");
    const what = message
      .replace(/ in JSON at position.*$/s, "")
      .replace(/^(Unexpected token '.+?'), .*$/s, "$1")
      .replace(/^Unexpected end of JSON input$/, "Unexpected end of the file");
    throw new Error(`${what} at line ${before.length} column ${(before.at(-1) ?? "").length + 1}`);
  }
}

/** Whether `value` is a JSON object (not a list or null). */
export function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** Saves `text` through a temp file and a rename, making the folder if needed. `exclusive` refuses to run while another
 *  save's temp file is there, for files other tools write too. */
export function saveFile(path: string, temp: string, text: string, exclusive = false): void {
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(temp, text, { flag: exclusive ? "wx" : "w" });
  try {
    renameSync(temp, path);
  } catch (error) {
    // Left behind, it would block the next exclusive save.
    rmSync(temp, { force: true });
    throw error;
  }
}
