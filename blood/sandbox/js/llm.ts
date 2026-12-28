// `codemod/llm` (experimental). The CLI has no model to ask.

import { host } from "codemod-internal:engine";

export async function generate(request: unknown): Promise<unknown> {
  host("experimental", "codemod/llm");
  const json = JSON.stringify(request);
  if (json === undefined) throw new Error("LLM request cannot be undefined");
  return host("llm", json);
}
export default generate;
