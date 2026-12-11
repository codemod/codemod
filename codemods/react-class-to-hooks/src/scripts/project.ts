// Resolves which class components a parent renders with a `ref`, across the project's files.
// Pure functions: the workflow body runs them between its two steps.

export interface ScannedImport {
  readonly local: string;
  /** As written, such as `./Modal` or `reactstrap`. */
  readonly source: string;
  /** `default` for a default import. */
  readonly name: string;
}

export interface ScannedFile {
  readonly path: string;
  /** Capitalized JSX tags given a `ref` in this file. */
  readonly refTags: readonly string[];
  /** Imports of those tags. */
  readonly imports: readonly ScannedImport[];
  /** Exported name → local name, for classes and names exported by this file. */
  readonly exports: Readonly<Record<string, string>>;
}

const EXTENSIONS = ["", ".js", ".jsx", ".ts", ".tsx", ".mjs", ".cjs", ".mts", ".cts"];

function join(from: string, source: string): string {
  const parts = from.split("/").slice(0, -1);
  for (const part of source.split("/")) {
    if (part === "..") parts.pop();
    else if (part !== "." && part !== "") parts.push(part);
  }
  return parts.join("/");
}

/** For each file, the local class names that some parent renders with a `ref`. */
export function resolveRefTargets(files: readonly ScannedFile[]): Record<string, string[]> {
  const byPath = new Map(files.map((f) => [f.path, f]));
  const resolve = (from: string, source: string): ScannedFile | undefined => {
    const base = join(from, source);
    for (const b of [base, base.replace(/\.[cm]?js$/, "")])
      for (const candidate of [
        ...EXTENSIONS.map((e) => b + e),
        ...EXTENSIONS.slice(1).map((e) => `${b}/index${e}`),
      ]) {
        const file = byPath.get(candidate);
        if (file) return file;
      }
    return undefined;
  };
  const targets: Record<string, Set<string>> = {};
  const mark = (path: string, name: string) => (targets[path] ??= new Set()).add(name);
  // A tag imported from a package or a path alias: any class of that name may be it.
  const byName = new Set<string>();
  for (const file of files) {
    const imported = new Set(file.imports.map((i) => i.local));
    for (const tag of file.refTags) if (!imported.has(tag)) mark(file.path, tag);
    for (const { local, source, name } of file.imports) {
      const target = source.startsWith(".") ? resolve(file.path, source) : undefined;
      if (target) {
        const exported = target.exports[name];
        if (exported) mark(target.path, exported);
      } else byName.add(name === "default" ? local : name);
    }
  }
  for (const file of files)
    for (const [exportName, local] of Object.entries(file.exports))
      if (byName.has(exportName) || byName.has(local)) mark(file.path, local);
  return Object.fromEntries(Object.entries(targets).map(([path, names]) => [path, [...names]]));
}
