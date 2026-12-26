// Entry: loads the iro-ui style and mounts the app and the Toaster inside its root.

import "iro-ui/styles/clean.css";
import "./styles.css";
import { Toaster } from "iro-ui";
import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./app/App";
import { SettingsProvider } from "./app/SettingsProvider";
import { ThemedRoot } from "./app/ThemedRoot";

createRoot(document.getElementById("root") as HTMLElement).render(
  <StrictMode>
    <SettingsProvider>
      <ThemedRoot>
        <App />
        <Toaster />
      </ThemedRoot>
    </SettingsProvider>
  </StrictMode>,
);
