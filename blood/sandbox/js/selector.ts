// The rule that a jssg transform says its files match.

import { host } from "codemod-internal:engine";
import "codemod-internal:nodes";
import "codemod-internal:console";
export { wake } from "codemod-internal:later";

export async function run(): Promise<void> {
  const { runSelector } = await import("__selector_extractor.js" as string);
  const rule: object | undefined = await runSelector();
  if (rule) host("done", JSON.stringify(rule));
}
