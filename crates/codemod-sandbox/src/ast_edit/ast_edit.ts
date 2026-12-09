// `codemod/ast-edit` (experimental). Everything here makes plain `Edit`
// objects for `root.commitEdits(edits)`; an edit carries `astEdit` with the
// nodes its text copies, so an edit inside one of them lands in the copy.
//
// Positions: `range().start.index` and an Edit's positions are UTF-8 bytes,
// JavaScript strings count UTF-16 units. Text built here stays a string until
// an Edit is made, which converts its offsets.

import { parse } from "codemod/ast-grep";

type Node = any;

interface Native {
  grammar(lang: string): string | null;
  language(node: Node): string;
  rootId(node: Node): number;
  /** Logs at debug level: shown with `--verbose`. */
  debug(message: string): void;
}

interface Slot {
  multiple: boolean;
  required: boolean;
  types: string[];
}

interface Grammar {
  word: string | null;
  externals: string[];
  inline: string[];
  supertypes: Record<string, string[]>;
  slots: Record<string, Record<string, Slot>>;
  rules: Record<string, Rule>;
}

type Rule = { type: string; [key: string]: any };

type Value = Node | Code | string | null | undefined | Value[];

interface Hole {
  node: Node | null;
  at: number;
  len: number;
  dedent: number;
  indent: string;
}

interface Rendered {
  text: string;
  holes: Hole[];
  /** The kind of node the text is, when it is known. */
  kind: string | null;
}

const PLACEHOLDER = (i: number) => `__ae${i}__`;
const METAVARIABLE = /\$(\$\$)?([A-Z_][A-Z0-9_]*)/g;
const BRACE_LANGUAGES = new Set([
  "javascript",
  "typescript",
  "tsx",
  "rust",
  "go",
  "java",
  "c",
  "cpp",
  "csharp",
  "kotlin",
  "swift",
  "scala",
  "php",
  "dart",
  "solidity",
]);
const JS_LANGUAGES = new Set(["javascript", "typescript", "tsx"]);

/** A template or a built node, written out once the place it goes is known. */
class Code {
  template: string | null;
  values: Record<string, Value>;
  origin: string;
  build: { lang: string; kind: string; input: any } | null;
  constructor(
    template: string | null,
    values: Record<string, Value>,
    origin: string,
    build: { lang: string; kind: string; input: any } | null = null,
  ) {
    this.template = template;
    this.values = values;
    this.origin = origin;
    this.build = build;
  }
}

class AstEditError extends Error {
  constructor(message: string, origin?: string) {
    super(origin ? `${message} (template at ${origin})` : message);
    this.name = "AstEditError";
  }
}

/**
 * The script line that called into this module. A workflow callback runs as
 * a generated module (`__cb_<id>.js`); its build leaves a table of which
 * workflow line each generated line came from in `__codemodLines`.
 */
