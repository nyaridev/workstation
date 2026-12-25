// useUpdate: what the app's own updater knows, kept current by its `update-changed` reports. The update
// banner and Settings → About show it.

import { useEffect, useState } from "react";
import type { UpdateStatus } from "../../shared/types";
import { backend, onEvent } from "../lib/backend";

/** The updater's status; `null` until it's read. */
export function useUpdate(): UpdateStatus | null {
  const [status, setStatus] = useState<UpdateStatus | null>(null);
  useEffect(() => {
    void backend.updateStatus().then(setStatus);
    return onEvent("update-changed", setStatus);
  }, []);
  return status;
}
