import { current, deprecated } from "./context.mts";

function target() {
  const api = current("files").files;
  if (!api) throw new Error("files is only available in workflow callbacks");
  return api;
}

export const files = Object.freeze({
  read: (path: string) => target().read(path),
  exists: (path: string) => target().exists(path),
  list: (glob: string, options?: { includeIgnored?: boolean }) =>
    target().list(glob, options?.includeIgnored === true),
  /** @deprecated `commitChanges([createFile(path, text)])`. */
  create: (path: string, text: string) => {
    deprecated("files.create");
    return target().create(path, text);
  },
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
