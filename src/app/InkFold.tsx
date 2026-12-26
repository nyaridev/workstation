// InkFold: a fold whose inside bleeds in like ink on wet paper when it opens, and runs and washes away before it shuts
// (iro-ui's ink bleed over `Unfold`). With motion reduced or off in the system, iro-ui fades or skips it by itself.

import { closeInkBleed, hideWindow, openInkBleed } from "iro-ui/effects";
import { type ReactNode, useLayoutEffect, useRef, useState } from "react";
import { Unfold } from "./Unfold";

// Made for whole windows, the ink is slow for a list row: these keep an opening under a second and a closing shorter.
const OPEN_SPEED = 1.8;
const CLOSE_SPEED = 2.6;

/** Shut or open at once when it's made, animated from then on; a click halfway turns it around. */
export function InkFold({ open, children }: { open: boolean; children: ReactNode }) {
  const inside = useRef<HTMLDivElement>(null);
  const settled = useRef(open);
  // Stays open while the ink washes away.
  const [unfolded, setUnfolded] = useState(open);
  if (open && !unfolded) setUnfolded(true);

  // Before the browser paints, so the inside never shows for a frame ahead of its ink.
  useLayoutEffect(() => {
    const node = inside.current;
    if (!node || settled.current === open) return;
    settled.current = open;
    if (open) {
      if (!node.dataset.iroReveal) hideWindow(node);
      void openInkBleed(node, { speed: OPEN_SPEED });
      return;
    }
    let current = true;
    void closeInkBleed(node, { speed: CLOSE_SPEED }).then(() => current && setUnfolded(false));
    return () => {
      current = false;
    };
  }, [open]);

  return (
    <Unfold open={unfolded}>
      <div ref={inside}>{children}</div>
    </Unfold>
  );
}
