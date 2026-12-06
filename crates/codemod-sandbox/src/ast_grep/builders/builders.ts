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
  /** The grammar's start rule: the kind of a whole file. */
  root: string;
  rules: Record<string, Rule>;
  /** Kinds made by a named alias that have no rule of their own. */
  aliases: Record<string, Rule>;
  /** Other forms of kinds that have a rule, made by named aliases elsewhere. */
  alternatives?: Record<string, Rule[]>;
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
  /** Keys `withStyle` set: they win over what the file shows. */
  set?: string[];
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
  findAll(matcher: { rule: { kind: string } }): ParsedNode[];
  children(): ParsedNode[];
}

/** `parse(language, text)` of `codemod/ast-grep`. */
export type Parse = (language: string, text: string) => { root(): ParsedNode };

/**
 * Facts about a language that its grammar does not hold. `languageHints`
 * works most of them out from the table; a language's own hints add to them.
 */
export interface LanguageHints {
  /** Language name `parse()` takes, to check expressions. */
  parseLanguage: string;
  /** Root kind; its children go one per line. */
  root: string;
  /**
   * Kinds whose children go one per line: indented between `{` and `}`, or,
   * for an indentation block (a rule that ends in a dedent), as they are.
   */
  blocks: string[];
  /** Kinds that print `{ a, b }` rather than `{a, b}`. */
  spacedBraces: string[];
  /** Tokens with a space on both sides, by parent kind. `"*"`: every token. */
  spaceAround: Record<string, string[] | "*">;
  /** Tokens followed by a space, by parent kind. */
  spaceAfter: Record<string, string[]>;
  /** Token pairs printed with nothing between them. */
  joined?: [string, string][];
  /**
   * Text for hidden external tokens; `null` when the builder cannot print
   * one. `NEWLINE`, `INDENT` and `DEDENT` stand for layout.
   */
  externals: Record<string, (style: Style) => string | null>;
  /** Builders written by hand, e.g. `string` from an unquoted value. Return the text. */
  custom?: Record<string, (style: Style, ...args: never[]) => string>;
  /**
   * How to check expressions (and types, where types have parentheses) and
   * how to wrap one in parentheses: the first that holds a kind checks it.
   */
  parens?: Parens[];
  /**
   * How to check statements, which may read back another way (`else` taken
   * by an inner `if`), and the block that wraps one to fix it.
   */
  statements?: {
    /** Supertype or hidden choice of the statement kinds. */
    supertype: string;
    /** Kind of a braced block that holds statements. */
    block: string;
    /** Puts a statement where the parser reads it as one. */
    context: (text: string) => string;
  };
  /**
   * Rules a parser that accepts more than the language does cannot show:
   * changes a node's children before it is checked, e.g. puts `{ a: 1 }` at
   * the start of a JavaScript statement in parentheses.
   */
  fix?: (kind: string, items: readonly FixItem[], style: Style) => FixItem[];
  /**
   * Tokens whose presence or choice is style, not meaning (a trailing `,`, `;`
   * or `,` between members). With a learned style, the file picks among them.
   */
  styleTokens?: string[];
  /** Kinds whose whitespace between children is content: strings, JSX children. */
  verbatim?: string[];
  /** Style the language reads from a file besides spacing, such as its quote. */
  fileStyle?: (root: SourceNode) => Partial<Style>;
  /** Indent of one level when the file shows none. */
  indentUnit?: string;
  /** Characters of a word, which need a space before another word. */
  wordChar?: RegExp;
  /**
   * Tokens the language allows but seldom writes, printed only when no other
   * walk fits: `;` between Python statements, which go on separate lines.
   */
  discouraged?: string[];
}

/** One kind of parentheses: `parenthesized_expression`, `parenthesized_type`. */
export interface Parens {
  /** Kind of the parenthesized node. */
  kind: string;
  /** Supertype of the kinds that are checked and wrapped. */
  supertype: string;
  /** Puts a node where the parser reads it as one, inside parentheses. */
  context: (text: string) => string;
}

/** A child as `LanguageHints.fix` sees it: a node (`k`, its kind) or a token. */
export interface FixItem {
  k?: string;
  t: string;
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
/** A built node's text with `KEEP` marks, which `text()` leaves out. */
const MARKED = Symbol("marked");
/**
 * Marks a line that starts inside a literal (a template or string over
 * several lines): re-indenting leaves it alone, as its whitespace is content.
 */
const KEEP = "\u0004";
const shown = (text: string) => (text.includes(KEEP) ? text.replaceAll(KEEP, "") : text);

/** A normalized input: a node (`k` kind, `t` text) or a bare string (`s`). */
type Value = { k: string; t: string; s?: undefined } | { s: string; k?: undefined; t?: undefined };

interface Input {
  /** Kind being built, or `""` inside a field's value. */
  kind: string;
  children: Value[];
  fields: Record<string, Value[]>;
  /** Field names in the order the input lists them. */
  order?: string[];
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
  /** Tokens a required choice printed because nothing else fit: `this`, `nil`. */
  f: number;
  /** Hidden rules entered since the walk last used an input, for left recursion. */
  inl: readonly string[];
  /** Fields used out of the order the input lists them: `i++` vs `++i`. */
  o: number;
  /** Position in the input of the field used last. */
  lk: number;
}

const START_STATE: State = { ci: 0, fi: {}, used: [], n: 0, d: 0, f: 0, inl: [], o: 0, lk: -1 };

type Walk = Generator<[Item[], State]>;

const MAX_INLINE_DEPTH = 40;
const MAX_DEFAULT_CANDIDATES = 64;
/** Complete walks compared for the fewest forced tokens. */
const MAX_CANDIDATES = 32;
/** Steps one build may take: a grammar whose choices multiply stops here instead of hanging. */
const MAX_SEARCH_STEPS = 200_000;
/** Nodes with children `learnStyle` reads, from the top of the file: style shows long before. */
const MAX_LEARNED_NODES = 5000;
/** Characters of a word: two words need a space between them. JavaScript adds `$`. */
const WORD_CHAR = /[\p{L}\p{N}_]/u;
const NO_SPACE_AFTER_KEYWORD = new Set([";", ",", ")", "]", ".", ":", "?", "!"]);
const BRACKETS = new Set(["(", ")", "[", "]", "{", "}"]);
/** Member access, never spaced: `a.b`, `a::b`, `a?.b`, `a&.b`. */
const ACCESS = new Set([".", "::", "?.", "&.", "->", ","]);
/** Keywords that close a body opened by a line break: Ruby's `end`, Bash's `fi`. */
const CLOSERS = new Set(["end", "fi", "done", "esac"]);
/** Joins the parts of a learned key. */
const SEP = "\u0001";
/**
 * Layout a token stands for, resolved when its node is printed: a line break,
 * and one indent level more or less. Externals return them (`_newline`,
 * `_indent`, `_dedent`), and a newline token or pattern is `NEWLINE`.
 */
export const NEWLINE = "\u0003newline";
export const INDENT = "\u0003indent";
export const DEDENT = "\u0003dedent";
const isLayout = (item: Item) => !item.k && item.t.charCodeAt(0) === 3;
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
      if (i === 0 || line.startsWith(KEEP)) return line;
      let cut = 0;
      while (cut < column && (line[cut] === " " || line[cut] === "\t")) cut++;
      return line.slice(cut);
    })
    .join("\n");
}

/** A node from a file: what a slot sees of it. */
interface FileNode {
  text(): string;
  kind(): string;
  children?: () => FileNode[];
}

/**
 * The node's text with the lines that start inside a literal marked `KEEP`,
 * found by walking down only into children over several lines.
 */
