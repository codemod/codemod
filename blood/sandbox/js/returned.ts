// What a transform may return: the new text, nothing, or `{ edit, data }`,
// where `edit` is one of those and `data` any JSON.

import { typeName } from "codemod-internal:arguments";

/** What the program reads: `why` when it is none of those, and says so. */
export interface Outcome {
  why?: string;
  /** The new text; null leaves the file as it is. */
  edit?: string | null;
  /** The data as JSON text, when there is any. */
  data?: string;
}

export function outcome(returned: unknown): Outcome {
  if (typeof returned !== "object" || returned === null || Array.isArray(returned)) {
    return edited(returned);
  }
  for (const key of Object.keys(returned)) {
    if (key !== "edit" && key !== "data") {
      return {
        why: `A transform's result object takes only \`edit\` and \`data\`. Received \`${key}\``,
      };
    }
  }
  const { edit, data } = returned as { edit?: unknown; data?: unknown };
  // The edit first: a file that fails returns no data.
  const result = edited(edit);
  if (result.why !== undefined || data === undefined) return result;
  let json: string | undefined;
  try {
    json = JSON.stringify(data);
  } catch (error) {
    return { why: `A transform's \`data\` must be JSON: ${(error as Error)?.message ?? error}` };
  }
  if (json === undefined) {
    return { why: `A transform's \`data\` must be JSON. Received ${typeName(data)}` };
  }
  return { ...result, data: json };
}

function edited(edit: unknown): Outcome {
  if (typeof edit === "string") return { edit };
  if (edit === undefined || edit === null) return { edit: null };
  return {
    why: `Codemod transform functions must return a string, null/undefined, or { edit, data }. Received ${typeName(edit)}`,
  };
}
