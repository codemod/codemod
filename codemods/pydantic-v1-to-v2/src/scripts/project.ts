// Resolves which names in each file are Pydantic models, following imports and re-exports
// across the project. Pure functions: the workflow body runs them between its two steps.

export const MODEL = "@model";
export const SETTINGS = "@settings";

export type Kind = "model" | "settings";

export interface ScannedClass {
  readonly name: string;
  /** Bases as written, or `MODEL` / `SETTINGS` for pydantic's own. */
  readonly bases: readonly string[];
}

export interface ScannedImport {
  readonly local: string;
  readonly module: string;
  /** Null for `import a.b [as c]`. */
  readonly name: string | null;
}

export interface ScannedFile {
  readonly path: string;
  readonly classes: readonly ScannedClass[];
  readonly imports: readonly ScannedImport[];
}

export interface FileModels {
  /** Names in the file that are models: its own classes and imported ones. */
  names: Record<string, Kind>;
  /** For `import pkg.mod [as m]` and `from pkg import mod`: the models reachable as `m.Name`. */
  modules: Record<string, Record<string, Kind>>;
}

type Target = { symbol: string } | { module: string };

const moduleKey = (path: string) => path.replace(/\.pyi?$/, "").replace(/\/__init__$/, "");

export function resolveProject(files: readonly ScannedFile[]): Record<string, FileModels> {
  const byKey = new Map<string, ScannedFile>();
  for (const file of files) byKey.set(moduleKey(file.path), file);
  const isPackage = (file: ScannedFile) => /(^|\/)__init__\.pyi?$/.test(file.path);

  // Modules and packages, including directories without an `__init__.py`.
  const known = new Set<string>();
  for (const key of byKey.keys()) {
    const parts = key.split("/");
    for (let i = 1; i <= parts.length; i++) known.add(parts.slice(0, i).join("/"));
  }

  const resolveModule = (from: ScannedFile, spec: string): string | undefined => {
    const dots = /^\.*/.exec(spec)![0].length;
    const rest = spec.slice(dots).split(".").filter(Boolean);
    if (dots > 0) {
      const parts = moduleKey(from.path).split("/");
      if (!isPackage(from)) parts.pop();
      for (let i = 1; i < dots; i++) parts.pop();
      const key = [...parts, ...rest].join("/");
      return known.has(key) || key === "" ? key : undefined;
    }
    const suffix = rest.join("/");
    const matches = [...known].filter((k) => k === suffix || k.endsWith(`/${suffix}`));
    // Prefer a module over a same-named directory deeper in the tree; give up when it is ambiguous.
    const modules = matches.filter((k) => byKey.has(k));
    if (modules.length === 1) return modules[0];
    return matches.length === 1 ? matches[0] : undefined;
  };

  const lookup = (key: string, name: string, seen = new Set<string>()): Target | undefined => {
    const id = `${key}#${name}`;
    if (seen.has(id)) return undefined;
    seen.add(id);
    const file = byKey.get(key);
    if (file?.classes.some((cls) => cls.name === name)) return { symbol: id };
    const binding = file?.imports.find((i) => i.local === name);
    if (file && binding) {
      const { module: spec, name: imported } = binding;
      if (imported === null) {
        const module = resolveModule(file, spec.split(".")[0] === name ? name : spec);
        return module ? { module } : undefined;
      }
      const module = resolveModule(file, spec);
      if (!module) return undefined;
      return lookup(module, imported, seen) ?? submodule(module, imported);
    }
    return submodule(key, name);
  };

  const submodule = (key: string, name: string): Target | undefined => {
    const child = key ? `${key}/${name}` : name;
    return known.has(child) ? { module: child } : undefined;
  };

  const resolveDotted = (key: string, text: string): Target | undefined => {
    const [first, ...rest] = text.split(".");
    let target = lookup(key, first!);
    for (const segment of rest) {
      if (!target || !("module" in target)) return undefined;
      target = lookup(target.module, segment);
    }
    return target;
  };

  const kinds = new Map<string, Kind>();
  let grew = true;
  while (grew) {
    grew = false;
    for (const [key, file] of byKey) {
      for (const { name, bases } of file.classes) {
        const id = `${key}#${name}`;
        let kind: Kind | undefined;
        for (const base of bases) {
          const baseKind =
            base === SETTINGS
              ? "settings"
              : base === MODEL
                ? "model"
                : kindOfTarget(resolveDotted(key, base));
          if (baseKind === "settings") kind = "settings";
          else if (baseKind === "model") kind ??= "model";
        }
        if (kind && kinds.get(id) !== kind) {
          kinds.set(id, kind);
          grew = true;
        }
      }
    }
  }

  function kindOfTarget(target: Target | undefined): Kind | undefined {
    return target && "symbol" in target ? kinds.get(target.symbol) : undefined;
  }

  const modelsIn = (module: string): Record<string, Kind> => {
    const file = byKey.get(module);
    const result: Record<string, Kind> = {};
    const names = [
      ...(file?.classes.map((c) => c.name) ?? []),
      ...(file?.imports.map((i) => i.local) ?? []),
    ];
    for (const name of names) {
      const kind = kindOfTarget(lookup(module, name));
      if (kind) result[name] = kind;
    }
    return result;
  };

  const result: Record<string, FileModels> = {};
  for (const [key, file] of byKey) {
    const names: Record<string, Kind> = {};
    const modules: Record<string, Record<string, Kind>> = {};
    for (const name of [...file.classes.map((c) => c.name), ...file.imports.map((i) => i.local)]) {
      const target = lookup(key, name);
      const kind = kindOfTarget(target);
      if (kind) names[name] = kind;
      if (target && "module" in target) {
        const models = modelsIn(target.module);
        if (Object.keys(models).length) modules[name] = models;
      }
    }
    // `import pkg.mod` binds `pkg`; code refers to `pkg.mod.Name`.
    for (const { local, module: spec, name: imported } of file.imports) {
      if (imported !== null || local !== spec.split(".")[0] || !spec.includes(".")) continue;
      const module = resolveModule(file, spec);
      const models = module ? modelsIn(module) : {};
      if (Object.keys(models).length) modules[spec] = models;
    }
    if (Object.keys(names).length || Object.keys(modules).length)
      result[file.path] = { names, modules };
  }
  return result;
}
