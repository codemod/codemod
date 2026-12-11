// What a setup.py expression or a setup.cfg value can be known to hold without running it.

/** A Python dict with string keys, in insertion order. */
export class Dict {
  readonly entries: [string, Value][];
  constructor(entries: [string, Value][]) {
    this.entries = entries;
  }
  get(key: string): Value | undefined {
    return this.entries.find(([k]) => k === key)?.[1];
  }
}

/** A path relative to the project directory (the one holding setup.py). `""` is the directory itself. */
export class PathValue {
  readonly path: string;
  constructor(path: string) {
    this.path = path;
  }
}

/** An open file handle. */
export class OpenFile {
  readonly path: string;
  constructor(path: string) {
    this.path = path;
  }
}

/** The text of one or more files, joined. */
export class FileText {
  readonly paths: string[];
  /** Split into lines, as `install_requires=read("requirements.txt").splitlines()` does. */
  readonly lines: boolean;
  constructor(paths: string[], lines = false) {
    this.paths = paths;
    this.lines = lines;
  }
}

/** Something computed from the text of these files that can't be evaluated here. */
export class Derived {
  readonly paths: string[];
  constructor(paths: string[]) {
    this.paths = paths;
  }
}

/** A dict filled by `exec(open(path).read(), about)`: the module's top-level names. */
export class ModuleDict {
  readonly path: string;
  constructor(path: string) {
    this.path = path;
  }
}

/** A top-level name read from a project module, with its literal value when it has one. */
export class ModuleName {
  readonly path: string;
  readonly name: string;
  readonly value: Value | undefined;
  constructor(path: string, name: string, value: Value | undefined) {
    this.path = path;
    this.name = name;
    this.value = value;
  }
}

/** `version = attr: pkg.__version__` from setup.cfg. */
export class Attr {
  readonly attr: string;
  constructor(attr: string) {
    this.attr = attr;
  }
}

/** `find_packages(...)` or `find_namespace_packages(...)`. */
export class Find {
  readonly where: string | undefined;
  readonly include: string[] | undefined;
  readonly exclude: string[] | undefined;
  readonly namespaces: boolean;
  constructor(
    where: string | undefined,
    include: string[] | undefined,
    exclude: string[] | undefined,
    namespaces: boolean,
  ) {
    this.where = where;
    this.include = include;
    this.exclude = exclude;
    this.namespaces = namespaces;
  }
}

export type Value =
  | string
  | number
  | boolean
  | null
  | Value[]
  | Dict
  | PathValue
  | OpenFile
  | FileText
  | Derived
  | ModuleDict
  | ModuleName
  | Attr
  | Find;

/** A plain string, or a module name whose literal value is one. */
export function stringOf(value: Value | undefined): string | undefined {
  if (typeof value === "string") return value;
  if (value instanceof ModuleName && typeof value.value === "string") return value.value;
  return undefined;
}

/** A list or tuple of strings. */
export function stringsOf(value: Value | undefined): string[] | undefined {
  const plain = value instanceof ModuleName ? value.value : value;
  if (!Array.isArray(plain)) return undefined;
  const out: string[] = [];
  for (const item of plain) {
    if (typeof item !== "string") return undefined;
    out.push(item);
  }
  return out;
}
