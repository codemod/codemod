// What `fs_compat.js`, the `fs` of 1.x transforms in a step, stands on.

import { host } from "codemod-internal:engine";
import { text } from "codemod-internal:arguments";

export const kind = (path: unknown): string => host("files.kind", text(path));
/** `[name, kind]` of each entry, as JSON. */
export const directory = (path: unknown): string =>
  JSON.stringify(host("files.entries", text(path)));
export const mkdir = (path: unknown): void => host("files.mkdir", text(path));
export const write = (path: unknown, content: unknown): void =>
  host("files.write", text(path), text(content));
export const create = (path: unknown, content: unknown): void =>
  host("files.create", text(path), text(content));
export const remove = (path: unknown): void => host("files.remove", text(path));
export const defer = async (): Promise<void> => {};
