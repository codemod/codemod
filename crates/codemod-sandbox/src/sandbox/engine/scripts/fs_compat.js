import { files } from "codemod/files";
import {
  kind,
  directory,
  defer,
  mkdir as validateDirectory,
  write,
  create,
  remove,
} from "codemod-internal:fs-compat-host";
import { Buffer } from "buffer";

const encoding = (options) => (typeof options === "string" ? options : options?.encoding);
const missing = (path) =>
  Object.assign(new Error(`ENOENT: no such file or directory, '${path}'`), { code: "ENOENT" });
const stats = (type) => ({
  isFile: () => type === "file",
  isDirectory: () => type === "directory",
  isSymbolicLink: () => false,
});
export const constants = Object.freeze({ F_OK: 0, R_OK: 4 });
export const { F_OK, R_OK } = constants;
export const existsSync = files.exists;
export function accessSync(path, mode = F_OK) {
  if (mode !== F_OK && mode !== R_OK) throw new Error("Only read access is supported in workflows");
  if (!files.exists(path)) throw missing(path);
}
export function statSync(path, options) {
  const type = kind(path);
  if (type === "missing") {
    if (options?.throwIfNoEntry === false) return undefined;
    throw missing(path);
  }
  return stats(type);
}
export function readFileSync(path, options) {
  if (!files.exists(path)) throw missing(path);
  const text = files.read(path);
  const format = encoding(options);
  if (!format) return Buffer.from(text);
  if (/^utf-?8$/i.test(format)) return text;
  return Buffer.from(text).toString(format);
}
// As 1.x's fs: a write replaces the file's text (or creates it), and
// unlink deletes it, inside the target. The step commits them.
const fsError = (error) => {
  const message = String(error?.message ?? error);
  const code = /^(E[A-Z]+):/.exec(message)?.[1];
  return code ? Object.assign(new Error(message), { code }) : error;
};
export function writeFileSync(path, data, options) {
  const flag = typeof options === "object" ? options?.flag : undefined;
  if (flag && flag !== "w" && flag !== "wx") {
    throw new Error(
      `Workflow fs writes replace or create a file; the '${flag}' flag is not supported`,
    );
  }
  const text = typeof data === "string" ? data : Buffer.from(data).toString("utf8");
  if (flag === "wx") return create(path, text);
  try {
    write(path, text);
  } catch (error) {
    throw fsError(error);
  }
}
export function unlinkSync(path) {
  try {
    remove(path);
  } catch (error) {
    throw fsError(error);
  }
}
export function readdirSync(path, options) {
  return JSON.parse(directory(path)).map(([name, type]) =>
    options?.withFileTypes ? { name, ...stats(type) } : name,
  );
}

export const mkdirSync = validateDirectory;

const asyncCall =
  (fn) =>
  async (...args) => {
    await defer();
    return fn(...args);
  };
export const promises = Object.freeze({
  access: asyncCall(accessSync),
  stat: asyncCall(statSync),
  readFile: asyncCall(readFileSync),
  writeFile: async (...args) => writeFileSync(...args),
  readdir: asyncCall(readdirSync),
  mkdir: asyncCall(mkdirSync),
  unlink: asyncCall(unlinkSync),
  constants,
});
const callbackForm =
  (fn) =>
  (...args) => {
    const last = args.at(-1);
    if (typeof last !== "function") return fn(...args);
    args.pop();
    fn(...args).then(
      (result) => last(null, result),
      (error) => last(error),
    );
  };
export const access = callbackForm(promises.access);
export const stat = callbackForm(promises.stat);
export const readFile = callbackForm(promises.readFile);
export const writeFile = callbackForm(promises.writeFile);
export const readdir = callbackForm(promises.readdir);
export const mkdir = callbackForm(promises.mkdir);
export const unlink = callbackForm(promises.unlink);
export default {
  access,
  accessSync,
  constants,
  F_OK,
  R_OK,
  existsSync,
  stat,
  statSync,
  readFile,
  readFileSync,
  writeFile,
  writeFileSync,
  readdir,
  readdirSync,
  mkdir,
  mkdirSync,
  unlink,
  unlinkSync,
  promises,
};
