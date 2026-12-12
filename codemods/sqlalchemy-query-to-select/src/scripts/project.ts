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
  /** Sets `query_class`, which Flask-SQLAlchemy's `Model.query` uses. */
  readonly customQuery?: boolean;
  /** Has a relationship with `lazy="joined"`, which needs `.unique()` on `select()` results. */
  readonly joinedEager?: boolean;
  /** Classes, by name, that a `backref(..., lazy="joined")` here gives such a relationship. */
  readonly joinedBackrefs?: readonly string[];
}

export interface ScannedAssign {
  readonly name: string;
  /** The value as a dotted name, or a marker for a SQLAlchemy call. */
  readonly value: string;
  /** The value is a call of `value` rather than `value` itself. */
  readonly call: boolean;
  /** `SQLAlchemy(query_class=...)`. */
  readonly customQuery?: boolean;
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
  /** Flask-SQLAlchemy objects and their models, when the file can see any. */
  flask?: FlaskNames;
  /** Mapped classes, as the file names them, with a relationship loaded by a join. */
  joinedEager?: string[];
}

export interface FlaskNames {
  /**
   * Models and `SQLAlchemy()` objects as the file names them (`User`, `models.User`, `db`), with
   * the `SQLAlchemy()` object each belongs to, as an id that is the same across files.
   */
  owners: Record<string, string>;
  /** Names of models whose `Model.query` uses a custom `query_class`. */
  custom: string[];
  /** For each `from <module> import ...` in the file: the `SQLAlchemy()` objects it could import. */
  exports: Record<string, Record<string, string>>;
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
    // `import csv` can't mean `pkg/utils/csv.py`: the part before the match must not be a package.
    const matches = [...known].filter(
      (k) =>
        k === suffix || (k.endsWith(`/${suffix}`) && !byKey.has(k.slice(0, -suffix.length - 1))),
    );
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

  // The `SQLAlchemy()` object each model, `db.Model` alias and `SQLAlchemy()` alias belongs to.
  const owners = new Map<string, string>();
  const custom = new Set<string>();
  const symbolOf = (key: string, text: string) => {
    const target = resolveDotted(key, text);
    return target && "symbol" in target ? target.symbol : undefined;
  };
  /** The symbols whose owner `text` shares: itself, or the object of `db.Model`. */
  const ownedBy = (key: string, text: string): string[] => {
    const own = symbolOf(key, text);
    const dot = text.lastIndexOf(".");
    const head =
      dot > 0 && text.slice(dot + 1) === "Model" ? symbolOf(key, text.slice(0, dot)) : undefined;
    return [own, head && kinds.get(head) === "flask" ? head : undefined].filter(
      (id): id is string => !!id,
    );
  };

  // Mapped classes that load a relationship with a join, by symbol.
  const joined = new Set<string>();
  const backrefTargets = new Set(
    files.flatMap((f) => f.classes.flatMap((c) => c.joinedBackrefs ?? [])),
  );

  let grew = true;
  while (grew) {
    grew = false;
    const set = (id: string, kind: Kind | undefined) => {
      if (kind && kinds.get(id) !== kind) {
        kinds.set(id, kind);
        grew = true;
      }
    };
    const setOwner = (id: string, from: readonly string[], customQuery = false) => {
      const owner = from.map((f) => owners.get(f)).find(Boolean);
      if (owner && owners.get(id) !== owner) {
        owners.set(id, owner);
        grew = true;
      }
      if ((customQuery || from.some((f) => custom.has(f))) && !custom.has(id)) {
        custom.add(id);
        grew = true;
      }
    };
    for (const [key, file] of byKey) {
      for (const { name, bases, abstract, customQuery, joinedEager } of file.classes) {
        const eager =
          joinedEager ||
          backrefTargets.has(name) ||
          bases.some((b) => joined.has(symbolOf(key, b) ?? ""));
        if (eager && !joined.has(`${key}#${name}`)) {
          joined.add(`${key}#${name}`);
          grew = true;
        }
        setOwner(
          `${key}#${name}`,
          bases.flatMap((b) => ownedBy(key, b)),
          customQuery,
        );
        let kind: Kind | undefined;
        for (const base of bases) {
          if (base === "@base") kind = "base";
          const baseKind = kindOfText(key, base);
          if (baseKind === "base" || baseKind === "entity") kind ??= abstract ? "base" : "entity";
        }
        set(`${key}#${name}`, kind);
      }
      for (const { name, value, call, customQuery } of file.assigns) {
        const id = `${key}#${name}`;
        if (value === "@flask" && call) {
          if (!owners.has(id)) {
            owners.set(id, id);
            grew = true;
          }
          setOwner(id, [id], customQuery);
        } else if (!call) setOwner(id, ownedBy(key, value));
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

  /** Each name the file can use for a model or `SQLAlchemy()` object, and its owner. */
  const flaskNames = (
    key: string,
    file: ScannedFile,
    modules: Record<string, Record<string, Kind>>,
  ) => {
    const owned: Record<string, string> = {};
    const customNames: string[] = [];
    const note = (text: string, symbol: string | undefined) => {
      const owner = symbol && owners.get(symbol);
      if (!owner) return;
      owned[text] = owner;
      if (custom.has(symbol)) customNames.push(text);
    };
    const own = [
      ...file.classes.map((c) => c.name),
      ...file.assigns.map((a) => a.name),
      ...file.imports.map((i) => i.local),
    ];
    for (const name of own) note(name, symbolOf(key, name));
    for (const [module, found] of Object.entries(modules))
      for (const name of Object.keys(found))
        note(`${module}.${name}`, symbolOf(key, `${module}.${name}`));
    const exports: Record<string, Record<string, string>> = {};
    for (const { module: spec, name: imported } of file.imports) {
      if (imported === null) continue;
      const module = resolveModule(file, spec);
      const source = module === undefined ? undefined : byKey.get(module);
      if (!source || module === undefined) continue;
      const names = [...source.assigns.map((a) => a.name), ...source.imports.map((i) => i.local)];
      for (const name of names) {
        const target = lookup(module, name);
        const symbol = target && "symbol" in target ? target.symbol : undefined;
        if (!symbol || kinds.get(symbol) !== "flask" || !owners.has(symbol)) continue;
        (exports[spec] ??= {})[name] = owners.get(symbol)!;
      }
    }
    if (!Object.keys(owned).length && !Object.keys(exports).length) return undefined;
    return { owners: owned, custom: customNames, exports };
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
    const joinedEager = [
      ...Object.keys(names).filter((n) => joined.has(symbolOf(key, n) ?? "")),
      ...Object.entries(modules).flatMap(([module, found]) =>
        Object.keys(found)
          .map((n) => `${module}.${n}`)
          .filter((n) => joined.has(symbolOf(key, n) ?? "")),
      ),
    ];
    const flask = flaskNames(key, file, modules);
    if (!flask && !Object.keys(names).length && !Object.keys(modules).length) continue;
    result[file.path] = {
      names,
      modules,
      ...(flask && { flask }),
      ...(joinedEager.length && { joinedEager }),
    };
  }
  return result;
}
