/**
 * `root.builder`: node builders driven by a tree-sitter grammar, printing in
 * the style of the root's file.
 *
 * This file is shared by both hosts. The QuickJS runtime strips its types
 * and loads it the first time a root's `builder` is read
 * (`src/ast_grep/builders/mod.rs`); the npm package copies it in
 * (`crates/cli/npm/scripts/build.mjs`). It has no runtime imports: the host
 * passes `parse` and each language's table (`tables/<lang>.json`, written by
 * `scripts/generate-builders.mts`).
 *
 * A builder call such as `b.functionDeclaration({ name, async: true })` is
 * matched against the kind's rule from `grammar.json`: the search walks the
 * rule, takes fields from the input's named values, plain children from its
 * `children` list in order, and optional keywords from its boolean options,
 * and keeps the first walk that uses every input. The tokens of that walk are
 * printed with the language's spacing and layout hints.
 *
 * Expressions whose children are expressions are parsed back, and a child is
 * put in parentheses when the parser would read the text another way.
 */

// ---------------------------------------------------------------------------
// Tables written by scripts/generate-builders.mts

export type Rule =
  | [0, string] // STRING
  | [1, string] // SYMBOL
  | [2, Rule[]] // SEQ
  | [3, Rule[]] // CHOICE
  | [4, Rule] // REPEAT
  | [5, Rule] // REPEAT1
  | [6, string, Rule] // FIELD
  | [7, Rule, 0 | 1, string] // ALIAS (content, named, value)
  | [8] // BLANK
  | [9, string]; // PATTERN

export interface LanguageTable {
  name: string;
  rules: Record<string, Rule>;
  /** Kinds made by a named alias that have no rule of their own. */
  aliases: Record<string, Rule>;
  supertypes: Record<string, string[]>;
  /** Kinds with no fields and no named children. */
  leaves: string[];
  externals: string[];
  /** Kinds a builder can make with no input. */
  emptyKinds: string[];
}

// ---------------------------------------------------------------------------
// Public types

/** A node made by a builder. */
export interface Built<K extends string = string> {
  kind(): K;
  text(): string;
  /** The node's text, so a built node can go straight into a template string. */
  toString(): string;
}

/**
 * A node from the file being changed (an `SgNode`). Its kind is checked when
 * the builder runs, since `find()` seldom gives a narrow type.
 */
export interface ExistingNode {
  kind(): string;
  text(): string;
  range(): { start: { column: number } };
}

/** What a slot of kind `K` takes: a built node of that kind, or a node from the file. */
export type Child<K extends string = string> = Built<K> | ExistingNode;

export interface Style {
  /** Quote for new string literals. */
  quote: string;
  /** `";"` to end statements with a semicolon, `""` to leave it out. */
  semicolon: string;
  /** Whitespace of one indent level. */
  indentUnit: string;
  /** What `learnStyle` counted in a file. Without it the language's hints decide. */
  learned?: LearnedStyle;
}

/**
 * Counts `learnStyle` reads from a file. Keys join a parent kind and children,
 * each child by its kind (named) or its text (token), or `_` for any named child.
 */
export interface LearnedStyle {
  /** `parent left right` → how often the two touch, are a space apart, or on separate lines. */
  gaps: Record<string, [number, number, number]>;
  /**
   * Children in a row: `parent a b`, and `parent a token b` for style tokens.
   * The parent kind ends in a line break when the node spans several lines.
   */
  runs: Record<string, number>;
  /** Nodes of each kind. */
  nodes: Record<string, number>;
  /** `parent child` for kinds a builder can make empty → [empty, not empty] counts. */
  empties: Record<string, [number, number]>;
}

/** A node of a parsed file as `learnStyle` reads it: an `SgNode`. */
export interface SourceNode {
  /** `string | number` so an untyped `parse()` result fits. */
  kind(): string | number;
  isNamed(): boolean;
  text(): string;
  children(): SourceNode[];
  range(): {
    start: { line: number; column: number };
    end: { line: number; column: number };
  };
}

export const defaultStyle: Style = { quote: "'", semicolon: ";", indentUnit: "  " };

/** A node `parse` returns, as the builders read it. */
export interface ParsedNode extends SourceNode {
  find(matcher: { rule: { kind: string } }): ParsedNode | null;
  children(): ParsedNode[];
}

/** `parse(language, text)` of `codemod/ast-grep`. */
export type Parse = (language: string, text: string) => { root(): ParsedNode };

/** Hand-written facts about a language that its grammar does not hold. */
export interface LanguageHints {
  /** Language name `parse()` takes, to check expressions. */
  parseLanguage: string;
  /** Root kind; its children go one per line. */
  root: string;
  /** Kinds whose children go one per line, indented, between `{` and `}`. */
  blocks: string[];
  /** Kinds that print `{ a, b }` rather than `{a, b}`. */
  spacedBraces: string[];
  /** Tokens with a space on both sides, by parent kind. `"*"`: every token. */
  spaceAround: Record<string, string[] | "*">;
  /** Tokens followed by a space, by parent kind. */
  spaceAfter: Record<string, string[]>;
  /** Token pairs printed with nothing between them. */
  joined?: [string, string][];
  /** Text for hidden external tokens; `null` when the builder cannot print one. */
  externals: Record<string, (style: Style) => string | null>;
  /** Builders written by hand, e.g. `string` from an unquoted value. Return the text. */
  custom?: Record<string, (style: Style, ...args: never[]) => string>;
  /** How to check an expression and how to wrap one in parentheses. */
  parens?: {
    /** Kind of a parenthesized expression. */
    kind: string;
    /** Supertype of the kinds that are checked and wrapped. */
    supertype: string;
    /** Puts an expression where the parser reads it as one. */
    context: (text: string) => string;
  };
  /**
   * Tokens whose presence or choice is style, not meaning (a trailing `,`, `;`
   * or `,` between members). With a learned style, the file picks among them.
   */
  styleTokens?: string[];
  /** Kinds whose whitespace between children is content: strings, JSX children. */
  verbatim?: string[];
  /** Style the language reads from a file besides spacing, such as its quote. */
  fileStyle?: (root: SourceNode) => Partial<Style>;
}

