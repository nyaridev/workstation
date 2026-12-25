// The window alone, in a browser with made-up projects (`pnpm dev`), and the unit tests (`pnpm test`). The app itself is
// built by `electron.vite.config.ts`.

import react from "@vitejs/plugin-react";
import { defineConfig } from "vitest/config";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 4420, strictPort: true },
  test: { include: ["{src,electron}/**/*.test.ts", "scripts/*.test.mjs"] },
});
