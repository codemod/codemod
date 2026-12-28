// `console`: its lines are events, since only the program may write to the
// terminal. It prints values as `JSON.stringify` does.

import { host } from "codemod-internal:engine";

function shown(value: unknown): string {
  switch (typeof value) {
    case "undefined":
    case "boolean":
    case "number":
    case "string":
      return String(value);
  }
  if (value === null) return "null";
  try {
    return JSON.stringify(value) ?? "<unprintable>";
  } catch {
    return "<unprintable>";
  }
}

const print =
  (kind: string) =>
  (...values: unknown[]): void => {
    host("event", kind, values.map(shown).join(" "), "console");
  };

(globalThis as unknown as { console: unknown }).console = {
  log: print("progress"),
  info: print("progress"),
  debug: print("progress"),
  warn: print("warn"),
  error: print("warn"),
};
