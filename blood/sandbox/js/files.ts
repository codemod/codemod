// `codemod/files`: the files of the target, and changes to whole files for
// `commitChanges()`.

import { host } from "codemod-internal:engine";
import { text } from "codemod-internal:arguments";

export const files = Object.freeze({
  read: (path: unknown): string => host("files.read", text(path)),
  exists: (path: unknown): boolean => host("files.exists", text(path)),
  list: (glob: unknown): string[] => host("files.list", text(glob)),
  /** Deprecated: `commitChanges([createFile(path, text)])`. */
  create(path: unknown, content: unknown): void {
    host("deprecated", "files.create");
    host("files.create", text(path), text(content));
  },
});

function pathOf(call: string, path: unknown): string {
  if (typeof path === "string" && path !== "") return path;
  throw new TypeError(`${call} expects a non-empty path relative to the target`);
}

export function createFile(path: unknown, content: unknown): object {
  const call = "createFile(path, text)";
  const checked = pathOf(call, path);
  if (typeof content !== "string") throw new TypeError(`${call} expects text`);
  return Object.freeze({ op: "create", path: checked, text: content });
}

export function moveFile(from: unknown, to: unknown): object {
  const call = "moveFile(from, to)";
  return Object.freeze({ op: "move", from: pathOf(call, from), to: pathOf(call, to) });
}

export function deleteFile(path: unknown): object {
  return Object.freeze({ op: "delete", path: pathOf("deleteFile(path)", path) });
}
