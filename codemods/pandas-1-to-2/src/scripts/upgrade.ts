import { parse } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";
import type { FileCallback, WorkflowFile } from "codemod/workflow";
import { FRAME_ATTRIBUTES } from "./frame-attributes.ts";
import {
  fieldOf,
  fieldsOf,
  isFrameLike,
  Kinds,
  type Node,
  pandasNames,
  pandasRef,
} from "./kinds.ts";

export interface Change {
  rule: string;
  line: number;
  /** Why the code was left as it is, for a person to finish. */
  skipped?: string;
}

export interface Options {
  /** What to do with `.iteritems()` on a receiver that isn't known to be a DataFrame or Series. */
  unknownIteritems?: "report" | "rewrite";
}

interface Planned {
  start: number;
  end: number;
  text: string;
  changes: Change[];
  /** Imports the new text relies on, added only if the edit is kept. */
  needs?: Need[];
}

type Need = { pandas: string } | { numpy: true } | { datetime: true };

interface Context {
  file: WorkflowFile;
  root: Node;
  kinds: Kinds;
  options: Options;
  planned: Planned[];
  flags: Change[];
}

const line = (node: Node) => node.range().start.line + 1;
const named = (node: Node | null | undefined) =>
  (node?.children() ?? []).filter((c) => c.isNamed() && !c.is("comment"));

const replaceNode = (node: Node, text: string, changes: Change[], needs?: Need[]): Planned => ({
  start: node.range().start.index,
  end: node.range().end.index,
  text,
  changes,
  needs,
});

function flag(ctx: Context, rule: string, node: Node, skipped: string) {
  ctx.flags.push({ rule, line: line(node), skipped });
}

interface Arguments {
  all: Node[];
  positional: Node[];
  keywords: Map<string, Node>;
  splat: boolean;
}

function argumentsOf(call: Node): Arguments {
  const all = named(fieldOf(call, "arguments"));
  const keywords = new Map<string, Node>();
  const positional: Node[] = [];
  let splat = false;
  for (const arg of all) {
    if (arg.is("keyword_argument")) keywords.set(fieldOf(arg, "name")?.text() ?? "", arg);
    else if (arg.is("list_splat") || arg.is("dictionary_splat")) splat = true;
    else positional.push(arg);
  }
  return { all, positional, keywords, splat };
}

const valueText = (keyword: Node) => fieldOf(keyword, "value")?.text() ?? "";

/** The call's text with one argument removed, keeping the layout of the rest. */
function withoutArgument(call: Node, arg: Node): string {
  const all = argumentsOf(call).all;
  const index = all.findIndex((a) => a.equals(arg));
  const base = call.range().start.index;
  const next = all[index + 1];
  const previous = all[index - 1];
  const [from, to] = next
    ? [arg.range().start.index, next.range().start.index]
    : previous
      ? [previous.range().end.index, arg.range().end.index]
      : [arg.range().start.index, arg.range().end.index];
  const text = call.text();
  return text.slice(0, from - base) + text.slice(to - base);
}

function hasComments(node: Node) {
  return node.findAll({ rule: { kind: "comment" } }).length > 0;
}

/** The indentation of the line `node` starts on. */
function indentOf(ctx: Context, node: Node): string {
  const text = ctx.root.text();
  const start = text.lastIndexOf("\n", node.range().start.index - 1) + 1;
  return /^[ \t]*/.exec(text.slice(start))?.[0] ?? "";
}

// ---- string literals ----

const ESCAPES: Record<string, string> = {
  n: "\n",
  t: "\t",
  r: "\r",
  "\\": "\\",
  "'": "'",
  '"': '"',
  a: "\x07",
  b: "\b",
  f: "\f",
  v: "\v",
  "0": "\0",
  "\n": "",
};

