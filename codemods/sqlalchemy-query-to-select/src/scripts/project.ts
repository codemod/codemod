// Resolves which names in each file are mapped classes, declarative bases, sessions, session
// factories or Flask-SQLAlchemy objects, following imports and re-exports across the project.
// Pure functions: the workflow body runs them between its two steps.

export type Kind = "entity" | "base" | "session" | "factory" | "flask";

/** Written in place of a base or a value that comes from SQLAlchemy itself. */
export const MARKERS: Record<string, Kind> = {
  "@base": "base",
  "@session": "session",
  "@factory": "factory",
  "@flask": "flask",
};

export interface ScannedClass {
  readonly name: string;
  /** Bases as written, or `@base` when the class is itself a declarative base. */
  readonly bases: readonly string[];
  /** `__abstract__ = True`: a mixin of the base rather than a mapped class. */
  readonly abstract: boolean;
}

export interface ScannedAssign {
  readonly name: string;
  /** The value as a dotted name, or a marker for a SQLAlchemy call. */
  readonly value: string;
  /** The value is a call of `value` rather than `value` itself. */
  readonly call: boolean;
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
  readonly assigns: readonly ScannedAssign[];
  readonly imports: readonly ScannedImport[];
}

export interface FileNames {
  /** Names in the file with a known kind: its own classes and assignments, and imported ones. */
  names: Record<string, Kind>;
  /** For `import pkg.mod [as m]` and `from pkg import mod`: the names reachable as `m.Name`. */
  modules: Record<string, Record<string, Kind>>;
}

type Target = { symbol: string } | { module: string };

const moduleKey = (path: string) => path.replace(/\.pyi?$/, "").replace(/\/__init__$/, "");

// Flask-SQLAlchemy's `db.Model` and `db.session`.
export const FLASK_MEMBERS: Record<string, Kind> = { Model: "base", session: "session" };

export function resolveProject(files: readonly ScannedFile[]): Record<string, FileNames> {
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

  const defines = (file: ScannedFile, name: string) =>
    file.classes.some((c) => c.name === name) || file.assigns.some((a) => a.name === name);

  const lookup = (key: string, name: string, seen = new Set<string>()): Target | undefined => {
    const id = `${key}#${name}`;
    if (seen.has(id)) return undefined;
    seen.add(id);
    const file = byKey.get(key);
    if (file && defines(file, name)) return { symbol: id };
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
  const kindOfText = (key: string, text: string): Kind | undefined => {
    const direct = kindOfTarget(resolveDotted(key, text));
    if (direct) return direct;
    const dot = text.lastIndexOf(".");
    if (dot < 0) return undefined;
    const member = FLASK_MEMBERS[text.slice(dot + 1)];
    return member && kindOfTarget(resolveDotted(key, text.slice(0, dot))) === "flask"
      ? member
      : undefined;
  };

  let grew = true;
  while (grew) {
    grew = false;
    const set = (id: string, kind: Kind | undefined) => {
      if (kind && kinds.get(id) !== kind) {
        kinds.set(id, kind);
        grew = true;
      }
    };
    for (const [key, file] of byKey) {
      for (const { name, bases, abstract } of file.classes) {
        let kind: Kind | undefined;
        for (const base of bases) {
          if (base === "@base") kind = "base";
          const baseKind = kindOfText(key, base);
          if (baseKind === "base" || baseKind === "entity") kind ??= abstract ? "base" : "entity";
        }
        set(`${key}#${name}`, kind);
      }
      for (const { name, value, call } of file.assigns) {
        let kind: Kind | undefined;
        if (MARKERS[value]) kind = call ? MARKERS[value] : undefined;
        else {
          const target = kindOfText(key, value);
          kind = !call ? target : target === "factory" ? "session" : undefined;
        }
        set(`${key}#${name}`, kind);
      }
    }
  }

  function kindOfTarget(target: Target | undefined): Kind | undefined {
    return target && "symbol" in target ? kinds.get(target.symbol) : undefined;
  }

  const namesIn = (module: string): Record<string, Kind> => {
    const file = byKey.get(module);
    const result: Record<string, Kind> = {};
    const names = [
      ...(file?.classes.map((c) => c.name) ?? []),
      ...(file?.assigns.map((a) => a.name) ?? []),
      ...(file?.imports.map((i) => i.local) ?? []),
    ];
    for (const name of names) {
      const kind = kindOfTarget(lookup(module, name));
      if (kind) result[name] = kind;
    }
    return result;
  };

  const result: Record<string, FileNames> = {};
  for (const [key, file] of byKey) {
    const names: Record<string, Kind> = {};
    const modules: Record<string, Record<string, Kind>> = {};
    const own = [
      ...file.classes.map((c) => c.name),
      ...file.assigns.map((a) => a.name),
      ...file.imports.map((i) => i.local),
    ];
    for (const name of own) {
      const target = lookup(key, name);
      const kind = kindOfTarget(target);
      if (kind) names[name] = kind;
      if (target && "module" in target) {
        const found = namesIn(target.module);
        if (Object.keys(found).length) modules[name] = found;
      }
    }
    // `import pkg.mod` binds `pkg`; code refers to `pkg.mod.Name`.
    for (const { local, module: spec, name: imported } of file.imports) {
      if (imported !== null || local !== spec.split(".")[0] || !spec.includes(".")) continue;
      const module = resolveModule(file, spec);
      const found = module ? namesIn(module) : {};
      if (Object.keys(found).length) modules[spec] = found;
    }
    if (Object.keys(names).length || Object.keys(modules).length)
      result[file.path] = { names, modules };
  }
  return result;
}
