// Resolves which imported names hold a v2 client created in another module of the project.
// Pure functions: the workflow body runs them between its two steps.
import type { Kind } from "./v2.ts";

export interface ScannedImport {
  readonly local: string;
  /** The relative path as written, such as `./dynamodb`. */
  readonly source: string;
  /** `default` for a default import or a whole `require`. */
  readonly name: string;
}

export interface ScannedFile {
  readonly path: string;
  /** Exported names that hold a client, `default` for `module.exports = client`. */
  readonly exports: Readonly<Record<string, Kind>>;
  readonly imports: readonly ScannedImport[];
}

const EXTENSIONS = ["", ".js", ".ts", ".mjs", ".cjs", ".mts", ".cts", ".jsx", ".tsx"];

function join(from: string, source: string): string {
  const parts = from.split("/").slice(0, -1);
  for (const part of source.split("/")) {
    if (part === "..") parts.pop();
    else if (part !== "." && part !== "") parts.push(part);
  }
  return parts.join("/");
}

export function resolveProject(
  files: readonly ScannedFile[],
): Record<string, Record<string, Kind>> {
  const byPath = new Map(files.map((f) => [f.path, f]));
  const resolve = (from: string, source: string): ScannedFile | undefined => {
    const base = join(from, source);
    // TypeScript sources are often imported as `./client.js`.
    const bases = [base, base.replace(/\.[cm]?js$/, "")];
    for (const b of bases) {
      for (const candidate of [
        ...EXTENSIONS.map((e) => b + e),
        ...EXTENSIONS.slice(1).map((e) => `${b}/index${e}`),
      ]) {
        const file = byPath.get(candidate);
        if (file) return file;
      }
    }
    return undefined;
  };

  const result: Record<string, Record<string, Kind>> = {};
  for (const file of files) {
    const known: Record<string, Kind> = {};
    for (const { local, source, name } of file.imports) {
      const kind = resolve(file.path, source)?.exports[name];
      if (kind) known[local] = kind;
    }
    if (Object.keys(known).length) result[file.path] = known;
  }
  return result;
}
