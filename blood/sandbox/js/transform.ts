// One jssg transform on one file. `transforms` in Blood gives it the file.

import { declare, host } from "codemod-internal:engine";
import "codemod-internal:nodes";
import "codemod-internal:console";
import { outcome } from "codemod-internal:returned";
export { wake } from "codemod-internal:later";

export async function run(): Promise<void> {
  try {
    declare("__codemod_entry.js");
  } catch (error) {
    // It cannot be loaded, which is another failure than one while it runs.
    host("undeclared");
    throw error;
  }
  const { executeCodemod } = await import("__codemod_entry.js" as string);
  const { root, options } = host("work");
  const made = outcome(await executeCodemod(root, options));
  host("done", { ...made, recovered: root._jssgHasSyntaxErrors() });
}
