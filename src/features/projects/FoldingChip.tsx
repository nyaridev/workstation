// FoldingChip: a removable chip that folds in and out, so the ones beside it move along; it keeps its words while it
// folds away. For the filters in use and a project's tags.

import { Chip } from "iro-ui";
import { Unfold } from "../../app/Unfold";
import { useLast } from "../../app/useLast";

interface Props {
  /** What it says, or null to fold it away. */
  label: string | null;
  /** The × button's name. */
  removeLabel: string;
  onRemove: () => void;
  /** For one that's made at the moment it's first needed. */
  appear?: boolean;
}

/** A list item with the chip in it. */
export function FoldingChip({ label, removeLabel, onRemove, appear }: Props) {
  const shown = useLast(label);
  return (
    <Unfold as="li" axis="width" open={label !== null} appear={appear}>
      <Chip size="sm" selected onRemove={onRemove} removeLabel={removeLabel}>
        {shown}
      </Chip>
    </Unfold>
  );
}
