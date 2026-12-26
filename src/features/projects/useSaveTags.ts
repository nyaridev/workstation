// useSaveTags: saves a registered project's tags to its .workstation, with the saving state and the error.

import { useState } from "react";
import { backend } from "../../lib/backend";

/** `save` resolves true when the tags were written; then `onSaved` rescans. */
export function useSaveTags(root: string, path: string, onSaved: () => void) {
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const save = async (tags: string[]) => {
    setSaving(true);
    setError(null);
    try {
      await backend.setTags(root, path, tags);
      onSaved();
      return true;
    } catch (reason) {
      setError(String(reason));
      return false;
    } finally {
      setSaving(false);
    }
  };

  return { save, saving, error, forgetError: () => setError(null) };
}
