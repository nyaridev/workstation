// Unfold: a box that grows open and shrinks shut, moving what comes after it along (`.unfold` in styles.css). What's
// inside is made on the first opening, then kept, so it can shrink away and come back as it was.

import { type ReactNode, useState } from "react";

interface Props {
  open: boolean;
  /** Which way it grows; `width` is for chips on a line. */
  axis?: "height" | "width";
  /** Grows in when it's first made open too, for a box that comes with something new. */
  appear?: boolean;
  as?: "div" | "li" | "span";
  children: ReactNode;
}

/** Open or shut at once when it's made, animated from then on. */
export function Unfold({ open, axis = "height", appear, as: Element = "div", children }: Props) {
  const [opened, setOpened] = useState(open);
  if (open && !opened) setOpened(true);
  return (
    <Element className="unfold" data-axis={axis} data-open={open || undefined} data-appear={appear || undefined}>
      {opened && children}
    </Element>
  );
}