function keepLiterals(node: FileNode, isLiteral: (kind: string) => boolean): string {
  const text = node.text();
  if (!text.includes("\n")) return text;
  if (isLiteral(node.kind())) return text.replaceAll("\n", "\n" + KEEP);
  if (typeof node.children !== "function") return text;
  const spans: [number, number][] = [];
  let cursor = 0;
  const visit = (n: FileNode) => {
    for (const child of n.children?.() ?? []) {
      const t = child.text();
      if (!t.includes("\n")) continue;
      if (!isLiteral(child.kind())) {
        visit(child);
        continue;
      }
      const at = text.indexOf(t, cursor);
      if (at < 0) continue;
      spans.push([at, at + t.length]);
      cursor = at + t.length;
    }
  };
  visit(node);
  if (spans.length === 0) return text;
  let out = "";
  let from = 0;
  for (const [start, end] of spans) {
    out += text.slice(from, start) + text.slice(start, end).replaceAll("\n", "\n" + KEEP);
    from = end;
  }
  return out + text.slice(from);
}

function toValue(value: unknown, isLiteral: (kind: string) => boolean = () => false): Value {
  if (typeof value === "string") return { s: value };
  if (isChild(value)) {
    const raw = (value as { [RAW]?: boolean })[RAW];
    const marked = (value as { [MARKED]?: string })[MARKED];
    let text = marked ?? value.text();
    if (!(value as { [BUILT]?: boolean })[BUILT] && typeof value.range === "function") {
      text = dedent(keepLiterals(value as FileNode, isLiteral), value.range().start.column);
    }
    return { k: raw ? "*" : value.kind(), t: text };
  }
  throw new TypeError(`Expected a node or a string, got ${JSON.stringify(value)}`);
}

function describeValue(value: Value): string {
  return value.s !== undefined
    ? JSON.stringify(value.s)
    : `${value.k} ${JSON.stringify(shown(value.t))}`;
}

