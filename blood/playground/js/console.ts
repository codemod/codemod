// `console`, `atob` and `btoa`, which are the page's.

import { ask, tell } from "codemod-internal:library";
import { text } from "codemod-internal:arguments";

const print =
  (method: string) =>
  (...values: unknown[]): void =>
    tell(`console.${method}`, "<Unrepresentable value>", ...values);

const convert =
  (name: string) =>
  (value: unknown): string =>
    ask(name, text(value));

Object.assign(globalThis, {
  console: { log: print("log"), error: print("error"), warn: print("warn") },
  atob: convert("atob"),
  btoa: convert("btoa"),
});