/** The value of a plain string literal, or undefined for f-strings, bytes and anything else. */
export function stringValue(node: Node | null | undefined): string | undefined {
  if (!node) return undefined;
  if (node.is("concatenated_string")) {
    const parts = named(node).map(stringValue);
    return parts.every((p) => p !== undefined) ? parts.join("") : undefined;
  }
  if (!node.is("string")) return undefined;
  const start =
    node
      .children()
      .find((c) => c.is("string_start"))
      ?.text() ?? "";
  const prefix = start.replace(/['"]/g, "").toLowerCase();
  if (/[fb]/.test(prefix)) return undefined;
  const quote = start.slice(prefix.length);
  const body = node.text().slice(start.length, node.text().length - quote.length);
  if (prefix.includes("r")) return body;
  return body.replace(/\\(x[0-9a-fA-F]{2}|u[0-9a-fA-F]{4}|.|\n)/g, (all, c: string) => {
    if (c.length > 1) return String.fromCharCode(parseInt(c.slice(1), 16));
    return ESCAPES[c] ?? all;
  });
}

const isString = (node: Node) =>
  node.is("string") || node.is("concatenated_string") || node.is("string_content");

// ---- imports ----

interface Imports {
  pandas: Set<string>;
  numpy: boolean;
  datetime: boolean;
}

function pandasName(ctx: Context, name: string): { text: string; need?: Need } | undefined {
  const { names } = ctx.kinds;
  const module = names.modules.find((m) => m !== "pandas") ?? names.modules[0];
  if (module) return { text: `${module}.${name}` };
  for (const [local, imported] of names.names) if (imported === name) return { text: local };
  const from = names.statements.find((s) => s.is("import_from_statement"));
  if (!from || !ctx.kinds.isFree(name)) return undefined;
  return { text: name, need: { pandas: name } };
}

function numpyName(ctx: Context): { text: string; need?: Need } | undefined {
  const numpy = ctx.kinds.names.numpy;
  if (numpy) return { text: numpy };
  if (!ctx.kinds.isFree("np")) return undefined;
  return { text: "np", need: { numpy: true } };
}

function datetimeName(ctx: Context): { text: string; need?: Need } | undefined {
  for (const statement of ctx.root.findAll({ rule: { kind: "import_statement" } })) {
    for (const item of statement.children()) {
      const module = item.is("aliased_import") ? fieldOf(item, "name")?.text() : item.text();
      if (module !== "datetime") continue;
      const alias = item.is("aliased_import") ? fieldOf(item, "alias")?.text() : "datetime";
      return { text: `${alias}.datetime` };
    }
  }
  for (const statement of ctx.root.findAll({ rule: { kind: "import_from_statement" } })) {
    if (fieldOf(statement, "module_name")?.text() !== "datetime") continue;
    for (const name of fieldsOf(statement, "name")) {
      if (name.is("aliased_import") && fieldOf(name, "name")?.text() === "datetime") {
        return { text: fieldOf(name, "alias")?.text() ?? "datetime" };
      }
      if (name.text() === "datetime") return { text: "datetime" };
    }
  }
  if (!ctx.kinds.isFree("datetime")) return undefined;
  return { text: "datetime", need: { datetime: true } };
}

/** isort's default order for names in `from x import a, B, C`: constants, classes, then functions. */
function sortKey(name: string): string {
  const type = name.length > 1 && name === name.toUpperCase() ? 0 : /^[A-Z]/.test(name) ? 1 : 2;
  return `${type}${name.toLowerCase()}`;
}

function importEdits(ctx: Context, imports: Imports): Planned[] {
  const edits: Planned[] = [];
  const topLevel = ctx.root
    .children()
    .filter((c) => c.is("import_statement") || c.is("import_from_statement"))
    .filter((c) => fieldOf(c, "module_name")?.text() !== "__future__");
  if (imports.pandas.size) {
    const from = ctx.kinds.names.statements.find((s) => s.is("import_from_statement"))!;
    const names = fieldsOf(from, "name");
    const existing = names.map((n) =>
      n.is("aliased_import") ? fieldOf(n, "name")!.text() : n.text(),
    );
    const sorted = existing.every((n, i) => i === 0 || sortKey(existing[i - 1]!) <= sortKey(n));
    const second = names[1];
    const separator = second
      ? ctx.root.text().slice(names[0]!.range().end.index, second.range().start.index)
      : ", ";
    for (const name of [...imports.pandas].sort((a, b) => (sortKey(a) < sortKey(b) ? -1 : 1))) {
      const before = sorted
        ? names.find((n, i) => sortKey(existing[i]!) > sortKey(name))
        : undefined;
      if (before) {
        const at = before.range().start.index;
        edits.push({ start: at, end: at, text: `${name}${separator}`, changes: [] });
      } else {
        const at = names[names.length - 1]!.range().end.index;
        edits.push({ start: at, end: at, text: `${separator}${name}`, changes: [] });
      }
    }
  }
  if (imports.numpy) {
    const pandasImport = ctx.kinds.names.statements.find((s) => s.is("import_statement"));
    const anchor = pandasImport ?? ctx.kinds.names.statements[0] ?? topLevel[0];
    if (anchor) {
      const at = anchor.range().start.index;
      edits.push({ start: at, end: at, text: "import numpy as np\n", changes: [] });
    }
  }
  if (imports.datetime) {
    const anchor = topLevel[0];
    if (anchor) {
      const at = anchor.range().start.index;
      edits.push({ start: at, end: at, text: "from datetime import datetime\n", changes: [] });
    }
  }
  return edits;
}

// ---- rules ----

const APPEND_KEYWORDS = ["ignore_index", "verify_integrity", "sort"];

/** `df.append(other)` -> `pd.concat([df, other])`. */
function append(ctx: Context, call: Node) {
  const fn = fieldOf(call, "function");
  if (!fn?.is("attribute") || fieldOf(fn, "attribute")?.text() !== "append") return;
  const receiver = fieldOf(fn, "object")!;
  const kind = ctx.kinds.of(receiver);
  const args = argumentsOf(call);
  const pandasKeywords = APPEND_KEYWORDS.some((k) => args.keywords.has(k));
  if (kind === "Index" || kind === "window") return;
  if (!isFrameLike(kind) && !pandasKeywords) return;
  const rule = "append";

  const otherKeyword = args.keywords.get("other") ?? args.keywords.get("to_append");
  const unexpected = [...args.keywords.keys()].filter(
    (k) => !APPEND_KEYWORDS.includes(k) && k !== "other" && k !== "to_append",
  );
  const maxPositional = kind === "Series" ? 3 : 4;
  if (unexpected.length) {
    // Not pandas' append, which takes no other arguments: another library's DataFrame.
    if (!isFrameLike(kind)) return;
    return flag(ctx, rule, call, "unexpected-arguments");
  }
  if (args.splat || args.positional.length > maxPositional) {
    return flag(ctx, rule, call, "unexpected-arguments");
  }
  const other = otherKeyword ? fieldOf(otherKeyword, "value") : args.positional[0];
  if (!other || (otherKeyword && args.positional.length)) {
    return flag(ctx, rule, call, "unexpected-arguments");
  }
  if (hasComments(fieldOf(call, "arguments")!)) return flag(ctx, rule, call, "comment-inside");

  // The positional flags become keywords, since concat's positions differ.
  const options: string[] = [];
  args.positional.slice(1).forEach((p, i) => options.push(`${APPEND_KEYWORDS[i]}=${p.text()}`));
  for (const keyword of APPEND_KEYWORDS) {
    const given = args.keywords.get(keyword);
    if (given) options.push(given.text());
  }
  const ignoreIndex = args.keywords.has("ignore_index")
    ? valueText(args.keywords.get("ignore_index")!)
    : args.positional[1]?.text();

  const needs: Need[] = [];
  const name = (pandasFn: string) => {
    const found = pandasName(ctx, pandasFn);
    if (found?.need) needs.push(found.need);
    return found?.text;
  };

  let items: string[] | undefined;
  let reason: string | undefined;
  if (other.is("list") || other.is("tuple")) {
    const elements = named(other);
    const kinds = elements.map((e) => ctx.kinds.of(e));
    if (elements.length && elements.every((e) => e.is("dictionary"))) {
      if (kind !== "DataFrame") reason = "unknown-receiver-type";
      else if (ignoreIndex !== "True") reason = "dict-without-ignore-index";
      else {
        const frame = name("DataFrame");
        if (frame) items = [`${frame}(${other.text()})`];
        else reason = "no-pandas-import";
      }
    } else if (elements.length && kinds.every((k) => k === "DataFrame")) {
      items = elements.map((e) => e.text());
    } else if (kind === "Series" && elements.length && kinds.every(isFrameLike)) {
      items = elements.map((e) => e.text());
    } else reason = "unknown-argument";
  } else if (other.is("dictionary")) {
    if (kind !== "DataFrame") reason = "unknown-receiver-type";
    else if (ignoreIndex !== "True") reason = "dict-without-ignore-index";
    else if (!sameDtypesAsAppend(ctx, other)) reason = "dict-row-dtypes";
    else {
      const frame = name("DataFrame");
      if (frame) items = [`${frame}([${other.text()}])`];
      else reason = "no-pandas-import";
    }
  } else {
    const otherKind = ctx.kinds.of(other);
    if (otherKind === "DataFrame") items = [other.text()];
    else if (kind === "Series" && isFrameLike(otherKind)) items = [other.text()];
    else if (otherKind === "Series") reason = "series-row";
    else reason = isFrameLike(kind) ? "unknown-argument" : "unknown-receiver-type";
  }
  if (reason || !items) return flag(ctx, rule, call, reason ?? "unknown-argument");
  const concat = name("concat");
  if (!concat) return flag(ctx, rule, call, "no-pandas-import");

  const list = `[${[receiver.text(), ...items].join(", ")}]`;
  let text: string;
  if (call.text().includes("\n")) {
    const indent = indentOf(ctx, call);
    const inner = `${indent}    `;
    text = `${concat}(\n${[list, ...options].map((p) => `${inner}${p},\n`).join("")}${indent})`;
  } else text = `${concat}(${[list, ...options].join(", ")})`;
  const changes: Change[] = [{ rule, line: line(call) }];
  // An append whose result is dropped did nothing before either; worth a look.
  if (call.parent()?.is("expression_statement")) {
    changes.push({ rule, line: line(call), skipped: "result-discarded" });
  }
  ctx.planned.push(replaceNode(call, text, changes, needs));
}

/**
 * Whether `pd.DataFrame([row])` builds the same row as `append(row)`, which went through
 * `pd.Series(row)`: a Series of only numbers upcasts ints to floats, so a row that mixes
 * ints with floats or None changes dtype. A string, bool or `str()` value keeps the Series as objects.
 */
function sameDtypesAsAppend(ctx: Context, dict: Node): boolean {
  const values = named(dict)
    .filter((p) => p.is("pair"))
    .map((p) => fieldOf(p, "value"));
  if (values.some((v) => !v)) return false;
  const types = values.map((v) => {
    const value = v!.is("unary_operator") ? fieldOf(v, "argument") : v;
    if (!value) return "other";
    if (isString(value) || value.is("true") || value.is("false")) return "object";
    const fn = value.is("call") ? fieldOf(value, "function") : undefined;
    if (fn?.is("identifier") && fn.text() === "str" && ctx.kinds.isUnbound("str")) return "object";
    if (value.is("integer")) return "int";
    if (value.is("float")) return "float";
    return "other";
  });
  if (types.includes("object")) return true;
  return types.length > 0 && types.every((t) => t === types[0] && t !== "other");
}

/** Renames `.iteritems` to `.items`, and `.is_monotonic` to `.is_monotonic_increasing`. */
function renamedAttributes(ctx: Context, attribute: Node) {
  const name = fieldOf(attribute, "attribute");
  const object = fieldOf(attribute, "object");
  if (!name || !object) return;
  if (name.text() === "iteritems") {
    const kind = ctx.kinds.of(object);
    if (kind === "Index" || kind === "window") return;
    if (isFrameLike(kind) || ctx.options.unknownIteritems === "rewrite") {
      ctx.planned.push(replaceNode(name, "items", [{ rule: "iteritems", line: line(name) }]));
    } else flag(ctx, "iteritems", attribute, "unknown-receiver");
  }
  if (name.text() === "is_monotonic") {
    const kind = ctx.kinds.of(object);
    const isIndex =
      kind === "Index" ||
      (object.is("attribute") &&
        /^(index|columns)$/.test(fieldOf(object, "attribute")?.text() ?? ""));
    if (isFrameLike(kind) || isIndex) {
      ctx.planned.push(
        replaceNode(name, "is_monotonic_increasing", [{ rule: "is_monotonic", line: line(name) }]),
      );
    } else flag(ctx, "is_monotonic", attribute, "unknown-receiver");
  }
}

/** `to_csv(line_terminator=...)` -> `to_csv(lineterminator=...)`. */
function lineTerminator(ctx: Context, call: Node) {
  const fn = fieldOf(call, "function");
  if (!fn?.is("attribute") || fieldOf(fn, "attribute")?.text() !== "to_csv") return;
  const args = argumentsOf(call);
  const keyword = args.keywords.get("line_terminator");
  if (!keyword) return;
  const kind = ctx.kinds.of(fieldOf(fn, "object"));
  if (kind === "Index" || kind === "window") return;
  if (args.keywords.has("lineterminator")) {
    return flag(ctx, "line_terminator", call, "both-spellings");
  }
  const name = fieldOf(keyword, "name")!;
  ctx.planned.push(
    replaceNode(name, "lineterminator", [{ rule: "line_terminator", line: line(name) }]),
  );
}

const SQUEEZABLE = new Set(["read_csv", "read_table", "read_fwf", "read_excel"]);

/** `pd.read_csv(..., squeeze=True)` -> `pd.read_csv(...).squeeze("columns")`. */
function squeeze(ctx: Context, call: Node) {
  const ref = pandasRef(fieldOf(call, "function"), ctx.kinds.names);
  if (!ref || !SQUEEZABLE.has(ref)) return;
  const args = argumentsOf(call);
  const keyword = args.keywords.get("squeeze");
  if (!keyword) return;
  const value = fieldOf(keyword, "value");
  const rule = "squeeze";
  if (value?.is("false")) {
    ctx.planned.push(
      replaceNode(call, withoutArgument(call, keyword), [{ rule, line: line(call) }]),
    );
    return;
  }
  if (!value?.is("true")) return flag(ctx, rule, call, "not-a-literal");
  if (args.keywords.has("chunksize") || args.keywords.has("iterator")) {
    return flag(ctx, rule, call, "with-chunks");
  }
  const text = `${withoutArgument(call, keyword)}.squeeze("columns")`;
  ctx.planned.push(replaceNode(call, text, [{ rule, line: line(call) }]));
}

const OLD_INDEXES: Record<string, string> = {
  Int64Index: "int64",
  UInt64Index: "uint64",
  Float64Index: "float64",
};

/** `pd.np`, `pd.datetime` and the numeric index classes, all removed from the namespace. */
function removedNames(ctx: Context, node: Node) {
  const { names } = ctx.kinds;
  if (node.is("identifier")) {
    const imported = names.names.get(node.text());
    const parent = node.parent();
    if (
      imported &&
      imported in OLD_INDEXES &&
      !parent?.is("import_from_statement") &&
      !parent?.is("aliased_import")
    ) {
      flag(ctx, imported, node, "imported-name");
    }
    return;
  }
  if (!node.is("attribute")) return;
  const object = fieldOf(node, "object");
  if (!object?.is("identifier") || !names.modules.includes(object.text())) return;
  const name = fieldOf(node, "attribute")?.text() ?? "";
  if (name === "np") {
    const numpy = numpyName(ctx);
    if (!numpy) return flag(ctx, "pd.np", node, "np-taken");
    ctx.planned.push(
      replaceNode(
        node,
        numpy.text,
        [{ rule: "pd.np", line: line(node) }],
        numpy.need ? [numpy.need] : [],
      ),
    );
    return;
  }
  if (name === "datetime") {
    const datetime = datetimeName(ctx);
    if (!datetime) return flag(ctx, "pd.datetime", node, "datetime-taken");
    ctx.planned.push(
      replaceNode(
        node,
        datetime.text,
        [{ rule: "pd.datetime", line: line(node) }],
        datetime.need ? [datetime.need] : [],
      ),
    );
    return;
  }
  const dtype = OLD_INDEXES[name];
  if (!dtype) return;
  const call = node.parent();
  if (!call?.is("call") || !fieldOf(call, "function")?.equals(node)) {
    const holder = call?.is("tuple") ? call.parent() : call;
    const isinstance = holder?.is("argument_list") ? holder.parent() : undefined;
    const checked =
      isinstance?.is("call") &&
      /^(isinstance|issubclass)$/.test(fieldOf(isinstance, "function")?.text() ?? "");
    return flag(ctx, name, node, checked ? "type-check" : "not-a-call");
  }
  const args = argumentsOf(call);
  if (args.splat) return flag(ctx, name, node, "unexpected-arguments");
  const index = `${object.text()}.Index`;
  const rest = fieldOf(call, "arguments")!.text();
  const hasDtype = args.keywords.has("dtype") || args.positional.length > 1;
  let text: string;
  if (hasDtype) text = `${index}${rest}`;
  else if (args.all.length === 0) text = `${index}(dtype="${dtype}")`;
  else {
    const last = args.all[args.all.length - 1]!;
    const base = fieldOf(call, "arguments")!.range().start.index;
    const at = last.range().end.index - base;
    text = `${index}${rest.slice(0, at)}, dtype="${dtype}"${rest.slice(at)}`;
  }
  ctx.planned.push(replaceNode(call, text, [{ rule: name, line: line(call) }]));
}

const PUBLIC_TESTING = new Set([
  "assert_frame_equal",
  "assert_series_equal",
  "assert_index_equal",
  "assert_extension_array_equal",
]);

/** `pandas.util.testing` -> `pandas.testing`, when only its public assertions are used. */
function utilTesting(ctx: Context) {
  const rule = "pandas.util.testing";
  for (const statement of ctx.root.findAll({ rule: { kind: "import_statement" } })) {
    for (const item of statement.children()) {
      const dotted = item.is("aliased_import") ? fieldOf(item, "name") : item;
      if (dotted?.text() !== "pandas.util.testing") continue;
      const alias = item.is("aliased_import") ? fieldOf(item, "alias")?.text() : undefined;
      if (!alias) {
        flag(ctx, rule, statement, "imported-without-alias");
        continue;
      }
      const used = ctx.root
        .findAll({ rule: { kind: "attribute" } })
        .filter((a) => fieldOf(a, "object")?.text() === alias)
        .map((a) => fieldOf(a, "attribute")?.text() ?? "");
      if (used.every((u) => PUBLIC_TESTING.has(u))) {
        ctx.planned.push(replaceNode(dotted, "pandas.testing", [{ rule, line: line(dotted) }]));
      } else flag(ctx, rule, statement, "private-helpers");
    }
  }
  for (const statement of ctx.root.findAll({ rule: { kind: "import_from_statement" } })) {
    const module = fieldOf(statement, "module_name");
    if (module?.text() !== "pandas.util.testing") continue;
    const imported = fieldsOf(statement, "name").map((n) =>
      n.is("aliased_import") ? fieldOf(n, "name")?.text() : n.text(),
    );
    if (imported.every((n) => n && PUBLIC_TESTING.has(n))) {
      ctx.planned.push(replaceNode(module, "pandas.testing", [{ rule, line: line(module) }]));
    } else flag(ctx, rule, statement, "private-helpers");
  }
  for (const attribute of ctx.root.findAll({ rule: { kind: "attribute" } })) {
    // pd.util.testing.assert_frame_equal
    const testing = fieldOf(attribute, "object");
    if (!testing?.is("attribute") || fieldOf(testing, "attribute")?.text() !== "testing") continue;
    const util = fieldOf(testing, "object");
    if (!util?.is("attribute") || fieldOf(util, "attribute")?.text() !== "util") continue;
    const module = fieldOf(util, "object");
    if (!module?.is("identifier") || !ctx.kinds.names.modules.includes(module.text())) continue;
    if (PUBLIC_TESTING.has(fieldOf(attribute, "attribute")?.text() ?? "")) {
      ctx.planned.push(
        replaceNode(testing, `${module.text()}.testing`, [{ rule, line: line(testing) }]),
      );
    } else flag(ctx, rule, attribute, "private-helpers");
  }
}

const REGEX_CHARACTERS = /[.+*|^$?[\](){}\\]/;

/**
 * `.str.replace` treated a pattern as a regular expression by default before 2.0, and as
 * plain text since. Adds `regex=True` where that changes the result.
 */
function strReplace(ctx: Context, call: Node) {
  const fn = fieldOf(call, "function");
  if (!fn?.is("attribute") || fieldOf(fn, "attribute")?.text() !== "replace") return;
  const accessor = fieldOf(fn, "object");
  if (!accessor?.is("attribute") || fieldOf(accessor, "attribute")?.text() !== "str") return;
  const kind = ctx.kinds.of(fieldOf(accessor, "object"));
  if (kind === "window") return;
  const args = argumentsOf(call);
  const rule = "str.replace";
  if (args.keywords.has("regex") || args.positional.length >= 6) return;
  if (args.splat) return flag(ctx, rule, call, "unexpected-arguments");
  const pattern = args.keywords.has("pat")
    ? fieldOf(args.keywords.get("pat")!, "value")
    : args.positional[0];
  const replacement = args.keywords.has("repl")
    ? fieldOf(args.keywords.get("repl")!, "value")
    : args.positional[1];
  if (!pattern || !replacement) return;
  const callableReplacement =
    replacement.is("lambda") ||
    (replacement.is("identifier") && !!ctx.kinds.functionFor(replacement));
  const compiled =
    pattern.is("call") && /^(re\.)?compile$/.test(fieldOf(pattern, "function")?.text() ?? "");
  const value = stringValue(pattern);
  let needsRegex = compiled;
  if (value !== undefined && value.length === 1) {
    // One character was always plain text before 2.0, even with regex=True.
    if (callableReplacement) return flag(ctx, rule, call, "one-character-pattern");
    return;
  }
  if (callableReplacement) needsRegex = true;
  if (value !== undefined) {
    const replacementValue = stringValue(replacement);
    if (REGEX_CHARACTERS.test(value)) needsRegex = true;
    // re.sub reads backslashes in the replacement too.
    if (replacementValue?.includes("\\")) needsRegex = true;
  } else if (!needsRegex) {
    return flag(ctx, rule, call, "pattern-not-a-literal");
  }
  if (!needsRegex) return;
  const last = args.all[args.all.length - 1]!;
  const at = last.range().end.index;
  ctx.planned.push({
    start: at,
    end: at,
    text: ", regex=True",
    changes: [{ rule, line: line(call) }],
  });
}

const LEVEL_METHODS = new Set([
  "sum",
  "prod",
  "product",
  "mean",
  "median",
  "min",
  "max",
  "std",
  "var",
  "sem",
  "any",
  "all",
]);
const LEVEL_REMOVED = new Set(["count", "skew", "kurt", "kurtosis", "mad"]);

/** `df.sum(level=0)` -> `df.groupby(level=0, sort=False).sum()`. */
function levelReduction(ctx: Context, call: Node) {
  const fn = fieldOf(call, "function");
  if (!fn?.is("attribute")) return;
  const method = fieldOf(fn, "attribute")?.text() ?? "";
  if (!LEVEL_METHODS.has(method) && !LEVEL_REMOVED.has(method)) return;
  const args = argumentsOf(call);
  const level = args.keywords.get("level");
  if (!level) return;
  const receiver = fieldOf(fn, "object")!;
  const kind = ctx.kinds.of(receiver);
  if (kind === "Index" || kind === "window") return;
  const rule = "level";
  if (LEVEL_REMOVED.has(method)) return flag(ctx, rule, call, `no-groupby-${method}`);
  if (args.positional.length || args.splat) return flag(ctx, rule, call, "unexpected-arguments");
  const axis = args.keywords.get("axis");
  if (axis && !/^(0|['"]index['"])$/.test(valueText(axis))) return flag(ctx, rule, call, "axis");
  const skipna = args.keywords.get("skipna");
  if (skipna && valueText(skipna) !== "True") return flag(ctx, rule, call, "skipna");
  if (hasComments(call)) return flag(ctx, rule, call, "comment-inside");
  const rest = [...args.keywords]
    .filter(([k]) => !["level", "axis", "skipna"].includes(k))
    .map(([, v]) => v.text());
  const name = method === "product" ? "prod" : method;
  const text = `${receiver.text()}.groupby(${level.text()}, sort=False).${name}(${rest.join(", ")})`;
  ctx.planned.push(replaceNode(call, text, [{ rule, line: line(call) }]));
}

/** `DataFrame.mad` and `DataFrame.lookup` are gone with no one-line equivalent. */
function removedMethods(ctx: Context, call: Node) {
  const fn = fieldOf(call, "function");
  if (!fn?.is("attribute")) return;
  const method = fieldOf(fn, "attribute")?.text() ?? "";
  if (method !== "mad" && method !== "lookup") return;
  if (method === "mad" && argumentsOf(call).keywords.has("level")) return;
  if (!isFrameLike(ctx.kinds.of(fieldOf(fn, "object")))) return;
  flag(ctx, method, call, "removed");
}

// Methods whose inplace=True keeps the shape, so assigning the result back is the same edit.
const VALUE_METHODS = new Set([
  "fillna",
  "replace",
  "clip",
  "where",
  "mask",
  "interpolate",
  "ffill",
  "bfill",
  "pad",
  "backfill",
]);
const INPLACE_METHODS = new Set([
  ...VALUE_METHODS,
  "drop",
  "dropna",
  "drop_duplicates",
  "sort_values",
  "sort_index",
  "rename",
  "reset_index",
  "set_index",
  "astype",
  "update",
]);

/**
 * `df["a"].fillna(0, inplace=True)` changes a column through a temporary Series. Under
 * Copy-on-Write (opt-in in 2.x, the default in 3.0) that no longer reaches `df`.
 */
function chainedInplace(ctx: Context, call: Node) {
  const fn = fieldOf(call, "function");
  if (!fn?.is("attribute")) return;
  const method = fieldOf(fn, "attribute")?.text() ?? "";
  if (!INPLACE_METHODS.has(method)) return;
  const args = argumentsOf(call);
  const inplace = args.keywords.get("inplace");
  if (!inplace || valueText(inplace) !== "True") return;
  const target = fieldOf(fn, "object")!;
  const rule = "inplace";

  if (target.is("attribute")) {
    const owner = fieldOf(target, "object");
    const column = fieldOf(target, "attribute")?.text() ?? "";
    if (ctx.kinds.of(owner) === "DataFrame" && !FRAME_ATTRIBUTES.has(column)) {
      flag(ctx, rule, call, "attribute-column");
    }
    return;
  }
  if (!target.is("subscript")) return;
  const base = fieldOf(target, "value")!;
  if (
    base.is("attribute") &&
    /^(loc|iloc|at|iat)$/.test(fieldOf(base, "attribute")?.text() ?? "")
  ) {
    if (ctx.kinds.of(fieldOf(base, "object")) !== "Index") flag(ctx, rule, call, "chained-indexer");
    return;
  }
  const baseKind = ctx.kinds.of(base);
  if (baseKind === "unknown" || baseKind === "none" || baseKind === "Index") return;
  if (baseKind === "window") return;
  const keys = fieldsOf(target, "subscript");
  const key = keys.length === 1 ? keys[0] : undefined;
  if (baseKind !== "DataFrame" || !key || stringValue(key) === undefined) {
    return flag(ctx, rule, call, "chained-subscript");
  }
  if (!VALUE_METHODS.has(method)) return flag(ctx, rule, call, "changes-shape");
  if (!call.parent()?.is("expression_statement")) return flag(ctx, rule, call, "result-used");
  if (args.splat) return flag(ctx, rule, call, "unexpected-arguments");
  const text = `${target.text()} = ${withoutArgument(call, inplace)}`;
  ctx.planned.push(replaceNode(call, text, [{ rule, line: line(call) }]));
}

// ---- driver ----

function runPass(file: WorkflowFile, root: Node, options: Options) {
  const names = pandasNames(root);
  if (!names.modules.length && !names.names.size && !/pandas\.util\.testing/.test(root.text())) {
    return undefined;
  }
  const ctx: Context = {
    file,
    root,
    kinds: new Kinds(root, names),
    options,
    planned: [],
    flags: [],
  };
  for (const call of root.findAll({ rule: { kind: "call" } })) {
    append(ctx, call);
    lineTerminator(ctx, call);
    squeeze(ctx, call);
    strReplace(ctx, call);
    levelReduction(ctx, call);
    removedMethods(ctx, call);
    chainedInplace(ctx, call);
  }
  for (const attribute of root.findAll({ rule: { kind: "attribute" } })) {
    renamedAttributes(ctx, attribute);
    removedNames(ctx, attribute);
  }
  for (const identifier of root.findAll({ rule: { kind: "identifier" } })) {
    removedNames(ctx, identifier);
  }
  utilTesting(ctx);
  return ctx;
}

export function upgrade(file: WorkflowFile, options: Options = {}): Change[] | undefined {
  if (!/\bpandas\b/.test(file.text)) return undefined;
  let root = parse<Python>(file).root() as Node;
  const rewritten: Change[] = [];
  let flags: Change[] = [];
  // Nested rewrites (`df.append(a).append(b)`) overlap, so the outer one goes first and
  // the inner one is picked up by the next pass.
  for (let pass = 0; pass < 8; pass++) {
    const ctx = runPass(file, root, options);
    if (!ctx) return undefined;
    flags = ctx.flags;
    const kept: Planned[] = [];
    const sorted = ctx.planned.sort((a, b) => a.start - b.start || b.end - a.end);
    for (const edit of sorted) {
      const last = kept[kept.length - 1];
      if (last && edit.start < last.end) continue;
      if (last && edit.start === last.end && edit.start === edit.end && last.start === last.end) {
        continue;
      }
      kept.push(edit);
    }
    if (!kept.length) break;
    const imports: Imports = { pandas: new Set(), numpy: false, datetime: false };
    for (const edit of kept) {
      rewritten.push(...edit.changes);
      for (const need of edit.needs ?? []) {
        if ("pandas" in need) imports.pandas.add(need.pandas);
        else if ("numpy" in need) imports.numpy = true;
        else imports.datetime = true;
      }
    }
    const edits = [...kept, ...importEdits(ctx, imports)].map((e) => ({
      startPos: e.start,
      endPos: e.end,
      insertedText: e.text,
    }));
    root = root.edited(edits) as Node;
  }
  // The module node starts at the first statement, so its text drops leading blank lines.
  const text = root.getRoot().source();
  if (rewritten.length && text !== file.text) file.write(text);
  const changes = [...rewritten, ...flags].sort((a, b) => a.line - b.line);
  return changes.length ? changes : undefined;
}

const upgradeFile: FileCallback<Change[]> = (file) => upgrade(file);

export default upgradeFile;
