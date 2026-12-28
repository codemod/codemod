// The `fs` of a transform that was not given the `fs` capability, and of
// every dry run: `target_fs.Curated` decides what it sees and may write.

import { host } from "codemod-internal:engine";
import { text } from "codemod-internal:arguments";

type Options = { encoding?: unknown; recursive?: unknown; withFileTypes?: unknown };
const option = (options: unknown, name: keyof Options): unknown =>
  typeof options === "object" && options !== null ? (options as Options)[name] : undefined;

function encodingOf(options: unknown): string | null {
  const encoding = typeof options === "string" ? options : option(options, "encoding");
  return typeof encoding === "string" ? encoding : null;
}

const never = () => false;

export function readFileSync(path: unknown, options?: unknown): string | Uint8Array {
  if (encodingOf(options) !== null) return host("fs.text", text(path));
  // Bytes come as text with a character for each.
  const bytes: string = host("fs.bytes", text(path));
  return Uint8Array.from(bytes, (byte) => byte.charCodeAt(0));
}
export function writeFileSync(path: unknown, data: unknown, _options?: unknown): void {
  host("fs.write", text(path), text(data));
}
export function existsSync(path: unknown): boolean {
  return host("fs.exists", text(path));
}
export function accessSync(path: unknown, _mode?: unknown): void {
  host("fs.access", text(path));
}
export function readdirSync(path: unknown, options?: unknown): unknown[] {
  if (option(options, "withFileTypes") !== true) return host("fs.list", text(path)).names;
  const listed = host("fs.kinds", text(path));
  return listed.names.map((name: string, i: number) => ({
    name,
    parentPath: listed.path,
    path: listed.path,
    isFile: () => !listed.directories[i],
    isDirectory: () => listed.directories[i],
    isBlockDevice: never,
    isCharacterDevice: never,
    isSymbolicLink: never,
    isFIFO: never,
    isSocket: never,
  }));
}
export function mkdirSync(path: unknown, options?: unknown): void {
  host("fs.mkdir", text(path), option(options, "recursive") === true);
}
export function statSync(path: unknown): object {
  const { size, directory } = host("fs.stat", text(path));
  return { size, isFile: () => !directory, isDirectory: () => directory };
}
export function unlinkSync(path: unknown): void {
  host("fs.unlink", text(path));
}

export const promises = {
  readFile: async (path: unknown, options?: unknown) => readFileSync(path, options),
  writeFile: async (path: unknown, data: unknown, options?: unknown) =>
    writeFileSync(path, data, options),
  readdir: async (path: unknown, options?: unknown) => readdirSync(path, options),
  mkdir: async (path: unknown, options?: unknown) => mkdirSync(path, options),
  stat: async (path: unknown) => statSync(path),
  unlink: async (path: unknown) => unlinkSync(path),
};

export default {
  readFileSync,
  writeFileSync,
  existsSync,
  accessSync,
  readdirSync,
  mkdirSync,
  statSync,
  unlinkSync,
  promises,
};