/** Methods every language's builder object has besides its node kinds. */
export interface BuilderExtras {
  /**
   * Text used as it is. With no `kind` it fits any slot; nothing checks it.
   */
  raw(text: string, kind?: string): Built<never>;
  /** Builds a node by kind name. */
  build(kind: string, input?: unknown): Built;
  /** The same builders with another quote, semicolon or indent. */
  withStyle(style: Partial<Style>): this;
  /**
   * The same builders printing like `root`'s file: its quote, semicolons and
   * indent, the spacing it puts between each pair of children, where it
   * breaks lines before braces, which style tokens it writes (trailing
   * commas, member separators), and whether it writes empty optional parts
   * such as the `()` of `new A()`.
   */
  learnStyle(root: SourceNode): this;
  readonly style: Style;
}

// ---------------------------------------------------------------------------
// Inputs

const BUILT = Symbol("built");
const RAW = Symbol("raw");

/** A normalized input: a node (`k` kind, `t` text) or a bare string (`s`). */
type Value = { k: string; t: string; s?: undefined } | { s: string; k?: undefined; t?: undefined };

interface Input {
  /** Kind being built, or `""` inside a field's value. */
  kind: string;
  children: Value[];
  fields: Record<string, Value[]>;
  flags: Set<string>;
  /** Second pass: a required field with no value is built empty. */
  defaults: boolean;
}

/**
 * A printed piece: a token (no `k`) or a node. `alts` marks a choice among
 * style tokens (`""` for none), decided once the whole walk is known.
 */
interface Item {
  k?: string;
  t: string;
  alts?: string[];
}

interface State {
  /** Next child. */
  ci: number;
  /** Next value of each field. */
  fi: Readonly<Record<string, number>>;
  /** Optional keywords printed so far. */
  used: readonly string[];
  /** How many inputs this walk has used. */
  n: number;
  /** How many required fields this walk built empty. */
  d: number;
}

type Walk = Generator<[Item[], State]>;

const MAX_INLINE_DEPTH = 40;
const MAX_DEFAULT_CANDIDATES = 64;
/** Nodes with children `learnStyle` reads, from the top of the file: style shows long before. */
const MAX_LEARNED_NODES = 5000;
const WORD_CHAR = /[\p{L}\p{N}_$]/u;
const NO_SPACE_AFTER_KEYWORD = new Set([";", ",", ")", "]", ".", ":", "?", "!"]);
const BRACKETS = new Set(["(", ")", "[", "]", "{", "}"]);
/** Joins the parts of a learned key. */
const SEP = "\u0001";
const START = "\u0002start";
const END = "\u0002end";
const ANY = "_";

/** How `learnStyle` and the printer name a child in a key. */
function childKey(named: boolean, kind: string, text: string, general: boolean): string {
  if (!named) return text;
  return general || kind === "*" ? ANY : kind;
}

const itemKey = (item: Item, general: boolean) => childKey(!!item.k, item.k ?? "", item.t, general);

/** Keys of the gap between two children, most specific first. */
function gapKeys(parent: string, a: [boolean, string, string], b: [boolean, string, string]) {
  const ka = childKey(a[0], a[1], a[2], false);
  const kb = childKey(b[0], b[1], b[2], false);
  const ga = childKey(a[0], a[1], a[2], true);
  const gb = childKey(b[0], b[1], b[2], true);
  const keys = [[parent, ka, kb].join(SEP)];
  if (ga !== ka || gb !== kb) keys.push([parent, ga, gb].join(SEP));
  if (!(a[0] && b[0])) keys.push(["*", ga, gb].join(SEP));
  return keys;
}

/** Comments sit anywhere, so they are no evidence of spacing or order. */
const isExtra = (node: SourceNode) => node.isNamed() && String(node.kind()).includes("comment");

/** The most common step by which a line is indented more than the line before. */
function learnIndent(text: string): string | null {
  const counts = new Map<string, number>();
  let previous = "";
  for (const line of text.split("\n")) {
    if (line.trim() === "") continue;
    const indent = /^[ \t]*/.exec(line)![0];
    if (indent.length > previous.length && indent.startsWith(previous)) {
      const step = indent.slice(previous.length);
      counts.set(step, (counts.get(step) ?? 0) + 1);
    }
    previous = indent;
  }
  let best: string | null = null;
  for (const [step, count] of counts) if (best === null || count > counts.get(best)!) best = step;
  return best;
}

function isChild(value: unknown): value is Built & { range?: () => { start: { column: number } } } {
  return (
    typeof value === "object" &&
    value !== null &&
    typeof (value as Built).kind === "function" &&
    typeof (value as Built).text === "function"
  );
}

/**
 * Lines after the first keep the indentation they had in their file. Strip the
 * node's own column so the text starts at column 0 like a built node's.
 */
function dedent(text: string, column: number): string {
  if (column <= 0 || !text.includes("\n")) return text;
  return text
    .split("\n")
    .map((line, i) => {
      if (i === 0) return line;
      let cut = 0;
      while (cut < column && (line[cut] === " " || line[cut] === "\t")) cut++;
      return line.slice(cut);
    })
    .join("\n");
}

function toValue(value: unknown): Value {
  if (typeof value === "string") return { s: value };
  if (isChild(value)) {
    const raw = (value as { [RAW]?: boolean })[RAW];
    let text = value.text();
    if (!(value as { [BUILT]?: boolean })[BUILT] && typeof value.range === "function") {
      text = dedent(text, value.range().start.column);
    }
    return { k: raw ? "*" : value.kind(), t: text };
  }
  throw new TypeError(`Expected a node or a string, got ${JSON.stringify(value)}`);
}

function describeValue(value: Value): string {
  return value.s !== undefined ? JSON.stringify(value.s) : `${value.k} ${JSON.stringify(value.t)}`;
}

