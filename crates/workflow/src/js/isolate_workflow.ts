// `codemod/workflow` inside steps and callbacks, for the files they import.
// These functions only work in the workflow body, so using one here says so;
// importing one still works, for helpers the body and callbacks share.

export {
  AwaitingApprovalError,
  CanceledError,
  StepError,
  WorkflowFailure,
} from "codemod-internal:orchestrator";

function bodyOnly(name: string): () => never {
  return () => {
    throw new Error(
      `${name}() can only be called in the workflow body, not inside a step or forEachFile callback`,
    );
  };
}

type CommitOptions = { overlaps?: "error" | "first-wins"; check?: boolean };

/**
 * Edits in any file and whole-file changes, checked together and kept for
 * the end of the step: all of them, or (when this throws) none.
 */
export function commitChanges(changes: readonly unknown[], options?: CommitOptions): void {
  (
    globalThis as unknown as {
      __codemodCommit: (changes: readonly unknown[], options?: CommitOptions) => void;
    }
  ).__codemodCommit(changes, options);
}

export const step = bodyOnly("step");
export const sleep = bodyOnly("sleep");
export const waitForEvent = bodyOnly("waitForEvent");
export const forEachFile = bodyOnly("forEachFile");
export const shell = bodyOnly("shell");
export const http = bodyOnly("http");
export const shard = bodyOnly("shard");
export const codemod = bodyOnly("codemod");
export const approval = bodyOnly("approval");
export const choose = bodyOnly("choose");
export const fail = bodyOnly("fail");
export const repo = Object.freeze({
  def: bodyOnly("repo.def"),
  refs: bodyOnly("repo.refs"),
  callers: bodyOnly("repo.callers"),
  outline: bodyOnly("repo.outline"),
  grep: bodyOnly("repo.grep"),
});
