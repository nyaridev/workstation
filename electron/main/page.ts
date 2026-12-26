// Page: serves the built window over `app://workstation/`, and locks down what a page can do. The window shows only the
// app's own files: it opens no other page or window, gets no permission but copying text, and loads nothing from the
// network.

import { join, normalize, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { app, Menu, net, protocol, type Session, session, type WebContents } from "electron";

// ── Constants ─────────────────────────────
const ROOT = join(import.meta.dirname, "../renderer");
/** The dev server while `electron-vite dev` runs, else the built files. */
export const PAGE = (!app.isPackaged && process.env.ELECTRON_RENDERER_URL) || "app://workstation/index.html";
const ORIGIN = new URL(PAGE).origin === "null" ? "app://workstation" : new URL(PAGE).origin;
/** Vite writes small images as `data:` URLs, iro-ui sets inline styles, and its ink effect reads the app's fonts. */
const POLICY = [
  "default-src 'none'",
  "script-src 'self'",
  "style-src 'self' 'unsafe-inline'",
  "img-src 'self' data:",
  "font-src 'self'",
  "connect-src 'self'",
  "base-uri 'none'",
  "form-action 'none'",
  "frame-ancestors 'none'",
].join("; ");

// ── Private helpers ───────────────────────
async function answer(url: string): Promise<Response> {
  const { host, pathname } = new URL(url);
  const file = normalize(join(ROOT, decodeURIComponent(pathname)));
  if (host !== "workstation" || !file.startsWith(ROOT + sep)) return new Response("Not found", { status: 404 });
  const found = await net.fetch(pathToFileURL(file).href).catch(() => null);
  if (!found?.ok) return new Response("Not found", { status: 404 });
  const headers = new Headers(found.headers);
  headers.set("Content-Security-Policy", POLICY);
  headers.set("X-Content-Type-Options", "nosniff");
  return new Response(found.body, { headers });
}

function limitPermissions(target: Session): void {
  const allowed = (permission: string) => permission === "clipboard-sanitized-write";
  target.setPermissionRequestHandler((_page, permission, decide) => decide(allowed(permission)));
  target.setPermissionCheckHandler((_page, permission) => allowed(permission));
}

// ── Public API ────────────────────────────
/** Names the app's own scheme. Runs before Electron is ready. */
export function registerScheme(): void {
  protocol.registerSchemesAsPrivileged([{ scheme: "app", privileges: { standard: true, secure: true } }]);
}

/** Starts serving the window's files. Runs once Electron is ready. */
export function servePage(): void {
  protocol.handle("app", (request) => answer(request.url));
  limitPermissions(session.defaultSession);
}

/** Whether `url` is the app's own page. */
export function isOwnPage(url: string): boolean {
  return url === ORIGIN || url.startsWith(`${ORIGIN}/`);
}

/** Keeps `page` on the app's own page: no other address, window or embedded page. */
export function lockPage(page: WebContents): void {
  page.on("will-navigate", (event) => {
    if (!isOwnPage(event.url)) event.preventDefault();
  });
  page.on("will-attach-webview", (event) => event.preventDefault());
  page.setWindowOpenHandler(() => ({ action: "deny" }));
}

/** Gives text its right-click menu, which Electron leaves to the app: editing in a field, Copy on selected text. The
 *  page's own menus cancel the event, so they never meet. */
export function addTextMenu(page: WebContents): void {
  page.on("context-menu", (_event, { isEditable, selectionText }) => {
    const roles = isEditable ? (["cut", "copy", "paste", "selectAll"] as const) : (["copy"] as const);
    if (isEditable || selectionText.trim()) Menu.buildFromTemplate(roles.map((role) => ({ role }))).popup();
  });
}