/** `returnType` → `return_type`: builders and fields take either spelling. */
function snakeCase(name: string): string {
  return name.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`);
}

/** Field names such as `constructor` must not read `Object.prototype`. */
function ownValue<T>(record: Readonly<Record<string, T>>, key: string): T | undefined {
  return Object.prototype.hasOwnProperty.call(record, key) ? record[key] : undefined;
}

/** Pads each line after the first that has text, but not a literal's lines. */
function padLines(text: string, pad: string): string {
  return text
    .split("\n")
    .map((line, i) => (i === 0 || line === "" || line.startsWith(KEEP) ? line : pad + line))
    .join("\n");
}

function indentLines(text: string, unit: string): string {
  return text
    .split("\n")
    .map((line) => (line === "" || line.startsWith(KEEP) ? line : unit + line))
    .join("\n");
}

/** Escapes text for a `u`-flag regex, where escaping anything else (such as `-`) is an error. */
function escapeRegex(text: string): string {
  return text.replace(/[\\^$.*+?()[\]{}|/]/g, "\\$&");
}

/** A build that took more than `MAX_SEARCH_STEPS`. */
class SearchLimit extends Error {}

// ---------------------------------------------------------------------------

export function createBuilders<B>(
  table: LanguageTable,
  hints: LanguageHints,
  parse: Parse,
  style: Style = { ...defaultStyle, indentUnit: hints.indentUnit ?? defaultStyle.indentUnit },
): B & BuilderExtras {
  const leaves = new Set(table.leaves);
  const externals = new Set(table.externals);
  const emptyKinds = new Set(table.emptyKinds);
  const blocks = new Set(hints.blocks);
  const spacedBraces = new Set(hints.spacedBraces);
  const styleTokens = new Set(hints.styleTokens ?? []);
  const verbatim = new Set(hints.verbatim ?? []);
  const wordChar = hints.wordChar ?? WORD_CHAR;
  const discouraged = new Set(hints.discouraged ?? []);
  const learned = style.learned;
  /**
   * Kinds whose named children the file always puts on separate lines when
   * nothing is between them: statement lists that no token ends (HCL's
   * `body`, Lua's `block`).
   */
  const learnedLines = new Set<string>();
  if (learned) {
    for (const [key, counts] of Object.entries(learned.gaps)) {
      const [parent, a, b] = key.split(SEP);
      if (parent === "*" || a !== ANY || b !== ANY) continue;
      if (counts[2] >= 2 && counts[2] >= 9 * (counts[0] + counts[1])) learnedLines.add(parent!);
    }
  }

  /**
   * A kind's rule, with the forms aliases give it. An alias-only kind
   * (`interface_body`) uses the rule it renames (`object_type`).
   */
  const ruleCache = new Map<string, Rule>();
  const ruleOf = (kind: string): Rule | undefined => {
    const own = table.rules[kind];
    const others = table.alternatives?.[kind];
    if (own && others?.length) {
      let rule = ruleCache.get(kind);
      if (!rule) ruleCache.set(kind, (rule = [3, [own, ...others]]));
      return rule;
    }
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
  /** The tokens `flagKey` names, as printed items. */
  const flagItems = (rule: Rule): Item[] => {
    const items: Item[] = [];
    const walk = (r: Rule) => {
      if (r[0] === 0) {
        if (r[1] === "\n" || r[1] === "\r\n") items.push({ t: NEWLINE });
        else if (r[1] !== "\u0000") items.push({ t: r[1] });
      } else if (r[0] === 1) walk(table.rules[r[1]]!);
      else if (r[0] === 2) r[1].forEach(walk);
      else if (r[0] === 3) walk(r[1][0]!);
      else if (r[0] === 7) items.push({ t: r[3] });
    };
    walk(rule);
    return items;
  };

  // ----- the search

  const patterns = new Map<string, RegExp>();
  const patternRegex = (source: string): RegExp => {
    let regex = patterns.get(source);
    if (!regex) {
      try {
        regex = new RegExp(`^(?:${source})$`, "u");
      } catch {
        regex = /$^/;
      }
      patterns.set(source, regex);
    }
    return regex;
  };
  /** A pattern that matches a line break and nothing else a builder would print. */
  const isNewlinePattern = (source: string): boolean => {
    const regex = patternRegex(source);
    return regex.test("\n") && !regex.test("") && !regex.test(" ") && !regex.test("a");
  };

  const advanceChild = (st: State): State => ({ ...st, ci: st.ci + 1, n: st.n + 1, inl: [] });

  /** A named node slot (`kind`) filled by the next child. */
  function* slot(kind: string, st: State, cx: Input, depth: number): Walk {
    const next = cx.children[st.ci];
    if (!next) return;
    const item = fill(kind, next);
    if (item) {
      yield [[item], advanceChild(st)];
      return;
    }
    const wrapped = wrapToFit(kind, next);
    if (wrapped) {
      yield [[wrapped], { ...advanceChild(st), f: st.f + 1 }];
      return;
    }
    // A hidden supertype of tokens (Ruby's `_call_operator`) takes a bare string by its rule.
    const rule = table.rules[kind];
    if (next.s !== undefined && kind.startsWith("_") && rule && depth < MAX_INLINE_DEPTH) {
      yield* walk(rule, st, cx, depth + 1);
    }
  }

  function fill(kind: string, value: Value): Item | null {
    if (value.s !== undefined) {
      const leaf = leafFor(kind, value.s);
      return leaf ? { k: leaf, t: value.s } : null;
    }
    if (value.k === "*" || expand(kind).has(value.k)) return { k: value.k, t: value.t };
    return null;
  }

  let steps = 0;

  function* walk(rule: Rule, st: State, cx: Input, depth: number): Walk {
    if (++steps > MAX_SEARCH_STEPS) throw new SearchLimit();
    switch (rule[0]) {
      case 0: {
        // `"\0"` ends a file in some grammars (Go's terminators): never printed.
        if (rule[1] === "\u0000") return;
        if (rule[1] === "\n" || rule[1] === "\r\n") {
          yield [[{ t: NEWLINE }], st];
          return;
        }
        // A keyword the input asks for (`default: true`) inside a longer alternative.
        if (cx.flags.has(rule[1]) && !st.used.includes(rule[1])) {
          yield [[{ t: rule[1] }], { ...st, used: [...st.used, rule[1]], n: st.n + 1, inl: [] }];
        }
        // A bare string child equal to the token is the token: `operator: "+"`.
        const next = cx.children[st.ci];
        if (next && next.s === rule[1]) yield [[{ t: rule[1] }], advanceChild(st)];
        yield [[{ t: rule[1] }], discouraged.has(rule[1]) ? { ...st, f: st.f + 1 } : st];
        return;
      }
      case 8:
        yield [[], st];
        return;
      case 9: {
        const next = cx.children[st.ci];
        if (next?.s !== undefined && patternRegex(rule[1]).test(next.s)) {
          yield [[{ t: next.s }], advanceChild(st)];
        }
        // A line break written as a pattern (`/\r?\n/`) needs no input.
        if (isNewlinePattern(rule[1])) yield [[{ t: NEWLINE }], st];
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
          if (depth >= MAX_INLINE_DEPTH) return;
          // Left recursion (`_expr: seq(_expr, attr)`) goes as deep as the
          // input left to use, since each level must use some.
          const again = st.inl.filter((n) => n === name).length;
          if (again > 0 && again >= inputLeft(st, cx)) return;
          const inner: State = { ...st, inl: [...st.inl, name] };
          for (const [items, end] of walk(table.rules[name]!, inner, cx, depth + 1)) {
            yield [items, end.n === st.n ? { ...end, inl: st.inl } : end];
          }
          return;
        }
        if (externals.has(name) && name.startsWith("_")) {
          const text = hints.externals[name]?.(style) ?? null;
          if (text !== null) yield [text ? [{ t: text }] : [], st];
          return;
        }
        yield* slot(name, st, cx, depth);
        return;
      }
    }
  }

  /** Children, field values and flags the walk has not used yet. */
  function inputLeft(st: State, cx: Input): number {
    let left = cx.children.length - st.ci + cx.flags.size - st.used.length;
    for (const [name, values] of Object.entries(cx.fields)) {
      left += values.length - (ownValue(st.fi, name) ?? 0);
    }
    return left;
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
      for (const [items] of choiceInOrder(members, { ...START_STATE }, empty, depth)) {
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

  /** Each keyword a pure rule can print: one per alternative of a choice. */
  const flagKeys = (rule: Rule): string[] =>
    rule[0] === 3 ? rule[1].filter((m) => m[0] !== 8).flatMap(flagKeys) : [flagKey(rule)];

  function* choiceInOrder(members: Rule[], st: State, cx: Input, depth: number): Walk {
    const hasBlank = members.some((m) => m[0] === 8);
    for (const member of members) {
      if (member[0] === 8 || !isPure(member)) continue;
      // A choice of keywords (`get`, `set` or `*`): the one asked for is chosen inside.
      const keys = flagKeys(member);
      if (keys.length > 1) {
        if (keys.some((k) => cx.flags.has(k) && !st.used.includes(k))) {
          yield* walk(member, st, cx, depth);
        }
        continue;
      }
      const key = flagKey(member);
      if (!cx.flags.has(key) || st.used.includes(key)) continue;
      const marked = { ...st, used: [...st.used, key], n: st.n + 1, inl: [] };
      // The flag names the tokens to print. A walk would drop those behind an
      // optional (`optional("accessor")`, `"abstract readonly"`), since the
      // flag is already used.
      yield [flagItems(member), marked];
    }
    // An optional alternative that takes input but was given none would print
    // a keyword nobody asked for (`declare` of `declare public x`): after blank.
    const unasked: [Item[], State][] = [];
    for (const member of byFixedTokens(members)) {
      for (const result of walk(member, st, cx, depth)) {
        const [items, end] = result;
        if (hasBlank && end.n === st.n && items.some((i) => !i.k && wordChar.test(i.t))) {
          unasked.push(result);
        } else yield result;
      }
    }
    if (!hasBlank) {
      // Inside an alternative a flag chose (`static`), its token comes first.
      const chosen = members.filter((m) => isPure(m) && st.used.includes(flagKey(m)));
      // Shortest first: `"` before `L"`, a plain form before a decorated one.
      const others = members
        .filter((m) => isPure(m) && !cx.flags.has(flagKey(m)))
        .map((m, i) => [flagKey(m).length, i, m] as const)
        .sort((a, b) => a[0] - b[0] || a[1] - b[1])
        .map((entry) => entry[2]);
      for (const member of chosen) yield* walk(member, st, cx, depth);
      const forced = { ...st, f: st.f + 1 };
      for (const member of others) yield* walk(member, forced, cx, depth);
    } else {
      yield [[], st];
      yield* unasked;
    }
  }

  /**
   * The alternatives that take input, those that print fewer tokens of their
   * own first: `&mut x` before `&raw mut x` when both use the same input.
   */
  const orderCache = new WeakMap<Rule[], Rule[]>();
  function byFixedTokens(members: Rule[]): Rule[] {
    let order = orderCache.get(members);
    if (!order) {
      const taking = members.filter((m) => !isPure(m));
      // A named alias of another rule (Python's one-line `block`) takes any
      // node of its kind, so it goes after forms that print the node as built.
      const aliasOf = (m: Rule) => (m[0] === 7 && m[2] === 1 ? 1 : 0);
      order = taking
        .map((m, i) => [aliasOf(m), fixedTokens(m, 0), i, m] as const)
        .sort((a, b) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2])
        .map((entry) => entry[3]);
      orderCache.set(members, order);
    }
    return order;
  }

  /** The fewest tokens a rule prints whatever its input. */
  const fixedCache = new WeakMap<Rule, number>();
  function fixedTokens(rule: Rule, depth: number): number {
    const cached = fixedCache.get(rule);
    if (cached !== undefined) return cached;
    let count = 0;
    switch (rule[0]) {
      case 0:
        count = 1;
        break;
      case 1:
        count = isHidden(rule[1]) && depth < 4 ? fixedTokens(table.rules[rule[1]]!, depth + 1) : 0;
        break;
      case 2:
        count = rule[1].reduce((sum, m) => sum + fixedTokens(m, depth), 0);
        break;
      case 3:
        count = Math.min(...rule[1].map((m) => fixedTokens(m, depth)));
        break;
      case 5:
        count = fixedTokens(rule[1], depth);
        break;
      case 6:
        count = fixedTokens(rule[2], depth);
        break;
      case 7:
        count = rule[2] === 0 ? 1 : 0;
        break;
    }
    if (depth === 0) fixedCache.set(rule, count);
    return count;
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
  function* single(content: Rule, value: Value, depth: number): Generator<[Item[], number]> {
    const sub: Input = {
      kind: "",
      children: [value],
      fields: {},
      flags: new Set(),
      defaults: false,
    };
    const start: State = { ...START_STATE };
    for (const [items, end] of walk(content, start, sub, depth)) {
      if (end.ci === 1) yield [items, end.f];
    }
  }

  function* field(name: string, content: Rule, st: State, cx: Input, depth: number): Walk {
    const values = ownValue(cx.fields, name) ?? [];
    const index = ownValue(st.fi, name) ?? 0;
    if (index < values.length) {
      const at = cx.order?.indexOf(name) ?? -1;
      const next: State = {
        ...st,
        fi: { ...st.fi, [name]: index + 1 },
        n: st.n + 1,
        inl: [],
        o: at >= 0 && at < st.lk ? st.o + 1 : st.o,
        lk: Math.max(at, st.lk),
      };
      for (const [items, f] of single(content, values[index]!, depth)) {
        yield [items, f ? { ...next, f: next.f + f } : next];
      }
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
    const start: State = { ...START_STATE };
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
    const next = cx.children[st.ci];
    if (!named) {
      // As a token: a bare string equal to it is it (Ruby's `-`, aliased from a scanner token).
      if (next?.s === kind) yield [[{ t: kind }], advanceChild(st)];
      yield [[{ t: kind }], st];
      return;
    }
    if (!next) return;
    if (next.s !== undefined) {
      // Text names a leaf; a node kind (Ruby's `binary`) is built from its parts.
      const leafLike = leaves.has(kind) || takesNoInput(content) || content[0] === 9;
      if (leafLike && leafAccepts(kind, next.s)) {
        yield [[{ k: kind, t: next.s }], advanceChild(st)];
      }
      return;
    }
    if (next.k === kind || next.k === "*") {
      yield [[{ k: kind, t: next.t }], advanceChild(st)];
      return;
    }
    // Lenient: `identifier` where the grammar renames it (`property_identifier`).
    for (const [items] of single(content, next, depth)) {
      yield [[{ k: kind, t: render(kind, items) }], advanceChild(st)];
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
    const around = ownValue(hints.spaceAround, kind) ?? ownValue(hints.spaceAround, "*");
    const spacedToken = (item: Item) =>
      !item.k &&
      around !== undefined &&
      (around === "*" ? !BRACKETS.has(item.t) && !ACCESS.has(item.t) : around.includes(item.t));
    if (spacedToken(prev) || spacedToken(next)) return " ";
    const after = ownValue(hints.spaceAfter, kind) ?? ownValue(hints.spaceAfter, "*");
    if (!prev.k && after?.includes(a)) return " ";
    if (wordChar.test(last) && wordChar.test(first)) return " ";
    // After `,` or `;`, also one that ends a statement: `for (let i = 0; i < n;`, `x; else`.
    if ((!prev.k && (a === "," || a === ";")) || (prev.k && last === ";")) {
      return /[)\]};]/.test(first) ? "" : " ";
    }
    if (first === "{" && (wordChar.test(last) || last === ")")) return " ";
    if (")]}".includes(last) && wordChar.test(first)) return " ";
    // A keyword token followed by punctuation: `if (`, `return -1`, `from '…'`.
    if (
      !prev.k &&
      wordChar.test(a[0]!) &&
      wordChar.test(last) &&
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
    if (wordChar.test(last) && wordChar.test(first)) return true;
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
      // A semicolon `withStyle` chose, whatever the file writes.
      if (style.set?.includes("semicolon") && item.alts.includes(";") && item.alts.includes("")) {
        if (style.semicolon) out.push({ t: ";" });
        return;
      }
      const prev = out[out.length - 1];
      const next = items.slice(i + 1).find((x) => !x.alts && !isLayout(x));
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

  /**
   * Prints a walk's items. Braced blocks put each named child on its own
   * line, indented; the root and indentation blocks put each on its own line.
   * Layout items break lines: an `INDENT` indents what follows up to its
   * `DEDENT`, or, when the dedent ends a child's own rule (Python's `block`),
   * the next child.
   */
  function render(kind: string, items: Item[]): string {
    // A string's or template's pieces are its content: nothing goes between them.
    if (verbatim.has(kind)) {
      return items.map((i) => (i.t === NEWLINE ? "\n" : isLayout(i) ? "" : i.t)).join("");
    }
    const open = items.findIndex((i) => !i.k && i.t === "{");
    let close = -1;
    for (let i = items.length - 1; i > open; i--) {
      if (!items[i]!.k && items[i]!.t === "}") {
        close = i;
        break;
      }
    }
    const hasInner = open >= 0 && close > open + 1;
    const learnedLine = learnedLines.has(kind);
    const block =
      (blocks.has(kind) || learnedLine) &&
      hasInner &&
      items.slice(open + 1, close).some((i) => i.k);
    const lines = kind === hints.root || (blocks.has(kind) && open < 0);
    const spaced = spacedBraces.has(kind) && hasInner;
    const inBlock = (i: number) => block && i > open && i <= close;
    // A body closed by a keyword (`def … end`) is indented once a line break opens it.
    let closer = -1;
    for (let i = items.length - 1; i >= 0; i--) {
      if (isLayout(items[i]!) || !items[i]!.t) continue;
      if (!items[i]!.k && CLOSERS.has(items[i]!.t)) closer = i;
      break;
    }
    let body = false;
    let out = "";
    let level = 0;
    let indentNext = false;
    let pending = false;
    let prev: Item | null = null;
    items.forEach((item, i) => {
      if (isLayout(item)) {
        if (item.t === INDENT) {
          const closed = items.slice(i + 1).some((x) => !x.k && x.t === DEDENT);
          if (closed) level++;
          else indentNext = true;
        } else if (item.t === DEDENT) {
          level = Math.max(0, level - 1);
        } else if (closer > i && prev !== null) {
          body = true;
        }
        if (!inBlock(i)) pending = prev !== null;
        return;
      }
      if (!item.t) return;
      if (i === closer && body) {
        body = false;
        pending = true;
      }
      const depth = level + (indentNext && item.k ? 1 : 0) + (body && item.k ? 1 : 0);
      const pad = style.indentUnit.repeat(depth);
      const text = depth > 0 ? padLines(item.t, pad) : item.t;
      if (prev === null) {
        out += text;
      } else if (inBlock(i)) {
        if (i === close) out += "\n" + item.t;
        else if (item.k) out += "\n" + indentLines(item.t, style.indentUnit);
        else out += separator(kind, prev, item, () => spaceBetween(kind, prev!, item)) + item.t;
      } else if (
        pending ||
        (item.k && (lines || indentNext || (learnedLine && open < 0 && prev.k)))
      ) {
        out += "\n" + pad + text;
      } else {
        const before = prev;
        out +=
          separator(kind, before, item, () =>
            spaced && (i === open + 1 || i === close) ? " " : spaceBetween(kind, before, item),
          ) + text;
      }
      pending = false;
      if (indentNext && item.k) {
        // The child's own rule closed the indent: what follows starts a line.
        indentNext = false;
        pending = true;
      }
      prev = item;
    });
    return out;
  }

  // ----- parentheses

  /** Kinds of a supertype, or of a hidden rule that is a choice of kinds (`_expression`). */
  const kindsOf = (name: string, seen = new Set<string>()): Set<string> => {
    if (name in table.supertypes || !name.startsWith("_")) return expand(name);
    const out = new Set<string>();
    if (seen.has(name)) return out;
    seen.add(name);
    const collect = (rule: Rule | undefined) => {
      if (!rule) return;
      if (rule[0] === 3) rule[1].forEach(collect);
      else if (rule[0] === 1) for (const k of kindsOf(rule[1], seen)) out.add(k);
      else if (rule[0] === 7 && rule[2] === 1) out.add(rule[3]);
    };
    collect(table.rules[name]);
    return out;
  };
  /**
   * Kinds parentheses hold on their own, besides the supertype: Python's hold
   * `yield`, C's a comma expression. Not TypeScript's `(x: T)`, a kind beside another.
   */
  const heldBy = (rule: Rule | undefined): Set<string> => {
    const out = new Set<string>();
    const add = (member: Rule) => {
      if (member[0] === 1) for (const k of kindsOf(member[1])) out.add(k);
    };
    for (const member of rule?.[0] === 2 ? rule[1] : []) {
      if (member[0] === 3) member[1].forEach(add);
      else add(member);
    }
    return out;
  };
  const parens = (hints.parens ?? []).map((p) => ({
    ...p,
    kinds: new Set([...kindsOf(p.supertype), ...heldBy(table.rules[p.kind])]),
  }));
  const parensKinds = new Set(parens.map((p) => p.kind));
  /** The parentheses that hold a kind, if any. */
  const parensOf = (kind: string) =>
    parensKinds.has(kind) ? undefined : parens.find((p) => p.kinds.has(kind));
  const statementKinds = hints.statements ? kindsOf(hints.statements.supertype) : new Set();
  const isStatement = (kind: string) =>
    statementKinds.has(kind) && kind !== hints.statements?.block;

  /**
   * A node that does not fit a slot, in parentheses that do: Python's
   * `(a < b) < c`, whose operands must be primary expressions.
   */
  function wrapToFit(slotKind: string, value: Value): Item | null {
    if (value.k === undefined || value.k === "*") return null;
    const accepted = expand(slotKind);
    const p = parens.find((p) => p.kinds.has(value.k!) && accepted.has(p.kind));
    return p ? { k: p.kind, t: `(${value.t})` } : null;
  }

  /**
   * True when the parser reads `text` back as `kind` with the same children.
   * `wrapper`: the text sits in these parentheses in the context; otherwise
   * it is found by its text.
   */
  function readsBack(
    kind: string,
    items: Item[],
    text: string,
    context: (text: string) => string,
    wrapper?: string,
  ): boolean {
    const visible = shown(text);
    const root = parse(hints.parseLanguage, context(visible)).root();
    if (root.find({ rule: { kind: "ERROR" } })) return false;
    const node = wrapper
      ? root
          .find({ rule: { kind: wrapper } })
          ?.children()
          .find((c) => c.isNamed())
      : root.findAll({ rule: { kind } }).find((n) => n.text() === visible);
    if (!node || node.kind() !== kind || node.text() !== visible) return false;
    // Children inside blocks are indented in the text: compare them without whitespace.
    const bare = (t: string) => shown(t).replace(/\s+/g, "");
    const expected = items.filter((i) => i.k);
    const actual = node
      .children()
      .filter((c) => c.isNamed() && !String(c.kind()).includes("comment"));
    // A node's kind counts too (`() => { x: 1 }` has a block, not an object);
    // a leaf's does not, as the parser may name the same text another way.
    return (
      expected.length === actual.length &&
      expected.every(
        (item, i) =>
          bare(item.t) === bare(actual[i]!.text()) &&
          (item.k === "*" || leaves.has(item.k!) || item.k === actual[i]!.kind()),
      )
    );
  }

  /**
   * Checks that the text reads back as built, and when it does not, puts
   * children in parentheses (a statement in a block) until it does: one child
   * at a time first, nodes before leaves, then all of them. An expression
   * that cannot be fixed throws; a statement whose context cannot hold it
   * (`case` outside a `switch`) is left as it is.
   */
  function parenthesize(kind: string, built: Item[]): string {
    const items: Item[] = hints.fix ? hints.fix(kind, built, style) : built;
    const text = render(kind, items);
    const own = parensOf(kind);
    const statement = !own && isStatement(kind);
    if (!own && !statement) return text;
    const check = (list: Item[], t: string) =>
      own
        ? readsBack(kind, list, t, own.context, own.kind)
        : readsBack(kind, list, t, hints.statements!.context);
    const wrapItem = (item: Item): Item | null => {
      if (!item.k) return null;
      if (statement && isStatement(item.k)) {
        const block = hints.statements!.block;
        try {
          return { k: block, t: build(block, [makeBuilt(item.k, item.t)]).text() };
        } catch {
          return null; // a block that holds statement lists (Go's)
        }
      }
      const p = own?.kinds.has(item.k) ? own : parensOf(item.k);
      return p ? { k: p.kind, t: `(${item.t})` } : null;
    };
    const wrappable = (item: Item) =>
      item.k !== undefined &&
      ((statement && isStatement(item.k)) ||
        own?.kinds.has(item.k) === true ||
        parensOf(item.k) !== undefined);
    if (!items.some(wrappable) || check(items, text)) return text;
    const wraps = items.map((item) => (wrappable(item) ? wrapItem(item) : null));
    const candidates = wraps.map((w, i) => (w ? i : -1)).filter((i) => i >= 0);
    const nodes = candidates.filter((i) => !leaves.has(items[i]!.k!));
    const leafs = candidates.filter((i) => leaves.has(items[i]!.k!));
    const attempts = [...nodes.map((i) => [i]), ...leafs.map((i) => [i])];
    if (nodes.length > 1) attempts.push(nodes);
    if (leafs.length) attempts.push(candidates);
    for (const indexes of attempts) {
      const wrapped = items.map((item, i) => (indexes.includes(i) ? wraps[i]! : item));
      const wrappedText = render(kind, wrapped);
      if (check(wrapped, wrappedText)) return wrappedText;
    }
    if (statement) return text;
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

  /** Literal kinds, whose lines after the first are content: never re-indented. */
  const isLiteral = (kind: string) => verbatim.has(kind) && !/comment|jsx/.test(kind);
  const toValueHere = (value: unknown) => toValue(value, isLiteral);

  function makeBuilt<K extends string>(kind: K, text: string): Built<K> {
    const marked = isLiteral(kind)
      ? text
          .split("\n")
          .map((line, i) => (i === 0 || line.startsWith(KEEP) ? line : KEEP + line))
          .join("\n")
      : text;
    const visible = shown(marked);
    return {
      [BUILT]: true,
      [MARKED]: marked,
      kind: () => kind,
      text: () => visible,
      toString: () => visible,
    } as Built<K>;
  }

  function normalize(input: unknown, kind = ""): Input {
    const cx: Input = { kind, children: [], fields: {}, flags: new Set(), defaults: false };
    if (input === undefined || input === null) return cx;
    if (Array.isArray(input)) {
      cx.children = input.map(toValueHere);
      return cx;
    }
    if (typeof input !== "object")
      throw new TypeError(`Expected an object or a list, got ${String(input)}`);
    for (const [key, value] of Object.entries(input)) {
      if (value === undefined || value === null || value === false) continue;
      if (key === "children") cx.children = (value as unknown[]).map(toValueHere);
      else if (value === true) cx.flags.add(key);
      else cx.fields[snakeCase(key)] = (Array.isArray(value) ? value : [value]).map(toValueHere);
    }
    cx.order = Object.keys(cx.fields);
    return cx;
  }

  /**
   * The first walk that uses every input. With defaults on, the walk that
   * builds the fewest fields empty among the first few, so an optional field
   * stays out rather than being filled.
   */
  function solve(rule: Rule, cx: Input): Item[] | null {
    let best: [Item[], State] | null = null;
    let seen = 0;
    const better = (a: State, b: State) =>
      a.d !== b.d ? a.d < b.d : a.f !== b.f ? a.f < b.f : a.o < b.o;
    try {
      for (const [items, end] of walk(rule, { ...START_STATE }, cx, 0)) {
        const allChildren = end.ci === cx.children.length;
        const allFields = Object.entries(cx.fields).every(
          ([name, values]) => (ownValue(end.fi, name) ?? 0) === values.length,
        );
        const allFlags = [...cx.flags].every((flag) => end.used.includes(flag));
        if (!allChildren || !allFields || !allFlags) continue;
        if (!best || better(end, best[1])) best = [items, end];
        const clean = end.d <= (cx.defaults ? 1 : 0) && end.f === 0 && end.o === 0;
        if (clean || ++seen >= limit(cx)) break;
      }
    } catch (error) {
      // Out of steps while looking for a walk with fewer forced tokens: keep the one found.
      if (!(error instanceof SearchLimit) || !best) throw error;
    }
    return best ? best[0] : null;
  }

  const limit = (cx: Input) => (cx.defaults ? MAX_DEFAULT_CANDIDATES : MAX_CANDIDATES);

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

  let buildDepth = 0;

  /** `buildKind` with one step budget for the whole call, nested builds included. */
  function build(kind: string, input: unknown): Built {
    if (buildDepth === 0) steps = 0;
    buildDepth++;
    try {
      return buildKind(kind, input);
    } catch (error) {
      if (!(error instanceof SearchLimit) || buildDepth > 1) throw error;
      throw new Error(
        `Cannot build ${kind}: the grammar allows too many ways to print it. Pass its text with raw() instead`,
      );
    } finally {
      buildDepth--;
    }
  }

  function buildKind(kind: string, input: unknown): Built {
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
      const set = [...new Set([...(style.set ?? []), ...Object.keys(next)])];
      return createBuilders<B>(table, hints, parse, { ...style, ...next, set }) as never;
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
// Hints every language gets from its table

/** Kinds whose text is content (strings, comments): their whitespace is not style. */
const VERBATIM_KIND = /string|comment|heredoc|regex|template|raw_text|^text$|fragment|content$/;
/** Tokens spaced on both sides wherever they appear outside an operator's kind. */
const SPACED_TOKENS = ["=", "=>", ":="];

/** What a rule writes itself, hidden rules inlined: its tokens, fields and repeats. */
interface Shape {
  tokens: Set<string>;
  fields: Set<string>;
  /** Tokens inside each repeat. */
  repeats: Set<string>[];
}

function shapeOf(table: LanguageTable, rule: Rule, follow: (name: string) => boolean): Shape {
  const shape: Shape = { tokens: new Set(), fields: new Set(), repeats: [] };
  const seen = new Set<string>();
  const visit = (r: Rule, into: Set<string>, depth: number) => {
    switch (r[0]) {
      case 0:
        into.add(r[1]);
        break;
      case 1:
        if (follow(r[1]) && !seen.has(r[1]) && depth < 3) {
          seen.add(r[1]);
          visit(table.rules[r[1]]!, into, depth + 1);
        }
        break;
      case 2:
      case 3:
        r[1].forEach((m) => visit(m, into, depth));
        break;
      case 4:
      case 5: {
        const inner = new Set<string>();
        shape.repeats.push(inner);
        visit(r[1], inner, depth);
        inner.forEach((t) => into.add(t));
        break;
      }
      case 6:
        shape.fields.add(r[1]);
        visit(r[2], into, depth);
        break;
      case 7:
        if (r[2] === 0) into.add(r[3]);
        else visit(r[1], into, depth);
        break;
    }
  };
  visit(rule, shape.tokens, 0);
  return shape;
}

/** Layout that hidden externals of most grammars stand for, by name. */
function layoutExternal(name: string): ((style: Style) => string | null) | undefined {
  const bare = name.replace(/^_+/, "");
  if (/^(newline|line_break|line_ending|soft_line_ending|terminator)$/.test(bare)) {
    return () => NEWLINE;
  }
  if (/automatic_semicolon|implicit_semi/.test(bare)) return () => NEWLINE;
  if (bare === "indent") return () => INDENT;
  if (bare === "dedent" || bare === "outdent") return () => DEDENT;
  return undefined;
}

/**
 * Where an expression parses as one, for the parentheses check, by language.
 * A language missing here has no parentheses check.
 */
const PARENS_CONTEXT: Record<string, (text: string) => string> = {
  python: (text) => `(${text})\n`,
  rust: (text) => `fn _f() { (${text}); }`,
  go: (text) => `package p\nfunc _() { _ = (${text}) }`,
  java: (text) => `class _C { Object _f = (${text}); }`,
  c: (text) => `void _f() { (${text}); }`,
  cpp: (text) => `void _f() { (${text}); }`,
  csharp: (text) => `class _C { object _f = (${text}); }`,
  php: (text) => `<?php (${text});`,
  kotlin: (text) => `val _v = (${text})`,
  scala: (text) => `val _v = (${text})`,
  dart: (text) => `var _v = (${text});`,
  lua: (text) => `local _v = (${text})`,
  solidity: (text) => `contract _C { function _f() public { (${text}); } }`,
  nix: (text) => `(${text})`,
  ruby: (text) => `(${text})\n`,
};

/**
 * Where a statement parses as one, for the statement check, and the block
 * that wraps one, by language. Languages whose bodies always have braces or
 * indentation need no check.
 */
const STATEMENT_CONTEXT: Record<string, [string, (text: string) => string]> = {
  c: ["compound_statement", (text) => `void _f() {\n${text}\n}`],
  cpp: ["compound_statement", (text) => `void _f() {\n${text}\n}`],
  java: ["block", (text) => `class _C { void _f() {\n${text}\n} }`],
  csharp: ["block", (text) => `class _C { void _f() {\n${text}\n} }`],
  php: ["compound_statement", (text) => `<?php\n${text}`],
  go: ["block", (text) => `package p\nfunc _() {\n${text}\n}`],
  dart: ["block", (text) => `void _f() {\n${text}\n}`],
};

/**
 * Hints for a language from its table: its root, its blocks (braced bodies
 * of repeated children, and rules that end in a dedent), operators spaced
 * on both sides, string-like kinds, layout externals and the parentheses
 * check. `own` adds to them and wins where both say something.
 */
export function languageHints(
  table: LanguageTable,
  parseLanguage: string,
  own: Partial<LanguageHints> = {},
): LanguageHints {
  const externalSet = new Set(table.externals);
  const hidden = (name: string) =>
    name.startsWith("_") &&
    name in table.rules &&
    !(name in table.supertypes) &&
    !externalSet.has(name);
  const externals: LanguageHints["externals"] = {};
  for (const name of table.externals) {
    const layout = layoutExternal(name);
    if (layout) externals[name] = layout;
  }
  Object.assign(externals, own.externals);
  const dedents = new Set(
    Object.keys(externals).filter((name) => externals[name]!(defaultStyle) === DEDENT),
  );

  const verbatim = new Set(own.verbatim ?? []);
  const blocks: string[] = [];
  const spaceAround: LanguageHints["spaceAround"] = {};
  for (const [kind, rule] of Object.entries(table.rules)) {
    if (kind.startsWith("_")) continue;
    if (VERBATIM_KIND.test(kind)) {
      verbatim.add(kind);
      continue;
    }
    const top = rule[0] === 2 ? rule[1] : [rule];
    const last = top[top.length - 1]!;
    // `{` may follow an optional part, such as a Rust block's label.
    const opening = top.find((m) => m[0] === 0);
    const braced = opening?.[1] === "{" && last[0] === 0 && last[1] === "}";
    const dedented = last[0] === 1 && dedents.has(last[1]);
    // Named kinds count for blocks (`block` → `statement_list` in Go), not for tokens.
    const shape = shapeOf(table, rule, hidden);
    if (dedented) blocks.push(kind);
    else if (braced) {
      const deep = shapeOf(table, rule, (name) => hidden(name) || name in table.rules);
      if (deep.repeats.some((inner) => !inner.has(","))) blocks.push(kind);
    }
    // Binary operators: an operator between two operands, not `-x` or `i++`.
    const operands = ["left", "right", "lhs", "rhs"].some((f) => shape.fields.has(f));
    if (shape.fields.has("operator") && operands) spaceAround[kind] = "*";
    else {
      const spaced = SPACED_TOKENS.filter((token) => shape.tokens.has(token));
      if (spaced.length) spaceAround[kind] = spaced;
    }
  }

  const has = (name: string) => name in table.supertypes || name in table.rules;
  const context = ownValue(PARENS_CONTEXT, parseLanguage);
  const expression = ["expression", "_expression"].find(has);
  // Ruby's parentheses hold statements.
  const parensKind = ["parenthesized_expression", "parenthesized_statements"].find(has);
  const parens =
    context && expression && parensKind
      ? [{ kind: parensKind, supertype: expression, context }]
      : undefined;
  const statementContext = ownValue(STATEMENT_CONTEXT, parseLanguage);
  const statement = ["statement", "_statement"].find(has);
  const statements =
    statementContext && statement && has(statementContext[0])
      ? { supertype: statement, block: statementContext[0], context: statementContext[1] }
      : undefined;

  return {
    parseLanguage,
    root: table.root,
    spacedBraces: [],
    styleTokens: [",", ";"],
    parens,
    statements,
    ...own,
    blocks: own.blocks ?? blocks,
    spaceAround: { ...spaceAround, ...own.spaceAround },
    spaceAfter: { ...own.spaceAfter },
    externals,
    verbatim: [...verbatim],
  };
}

/** The quote of the first string literal of `kinds` in the file. */
function quoteStyle(kinds: string[]): (root: SourceNode) => Partial<Style> {
  return (root) => {
    const stack = [root];
    for (let budget = MAX_LEARNED_NODES; stack.length > 0 && budget > 0; budget--) {
      const node = stack.pop()!;
      if (kinds.includes(String(node.kind()))) {
        // Past a prefix such as Python's `f` or `r`.
        const quote = /^[A-Za-z]{0,2}(['"])/.exec(node.text())?.[1];
        if (quote) return { quote };
        continue;
      }
      const children = node.children();
      for (let i = children.length - 1; i >= 0; i--) stack.push(children[i]!);
    }
    return {};
  };
}

/** Tokens that external scanners make, printed as the token they stand for. */
const fixed = (tokens: Record<string, string>): LanguageHints["externals"] =>
  Object.fromEntries(Object.entries(tokens).map(([name, text]) => [name, () => text]));

/**
 * What each language adds to the hints its table gives: its indent, the
 * tokens its external scanner makes, and spacing its table does not show.
 */
const LANGUAGE_HINTS: Record<string, Partial<LanguageHints>> = {
  bash: {
    externals: fixed({
      _concat: "",
      _empty_value: "",
      _bare_dollar: "$",
      _brace_start: "{",
      _immediate_double_hash: "##",
      _external_expansion_sym_hash: "#",
      _external_expansion_sym_bang: "!",
      _external_expansion_sym_equal: "=",
    }),
    // `a=1`: a space would make it a command.
    spaceAround: { variable_assignment: [] },
  },
  c: { indentUnit: "    " },
  cpp: { indentUnit: "    " },
  csharp: { indentUnit: "    ", externals: fixed({ _optional_semi: ";" }) },
  css: {
    externals: fixed({ _descendant_operator: " ", _pseudo_class_selector_colon: ":" }),
    spaceAfter: { declaration: [":"] },
  },
  elixir: {
    discouraged: [";"],
    externals: fixed({ _before_unary_op: "", _not_in: "not in", _quoted_atom_start: ":" }),
  },
  go: { indentUnit: "\t", spaceAfter: { "*": [":"], slice_expression: [] } },
  haskell: {
    externals: {
      ...fixed({
        _cmd_brace_open: "{",
        _cmd_brace_close: "}",
        _phantom_where: "",
        _phantom_in: "",
        _phantom_arrow: "",
        _phantom_bar: "",
        _phantom_deriving: "",
        _cond_splice: "",
        _cond_qual_dot: ".",
        _cond_tight_dot: ".",
        _cond_prefix_dot: ".",
        _cond_dotdot: "..",
        _cond_tight_at: "@",
        _cond_prefix_at: "@",
        _cond_tight_bang: "!",
        _cond_prefix_bang: "!",
        _cond_tight_tilde: "~",
        _cond_prefix_tilde: "~",
        _cond_prefix_percent: "%",
        _cond_minus: "-",
        _cond_context: "",
        _cond_infix: "",
        _cond_data_infix: "",
        _cond_assoc_tyinst: "",
        _cond_no_section_op: "",
        _cond_left_section_op: "",
      }),
      _cmd_layout_start: () => INDENT,
      _cmd_layout_start_do: () => INDENT,
      _cmd_layout_start_case: () => INDENT,
      _cmd_layout_start_if: () => INDENT,
      _cmd_layout_start_let: () => INDENT,
      _cond_layout_semicolon: () => NEWLINE,
      _cond_layout_end: () => DEDENT,
    },
  },
  java: { indentUnit: "    " },
  kotlin: {
    discouraged: [";"],
    spaceAfter: { "*": [":"] },
    indentUnit: "    ",
    externals: fixed({
      _string_start: '"',
      _string_end: '"',
      _import_dot: ".",
      _primary_constructor_keyword: "constructor",
      _interpolation_expression_start: "${",
      _interpolation_identifier_start: "$",
      _by_delegation_hint: "",
    }),
  },
  lua: { externals: fixed({ _block_string_start: "[[", _block_string_end: "]]" }) },
  markdown: { externals: fixed({ _block_close: "", _close_block: "", _eof: "" }) },
  php: {
    indentUnit: "    ",
    // Only before `?>`: statements end in `;`.
    externals: { ...fixed({ _eof: "" }), _automatic_semicolon: () => null },
  },
  python: {
    indentUnit: "    ",
    discouraged: [";"],
    custom: { string: stringLiteral },
    fileStyle: quoteStyle(["string"]),
    spaceAround: {
      keyword_argument: [],
      default_parameter: [],
      function_definition: ["->"],
      comparison_operator: "*",
    },
    spaceAfter: { "*": [":"], slice: [] },
  },
  ruby: {
    discouraged: [";"],
    externals: fixed({
      _no_line_break: "",
      _string_start: '"',
      _string_end: '"',
      _symbol_start: ":",
      _subshell_start: "`",
      _regex_start: "/",
      _block_ampersand: "&",
      _splat_star: "*",
      _unary_minus: "-",
      _unary_minus_num: "-",
      _binary_minus: "-",
      _binary_star: "*",
      _binary_star_star: "**",
      _hash_splat_star_star: "**",
      _singleton_class_left_angle_left_langle: "<<",
      _element_reference_bracket: "[",
    }),
  },
  rust: {
    // `a as u8 < b` reads `<` as the start of generic arguments.
    fix: (kind, items) => {
      if (kind !== "binary_expression") return [...items];
      const at = items.findIndex((item) => item.k);
      const op = items.find((item) => !item.k)?.t;
      const left = items[at];
      if (left?.k !== "type_cast_expression" || (op !== "<" && op !== "<<")) return [...items];
      return items.map((item, i) =>
        i === at ? { k: "parenthesized_expression", t: `(${item.t})` } : item,
      );
    },
    indentUnit: "    ",
    spaceAround: {
      function_item: ["->"],
      function_signature_item: ["->"],
      function_type: ["->"],
      closure_expression: ["->"],
      match_arm: ["=>"],
    },
    spaceAfter: { "*": [":"] },
    externals: fixed({ _raw_string_literal_start: 'r#"', _raw_string_literal_end: '"#' }),
  },
  scala: {
    discouraged: [";"],
    spaceAfter: { "*": [":"] },
    externals: fixed({
      _simple_string_start: '"',
      _single_line_string_end: '"',
      _simple_multiline_string_start: '"""',
      _multiline_string_end: '"""',
      _colon_eol: ":",
      _end_keyword: "end",
      _control_tail_gate: "",
      _name_gate: "",
      _erased_modifier: "erased",
      _open_modifier: "open",
      _opaque_modifier: "opaque",
      _infix_modifier: "infix",
      _tracked_modifier: "tracked",
      _transparent_modifier: "transparent",
      _inline_modifier: "inline",
      _into_modifier: "into",
      _update_modifier: "update",
      _consume_modifier: "consume",
    }),
  },
  solidity: { indentUnit: "    " },
  swift: {
    discouraged: [";"],
    spaceAfter: { "*": [":"] },
    indentUnit: "    ",
    externals: fixed({
      _explicit_semi: ";",
      _arrow_operator_custom: "->",
      _dot_custom: ".",
      _conjunction_operator_custom: "&&",
      _disjunction_operator_custom: "||",
      _nil_coalescing_operator_custom: "??",
      _eq_custom: "=",
      _eq_eq_custom: "==",
      _plus_then_ws: "+",
      _minus_then_ws: "-",
      _bang_custom: "!",
      _throws_keyword: "throws",
      _rethrows_keyword: "rethrows",
      _as_custom: "as",
      _as_quest_custom: "as?",
      _as_bang_custom: "as!",
      _async_keyword_custom: "async",
      _hash_symbol_custom: "#",
    }),
  },
};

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
    wordChar: /[\p{L}\p{N}_$]/u,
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
      function_type: ["=>"],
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
    parens: [
      {
        kind: "parenthesized_expression",
        supertype: "expression",
        context: (text) => `(${text});`,
      },
      ...(parseLanguage === "javascript"
        ? []
        : [
            {
              kind: "parenthesized_type",
              supertype: "type",
              context: (text: string) => `type _T = (${text});`,
            },
          ]),
    ],
    statements: { supertype: "statement", block: "statement_block", context: (text) => text },
    fix: javascriptFix,
    styleTokens: [",", ";"],
    verbatim: ["string", "template_string", "regex", "jsx_element"],
    fileStyle: javascriptFileStyle,
  };
}

