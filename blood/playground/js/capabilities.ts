// What the page does for code while other code runs.

import { text } from "codemod-internal:arguments";
import { later } from "codemod-internal:later";

export async function fetch(invocation: unknown, inputs: unknown): Promise<unknown> {
  const id = text(invocation);
  const json = JSON.stringify(inputs);
  if (json === undefined) throw new TypeError("fetch() needs inputs that JSON can say");
  return JSON.parse(await later("fetch", id, json));
}
