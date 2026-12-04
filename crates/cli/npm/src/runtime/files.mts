import { current, deprecated } from "./context.mts";

function target() {
  const api = current("files").files;
  if (!api) throw new Error("files is only available in workflow callbacks");
  return api;
}

export const files = Object.freeze({
  read: (path: string) => target().read(path),
  exists: (path: string) => target().exists(path),
  list: (glob: string) => target().list(glob),
  /** @deprecated `commitChanges([createFile(path, text)])`. */
  create: (path: string, text: string) => {
    deprecated("files.create");
    return target().create(path, text);
  },
});

function packageOnly(): never {
  throw new Error(
    'packageFiles is not available on the Node.js host yet: run the workflow with the codemod CLI, or test it with { host: "quickjs" }',
  );
}

/** The workflow package's own files: the CLI's for now. */
export const packageFiles = Object.freeze({
  read: (_path: string): string => packageOnly(),
  exists: (_path: string): boolean => packageOnly(),
  list: (_glob: string): string[] => packageOnly(),
});

// The whole-file changes `commitChanges()` takes: plain values, as in the
// CLI (crates/codemod-sandbox/src/sandbox/engine/target_files.rs).

function pathArgument(call: string, value: unknown): string {
  if (typeof value !== "string" || value === "") {
    throw new TypeError(`${call} expects a non-empty path relative to the target`);
  }
  return value;
}

export function createFile(path: string, text: string) {
  pathArgument("createFile(path, text)", path);
  if (typeof text !== "string") throw new TypeError("createFile(path, text) expects text");
  return Object.freeze({ op: "create", path, text } as const);
}

export function moveFile(from: string, to: string) {
  pathArgument("moveFile(from, to)", from);
  pathArgument("moveFile(from, to)", to);
  return Object.freeze({ op: "move", from, to } as const);
}

export function deleteFile(path: string) {
  pathArgument("deleteFile(path)", path);
  return Object.freeze({ op: "delete", path } as const);
}