/** Starts an expression statement where JavaScript reads a declaration or a block. */
const READ_AS_DECLARATION = /^(?:\{|function\b|class\b|async\s+function\b|let\s*\[)/;
/** Starts a statement that continues the one before when no `;` ends it. */
const CONTINUES_LINE = /^[([`+\-/]/;
/** Kinds whose children are statements. */
const STATEMENT_LISTS = new Set(["program", "statement_block", "switch_case", "switch_default"]);

/**
 * JavaScript rules tree-sitter does not show, as it reads more than
 * JavaScript allows: `({ a: 1 });` and `(function () {})();` as statements,
 * `() => ({})`, `(-a) ** b`, and a `;` before a line that would continue
 * the statement before it in a file without semicolons (`a;\n(b())`).
 */
function javascriptFix(kind: string, items: readonly FixItem[]): FixItem[] {
  const paren = (item: FixItem): FixItem => ({ k: "parenthesized_expression", t: `(${item.t})` });
  const out = [...items];
  const named = out.map((item, i) => (item.k ? i : -1)).filter((i) => i >= 0);
  const first = named[0];
  const last = named[named.length - 1];
  if (kind === "expression_statement" && first !== undefined) {
    if (READ_AS_DECLARATION.test(out[first]!.t)) out[first] = paren(out[first]!);
  } else if (kind === "arrow_function" && last !== undefined) {
    const body = out[last]!;
    if (body.k !== "statement_block" && body.t.startsWith("{")) out[last] = paren(body);
  } else if (kind === "binary_expression" && first !== undefined) {
    const left = out[first]!;
    const power = out.some((item) => !item.k && item.t === "**");
    if (power && (left.k === "unary_expression" || left.k === "await_expression")) {
      out[first] = paren(left);
    }
  } else if (kind === "for_statement" && first !== undefined) {
    // The first `;` of a for header is required, even where statements leave it out.
    const init = out[first]!;
    const declaration = init.k === "lexical_declaration" || init.k === "variable_declaration";
    if (declaration && !init.t.endsWith(";")) out[first] = { ...init, t: `${init.t};` };
  } else if (kind === "jsx_attribute") {
    // JSX strings have no backslash escapes: requote the value with entities.
    const at = out.findIndex((item) => item.k === "string" && item.t.includes("\\"));
    if (at >= 0) out[at] = { k: "string", t: jsxString(jsStringValue(out[at]!.t)) };
  } else if (STATEMENT_LISTS.has(kind)) {
    for (let j = 1; j < named.length; j++) {
      const prev = out[named[j - 1]!]!;
      const next = out[named[j]!]!;
      if (
        SEMICOLON_STATEMENTS.has(prev.k!) &&
        !prev.t.endsWith(";") &&
        CONTINUES_LINE.test(next.t)
      ) {
        out[named[j - 1]!] = { ...prev, t: `${prev.t};` };
      }
    }
  }
  return out;
}

/** The value of a JavaScript string literal. */
function jsStringValue(literal: string): string {
  const escapes: Record<string, string> = {
    n: "\n",
    t: "\t",
    r: "\r",
    b: "\b",
    f: "\f",
    v: "\v",
    0: "\0",
  };
  return literal
    .slice(1, -1)
    .replace(
      /\\(?:u\{([0-9a-fA-F]+)\}|u([0-9a-fA-F]{4})|x([0-9a-fA-F]{2})|(\r\n|[\s\S]))/g,
      (_, braced: string, u: string, x: string, char: string) => {
        const code = braced ?? u ?? x;
        if (code) return String.fromCodePoint(parseInt(code, 16));
        if (char === "\n" || char === "\r\n") return "";
        return escapes[char] ?? char;
      },
    );
}

/** A JSX attribute string of `value`: `&` and a quote the value holds as entities. */
function jsxString(value: string): string {
  const quote = value.includes('"') && !value.includes("'") ? "'" : '"';
  const text = value.replaceAll("&", "&amp;");
  return quote + (quote === '"' ? text.replaceAll('"', "&quot;") : text) + quote;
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

/**
 * Languages with builders: the languages built into the CLI, by the names
 * hosts report, lowercased (`TypeScript` → `typescript`, `CSharp` →
 * `csharp`). Each has a table of the same name.
 */
export const BUILDER_LANGUAGES = [
  "bash",
  "c",
  "cpp",
  "csharp",
  "css",
  "dart",
  "elixir",
  "go",
  "haskell",
  "hcl",
  "html",
  "java",
  "javascript",
  "json",
  "kotlin",
  "lua",
  "markdown",
  "nix",
  "php",
  "python",
  "ruby",
  "rust",
  "scala",
  "solidity",
  "swift",
  "tsx",
  "typescript",
  "yaml",
];

/** Other names `parse()` takes for a language with builders. */
const LANGUAGE_ALIASES: Record<string, string> = {
  "c#": "csharp",
  c_sharp: "csharp",
  "c++": "cpp",
  js: "javascript",
  ts: "typescript",
  py: "python",
  rb: "ruby",
  rs: "rust",
  kt: "kotlin",
  sh: "bash",
  yml: "yaml",
  md: "markdown",
};

function hintsFor(name: string, table: LanguageTable): LanguageHints {
  if (name === "javascript" || name === "typescript" || name === "tsx") {
    return javascriptHints(name);
  }
  return languageHints(table, name, ownValue(LANGUAGE_HINTS, name));
}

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
    const lower = language.toLowerCase();
    const name = ownValue(LANGUAGE_ALIASES, lower) ?? lower;
    let builders = byLanguage.get(name);
    if (!builders && BUILDER_LANGUAGES.includes(name)) {
      const json = table(name);
      if (json) {
        const parsed = JSON.parse(json) as LanguageTable;
        builders = createBuilders(parsed, hintsFor(name, parsed), parse);
        byLanguage.set(name, builders);
      }
    }
    if (!builders) {
      throw new Error(
        `root.builder is not available for ${lower}: builders cover ${BUILDER_LANGUAGES.join(", ")}`,
      );
    }
    const learned = builders.learnStyle(root.root());
    byRoot.set(root, learned);
    return learned;
  };
}
