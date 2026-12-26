// The app's build: the main process, the preload and the window, into out/. `vite.config.ts` serves the window alone.

import react from "@vitejs/plugin-react";
import { defineConfig } from "electron-vite";

export default defineConfig({
  main: {
    build: {
      rolldownOptions: {
        // Each worker runs in its own thread, so it's a file of its own.
        input: {
          index: "electron/main/index.ts",
          "reads-worker": "electron/core/reads-worker.ts",
          "edited-worker": "electron/core/scan/edited-worker.ts",
        },
      },
    },
  },
  preload: {
    build: {
      // A sandboxed preload can only be CommonJS.
      rolldownOptions: { input: "electron/preload/index.ts", output: { format: "cjs", entryFileNames: "[name].cjs" } },
    },
  },
  renderer: {
    root: ".",
    plugins: [react()],
    // Packaging puts pages of its own into release/, which would reload the window.
    server: { port: 4421, strictPort: true, watch: { ignored: ["**/release/**", "**/_dump/**"] } },
    build: { rolldownOptions: { input: "index.html" } },
  },
});
