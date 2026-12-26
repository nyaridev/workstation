// useLast: lets a panel keep showing what it had while it slides away.

import { useState } from "react";

/** `value`, or once it's null, the last one that wasn't. */
export function useLast<T>(value: T | null): T | null {
  const [last, setLast] = useState(value);
  if (value !== null && value !== last) setLast(value);
  return value ?? last;
}