function callerOrigin(): string {
  const stack = new Error().stack ?? "";
  const tables = (globalThis as { __codemodLines?: Record<string, [string, number[]]> })
    .__codemodLines;
  for (const line of stack.split("\n").slice(1)) {
    if (line.includes("ast-edit") || line.includes("ast_edit")) continue;
    const match = /\(?([^()\s]+?):(\d+)(?::\d+)?\)?$/.exec(line.trim());
    if (!match) continue;
    const file = match[1].replace(/^file:\/\//, "");
    const generated = /__(cb_[0-9a-f]+)\.js$/.exec(file);
    if (generated) {
      const table = tables?.[generated[1]];
      const at = table?.[1][Number(match[2]) - 1];
      if (table && at !== undefined && at >= 0) return `${table[0]}:${at + 1}`;
      continue;
    }
    return `${file}:${match[2]}`;
  }
  return "codemod/ast-edit";
}

function utf8Length(text: string): number {
  let bytes = 0;
  for (let i = 0; i < text.length; i++) {
    const code = text.charCodeAt(i);
    if (code < 0x80) bytes += 1;
    else if (code < 0x800) bytes += 2;
    else if (code >= 0xd800 && code <= 0xdbff) {
      bytes += 4;
      i++;
    } else bytes += 3;
  }
  return bytes;
}

/** The UTF-16 index of a UTF-8 byte offset in `text`. */
function indexOfByte(text: string, byte: number): number {
  let bytes = 0;
  let i = 0;
  while (i < text.length && bytes < byte) {
    const code = text.charCodeAt(i);
    if (code < 0x80) bytes += 1;
    else if (code < 0x800) bytes += 2;
    else if (code >= 0xd800 && code <= 0xdbff) {
      bytes += 4;
      i++;
    } else bytes += 3;
    i++;
  }
  return i;
}

/** Leading spaces and tabs of `line`. */
function leading(line: string): string {
  return /^[ \t]*/.exec(line)![0];
}

/** A template as written in a script: no first empty line, no common indentation. */
function dedentTemplate(template: string): string {
  let text = template.replace(/^[ \t]*\r?\n/, "").replace(/\r?\n[ \t]*$/, "");
  const lines = text.split("\n");
  const indents = lines.filter((line) => line.trim() !== "").map((line) => leading(line).length);
  const common = indents.length ? Math.min(...indents) : 0;
  return common
    ? lines.map((line) => line.slice(Math.min(common, leading(line).length))).join("\n")
    : text;
}

/** Add `indent` to each line of `text` after the first that isn't blank. */
function indentLines(text: string, indent: string): string {
  if (!indent) return text;
  return text
    .split("\n")
    .map((line, i) => (i === 0 || line.trim() === "" ? line : indent + line))
    .join("\n");
}

/** Strip up to `dedent` leading spaces or tabs from each line after the first. */
function dedentLines(text: string, dedent: number): string {
  if (!dedent) return text;
  return text
    .split("\n")
    .map((line, i) => (i === 0 ? line : line.slice(Math.min(dedent, leading(line).length))))
    .join("\n");
}

export function install(native: Native) {
  const grammars = new Map<string, Grammar | null>();
  const expanded = new Map<string, Set<string>>();

  function languageOf(node: Node): string {
    return native.language(node).toLowerCase();
  }

  function grammarOf(lang: string): Grammar | null {
    if (!grammars.has(lang)) {
      const json = native.grammar(lang);
      grammars.set(lang, json ? JSON.parse(json) : null);
    }
    return grammars.get(lang)!;
  }

  /** The concrete kinds `types` stand for, supertypes expanded. */
  function expand(lang: string, grammar: Grammar, types: string[]): Set<string> {
    const key = `${lang}\0${types.join(",")}`;
    let kinds = expanded.get(key);
    if (!kinds) {
      kinds = new Set();
      const visit = (type: string, depth: number) => {
        kinds!.add(type);
        if (depth > 8) return;
        for (const sub of grammar.supertypes[type] ?? []) visit(sub, depth + 1);
      };
      types.forEach((type) => visit(type, 0));
      expanded.set(key, kinds);
    }
    return kinds;
  }

  function lines(node: Node): string[] {
    return node.getRoot().source().split("\n");
  }

  function lineIndent(node: Node): string {
    return leading(lines(node)[node.range().start.line] ?? "");
  }

  /** Whether only spaces or tabs come before `node` on its line. */
  function startsLine(node: Node): boolean {
    const { line, column } = node.range().start;
    const text = lines(node)[line] ?? "";
    return leading(text).length >= column || text.slice(0, column).trim() === "";
  }

  function sameTree(a: Node, b: Node): boolean {
    return native.rootId(a) === native.rootId(b);
  }

  /** The file `node` is in, for a workspace `commitChanges()`; undefined for parsed text. */
  function fileOf(node: Node): string | undefined {
    return node.getRoot().filename() || undefined;
  }

  /** The field of its parent `node` fills, or "" for a child without one. */
  function fieldOf(lang: string, node: Node): string | null {
    const parent = node.parent();
    if (!parent) return null;
    const grammar = grammarOf(lang);
    for (const field of Object.keys(grammar?.slots[parent.kind()] ?? {})) {
      if (!field) continue;
      for (const child of parent.fieldChildren(field)) if (child.equals(node)) return field;
    }
    return "";
  }

  function slotOf(lang: string, node: Node): Slot | null {
    const parent = node.parent();
    const field = fieldOf(lang, node);
    if (!parent || field === null) return null;
    return grammarOf(lang)?.slots[parent.kind()]?.[field] ?? null;
  }

  // ---------------------------------------------------------------- render

  /** The deepest node that spans all of `text`, ignoring a final `;`. */
  function snippetKind(lang: string, text: string): string | null {
    const root = parse(lang, text).root();
    const want = utf8Length(text.replace(/;\s*$/, "").trimEnd());
    let node = root;
    for (;;) {
      const named = node.children().filter((child: Node) => child.isNamed());
      const whole = named.find((child: Node) => {
        const { start, end } = child.range();
        return start.index === leadingBytes(text) && end.index >= want;
      });
      if (!whole) break;
      node = whole;
    }
    return node === root ? null : node.kind();
  }

  function leadingBytes(text: string): number {
    return utf8Length(/^\s*/.exec(text)![0]);
  }

  /** Every node under `node`, parents before their children. */
  function descendants(node: Node): Node[] {
    const out: Node[] = [];
    const visit = (parent: Node) => {
      for (const child of parent.children()) {
        out.push(child);
        visit(child);
      }
    };
    visit(node);
    return out;
  }

  function ofKind(node: Node, kind: string): Node[] {
    return descendants(node).filter((child) => child.kind() === kind);
  }

  /** Error nodes and missing tokens in `text` parsed as `lang`. */
  function errorCount(lang: string, text: string): number {
    return descendants(parse(lang, text).root()).filter((node) => {
      if (node.kind() === "ERROR") return true;
      const { start, end } = node.range();
      return start.index === end.index && node.text() === "" && !node.isNamed();
    }).length;
  }

  function valueOf(code: Code, env: Node | null, name: string, multiple: boolean): Value {
    if (name in code.values) return code.values[name];
    if (env) {
      if (multiple) {
        const many = env.getMultipleMatches(name);
        if (many.length) return many.filter((node: Node) => node.isNamed());
      }
      const one = env.getMatch(name);
      if (one) return one;
    }
    throw new AstEditError(`$${multiple ? "$$" : ""}${name} has no value`, code.origin);
  }

  /** Write a value out on its own, at column 0. */
  function renderValue(lang: string, value: Value, env: Node | null): Rendered {
    if (value instanceof Code) return renderCode(lang, value, env);
    if (typeof value === "string") return { text: value, holes: [], kind: null };
    if (value == null) return { text: "", holes: [], kind: null };
    if (Array.isArray(value)) {
      const parts = value.map((item) => renderValue(lang, item, env));
      return joinRendered(parts, "\n");
    }
    const text = value.text();
    const dedent = lineIndent(value).length;
    return {
      text: dedentLines(text, dedent),
      holes: [{ node: value, at: 0, len: dedentLines(text, dedent).length, dedent, indent: "" }],
      kind: value.kind(),
    };
  }

  function joinRendered(parts: Rendered[], separator: string): Rendered {
    let text = "";
    const holes: Hole[] = [];
    parts.forEach((part, i) => {
      if (i) text += separator;
      for (const hole of part.holes) holes.push({ ...hole, at: hole.at + text.length });
      text += part.text;
    });
    return { text, holes, kind: parts.length === 1 ? parts[0].kind : null };
  }

  /** Move a value's text and holes to sit in a line indented by `indent`. */
  function placed(part: Rendered, indent: string): Rendered {
    if (!indent || !part.text.includes("\n")) return part;
    const text = indentLines(part.text, indent);
    const holes = part.holes.map((hole) => {
      const before = part.text.slice(0, hole.at);
      const newlines = before.split("\n").length - 1;
      const inside = part.text.slice(hole.at, hole.at + hole.len);
      return {
        ...hole,
        at:
          indentLines(before, indent).length +
          (before.endsWith("\n") && newlines ? indent.length : 0),
        len:
          indentLines((before.endsWith("\n") || !newlines ? "x" : "") + inside, indent).length -
          (before.endsWith("\n") || !newlines ? 1 : 0),
        indent: hole.indent + indent,
      };
    });
    return { text, holes, kind: part.kind };
  }

  function renderCode(lang: string, code: Code, env: Node | null): Rendered {
    if (code.build) return renderBuild(lang, code);
    const template = dedentTemplate(code.template!);
    const grammar = grammarOf(lang);

    // Where each metavariable sits, from the template with placeholders.
    const marks: { name: string; multiple: boolean; start: number; end: number }[] = [];
    let withPlaceholders = "";
    let last = 0;
    for (const match of template.matchAll(METAVARIABLE)) {
      withPlaceholders += template.slice(last, match.index) + PLACEHOLDER(marks.length);
      marks.push({
        name: match[2],
        multiple: !!match[1],
        start: match.index!,
        end: match.index! + match[0].length,
      });
      last = match.index! + match[0].length;
    }
    withPlaceholders += template.slice(last);
    const shape = parse(lang, withPlaceholders).root();
    const templateErrors = errorCount(lang, withPlaceholders);

    // Fill each hole, checking the value's kind against what its slot takes.
    let text = "";
    const holes: Hole[] = [];
    const filled: { mark: number; at: number; len: number; kind: string | null; text: string }[] =
      [];
    last = 0;
    marks.forEach((mark, i) => {
      text += template.slice(last, mark.start);
      const lineStart = text.lastIndexOf("\n") + 1;
      const indent = leading(text.slice(lineStart));
      const placeholder =
        descendants(shape)
          .filter((node) => node.isNamed() && node.text() === PLACEHOLDER(i))
          .pop() ?? null;
      let value = valueOf(code, env, mark.name, mark.multiple);
      let part: Rendered;
      if (mark.multiple || Array.isArray(value)) {
        const items = (Array.isArray(value) ? value : value == null ? [] : [value]).map((item) =>
          renderValue(lang, item, env),
        );
        for (const item of items)
          checkKind(lang, grammar, placeholder, item.kind, mark.name, code.origin);
        part = joinRendered(items, separatorAt(lang, placeholder, indent));
      } else {
        part = renderValue(lang, value, env);
        checkKind(lang, grammar, placeholder, part.kind, mark.name, code.origin);
      }
      part = placed(part, indent);
      for (const hole of part.holes) holes.push({ ...hole, at: hole.at + text.length });
      filled.push({
        mark: i,
        at: text.length,
        len: part.text.length,
        kind: part.kind,
        text: part.text,
      });
      text += part.text;
      last = mark.end;
    });
    text += template.slice(last);

    // A value that came apart in its new place (`a + b` into `$X * 2`) gets parentheses.
    const result = keepTogether(lang, text, holes, filled, templateErrors, code.origin);
    return { ...result, kind: snippetKind(lang, result.text) };
  }

  /** A change ast-edit made so the code stays valid where it goes, for `--verbose`. */
  function fixedUp(origin: string, what: string) {
    native.debug(`codemod/ast-edit: ${what} (template at ${origin})`);
  }

  function keepTogether(
    lang: string,
    text: string,
    holes: Hole[],
    filled: { at: number; len: number; kind: string | null; text: string }[],
    templateErrors: number,
    origin: string,
  ): { text: string; holes: Hole[] } {
    const root = parse(lang, text).root();
    const nodes = descendants(root);
    const apart = filled.filter((fill) => {
      if (!fill.kind || !fill.text.trim()) return false;
      const start = utf8Length(text.slice(0, fill.at));
      const end = start + utf8Length(fill.text);
      return !nodes.some(
        (node) =>
          node.kind() === fill.kind &&
          node.range().start.index === start &&
          node.range().end.index === end,
      );
    });
    if (apart.length && grammarOf(lang)?.rules["parenthesized_expression"]) {
      // Wrap each value that came apart, moving the holes after it.
      let out = "";
      let last = 0;
      const shifts: { at: number; by: number }[] = [];
      for (const fill of filled) {
        if (!apart.includes(fill)) continue;
        fixedUp(
          origin,
          `added parentheses around ${JSON.stringify(fill.text)} so it stays one ${fill.kind}`,
        );
        out += text.slice(last, fill.at) + "(" + fill.text + ")";
        shifts.push({ at: fill.at, by: 1 }, { at: fill.at + fill.len, by: 1 });
        last = fill.at + fill.len;
      }
      out += text.slice(last);
      const moved = (at: number) =>
        at + shifts.filter((shift) => shift.at <= at).reduce((sum, s) => sum + s.by, 0);
      holes = holes.map((hole) => ({ ...hole, at: moved(hole.at) }));
      text = out;
    }
    if (errorCount(lang, text) > templateErrors) {
      throw new AstEditError(
        `the filled template is not valid ${lang}: ${text.split("\n")[0]}`,
        origin,
      );
    }
    return { text, holes };
  }

  /** The kinds a placeholder's slot takes, at each node that is only the placeholder. */
  function acceptedAt(
    lang: string,
    grammar: Grammar,
    placeholder: Node | null,
  ): Set<string> | null {
    if (!placeholder) return null;
    const accepted = new Set<string>();
    let node = placeholder;
    let known = false;
    while (node.parent()) {
      const slot = slotOf(lang, node);
      if (slot) {
        known = true;
        expand(lang, grammar, slot.types).forEach((kind) => accepted.add(kind));
      }
      const parent = node.parent();
      const same =
        parent.range().start.index === placeholder.range().start.index &&
        parent.range().end.index <= placeholder.range().end.index + 1;
      if (!same || !parent.parent()) break;
      node = parent;
    }
    return known ? accepted : null;
  }

  function checkKind(
    lang: string,
    grammar: Grammar | null,
    placeholder: Node | null,
    kind: string | null,
    name: string,
    origin: string,
  ) {
    if (!grammar || !kind) return;
    const accepted = acceptedAt(lang, grammar, placeholder);
    if (!accepted || accepted.has(kind)) return;
    const list = [...accepted]
      .filter((type) => !type.startsWith("'"))
      .slice(0, 6)
      .join(", ");
    throw new AstEditError(
      `$${name} takes ${list}${accepted.size > 6 ? ", ..." : ""}, not ${kind}`,
      origin,
    );
  }

  /** How items in a `$$$` hole are joined: what separates the list it is in. */
  function separatorAt(lang: string, placeholder: Node | null, indent: string): string {
    const parent = placeholder?.parent();
    if (parent) {
      const tokens = parent
        .children()
        .filter((child: Node) => !child.isNamed())
        .map((child: Node) => child.text());
      if (tokens.includes(",")) return ", ";
      const slot = slotOf(lang, placeholder);
      if (
        slot?.multiple &&
        (parent.kind().includes("block") ||
          parent.kind() === "program" ||
          parent.kind() === "module" ||
          parent.kind() === "source_file")
      ) {
        return "\n" + indent;
      }
      const rule = grammarOf(lang)?.rules[parent.kind()];
      if (rule && JSON.stringify(rule).includes('"value":","')) return ", ";
    }
    return ", ";
  }

  // --------------------------------------------------------------- builders

  function renderBuild(lang: string, code: Code): Rendered {
    const { kind, input } = code.build!;
    const grammar = grammarOf(lang);
    if (!grammar)
      throw new AstEditError(`no builders for ${lang}: it has no grammar data`, code.origin);
    if (typeof input === "string") return { text: input, holes: [], kind };
    const rule = grammar.rules[kind];
    if (!rule) throw new AstEditError(`${lang} has no node kind ${kind}`, code.origin);
    const fields: Record<string, Value[]> = {};
    for (const [name, value] of Object.entries(input ?? {})) {
      if (name === "children") continue;
      fields[name] = Array.isArray(value) ? value : [value];
    }
    const children: Value[] = Array.isArray(input?.children) ? input.children : [];
    const builder = new RuleWriter(lang, grammar, fields, children);
    const out = builder.write(rule);
    const left = builder.leftovers(out?.state);
    if (!out || left.length) {
      throw new AstEditError(
        `can't write ${kind} from ${Object.keys(input ?? {}).join(", ") || "nothing"}${left.length ? `: ${left.join(", ")} not used` : ""}`,
        code.origin,
      );
    }
    const parts: Rendered[] = out.pieces.map((piece) =>
      piece.value === undefined
        ? { text: piece.text, holes: [], kind: null }
        : renderValue(lang, piece.value, null),
    );
    let text = "";
    const holes: Hole[] = [];
    parts.forEach((part, i) => {
      if (i && needsSpace(out.pieces[i - 1], out.pieces[i], text, part.text)) text += " ";
      for (const hole of part.holes) holes.push({ ...hole, at: hole.at + text.length });
      text += part.text;
    });
    return { text, holes, kind };
  }

  interface Piece {
    text: string;
    value?: Value;
    literal: boolean;
    immediate?: boolean;
    first?: boolean;
  }

  interface WriteState {
    fields: Record<string, number>;
    child: number;
  }

  class RuleWriter {
    lang: string;
    grammar: Grammar;
    fields: Record<string, Value[]>;
    children: Value[];
    constructor(
      lang: string,
      grammar: Grammar,
      fields: Record<string, Value[]>,
      children: Value[],
    ) {
      this.lang = lang;
      this.grammar = grammar;
      this.fields = fields;
      this.children = children;
    }

    write(rule: Rule): { pieces: Piece[]; state: WriteState } | null {
      return this.rule(rule, { fields: {}, child: 0 }, 0);
    }

    leftovers(state: WriteState | undefined): string[] {
      const left: string[] = [];
      for (const [name, values] of Object.entries(this.fields)) {
        if ((state?.fields[name] ?? 0) < values.length) left.push(name);
      }
      if ((state?.child ?? 0) < this.children.length) left.push("children");
      return left;
    }

    used(state: WriteState): number {
      return Object.values(state.fields).reduce((sum, n) => sum + n, 0) + state.child;
    }

    kindOf(value: Value): string | null {
      if (value instanceof Code) return value.build?.kind ?? null;
      if (value && typeof value === "object" && !Array.isArray(value)) return value.kind();
      return null;
    }

    accepts(symbol: string, value: Value): boolean {
      const kind = this.kindOf(value);
      if (!kind) return true;
      return kind === symbol || expand(this.lang, this.grammar, [symbol]).has(kind);
    }

    rule(
      rule: Rule,
      state: WriteState,
      depth: number,
    ): { pieces: Piece[]; state: WriteState } | null {
      if (depth > 60) return null;
      switch (rule.type) {
        case "BLANK":
          return { pieces: [], state };
        case "STRING":
          return { pieces: [{ text: rule.value, literal: true }], state };
        case "PATTERN":
          return null;
        case "TOKEN":
        case "IMMEDIATE_TOKEN": {
          if (rule.content.type !== "STRING") return null;
          return {
            pieces: [
              {
                text: rule.content.value,
                literal: true,
                immediate: rule.type === "IMMEDIATE_TOKEN",
              },
            ],
            state,
          };
        }
        case "SEQ": {
          let pieces: Piece[] = [];
          let current = state;
          for (const member of rule.members) {
            const out = this.rule(member, current, depth + 1);
            if (!out) return null;
            pieces = pieces.concat(out.pieces);
            current = out.state;
          }
          return { pieces, state: current };
        }
        case "CHOICE": {
          let best: { pieces: Piece[]; state: WriteState } | null = null;
          for (const member of rule.members) {
            const out = this.rule(member, state, depth + 1);
            if (out && (!best || this.used(out.state) > this.used(best.state))) best = out;
          }
          return best;
        }
        case "REPEAT":
        case "REPEAT1": {
          let pieces: Piece[] = [];
          let current = state;
          let times = 0;
          for (;;) {
            const out = this.rule(rule.content, current, depth + 1);
            if (!out || this.used(out.state) === this.used(current)) break;
            pieces = pieces.concat(out.pieces);
            current = out.state;
            times++;
          }
          if (rule.type === "REPEAT1" && times === 0) return null;
          return { pieces, state: current };
        }
        case "FIELD": {
          const values = this.fields[rule.name] ?? [];
          const at = state.fields[rule.name] ?? 0;
          if (at >= values.length) return null;
          const value = values[at];
          const next = { ...state, fields: { ...state.fields, [rule.name]: at + 1 } };
          if (typeof value === "string" && onlyTokens(rule.content)) {
            return tokens(rule.content).includes(value)
              ? { pieces: [{ text: value, literal: true }], state: next }
              : null;
          }
          return { pieces: [{ text: "", value, literal: false }], state: next };
        }
        case "ALIAS": {
          if (rule.named) return this.symbol(rule.value, state, depth, rule.content);
          return this.rule(rule.content, state, depth + 1);
        }
        case "SYMBOL":
          return this.symbol(rule.name, state, depth, null);
        default:
          return null;
      }
    }

    symbol(
      name: string,
      state: WriteState,
      depth: number,
      aliased: Rule | null,
    ): { pieces: Piece[]; state: WriteState } | null {
      if (this.grammar.externals.includes(name)) {
        if (name === "_newline" || name === "_line_break")
          return { pieces: [{ text: "\n", literal: true }], state };
        return null;
      }
      const hidden = name.startsWith("_") || this.grammar.inline.includes(name);
      if (hidden && !this.grammar.supertypes[name]) {
        const rule = aliased ?? this.grammar.rules[name];
        return rule ? this.rule(rule, state, depth + 1) : null;
      }
      const value = this.children[state.child];
      if (state.child < this.children.length && this.accepts(name, value)) {
        return {
          pieces: [{ text: "", value, literal: false }],
          state: { ...state, child: state.child + 1 },
        };
      }
      return null;
    }
  }

  function onlyTokens(rule: Rule): boolean {
    if (rule.type === "STRING") return true;
    if (rule.type === "CHOICE" || rule.type === "SEQ") return rule.members.every(onlyTokens);
    if (rule.type === "TOKEN" || rule.type === "IMMEDIATE_TOKEN" || rule.type === "ALIAS")
      return onlyTokens(rule.content);
    return false;
  }

  function tokens(rule: Rule): string[] {
    if (rule.type === "STRING") return [rule.value];
    if (rule.members) return rule.members.flatMap(tokens);
    if (rule.content) return tokens(rule.content);
    return [];
  }

  const WORD = /[A-Za-z0-9_$]/;
  const OPEN = new Set(["(", "[", "{", ".", "?.", "::", "@", "#"]);
  const CLOSE = new Set([")", "]", ",", ";", ".", "?.", "::", ":"]);

  function needsSpace(before: Piece, after: Piece, text: string, next: string): boolean {
    if (!text || !next) return false;
    if (after.immediate) return false;
    const a = text[text.length - 1];
    const b = next[0];
    if (/\s/.test(a) || /\s/.test(b)) return false;
    if (WORD.test(a) && WORD.test(b)) return true;
    if (after.literal && CLOSE.has(after.text)) return false;
    if (before.literal && OPEN.has(before.text)) return before.text === "{";
    if (after.literal && after.text === "(") return before.literal && WORD.test(a);
    if (after.literal && after.text === "[") return false;
    if (after.literal && after.text === "{") return true;
    if (before.literal && (before.text === "," || before.text === ";" || before.text === ":"))
      return true;
    if (after.literal && after.text === "}") return true;
    if (
      before.literal &&
      !WORD.test(before.text[0] ?? "") &&
      before.text.length &&
      !OPEN.has(before.text)
    )
      return true;
    if (after.literal && !WORD.test(after.text[0] ?? "")) return true;
    return false;
  }

  // ----------------------------------------------------------------- edits

  interface EditOptions {
    comments?: "keep" | "drop";
  }

  function makeEdit(target: Node, start: number, end: number, rendered: Rendered, origin: string) {
    const holes = rendered.holes
      .filter((hole) => hole.node && sameTree(hole.node, target))
      .map((hole) => ({
        startPos: hole.node.range().start.index,
        endPos: hole.node.range().end.index,
        at: utf8Length(rendered.text.slice(0, hole.at)),
        length: utf8Length(rendered.text.slice(hole.at, hole.at + hole.len)),
        dedent: hole.dedent,
        indent: hole.indent,
      }));
    return {
      startPos: start,
      endPos: end,
      insertedText: rendered.text,
      astEdit: { holes, origin, root: native.rootId(target), file: fileOf(target) },
    };
  }

  /** Comments that belong to `node`: right above it with no blank line, and after it on its last line. */
  function attachedComments(node: Node): { start: number; end: number } {
    let start = node.range().start.index;
    let end = node.range().end.index;
    let line = node.range().start.line;
    let prev = node.prev();
    while (prev && isComment(prev) && prev.range().end.line === line - 1 && startsLine(prev)) {
      start = prev.range().start.index;
      line = prev.range().start.line;
      prev = prev.prev();
    }
    let next = node.next();
    if (next && next.text() === "," && next.range().start.line === node.range().end.line)
      next = next.next();
    if (next && isComment(next) && next.range().start.line === node.range().end.line)
      end = next.range().end.index;
    return { start, end };
  }

  function isComment(node: Node): boolean {
    return /comment/.test(node.kind());
  }

  function usesSemicolons(target: Node): boolean {
    const root = target.getRoot().root();
    const statements = ofKind(root, "expression_statement").slice(0, 50);
    const withSemi = statements.filter((node: Node) => node.text().trimEnd().endsWith(";")).length;
    return statements.length === 0 || withSemi * 2 >= statements.length;
  }

  function indentUnit(target: Node): string {
    for (const line of lines(target)) {
      const indent = leading(line);
      if (indent && line.trim())
        return indent.startsWith("\t") ? "\t" : indent.length >= 4 ? "    " : indent;
    }
    return "    ";
  }

  /** Statements of `rendered`, one per entry, each with its own text and holes. */
  function splitStatements(lang: string, rendered: Rendered): Rendered[] {
    const root = parse(lang, rendered.text).root();
    const named = root.children().filter((child: Node) => child.isNamed());
    if (named.length <= 1) return [rendered];
    const parts: Rendered[] = [];
    let from = 0;
    named.forEach((child: Node, i: number) => {
      const start = indexOfByte(rendered.text, child.range().start.index);
      const end =
        i + 1 < named.length
          ? indexOfByte(rendered.text, named[i + 1].range().start.index)
          : rendered.text.length;
      const text = rendered.text.slice(start, end).trimEnd();
      parts.push({
        text,
        holes: rendered.holes
          .filter((h) => h.at >= start && h.at < start + text.length)
          .map((h) => ({ ...h, at: h.at - start })),
        kind: child.kind(),
      });
      from = end;
    });
    void from;
    return parts;
  }

  /** A statement as the file writes them: its semicolon, and none at a line start of `(`, `[` or `` ` `` without one. */
  function semicolonStyled(
    lang: string,
    target: Node,
    part: Rendered,
    semi: boolean,
    origin: string,
  ): Rendered {
    if (!JS_LANGUAGES.has(lang)) return part;
    const kind = part.kind ?? "";
    const takesSemi =
      /statement|declaration/.test(kind) &&
      !/^(if|for|while|function|class|try|switch|do)_|statement_block|function_declaration|class_declaration/.test(
        kind,
      ) &&
      !part.text.trimEnd().endsWith("}");
    let text = part.text.replace(/;\s*$/, "");
    let shift = 0;
    if (semi && (takesSemi || part.text.trimEnd().endsWith(";"))) text += ";";
    if (!semi && /^[([`]/.test(text)) {
      text = ";" + text;
      shift = 1;
    }
    if (text !== part.text.trimEnd()) {
      fixedUp(
        origin,
        `wrote ${JSON.stringify(text.split("\n")[0])} with the file's semicolon style`,
      );
    }
    return { text, holes: part.holes.map((h) => ({ ...h, at: h.at + shift })), kind: part.kind };
  }

  function replace(target: Node, value: Value, options: EditOptions = {}) {
    const origin = value instanceof Code ? value.origin : callerOrigin();
    const lang = languageOf(target);
    let rendered = renderValue(lang, value, target);
    let { start, end } =
      options.comments === "drop"
        ? attachedComments(target)
        : { start: target.range().start.index, end: target.range().end.index };
    const indent = lineIndent(target);
    const parent = target.parent();
    const statementLike =
      parent && /statement|declaration|_item$|^expression_statement$/.test(target.kind());
    const statements = statementLike ? splitStatements(lang, rendered) : [rendered];

    if (statementLike) {
      const semi = usesSemicolons(target);
      const styled = statements.map((part) => semicolonStyled(lang, target, part, semi, origin));
      const slot = slotOf(lang, target);
      const single = slot && !slot.multiple;
      if (styled.length > 1 && single && BRACE_LANGUAGES.has(lang)) {
        fixedUp(
          origin,
          `put ${styled.length} statements in braces: the place of ${target.kind()} takes one statement`,
        );
        const inner = indent + indentUnit(target);
        const body = joinRendered(
          styled.map((part) => placed(part, inner)),
          "\n" + inner,
        );
        rendered = joinRendered(
          [
            { text: "{\n" + inner, holes: [], kind: null },
            body,
            { text: "\n" + indent + "}", holes: [], kind: null },
          ],
          "",
        );
      } else if (
        styled.length > 1 &&
        lang === "python" &&
        parent.kind() === "block" &&
        parent.range().start.line === parent.parent()?.range().start.line
      ) {
        const header = lineIndent(parent.parent());
        const inner = header + indentUnit(target);
        rendered = joinRendered(
          [
            { text: "", holes: [], kind: null },
            joinRendered(
              styled.map((part) => placed(part, inner)),
              "\n" + inner,
            ),
          ],
          "\n" + inner,
        );
        fixedUp(
          origin,
          `moved ${styled.length} statements onto their own lines: a block on its header's line takes one`,
        );
        const colon = parent.prev();
        if (colon) start = colon.range().end.index;
      } else {
        rendered = joinRendered(
          styled.map((part) => placed(part, indent)),
          "\n" + indent,
        );
        if (
          lang === "rust" &&
          styled.length === 1 &&
          isTail(target) &&
          !target.text().endsWith(";")
        ) {
          if (/;\s*$/.test(rendered.text))
            fixedUp(origin, `dropped ";" so the block still returns its last value`);
          rendered = { ...rendered, text: rendered.text.replace(/;\s*$/, "") };
        }
      }
    } else {
      checkPlace(lang, target, rendered.kind, origin);
      rendered = placed(rendered, indent);
      rendered = parenthesizedInPlace(lang, target, rendered, origin);
    }
    return makeEdit(target, start, end, rendered, origin);
  }

  /** Throw when a node of `kind` can't go where `target` is. */
  function checkPlace(lang: string, target: Node, kind: string | null, origin: string) {
    const grammar = grammarOf(lang);
    const slot = slotOf(lang, target);
    if (!grammar || !slot || !kind || kind === target.kind()) return;
    const accepted = expand(lang, grammar, slot.types);
    if (accepted.has(kind)) return;
    const list = [...accepted]
      .filter((type) => !type.startsWith("'"))
      .slice(0, 6)
      .join(", ");
    throw new AstEditError(
      `replace: the place of ${target.kind()} at ${target.range().start.line + 1}:${target.range().start.column + 1} takes ${list}${accepted.size > 6 ? ", ..." : ""}, not ${kind}`,
      origin,
    );
  }

  function isTail(node: Node): boolean {
    const parent = node.parent();
    if (!parent || parent.kind() !== "block") return false;
    const named = parent.children().filter((child: Node) => child.isNamed() && !isComment(child));
    return named[named.length - 1]?.equals(node) ?? false;
  }

  /** An expression that would come apart where it goes gets parentheses. */
  function parenthesizedInPlace(
    lang: string,
    target: Node,
    rendered: Rendered,
    origin: string,
  ): Rendered {
    if (!rendered.kind || !grammarOf(lang)?.rules["parenthesized_expression"]) return rendered;
    const parent = target.parent();
    if (
      !parent ||
      !/expression|argument|binary|unary/.test(parent.kind()) ||
      /arguments|statement/.test(parent.kind())
    )
      return rendered;
    const source = target.getRoot().source();
    const from = indexOfByte(source, target.range().start.index);
    const to = indexOfByte(source, target.range().end.index);
    const candidate = source.slice(0, from) + rendered.text + source.slice(to);
    const start = target.range().start.index;
    const end = start + utf8Length(rendered.text);
    const root = parse(lang, candidate).root();
    const together = ofKind(root, rendered.kind).some(
      (node: Node) => node.range().start.index === start && node.range().end.index === end,
    );
    if (together) return rendered;
    fixedUp(
      origin,
      `added parentheses around ${JSON.stringify(rendered.text.split("\n")[0])} so it stays one ${rendered.kind} in ${target.parent()?.kind()}`,
    );
    return {
      text: `(${rendered.text})`,
      holes: rendered.holes.map((hole) => ({ ...hole, at: hole.at + 1 })),
      kind: "parenthesized_expression",
    };
  }

  /** The element after or before `node` in its comma list, and the comma between. */
  function listNeighbors(node: Node) {
    const next = node.next();
    const prev = node.prev();
    return {
      commaAfter: next && next.text() === "," ? next : null,
      commaBefore: prev && prev.text() === "," ? prev : null,
    };
  }

  function lineStartIndex(node: Node): number {
    const source = node.getRoot().source();
    const at = indexOfByte(source, node.range().start.index);
    return utf8Length(source.slice(0, source.lastIndexOf("\n", at - 1) + 1));
  }

  function lineEndIndex(source: string, byte: number): number {
    const at = indexOfByte(source, byte);
    const newline = source.indexOf("\n", at);
    return newline === -1 ? utf8Length(source) : utf8Length(source.slice(0, newline + 1));
  }

  function remove(node: Node) {
    const origin = callerOrigin();
    const lang = languageOf(node);
    const source = node.getRoot().source();
    let { start, end } = attachedComments(node);
    const { commaAfter, commaBefore } = listNeighbors(node);
    let inserted = "";
    if (commaAfter) {
      const after = commaAfter.next();
      if (after && after.range().start.line !== node.range().start.line && startsLine(node)) {
        start = lineStartIndex(node);
        end = lineStartIndex(after);
      } else {
        end = after && !isClosing(after) ? after.range().start.index : commaAfter.range().end.index;
        if (after && isClosing(after)) end = commaAfter.range().end.index;
      }
      end = Math.max(end, attachedComments(node).end);
    } else if (commaBefore) {
      const before = commaBefore.prev();
      if (startsLine(node) && before && before.range().end.line !== node.range().start.line) {
        start = lineStartIndex(node);
        end = lineEndIndex(source, end);
        // The comma before stays: it is now the list's trailing comma only if the list had one.
        start = commaBefore.range().start.index;
        end = node.range().end.index;
        end = Math.max(end, attachedComments(node).end);
      } else {
        start = commaBefore.range().start.index;
      }
    } else if (startsLine(node) && restOfLineIsBlank(source, end)) {
      start = Math.min(start, lineStartIndex(node));
      end = lineEndIndex(source, end);
      const parent = node.parent();
      if (lang === "python" && parent?.kind() === "block") {
        const named = parent
          .children()
          .filter((child: Node) => child.isNamed() && !isComment(child));
        if (named.length === 1) {
          fixedUp(origin, `left "pass" so the block isn't empty`);
          inserted = lineIndent(node) + "pass\n";
        }
      }
    }
    const key = rootKey(node);
    if (!pendingRemovals.has(key)) pendingRemovals.set(key, []);
    pendingRemovals.get(key)!.push({
      start: node.range().start.index,
      end: node.range().end.index,
      editStart: start,
      editEnd: end,
    });
    return makeEdit(node, start, end, { text: inserted, holes: [], kind: null }, origin);
  }

  function isClosing(node: Node): boolean {
    return /^[)\]}>]$/.test(node.text());
  }

  function restOfLineIsBlank(source: string, byte: number): boolean {
    const at = indexOfByte(source, byte);
    const newline = source.indexOf("\n", at);
    return source.slice(at, newline === -1 ? source.length : newline).trim() === "";
  }

  function insertNear(node: Node, value: Value, where: "before" | "after") {
    const origin = value instanceof Code ? value.origin : callerOrigin();
    const lang = languageOf(node);
    const indent = lineIndent(node);
    const { commaAfter, commaBefore } = listNeighbors(node);
    const inList =
      commaAfter ||
      commaBefore ||
      node
        .parent()
        ?.children()
        .some((child: Node) => child.text() === ",");
    const rendered = renderValue(lang, value, null);
    const attached = attachedComments(node);
    if (inList) {
      const neighbor = commaAfter?.next() ?? commaBefore?.prev();
      const multiline = neighbor && neighbor.range().start.line !== node.range().start.line;
      const part = placed(rendered, multiline ? indent : "");
      if (where === "after") {
        if (commaAfter && multiline) {
          const at =
            attached.end > commaAfter.range().end.index
              ? attached.end
              : commaAfter.range().end.index;
          const trailing = !commaAfter.next() || isClosing(commaAfter.next());
          return makeEdit(
            node,
            at,
            at,
            joinRendered(
              [
                { text: "\n" + indent, holes: [], kind: null },
                part,
                { text: trailing ? "," : ",", holes: [], kind: null },
              ],
              "",
            ),
            origin,
          );
        }
        const at = node.range().end.index;
        const glue = multiline ? ",\n" + indent : ", ";
        return makeEdit(
          node,
          at,
          at,
          joinRendered([{ text: glue, holes: [], kind: null }, part], ""),
          origin,
        );
      }
      const at = multiline ? attached.start : node.range().start.index;
      const glue = multiline ? ",\n" + indent : ", ";
      return makeEdit(
        node,
        at,
        at,
        joinRendered([part, { text: glue, holes: [], kind: null }], ""),
        origin,
      );
    }
    const semi = usesSemicolons(node);
    const parts = splitStatements(lang, rendered).map((part) =>
      placed(semicolonStyled(lang, node, part, semi, origin), indent),
    );
    const body = joinRendered(parts, "\n" + indent);
    if (where === "after") {
      const at = attached.end;
      return makeEdit(
        node,
        at,
        at,
        joinRendered([{ text: "\n" + indent, holes: [], kind: null }, body], ""),
        origin,
      );
    }
    if (startsLine(node)) {
      const at = attached.start;
      return makeEdit(
        node,
        at,
        at,
        joinRendered([body, { text: "\n" + indent, holes: [], kind: null }], ""),
        origin,
      );
    }
    const at = node.range().start.index;
    return makeEdit(
      node,
      at,
      at,
      joinRendered([body, { text: " ", holes: [], kind: null }], ""),
      origin,
    );
  }

  // ------------------------------------------------------------- templates

  function code(template: string | TemplateStringsArray, ...rest: any[]): Code {
    const origin = callerOrigin();
    if (typeof template === "string") return new Code(template, rest[0] ?? {}, origin);
    const values: Record<string, Value> = {};
    let text = template[0];
    rest.forEach((value, i) => {
      const name = `__V${i}`;
      values[name] = value;
      text += `$${Array.isArray(value) ? "$$" : ""}${name}` + template[i + 1];
    });
    return new Code(text, values, origin);
  }

  function builders(lang: string) {
    const normalized = lang.toLowerCase();
    return new Proxy(
      {},
      {
        get(_target, kind) {
          if (typeof kind !== "string") return undefined;
          return (input: any) =>
            new Code(null, {}, callerOrigin(), { lang: normalized, kind, input });
        },
      },
    );
  }

  // ---------------------------------------------------------- import helpers

  const pendingImports = new Map<
    string,
    Map<string, { names: { name: string; local: string }[]; edit: any; render: () => string }>
  >();

  /**
   * What `remove()` was asked to drop, per tree. An import going away isn't
   * reused by `ensureImport`, and the names it bound are free again, so
   * `remove(oldImport)` then `ensureImport(...)` for the same name keeps it.
   */
  const pendingRemovals = new Map<
    string,
    { start: number; end: number; editStart: number; editEnd: number }[]
  >();

  function rootKey(node: Node): string {
    return `${node.getRoot().filename()}\0${native.rootId(node)}`;
  }

  function isRemoved(node: Node): boolean {
    const removed = pendingRemovals.get(rootKey(node));
    if (!removed?.length) return false;
    const { start, end } = node.range();
    return removed.some((range) => range.start <= start.index && end.index <= range.end);
  }

  /** `at`, or the start of a removal's edit it falls inside, so the two edits don't overlap. */
  function besideRemovals(node: Node, at: number): number {
    for (const range of pendingRemovals.get(rootKey(node)) ?? [])
      if (range.editStart < at && at < range.editEnd) return range.editStart;
    return at;
  }

  /** The nodes naming what an import statement binds in the file. */
  function importBindings(lang: string, statement: Node): Node[] {
    const out: Node[] = [];
    if (JS_LANGUAGES.has(lang)) {
      const clause = statement.children().find((child: Node) => child.kind() === "import_clause");
      if (!clause) return out;
      for (const child of clause.children()) if (child.kind() === "identifier") out.push(child);
      const ns = clause.find({ rule: { kind: "namespace_import" } });
      const nsName = ns?.find({ rule: { kind: "identifier" } });
      if (nsName) out.push(nsName);
      for (const spec of clause.findAll({ rule: { kind: "import_specifier" } })) {
        const name = spec.field("alias") ?? spec.field("name");
        if (name) out.push(name);
      }
    } else if (lang === "python") {
      for (const name of statement.fieldChildren("name")) {
        if (name.kind() === "aliased_import") {
          const alias = name.field("alias");
          if (alias) out.push(alias);
        } else if (statement.kind() === "import_from_statement") {
          out.push(name);
        } else {
          // `import a.b` binds `a`.
          const first = name.children().find((child: Node) => child.kind() === "identifier");
          if (first) out.push(first);
        }
      }
    } else if (lang === "rust") {
      for (const found of descendants(statement)) {
        const parent = found.parent();
        if (found.kind() === "use_as_clause") {
          const alias = found.field("alias");
          if (alias) out.push(alias);
        } else if (parent && /^(use_declaration|use_list|scoped_use_list)$/.test(parent.kind())) {
          if (found.kind() === "identifier") out.push(found);
          else if (found.kind() === "scoped_identifier") {
            const name = found.field("name");
            if (name) out.push(name);
          }
        }
      }
    }
    return out;
  }

  function importStatements(lang: string, root: Node): Node[] {
    const kinds = JS_LANGUAGES.has(lang)
      ? ["import_statement"]
      : lang === "python"
        ? ["import_statement", "import_from_statement"]
        : lang === "rust"
          ? ["use_declaration"]
          : [];
    return kinds.flatMap((kind) => root.findAll({ rule: { kind } }));
  }

  /**
   * Names only removed imports bind: free again, and the file's uses of
   * them meant the removed import, so they don't hold the name.
   */
  function freedNames(node: Node): Set<string> {
    const lang = languageOf(node);
    const root = node.getRoot().root();
    const freed = new Set<string>();
    const kept = new Set<string>();
    if (!pendingRemovals.get(rootKey(node))?.length) return freed;
    for (const statement of importStatements(lang, root))
      for (const name of importBindings(lang, statement))
        (isRemoved(name) ? freed : kept).add(name.text());
    for (const name of kept) freed.delete(name);
    return freed;
  }

  /** Whether `node` names what its parent declares (`const x`, `def x`, `(x) =>`). */
  function isDeclaration(node: Node): boolean {
    const parent = node.parent();
    if (!parent) return false;
    if (/parameter|pattern/.test(parent.kind())) return true;
    return ["name", "pattern", "left"].some((field) => parent.field(field)?.equals(node));
  }

  /** Names declared or used anywhere in the file, which a new binding must not take. */
  function takenNames(node: Node): Set<string> {
    const root = node.getRoot().root();
    const names = new Set<string>();
    const word = grammarOf(languageOf(node))?.word ?? "identifier";
    const kinds = new Set([
      word,
      "identifier",
      "type_identifier",
      "property_identifier",
      "shorthand_property_identifier_pattern",
    ]);
    const freed = freedNames(node);
    for (const found of descendants(root)) {
      if (!kinds.has(found.kind()) || isRemoved(found)) continue;
      if (freed.has(found.text()) && !isDeclaration(found)) continue;
      names.add(found.text());
    }
    const pending = pendingImports.get(rootKey(node));
    for (const plan of pending?.values() ?? [])
      for (const name of plan.names) names.add(name.local);
    return names;
  }

  /** `name`, or `name2`, `name3`... whichever the file doesn't use yet. */
  function freshName(node: Node, name: string): string {
    const taken = takenNames(node);
    if (!taken.has(name)) return name;
    for (let n = 2; ; n++) if (!taken.has(`${name}${n}`)) return `${name}${n}`;
  }

  interface ImportRequest {
    from: string;
    name?: string;
    default?: string;
    namespace?: string;
  }

  /**
   * Make `name` from `from` available in `node`'s file and return the local
   * name to use. An existing import is reused; a new one takes a fresh name
   * when the file already uses `name`. Imports asked for in one file merge
   * into one statement per module.
   */
  function ensureImport(node: Node, request: ImportRequest): { name: string; edit: any | null } {
    const lang = languageOf(node);
    if (JS_LANGUAGES.has(lang)) return ensureJsImport(node, request);
    if (lang === "python") return ensurePythonImport(node, request);
    if (lang === "rust") return ensureRustImport(node, request);
    throw new AstEditError(
      `ensureImport doesn't know ${lang} imports yet: JavaScript, TypeScript, Python and Rust do`,
    );
  }

  function existingJsImport(root: Node, request: ImportRequest): string | null {
    for (const statement of root.findAll({ rule: { kind: "import_statement" } })) {
      const source = statement.field("source");
      if (!source || source.text().slice(1, -1) !== request.from) continue;
      if (isRemoved(statement)) continue;
      const clause = statement.children().find((child: Node) => child.kind() === "import_clause");
      if (!clause) continue;
      if (request.default) {
        const id = clause.children().find((child: Node) => child.kind() === "identifier");
        if (id && !isRemoved(id)) return id.text();
      }
      if (request.namespace) {
        const ns = clause.find({ rule: { kind: "namespace_import" } });
        if (ns && !isRemoved(ns)) return ns.find({ rule: { kind: "identifier" } })?.text() ?? null;
      }
      if (request.name) {
        for (const spec of clause.findAll({ rule: { kind: "import_specifier" } })) {
          if (spec.text().startsWith("type ") || isRemoved(spec)) continue;
          const imported = spec.field("name")?.text();
          if (imported === request.name) return spec.field("alias")?.text() ?? imported;
        }
      }
    }
    return null;
  }

  function ensureJsImport(node: Node, request: ImportRequest): { name: string; edit: any | null } {
    const root = node.getRoot().root();
    const existing = existingJsImport(root, request);
    if (existing) return { name: existing, edit: null };
    const wanted = request.name ?? request.default ?? request.namespace!;
    const local = freshName(node, wanted);
    const key = rootKey(node);
    if (!pendingImports.has(key)) pendingImports.set(key, new Map());
    const pending = pendingImports.get(key)!;
    const planKey = `${request.from}\0${request.name ? "named" : request.default ? "default" : "namespace"}`;
    const plan = pending.get(planKey);
    if (plan) {
      plan.names.push({ name: wanted, local });
      return { name: local, edit: null };
    }
    const quote = /from\s+(['"])/.exec(root.text())?.[1] ?? '"';
    const semi = usesSemicolons(node) ? ";" : "";
    const statement = root.findAll({ rule: { kind: "import_statement" } }).find((imp: Node) => {
      const source = imp.field("source");
      return (
        request.name &&
        !isRemoved(imp) &&
        source?.text().slice(1, -1) === request.from &&
        imp.find({ rule: { kind: "named_imports" } })
      );
    });
    const names: { name: string; local: string }[] = [{ name: wanted, local }];
    const specifiers = () =>
      names.map(({ name, local }) => (name === local ? name : `${name} as ${local}`)).join(", ");
    let edit: any;
    let render: () => string;
    if (statement) {
      // Merge into the module's existing `{ ... }`.
      const named = statement.find({ rule: { kind: "named_imports" } });
      const close = named.children().find((child: Node) => child.text() === "}");
      const specs = named
        .findAll({ rule: { kind: "import_specifier" } })
        .filter((spec: Node) => !isRemoved(spec));
      const lastSpec = specs[specs.length - 1];
      const at = lastSpec ? lastSpec.range().end.index : close.range().start.index;
      render = () => (lastSpec ? ", " : " ") + specifiers() + (lastSpec ? "" : " ");
      edit = {
        startPos: at,
        endPos: at,
        astEdit: {
          holes: [],
          origin: callerOrigin(),
          root: native.rootId(node),
          file: fileOf(node),
        },
      };
    } else {
      const imports = root
        .findAll({ rule: { kind: "import_statement" } })
        .filter((imp: Node) => !isRemoved(imp));
      const lastImport = imports[imports.length - 1];
      const at = lastImport
        ? lastImport.range().end.index
        : besideRemovals(node, firstCodeIndex(root));
      const clause = () =>
        request.name
          ? `{ ${specifiers()} }`
          : request.default
            ? names[0].local
            : `* as ${names[0].local}`;
      render = () => {
        const line = `import ${clause()} from ${quote}${request.from}${quote}${semi}`;
        return lastImport ? "\n" + line : line + "\n";
      };
      edit = {
        startPos: at,
        endPos: at,
        astEdit: {
          holes: [],
          origin: callerOrigin(),
          root: native.rootId(node),
          file: fileOf(node),
        },
      };
    }
    Object.defineProperty(edit, "insertedText", { get: render, enumerable: true });
    pending.set(planKey, { names, edit, render });
    return { name: local, edit };
  }

  /** Where code starts after leading comments such as a license or `"use client"`. */
  function firstCodeIndex(root: Node): number {
    for (const child of root.children()) {
      if (isComment(child)) continue;
      if (child.kind() === "expression_statement" && /^["']use /.test(child.text())) continue;
      if (child.kind() === "hash_bang_line") continue;
      return child.range().start.index;
    }
    return root.range().end.index;
  }

  function ensurePythonImport(
    node: Node,
    request: ImportRequest,
  ): { name: string; edit: any | null } {
    const root = node.getRoot().root();
    const module = request.from;
    const wanted = request.name ?? request.namespace ?? request.default!;
    for (const statement of root.findAll({ rule: { kind: "import_from_statement" } })) {
      if (statement.field("module_name")?.text() !== module || isRemoved(statement)) continue;
      for (const name of statement.fieldChildren("name")) {
        if (isRemoved(name)) continue;
        if (name.kind() === "aliased_import" && name.field("name")?.text() === wanted)
          return { name: name.field("alias").text(), edit: null };
        if (name.text() === wanted) return { name: wanted, edit: null };
      }
    }
    if (!request.name) {
      for (const statement of root.findAll({ rule: { kind: "import_statement" } })) {
        for (const name of statement.fieldChildren("name")) {
          if (isRemoved(name)) continue;
          if (name.kind() === "aliased_import" && name.field("name")?.text() === module)
            return { name: name.field("alias").text(), edit: null };
          if (name.text() === module) return { name: module, edit: null };
        }
      }
    }
    const local = freshName(node, request.name ? wanted : module.split(".").pop()!);
    const key = rootKey(node);
    if (!pendingImports.has(key)) pendingImports.set(key, new Map());
    const pending = pendingImports.get(key)!;
    const planKey = `${module}\0${request.name ? "from" : "import"}`;
    const plan = pending.get(planKey);
    if (plan && request.name) {
      plan.names.push({ name: wanted, local });
      return { name: local, edit: null };
    }
    const names = [{ name: wanted, local }];
    const as = (name: string, local: string) => (name === local ? name : `${name} as ${local}`);
    const imports = root
      .children()
      .filter((child: Node) => /import/.test(child.kind()) && !isRemoved(child));
    const lastImport = imports[imports.length - 1];
    const at = lastImport
      ? lastImport.range().end.index
      : besideRemovals(node, pythonCodeStart(root));
    const render = () => {
      const line = request.name
        ? `from ${module} import ${names.map(({ name, local }) => as(name, local)).join(", ")}`
        : `import ${as(module, local)}`;
      return lastImport ? "\n" + line : line + "\n";
    };
    const edit: any = {
      startPos: at,
      endPos: at,
      astEdit: { holes: [], origin: callerOrigin(), root: native.rootId(node), file: fileOf(node) },
    };
    Object.defineProperty(edit, "insertedText", { get: render, enumerable: true });
    pending.set(planKey, { names, edit, render });
    return { name: local, edit };
  }

  function pythonCodeStart(root: Node): number {
    for (const child of root.children()) {
      if (isComment(child)) continue;
      if (child.kind() === "expression_statement" && child.children()[0]?.kind() === "string")
        continue;
      if (child.kind() === "future_import_statement") continue;
      return child.range().start.index;
    }
    return root.range().end.index;
  }

  function ensureRustImport(
    node: Node,
    request: ImportRequest,
  ): { name: string; edit: any | null } {
    const root = node.getRoot().root();
    const path = request.name ? `${request.from}::${request.name}` : request.from;
    const wanted = request.name ?? request.from.split("::").pop()!;
    for (const decl of root.findAll({ rule: { kind: "use_declaration" } })) {
      if (isRemoved(decl)) continue;
      const text = decl.text().replace(/\s+/g, "");
      if (text === `use${path};`) return { name: wanted, edit: null };
      const alias = new RegExp(`^use${path.replace(/[$()*+.?[\\\]^{|}]/g, "\\$&")}as(\\w+);$`).exec(
        text,
      );
      if (alias) return { name: alias[1], edit: null };
      const group = new RegExp(
        `^use${request.from.replace(/[$()*+.?[\\\]^{|}]/g, "\\$&")}::\\{(.*)\\};$`,
      ).exec(text);
      if (group && request.name && group[1].split(",").includes(request.name))
        return { name: wanted, edit: null };
    }
    const local = freshName(node, wanted);
    const key = rootKey(node);
    if (!pendingImports.has(key)) pendingImports.set(key, new Map());
    const pending = pendingImports.get(key)!;
    const planKey = `${request.from}\0use`;
    const plan = pending.get(planKey);
    if (plan && request.name) {
      plan.names.push({ name: wanted, local });
      return { name: local, edit: null };
    }
    const names = [{ name: wanted, local }];
    const uses = root
      .findAll({ rule: { kind: "use_declaration" } })
      .filter((decl: Node) => decl.parent()?.equals(root) && !isRemoved(decl));
    const lastUse = uses[uses.length - 1];
    const at = lastUse ? lastUse.range().end.index : besideRemovals(node, rustCodeStart(root));
    const item = ({ name, local }: { name: string; local: string }) =>
      name === local ? name : `${name} as ${local}`;
    const render = () => {
      const line = !request.name
        ? `use ${request.from}${local === wanted ? "" : ` as ${local}`};`
        : names.length === 1
          ? `use ${request.from}::${item(names[0])};`
          : `use ${request.from}::{${names.map(item).join(", ")}};`;
      return lastUse ? "\n" + line : line + "\n";
    };
    const edit: any = {
      startPos: at,
      endPos: at,
      astEdit: { holes: [], origin: callerOrigin(), root: native.rootId(node), file: fileOf(node) },
    };
    Object.defineProperty(edit, "insertedText", { get: render, enumerable: true });
    pending.set(planKey, { names, edit, render });
    return { name: local, edit };
  }

  function rustCodeStart(root: Node): number {
    for (const child of root.children()) {
      if (isComment(child) || child.kind() === "inner_attribute_item") continue;
      return child.range().start.index;
    }
    return root.range().end.index;
  }

  return {
    code,
    builders,
    replace,
    remove,
    insertBefore: (node: Node, value: Value) => insertNear(node, value, "before"),
    insertAfter: (node: Node, value: Value) => insertNear(node, value, "after"),
    ensureImport,
    freshName,
  };
}
