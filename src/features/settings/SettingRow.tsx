// SettingRow: one setting on one line of a settings card: its name and what it does, then its control at the end. A
// card's rows go in a `<ul className="settings-list">`.

import { ListItem, Switch } from "iro-ui";
import { type ReactNode, useId } from "react";

interface RowProps {
  label: ReactNode;
  /** A line under the name: what it does, or when it applies. */
  hint?: ReactNode;
  /** The control. */
  children: ReactNode;
}

/** A setting with any control; the control carries its own accessible name. */
export function SettingRow({ label, hint, children }: RowProps) {
  return <ListItem as="li" wrap className="settings-row" title={label} description={hint} actions={children} />;
}

interface SwitchRowProps {
  label: string;
  hint?: string;
  checked: boolean;
  disabled?: boolean;
  onCheckedChange: (checked: boolean) => void;
}

/** A setting that's on or off; clicking its name toggles it too. */
export function SwitchRow({ label, hint, ...control }: SwitchRowProps) {
  const id = useId();
  return (
    <SettingRow label={<label htmlFor={id}>{label}</label>} hint={hint}>
      <Switch id={id} aria-label={label} {...control} />
    </SettingRow>
  );
}
