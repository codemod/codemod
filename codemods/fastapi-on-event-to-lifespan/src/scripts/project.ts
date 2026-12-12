// Finds apps that get event handlers from another module. Pure functions: the workflow body runs
// them between its two steps.

export interface ForeignRegistration {
  /** The module the receiver is imported from, as written (`app.main`, `.main`). */
  readonly module: string;
  /** The receiver's name in that module. */
  readonly name: string;
  readonly line: number;
}

export interface ScannedFile {
  readonly path: string;
  /** Names bound to `FastAPI(...)` / `Starlette(...)` at module level. */
  readonly apps: readonly string[];
  readonly foreign: readonly ForeignRegistration[];
}

export interface ProjectInfo {
  /** App names in this file that another module registers handlers on, with those modules. */
  registeredElsewhere: Record<string, string[]>;
  /** Lines in this file that register a handler on an app defined in another module. */
  onOtherApps: Record<number, string>;
}

const moduleKey = (path: string) => path.replace(/\.pyi?$/, "").replace(/\/__init__$/, "");

export function resolveProject(files: readonly ScannedFile[]): Record<string, ProjectInfo> {
  const byKey = new Map<string, ScannedFile>();
  for (const file of files) byKey.set(moduleKey(file.path), file);
  const isPackage = (file: ScannedFile) => /(^|\/)__init__\.pyi?$/.test(file.path);

  const resolve = (from: ScannedFile, spec: string): ScannedFile | undefined => {
    const dots = /^\.*/.exec(spec)![0].length;
    const rest = spec.slice(dots).split(".").filter(Boolean);
    if (dots > 0) {
      const parts = moduleKey(from.path).split("/");
      if (!isPackage(from)) parts.pop();
      for (let i = 1; i < dots; i++) parts.pop();
      return byKey.get([...parts, ...rest].join("/"));
    }
    // Absolute imports may be rooted anywhere above the target (`src/` layouts, nested apps).
    const suffix = rest.join("/");
    const matches = [...byKey.keys()].filter((k) => k === suffix || k.endsWith(`/${suffix}`));
    return matches.length === 1 ? byKey.get(matches[0]!) : undefined;
  };

  const info: Record<string, ProjectInfo> = {};
  const entry = (path: string) => (info[path] ??= { registeredElsewhere: {}, onOtherApps: {} });
  for (const file of files) {
    for (const registration of file.foreign) {
      const target = resolve(file, registration.module);
      if (!target?.apps.includes(registration.name)) continue;
      (entry(target.path).registeredElsewhere[registration.name] ??= []).push(file.path);
      entry(file.path).onOtherApps[registration.line] = target.path;
    }
  }
  return info;
}
