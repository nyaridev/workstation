// Preload: the only thing the window gets from Electron: one way to ask and one way to listen. The main process checks
// every call (`electron/main/commands.ts`).

import { contextBridge, ipcRenderer } from "electron";
import type { Bridge } from "../../shared/contract";

const EVENTS = new Set(["projects-changed", "update-changed", "maximized-changed"]);

const bridge: Bridge = {
  call: (command, ...args) => ipcRenderer.invoke("command", command, ...args),
  on: (event, handler) => {
    if (!EVENTS.has(event)) return () => {};
    // Only the payload: the event itself would hand the page a way to send anything.
    const listener = (_event: unknown, payload: Parameters<typeof handler>[0]) => handler(payload);
    ipcRenderer.on(event, listener);
    return () => void ipcRenderer.off(event, listener);
  },
};

contextBridge.exposeInMainWorld("workstation", bridge);