/** `returnType` → `return_type`: builders and fields take either spelling. */
function snakeCase(name: string): string {
  return name.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`);
}

/** Field names such as `constructor` must not read `Object.prototype`. */
function ownValue<T>(record: Readonly<Record<string, T>>, key: string): T | undefined {
  return Object.prototype.hasOwnProperty.call(record, key) ? record[key] : undefined;
}

function indentLines(text: string, unit: string): string {
  return text
    .split("\n")
    .map((line) => (line === "" ? line : unit + line))
    .join("\n");
}

/** Escapes text for a `u`-flag regex, where escaping anything else (such as `-`) is an error. */
function escapeRegex(text: string): string {
  return text.replace(/[\\^$.*+?()[\]{}|/]/g, "\\$&");
}

// ---------------------------------------------------------------------------

export function createBuilders<B>(
  table: LanguageTable,
  hints: LanguageHints,
  parse: Parse,
  style: Style = defaultStyle,
): B & BuilderExtras {
  const leaves = new Set(table.leaves);
  const externals = new Set(table.externals);
  const emptyKinds = new Set(table.emptyKinds);
  const blocks = new Set(hints.blocks);
  const spacedBraces = new Set(hints.spacedBraces);
  const styleTokens = new Set(hints.styleTokens ?? []);
  const verbatim = new Set(hints.verbatim ?? []);
  const learned = style.learned;

  /** A kind's rule. An alias-only kind (`interface_body`) uses the rule it renames (`object_type`). */
  const ruleOf = (kind: string): Rule | undefined => {
    const own = table.rules[kind];
    if (own) return own;
    const alias = table.aliases[kind];
    if (alias && alias[0] === 1 && table.rules[alias[1]]) return table.rules[alias[1]];
    return alias;
  };

  const isHidden = (name: string) =>
    name.startsWith("_") &&
    !(name in table.supertypes) &&
    !externals.has(name) &&
    name in table.rules;

  // ----- kinds a slot accepts

  const expandCache = new Map<string, Set<string>>();
  const expand = (kind: string): Set<string> => {
    let found = expandCache.get(kind);
    if (found) return found;
    found = new Set([kind]);
    expandCache.set(kind, found);
    const subs = table.supertypes[kind] ?? table.supertypes[kind.replace(/^_/, "")] ?? [];
    for (const sub of subs) for (const k of expand(sub)) found.add(k);
    return found;
  };

  // ----- leaves: which text a leaf kind accepts

  const regexCache = new Map<string, RegExp | null>();
  const toRegex = (rule: Rule, seen: Set<string>): string => {
    switch (rule[0]) {
      case 0:
        return escapeRegex(rule[1]);
      case 9:
        return `(?:${rule[1]})`;
      case 2:
        return rule[1].map((m) => toRegex(m, seen)).join("");
      case 3:
        return `(?:${rule[1].map((m) => toRegex(m, seen)).join("|")})`;
      case 4:
        return `(?:${toRegex(rule[1], seen)})*`;
      case 5:
        return `(?:${toRegex(rule[1], seen)})+`;
      case 6:
        return toRegex(rule[2], seen);
      case 7:
        return toRegex(rule[1], seen);
      case 8:
        return "";
      case 1: {
        const target = table.rules[rule[1]];
        if (!target || seen.has(rule[1])) throw new Error("no regex");
        seen.add(rule[1]);
        return toRegex(target, seen);
      }
    }
  };
  /** `null` when any text is accepted (an external token, or no usable regex). */
  const leafRegex = (kind: string): RegExp | null => {
    if (regexCache.has(kind)) return regexCache.get(kind)!;
    let regex: RegExp | null = null;
    const rule = ruleOf(kind);
    if (rule) {
      try {
        regex = new RegExp(`^(?:${toRegex(rule, new Set([kind]))})$`, "u");
      } catch {
        regex = null;
      }
    }
    regexCache.set(kind, regex);
    return regex;
  };
  const fixedText = (kind: string): string | null => {
    const rule = ruleOf(kind);
    return rule && rule[0] === 0 ? rule[1] : null;
  };
  const leafAccepts = (kind: string, text: string): boolean => {
    const fixed = fixedText(kind);
    if (fixed !== null) return fixed === text;
    const regex = leafRegex(kind);
    return regex === null || regex.test(text);
  };
  /** The leaf kind a bare string takes in a slot of `kind`, fixed-text kinds first. */
  const leafFor = (kind: string, text: string): string | null => {
    const candidates = [...expand(kind)].filter((k) => leaves.has(k));
    const fixed = candidates.find((k) => fixedText(k) === text);
    if (fixed) return fixed;
    return candidates.find((k) => fixedText(k) === null && leafAccepts(k, text)) ?? null;
  };

  // ----- optional keywords

  const pureCache = new WeakMap<Rule, boolean>();
  const isPure = (rule: Rule, depth = 0): boolean => {
    const cached = pureCache.get(rule);
    if (cached !== undefined) return cached;
    let pure: boolean;
    switch (rule[0]) {
      case 0:
      case 8:
        pure = true;
        break;
      case 9:
      case 6:
        pure = false;
        break;
      case 1:
        pure =
          isHidden(rule[1]) && depth < MAX_INLINE_DEPTH && isPure(table.rules[rule[1]]!, depth + 1);
        break;
      case 2:
      case 3:
        pure = rule[1].every((m) => isPure(m, depth));
        break;
      case 4:
      case 5:
        pure = isPure(rule[1], depth);
        break;
      case 7:
        pure = rule[2] === 0;
        break;
    }
    pureCache.set(rule, pure);
    return pure;
  };
  const flagKey = (rule: Rule): string => {
    const parts: string[] = [];
    const walk = (r: Rule) => {
      if (r[0] === 0) parts.push(r[1]);
      else if (r[0] === 1) walk(table.rules[r[1]]!);
      else if (r[0] === 2) r[1].forEach(walk);
      else if (r[0] === 3) walk(r[1][0]!);
      else if (r[0] === 7) parts.push(r[3]);
    };
    walk(rule);
    return parts.join(" ");
  };

  // ----- the search

  const advanceChild = (st: State): State => ({ ...st, ci: st.ci + 1, n: st.n + 1 });

  /** A named node slot (`kind`) filled by the next child. */
  function* slot(kind: string, st: State, cx: Input): Walk {
    const next = cx.children[st.ci];
    if (!next) return;
    const item = fill(kind, next);
    if (item) yield [[item], advanceChild(st)];
  }

  function fill(kind: string, value: Value): Item | null {
    if (value.s !== undefined) {
      const leaf = leafFor(kind, value.s);
      return leaf ? { k: leaf, t: value.s } : null;
    }
    if (value.k === "*" || expand(kind).has(value.k)) return { k: value.k, t: value.t };
    return null;
  }

  function* walk(rule: Rule, st: State, cx: Input, depth: number): Walk {
    switch (rule[0]) {
      case 0: {
        // A bare string child equal to the token is the token: `operator: "+"`.
        const next = cx.children[st.ci];
        if (next && next.s === rule[1]) yield [[{ t: rule[1] }], advanceChild(st)];
        yield [[{ t: rule[1] }], st];
        return;
      }
      case 8:
        yield [[], st];
        return;
      case 9: {
        const next = cx.children[st.ci];
        if (next?.s !== undefined && new RegExp(`^(?:${rule[1]})$`, "u").test(next.s)) {
          yield [[{ t: next.s }], advanceChild(st)];
        }
        return;
      }
      case 2:
        yield* sequence(rule[1], 0, st, cx, depth);
        return;
      case 3:
        yield* choice(rule[1], st, cx, depth);
        return;
      case 4:
        yield* repeat(rule[1], st, cx, depth, 0);
        return;
      case 5:
        yield* repeat(rule[1], st, cx, depth, 1);
        return;
      case 6:
        yield* field(rule[1], rule[2], st, cx, depth);
        return;
      case 7:
        yield* alias(rule, st, cx, depth);
        return;
      case 1: {
        const name = rule[1];
        if (isHidden(name)) {
          if (depth < MAX_INLINE_DEPTH) yield* walk(table.rules[name]!, st, cx, depth + 1);
          return;
        }
        if (externals.has(name) && name.startsWith("_")) {
          const text = hints.externals[name]?.(style) ?? null;
          if (text !== null) yield [text ? [{ t: text }] : [], st];
          return;
        }
        yield* slot(name, st, cx);
        return;
      }
    }
  }

  function* sequence(members: Rule[], i: number, st: State, cx: Input, depth: number): Walk {
    if (i === members.length) {
      yield [[], st];
      return;
    }
    for (const [head, s1] of walk(members[i]!, st, cx, depth)) {
      for (const [tail, s2] of sequence(members, i + 1, s1, cx, depth)) {
        yield [head.concat(tail), s2];
      }
    }
  }

  /**
   * Alternatives are tried in this order: optional keywords the input asks
   * for, alternatives that take input, plain tokens (only when the choice is
   * required), and last the empty alternative.
   */
  function* choice(members: Rule[], st: State, cx: Input, depth: number): Walk {
    const alts = styleAlternatives(members, cx, depth);
    if (alts) {
      yield [[{ t: alts[0]!, alts }], st];
      return;
    }
    yield* choiceInOrder(members, st, cx, depth);
  }

  /**
   * With a learned style, a choice whose alternatives print only style tokens
   * (`optional(",")`, `choice(",", ";")`) becomes one item that lists them,
   * in the order the search would try them. `null` for any other choice.
   */
  const alternativesCache = new WeakMap<Rule[], string[] | null>();
  function styleAlternatives(members: Rule[], cx: Input, depth: number): string[] | null {
    if (!learned || styleTokens.size === 0) return null;
    if (members.some((m) => m[0] !== 8 && isPure(m) && cx.flags.has(flagKey(m)))) return null;
    if (alternativesCache.has(members)) return alternativesCache.get(members)!;
    let alts: string[] | null = null;
    if (members.every((m) => takesNoInput(m, depth))) {
      const empty: Input = {
        kind: "",
        children: [],
        fields: {},
        flags: new Set(),
        defaults: false,
      };
      const texts: string[] = [];
      let ok = true;
      for (const [items] of choiceInOrder(
        members,
        { ci: 0, fi: {}, used: [], n: 0, d: 0 },
        empty,
        depth,
      )) {
        // A nested style choice (`optional(choice(",", ";"))`) brings its own alternatives.
        const options =
          items.length === 1 && items[0]!.alts ? items[0]!.alts : [items.map((i) => i.t).join("")];
        if (items.length > 1 || options.some((text) => text !== "" && !styleTokens.has(text))) {
          ok = false;
          break;
        }
        for (const text of options) if (!texts.includes(text)) texts.push(text);
      }
      if (ok && texts.length > 1) alts = texts;
    }
    alternativesCache.set(members, alts);
    return alts;
  }

  function* choiceInOrder(members: Rule[], st: State, cx: Input, depth: number): Walk {
    const hasBlank = members.some((m) => m[0] === 8);
    for (const member of members) {
      if (member[0] === 8 || !isPure(member)) continue;
      const key = flagKey(member);
      if (!cx.flags.has(key) || st.used.includes(key)) continue;
      const marked = { ...st, used: [...st.used, key], n: st.n + 1 };
      yield* walk(member, marked, cx, depth);
    }
    for (const member of members) {
      if (!isPure(member)) yield* walk(member, st, cx, depth);
    }
    if (!hasBlank) {
      // Inside an alternative a flag chose (`static`), its token comes first.
      const chosen = members.filter((m) => isPure(m) && st.used.includes(flagKey(m)));
      const others = members.filter((m) => isPure(m) && !cx.flags.has(flagKey(m)));
      for (const member of [...chosen, ...others]) yield* walk(member, st, cx, depth);
    } else {
      yield [[], st];
    }
  }

  /** Longest first. Every round after the required ones must use some input. */
  function* repeat(content: Rule, st: State, cx: Input, depth: number, min: number): Walk {
    for (const [items, next] of walk(content, st, cx, depth)) {
      if (next.n === st.n && min <= 0) continue;
      for (const [rest, end] of repeat(content, next, cx, depth, min - 1)) {
        yield [items.concat(rest), end];
      }
    }
    if (min <= 0) yield [[], st];
  }

  /** Walks `content` with `value` as the only child and yields what it prints. */
  function* single(content: Rule, value: Value, depth: number): Generator<Item[]> {
    const sub: Input = {
      kind: "",
      children: [value],
      fields: {},
      flags: new Set(),
      defaults: false,
    };
    const start: State = { ci: 0, fi: {}, used: [], n: 0, d: 0 };
    for (const [items, end] of walk(content, start, sub, depth)) {
      if (end.ci === 1) yield items;
    }
  }

  function* field(name: string, content: Rule, st: State, cx: Input, depth: number): Walk {
    const values = ownValue(cx.fields, name) ?? [];
    const index = ownValue(st.fi, name) ?? 0;
    if (index < values.length) {
      const next: State = { ...st, fi: { ...st.fi, [name]: index + 1 }, n: st.n + 1 };
      for (const items of single(content, values[index]!, depth)) yield [items, next];
      return;
    }
    // No value: the field may be optional inside (`arguments` of `new A`).
    // The file may write it empty anyway (`new A()`).
    if (printsNothing(content, depth)) {
      const kind = defaultKind(content);
      if (kind && writesEmpty(cx.kind, kind)) {
        yield [[{ k: kind, t: build(kind, undefined).text() }], st];
      }
      yield [[], st];
      return;
    }
    if (cx.defaults) {
      const kind = defaultKind(content);
      if (kind) yield [[{ k: kind, t: build(kind, undefined).text() }], { ...st, d: st.d + 1 }];
    }
  }

  /** True when the file writes `child` empty in `parent` more often than it leaves it out. */
  function writesEmpty(parent: string, child: string): boolean {
    const counts = learned && ownValue(learned.empties, parent + SEP + child);
    if (!learned || !counts) return false;
    const absent = (ownValue(learned.nodes, parent) ?? 0) - counts[0] - counts[1];
    return counts[0] > absent;
  }

  function printsNothing(content: Rule, depth: number): boolean {
    const empty: Input = { kind: "", children: [], fields: {}, flags: new Set(), defaults: false };
    const start: State = { ci: 0, fi: {}, used: [], n: 0, d: 0 };
    for (const [items] of walk(content, start, empty, depth)) if (items.length === 0) return true;
    return false;
  }

  function defaultKind(content: Rule): string | null {
    if (content[0] === 1) return emptyKinds.has(content[1]) ? content[1] : null;
    if (content[0] === 3) {
      for (const member of content[1]) {
        const kind = defaultKind(member);
        if (kind) return kind;
      }
    }
    return null;
  }

  function* alias(rule: [7, Rule, 0 | 1, string], st: State, cx: Input, depth: number): Walk {
    const [, content, named, kind] = rule;
    if (!named) {
      yield [[{ t: kind }], st];
      return;
    }
    const next = cx.children[st.ci];
    if (!next) return;
    if (next.s !== undefined) {
      if (leafAccepts(kind, next.s)) yield [[{ k: kind, t: next.s }], advanceChild(st)];
      return;
    }
    if (next.k === kind || next.k === "*") {
      yield [[{ k: kind, t: next.t }], advanceChild(st)];
      return;
    }
    // Lenient: `identifier` where the grammar renames it (`property_identifier`).
    for (const items of single(content, next, depth)) {
      yield [[{ k: kind, t: items.map((i) => i.t).join("") }], advanceChild(st)];
      return;
    }
  }

  // ----- printing

  function spaceBetween(kind: string, prev: Item, next: Item): string {
    const a = prev.t;
    const b = next.t;
    if (!a || !b) return "";
    const last = a[a.length - 1]!;
    const first = b[0]!;
    if (!prev.k && !next.k && hints.joined?.some(([x, y]) => x === a && y === b)) return "";
    const around = hints.spaceAround[kind];
    const spacedToken = (item: Item) =>
      !item.k &&
      around !== undefined &&
      (around === "*" ? !BRACKETS.has(item.t) : around.includes(item.t));
    if (spacedToken(prev) || spacedToken(next)) return " ";
    if (!prev.k && hints.spaceAfter[kind]?.includes(a)) return " ";
    if (WORD_CHAR.test(last) && WORD_CHAR.test(first)) return " ";
    if (!prev.k && (a === "," || a === ";")) return /[)\]}]/.test(first) ? "" : " ";
    if (first === "{" && (WORD_CHAR.test(last) || last === ")")) return " ";
    if (")]}".includes(last) && WORD_CHAR.test(first)) return " ";
    // A keyword token followed by punctuation: `if (`, `return -1`, `from '…'`.
    if (
      !prev.k &&
      WORD_CHAR.test(a[0]!) &&
      WORD_CHAR.test(last) &&
      !NO_SPACE_AFTER_KEYWORD.has(first)
    ) {
      return " ";
    }
    if ((last === "+" || last === "-") && first === last) return " ";
    if (last === "/" && (first === "/" || first === "*")) return " ";
    return "";
  }

  /** Whitespace a learned style puts here, or `null` when the file says nothing. */
  function learnedGap(kind: string, prev: Item, next: Item): string | null {
    if (!learned || verbatim.has(kind)) return null;
    const keys = gapKeys(kind, [!!prev.k, prev.k ?? "", prev.t], [!!next.k, next.k ?? "", next.t]);
    // A line break only before or after a block (`)\n{`, `}\nelse`): elsewhere
    // the file's line breaks come from line length, which a builder does not know.
    if ((prev.k && blocks.has(prev.k)) || (next.k && blocks.has(next.k))) {
      const counts = keys.map((key) => ownValue(learned.gaps, key)).find(Boolean);
      if (counts && counts[2] > counts[0] + counts[1]) return "\n";
    }
    for (const key of keys) {
      const counts = ownValue(learned.gaps, key);
      if (!counts || counts[0] === counts[1]) continue;
      if (counts[1] > counts[0]) return " ";
      return mustSpace(prev.t, next.t) ? " " : "";
    }
    return null;
  }

  /** Text that would read as one token if nothing were between them. */
  function mustSpace(a: string, b: string): boolean {
    const last = a[a.length - 1];
    const first = b[0];
    if (!last || !first) return false;
    if (WORD_CHAR.test(last) && WORD_CHAR.test(first)) return true;
    if ((last === "+" || last === "-") && first === last) return true;
    return last === "/" && (first === "/" || first === "*");
  }

  function separator(kind: string, prev: Item, next: Item, fallback: () => string): string {
    if (!prev.t || !next.t) return "";
    return learnedGap(kind, prev, next) ?? fallback();
  }

  /**
   * Picks each style-token choice by what the file writes between the same
   * neighbours in the same kind of parent, then with any named neighbour.
   * The first alternative when the file has no such place.
   */
  function decideStyleTokens(kind: string, items: Item[]): Item[] {
    if (!learned || !items.some((i) => i.alts)) return items;
    const lines =
      (blocks.has(kind) && items.some((i) => i.k)) || items.some((i) => i.t.includes("\n"));
    const parent = kind + (lines ? "\n" : "");
    const out: Item[] = [];
    items.forEach((item, i) => {
      if (!item.alts) {
        out.push(item);
        return;
      }
      const prev = out[out.length - 1];
      const next = items.slice(i + 1).find((x) => !x.alts);
      let pick = item.alts[0]!;
      for (const general of [false, true]) {
        const p = prev ? itemKey(prev, general) : START;
        const n = next ? itemKey(next, general) : END;
        const scores = item.alts.map(
          (alt) =>
            ownValue(learned.runs, (alt ? [parent, p, alt, n] : [parent, p, n]).join(SEP)) ?? 0,
        );
        const best = Math.max(...scores);
        if (best > 0) {
          pick = item.alts[scores.indexOf(best)]!;
          break;
        }
      }
      if (pick) out.push({ t: pick });
    });
    return out;
  }

  function render(kind: string, items: Item[]): string {
    if (kind === hints.root) return items.map((i) => i.t).join("\n");
    const open = items.findIndex((i) => !i.k && i.t === "{");
    let close = -1;
    for (let i = items.length - 1; i > open; i--) {
      if (!items[i]!.k && items[i]!.t === "}") {
        close = i;
        break;
      }
    }
    const hasInner = open >= 0 && close > open + 1;
    const block = blocks.has(kind) && hasInner && items.slice(open + 1, close).some((i) => i.k);
    const spaced = spacedBraces.has(kind) && hasInner;
    let out = "";
    items.forEach((item, i) => {
      if (i === 0) {
        out += item.t;
        return;
      }
      const prev = items[i - 1]!;
      if (block && i > open && i <= close) {
        if (i === close) out += "\n" + item.t;
        else if (item.k) out += "\n" + indentLines(item.t, style.indentUnit);
        else out += separator(kind, prev, item, () => spaceBetween(kind, prev, item)) + item.t;
        return;
      }
      const sep = separator(kind, prev, item, () =>
        spaced && (i === open + 1 || i === close) ? " " : spaceBetween(kind, prev, item),
      );
      out += sep + item.t;
    });
    return out;
  }

  // ----- parentheses

  const isExpression = (kind: string) =>
    hints.parens !== undefined && expand(hints.parens.supertype).has(kind);

  /** True when the parser reads `text` back as `kind` with the same children. */
  function readsBack(kind: string, items: Item[], text: string): boolean {
    const parens = hints.parens!;
    const root = parse(hints.parseLanguage, parens.context(text)).root();
    const wrapper = root.find({ rule: { kind: parens.kind } });
    const node = wrapper?.children().find((c) => c.isNamed());
    if (!node || node.kind() !== kind || node.text() !== text) return false;
    const expected = items.filter((i) => i.k).map((i) => i.t);
    const actual = node
      .children()
      .filter((c) => c.isNamed() && c.kind() !== "comment")
      .map((c) => c.text());
    return expected.length === actual.length && expected.every((t, i) => t === actual[i]);
  }

  /**
   * Puts children in parentheses until the text reads back as built: one child
   * at a time first, then all of them.
   */
  function parenthesize(kind: string, items: Item[]): string {
    const text = render(kind, items);
    if (!isExpression(kind)) return text;
    const parensKind = hints.parens!.kind;
    const candidates = items
      .map((item, i) =>
        item.k && item.k !== parensKind && isExpression(item.k) && !leaves.has(item.k) ? i : -1,
      )
      .filter((i) => i >= 0);
    if (candidates.length === 0 || readsBack(kind, items, text)) return text;
    const wrap = (indexes: number[]) =>
      items.map((item, i) => (indexes.includes(i) ? { k: parensKind, t: `(${item.t})` } : item));
    const attempts = [...candidates.map((i) => [i]), candidates];
    for (const indexes of attempts) {
      const wrapped = wrap(indexes);
      const wrappedText = render(kind, wrapped);
      if (readsBack(kind, wrapped, wrappedText)) return wrappedText;
    }
    throw new Error(
      `${kind} prints as ${JSON.stringify(text)}, which does not parse back as ${kind}`,
    );
  }

  // ----- learning a file's style

  /** A child as the learner reads it, each bridge call made once. */
  interface Seen {
    node: SourceNode;
    named: boolean;
    kind: string;
    extra: boolean;
    start: { line: number; column: number };
    end: { line: number; column: number };
  }

  function see(node: SourceNode): Seen {
    const named = node.isNamed();
    const kind = String(node.kind());
    const { start, end } = node.range();
    return { node, named, kind, extra: named && kind.includes("comment"), start, end };
  }

  function learn(root: SourceNode): LearnedStyle {
    const out: LearnedStyle = { gaps: {}, runs: {}, nodes: {}, empties: {} };
    const add = (key: string) => {
      out.runs[key] = (ownValue(out.runs, key) ?? 0) + 1;
    };
    const describe = (c: Seen): [boolean, string, string] => [c.named, c.kind, c.kind];
    const stack = [see(root)];
    let budget = MAX_LEARNED_NODES;
    while (stack.length > 0 && budget > 0) {
      const { node, kind, named, start, end } = stack.pop()!;
      if (kind === "ERROR" || !named) continue;
      const children = node.children().map(see);
      if (children.length === 0) continue;
      budget--;
      // Reversed, so nodes are read in the order they appear.
      for (let i = children.length - 1; i >= 0; i--) stack.push(children[i]!);
      if (verbatim.has(kind)) continue;
      out.nodes[kind] = (ownValue(out.nodes, kind) ?? 0) + 1;

      // Gaps between children that touch (no comment between them).
      for (let i = 1; i < children.length; i++) {
        const a = children[i - 1]!;
        const b = children[i]!;
        if (a.extra || b.extra) continue;
        const gap = b.start.line > a.end.line ? 2 : b.start.column > a.end.column ? 1 : 0;
        for (const key of gapKeys(kind, describe(a), describe(b))) {
          const counts = (out.gaps[key] ??= [0, 0, 0]);
          counts[gap]++;
        }
      }

      // Children in a row, and style tokens between their neighbours.
      const row = children.filter((c) => !c.extra);
      const parent = kind + (end.line > start.line ? "\n" : "");
      const keyAt = (i: number, general: boolean) => {
        if (i < 0) return START;
        if (i >= row.length) return END;
        const c = row[i]!;
        return childKey(c.named, c.kind, c.kind, general);
      };
      for (let i = -1; i < row.length; i++) {
        const keys = new Set<string>();
        for (const general of [false, true]) {
          keys.add([parent, keyAt(i, general), keyAt(i + 1, general)].join(SEP));
          const middle = row[i];
          if (middle && !middle.named && styleTokens.has(middle.kind)) {
            keys.add([parent, keyAt(i - 1, general), middle.kind, keyAt(i + 1, general)].join(SEP));
          }
        }
        keys.forEach(add);
      }

      // Parts a builder can make empty: written empty, or with something in them.
      for (const child of row) {
        if (!child.named || !emptyKinds.has(child.kind)) continue;
        const empty = !child.node.children().some((c) => c.isNamed() && !isExtra(c));
        const counts = (out.empties[kind + SEP + child.kind] ??= [0, 0]);
        counts[empty ? 0 : 1]++;
      }
    }
    return out;
  }

  // ----- builders

  function makeBuilt<K extends string>(kind: K, text: string): Built<K> {
    return {
      [BUILT]: true,
      kind: () => kind,
      text: () => text,
      toString: () => text,
    } as Built<K>;
  }

  function normalize(input: unknown, kind = ""): Input {
    const cx: Input = { kind, children: [], fields: {}, flags: new Set(), defaults: false };
    if (input === undefined || input === null) return cx;
    if (Array.isArray(input)) {
      cx.children = input.map(toValue);
      return cx;
    }
    if (typeof input !== "object")
      throw new TypeError(`Expected an object or a list, got ${String(input)}`);
    for (const [key, value] of Object.entries(input)) {
      if (value === undefined || value === null || value === false) continue;
      if (key === "children") cx.children = (value as unknown[]).map(toValue);
      else if (value === true) cx.flags.add(key);
      else cx.fields[snakeCase(key)] = (Array.isArray(value) ? value : [value]).map(toValue);
    }
    return cx;
  }

  /**
   * The first walk that uses every input. With defaults on, the walk that
   * builds the fewest fields empty among the first few, so an optional field
   * stays out rather than being filled.
   */
  function solve(rule: Rule, cx: Input): Item[] | null {
    const start: State = { ci: 0, fi: {}, used: [], n: 0, d: 0 };
    let best: [Item[], number] | null = null;
    let seen = 0;
    for (const [items, end] of walk(rule, start, cx, 0)) {
      const allChildren = end.ci === cx.children.length;
      const allFields = Object.entries(cx.fields).every(
        ([name, values]) => (ownValue(end.fi, name) ?? 0) === values.length,
      );
      const allFlags = [...cx.flags].every((flag) => end.used.includes(flag));
      if (!allChildren || !allFields || !allFlags) continue;
      if (!cx.defaults) return items;
      if (!best || end.d < best[1]) best = [items, end.d];
      if (end.d <= 1 || ++seen >= MAX_DEFAULT_CANDIDATES) break;
    }
    return best ? best[0] : null;
  }

  function describe(cx: Input): string {
    const parts: string[] = [];
    for (const [name, values] of Object.entries(cx.fields)) {
      parts.push(`${name}: ${values.map(describeValue).join(", ")}`);
    }
    if (cx.children.length) parts.push(`children: ${cx.children.map(describeValue).join(", ")}`);
    for (const flag of cx.flags) parts.push(`${flag}: true`);
    return parts.length ? `{ ${parts.join("; ")} }` : "no input";
  }

  /** Rules that print only tokens (`debugger;`): no fields, children or free text. */
  const takesNoInput = (rule: Rule, depth = 0): boolean => {
    switch (rule[0]) {
      case 0:
      case 8:
        return true;
      case 9:
      case 6:
        return false;
      case 1:
        if (externals.has(rule[1]) && rule[1].startsWith("_")) return true;
        return (
          isHidden(rule[1]) &&
          depth < MAX_INLINE_DEPTH &&
          takesNoInput(table.rules[rule[1]]!, depth + 1)
        );
      case 2:
      case 3:
        return rule[1].every((m) => takesNoInput(m, depth));
      case 4:
      case 5:
        return takesNoInput(rule[1], depth);
      case 7:
        return rule[2] === 0;
    }
  };

  function build(kind: string, input: unknown): Built {
    const leafRule = leaves.has(kind) ? ruleOf(kind) : undefined;
    if (leafRule && leafRule[0] !== 0 && takesNoInput(leafRule)) {
      const items = solve(leafRule, normalize(undefined));
      if (!items) throw new Error(`Cannot build ${kind}`);
      const text = render(kind, items);
      if (input === undefined || input === text) return makeBuilt(kind, text);
      // Text picks one of several forms (`import.meta` rather than `new.target`).
      if (typeof input === "string" && leafRegex(kind)?.test(input)) return makeBuilt(kind, input);
      throw new Error(`${JSON.stringify(input)} is not a valid ${kind}`);
    }
    if (leaves.has(kind)) {
      const fixed = fixedText(kind);
      if (fixed !== null && input !== undefined && input !== fixed) {
        throw new Error(`${kind} is always ${JSON.stringify(fixed)}, not ${JSON.stringify(input)}`);
      }
      const text = fixed ?? input;
      if (typeof text !== "string") throw new TypeError(`${kind} takes its text as a string`);
      if (!leafAccepts(kind, text))
        throw new Error(`${JSON.stringify(text)} is not a valid ${kind}`);
      return makeBuilt(kind, text);
    }
    const rule = ruleOf(kind);
    if (!rule || kind.startsWith("_")) throw new Error(`${table.name} has no node kind ${kind}`);
    const cx = normalize(input, kind);
    const items = solve(rule, cx) ?? solve(rule, { ...cx, defaults: true });
    if (!items) throw new Error(`Cannot build ${kind} from ${describe(cx)}`);
    return makeBuilt(kind, parenthesize(kind, decideStyleTokens(kind, items)));
  }

  const extras: BuilderExtras = {
    raw(text: string, kind?: string) {
      return {
        [RAW]: kind === undefined,
        ...makeBuilt(kind ?? "raw", text),
      } as unknown as Built<never>;
    },
    build: (kind: string, input?: unknown) => build(kindName(kind), input),
    withStyle(next: Partial<Style>) {
      return createBuilders<B>(table, hints, parse, { ...style, ...next }) as never;
    },
    learnStyle(root: SourceNode) {
      const indentUnit = learnIndent(root.text()) ?? style.indentUnit;
      return createBuilders<B>(table, hints, parse, {
        ...style,
        indentUnit,
        ...hints.fileStyle?.(root),
        learned: learn(root),
      }) as never;
    },
    style,
  };

  /** Node kinds by name, as the grammar spells them (`function_declaration`). */
  const kinds = new Set([...Object.keys(table.rules), ...Object.keys(table.aliases), ...leaves]);
  /** `functionDeclaration` → `function_declaration`; a kind spelled as the grammar does stays. */
  const kindName = (name: string) => (kinds.has(name) ? name : snakeCase(name));

  return new Proxy(extras, {
    get(target, key, receiver) {
      // Not a thenable: an async function may return the builders.
      if (typeof key === "string" && key !== "then" && !(key in target)) {
        const custom = hints.custom?.[key] as
          | ((style: Style, ...args: unknown[]) => string)
          | undefined;
        if (custom) return (...args: unknown[]) => makeBuilt(key, custom(style, ...args));
        const kind = kindName(key);
        return (input?: unknown) => build(kind, input);
      }
      return Reflect.get(target, key, receiver);
    },
  }) as B & BuilderExtras;
}

// ---------------------------------------------------------------------------
// JavaScript, TypeScript and TSX

/** Quotes `value` as a string literal, escaping what the quote needs. */
function stringLiteral(style: Style, value: string, options?: { quote?: string }): string {
  const quote = options?.quote ?? style.quote;
  const escaped = value
    .replace(/\\/g, "\\\\")
    .replace(/\n/g, "\\n")
    .replace(/\r/g, "\\r")
    .replace(/\u2028/g, "\\u2028")
    .replace(/\u2029/g, "\\u2029")
    .split(quote)
    .join(`\\${quote}`);
  return `${quote}${escaped}${quote}`;
}

/**
 * What the JavaScript, TypeScript and TSX grammars do not say: where spaces and
 * line breaks go, and how to print the tokens their external scanners make.
 */
function javascriptHints(parseLanguage: string): LanguageHints {
  return {
    parseLanguage,
    root: "program",
    blocks: ["statement_block", "class_body", "switch_body", "interface_body", "enum_body"],
    spacedBraces: ["object", "object_pattern", "named_imports", "export_clause", "object_type"],
    spaceAround: {
      binary_expression: "*",
      augmented_assignment_expression: "*",
      assignment_expression: ["="],
      assignment_pattern: ["="],
      variable_declarator: ["="],
      field_definition: ["="],
      public_field_definition: ["="],
      required_parameter: ["="],
      optional_parameter: ["="],
      type_alias_declaration: ["="],
      enum_assignment: ["="],
      arrow_function: ["=>"],
      ternary_expression: ["?", ":"],
      union_type: ["|"],
      intersection_type: ["&"],
      conditional_type: ["?", ":"],
      // Last token, so only the space before it: `<Button />`.
      jsx_self_closing_element: ["/>"],
    },
    spaceAfter: {
      pair: [":"],
      pair_pattern: [":"],
      type_annotation: [":"],
      labeled_statement: [":"],
      generator_function_declaration: ["*"],
      generator_function: ["*"],
    },
    joined: [
      ["function", "*"],
      ["yield", "*"],
    ],
    externals: {
      _automatic_semicolon: (style) => (style.semicolon === "" ? "" : null),
      _ternary_qmark: () => "?",
    },
    custom: {
      string: stringLiteral,
    },
    parens: {
      kind: "parenthesized_expression",
      supertype: "expression",
      context: (text) => `(${text});`,
    },
    styleTokens: [",", ";"],
    verbatim: ["string", "template_string", "regex", "jsx_element"],
    fileStyle: javascriptFileStyle,
  };
}

/** Statements that end in `;` when the file writes semicolons. */
const SEMICOLON_STATEMENTS = new Set([
  "expression_statement",
  "lexical_declaration",
  "variable_declaration",
  "return_statement",
  "throw_statement",
  "break_statement",
  "continue_statement",
  "debugger_statement",
  "import_statement",
  "export_statement",
]);

/**
 * The quote of the file's first module specifier, else of its first string,
 * and whether most of its statements end in `;`. Reads the top of the file,
 * as `learnStyle` does.
 */
function javascriptFileStyle(root: SourceNode): Partial<Style> {
  let specifierQuote: string | null = null;
  let stringQuote: string | null = null;
  let withSemicolon = 0;
  let without = 0;
  const stack = [root];
  for (let budget = MAX_LEARNED_NODES; stack.length > 0 && budget > 0; budget--) {
    const node = stack.pop()!;
    const kind = String(node.kind());
    const children = node.children();
    if (kind === "string") {
      const quote = node.text()[0] ?? "";
      if (quote === "'" || quote === '"') stringQuote ??= quote;
      continue;
    }
    if (SEMICOLON_STATEMENTS.has(kind) && children.length > 0) {
      const last = children[children.length - 1]!;
      // `export function f() {}` and `export class` take no semicolon either way.
      const declaration = kind === "export_statement" && last.isNamed();
      if (!declaration) {
        if (!last.isNamed() && String(last.kind()) === ";") withSemicolon++;
        else without++;
      }
      if ((kind === "import_statement" || kind === "export_statement") && !specifierQuote) {
        const source = children.find((c) => String(c.kind()) === "string");
        const quote = source?.text()[0];
        if (quote === "'" || quote === '"') specifierQuote = quote;
      }
    }
    for (let i = children.length - 1; i >= 0; i--) stack.push(children[i]!);
  }
  const style: Partial<Style> = {};
  const quote = specifierQuote ?? stringQuote;
  if (quote) style.quote = quote;
  if (withSemicolon + without > 0) style.semicolon = withSemicolon >= without ? ";" : "";
  return style;
}

// ---------------------------------------------------------------------------
// root.builder

/** Languages with builders, by the names hosts report (`TypeScript`, `tsx`). */
const LANGUAGES: Record<string, string> = {
  javascript: "javascript",
  typescript: "typescript",
  tsx: "tsx",
};

/** What a root needs for `root.builder`. */
export interface BuilderRoot {
  root(): SourceNode;
}

/**
 * Makes the function behind `root.builder`. `table(language)` gives a
 * language's table as JSON text, or nothing for a language without one.
 * Each root's builders are made once, learning the style of its file; the
 * builders of a language share its table.
 */
export function createRootBuilder(
  parse: Parse,
  table: (language: string) => string | undefined | null,
): (root: BuilderRoot, language: string) => BuilderExtras {
  const byLanguage = new Map<string, BuilderExtras>();
  const byRoot = new WeakMap<BuilderRoot, BuilderExtras>();
  return (root, language) => {
    const cached = byRoot.get(root);
    if (cached) return cached;
    const name = LANGUAGES[language.toLowerCase()];
    let builders = name ? byLanguage.get(name) : undefined;
    if (name && !builders) {
      const json = table(name);
      if (json) {
        builders = createBuilders(JSON.parse(json) as LanguageTable, javascriptHints(name), parse);
        byLanguage.set(name, builders);
      }
    }
    if (!builders) {
      throw new Error(
        `root.builder is not available for ${language.toLowerCase()}: builders cover javascript, typescript and tsx`,
      );
    }
    const learned = builders.learnStyle(root.root());
    byRoot.set(root, learned);
    return learned;
  };
}
