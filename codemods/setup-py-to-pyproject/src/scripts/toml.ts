// Just enough TOML writing for the tables this codemod adds.

export class Inline {
  readonly entries: [string, Toml][];
  constructor(entries: [string, Toml][]) {
    this.entries = entries;
  }
}

export type Toml = string | number | boolean | Toml[] | Inline;

/** An ordered table: `[name]` followed by `key = value` lines. */
export class Table {
  readonly entries: [string, Toml][] = [];
  readonly name: string;
  constructor(name: string) {
    this.name = name;
  }
  set(key: string, value: Toml): this {
    const at = this.entries.findIndex(([k]) => k === key);
    if (at < 0) this.entries.push([key, value]);
    else this.entries[at] = [key, value];
    return this;
  }
  get(key: string): Toml | undefined {
    return this.entries.find(([k]) => k === key)?.[1];
  }
  delete(key: string): void {
    const at = this.entries.findIndex(([k]) => k === key);
    if (at >= 0) this.entries.splice(at, 1);
  }
}

export function key(name: string): string {
  return /^[A-Za-z0-9_-]+$/.test(name) ? name : string(name);
}

/** A dotted table name, quoting the parts that need it: `project.entry-points."flake8.extension"`. */
export function tableName(parts: string[]): string {
  return parts.map(key).join(".");
}

export function string(text: string): string {
  // A literal string reads better when the text has double quotes and nothing to escape.
  const plain = [...text].every(
    (char) => char !== "'" && char !== "\\" && char >= " " && char !== "\u007f",
  );
  if (text.includes('"') && plain) return `'${text}'`;
  return JSON.stringify(text).replaceAll("\u007f", "\\u007F");
}

/** A value; arrays of more than one item take a line each, except inside inline tables. */
export function value(item: Toml, indent = "", inline = false): string {
  if (typeof item === "string") return string(item);
  if (typeof item === "number" || typeof item === "boolean") return String(item);
  if (item instanceof Inline) {
    if (!item.entries.length) return "{}";
    return `{ ${item.entries.map(([k, v]) => `${key(k)} = ${value(v, indent, true)}`).join(", ")} }`;
  }
  if (item.length === 0) return "[]";
  if (inline || (item.length === 1 && !(item[0] instanceof Inline))) {
    return `[${item.map((element) => value(element, indent, true)).join(", ")}]`;
  }
  const inner = `${indent}    `;
  return `[\n${item.map((element) => `${inner}${value(element, inner)},`).join("\n")}\n${indent}]`;
}

export function render(tables: Table[]): string {
  return tables
    .filter((table) => table.entries.length || table.name === "project")
    .map((table) =>
      [`[${table.name}]`, ...table.entries.map(([k, v]) => `${key(k)} = ${value(v)}`)].join("\n"),
    )
    .join("\n\n");
}
