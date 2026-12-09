declare module "codemod:ast-grep" {
  export class SgNode<M extends TypesMap = TypesMap, out T extends Kinds<M> = Kinds<M>> {
    /** Returns the node's id */
    id(): number;
    range(): Range;
    isLeaf(): boolean;
    isNamed(): boolean;
    isNamedLeaf(): boolean;
    text(): string;
    matches(m: string | number | RuleConfig<M>): boolean;
    inside(m: string | number | RuleConfig<M>): boolean;
    has(m: string | number | RuleConfig<M>): boolean;
    precedes(m: string | number | RuleConfig<M>): boolean;
    follows(m: string | number | RuleConfig<M>): boolean;
    /** Returns the string name of the node kind */
    kind(): T;
    readonly kindToRefine: T;
    /** Check if the node is the same kind as the given `kind` string */
    is<K extends T>(kind: K): this is SgNode<M, K>;
    // we need this override to allow string literal union
    is(kind: string): boolean;

    getMatch: NodeMethod<M, [mv: string]>;
    getMultipleMatches(m: string): Array<SgNode<M>>;
    getTransformed(m: string): string | null;
    /** Returns the node's SgRoot */
    getRoot(): SgRoot<M>;
    children(): Array<SgNode<M>>;
    find: NodeMethod<M, [matcher: string | number | RuleConfig<M>]>;
    findAll<K extends Kinds<M>>(matcher: string | number | RuleConfig<M>): Array<RefineNode<M, K>>;
    /** Finds the first child node in the `field` */
    field<F extends FieldNames<M[T]>>(name: F): FieldNode<M, T, F>;
    /** Finds all the children nodes in the `field` */
    fieldChildren<F extends FieldNames<M[T]>>(name: F): Exclude<FieldNode<M, T, F>, null>[];
    parent: NodeMethod<M>;
    child(nth: number): SgNode<M, ChildKinds<M, T>> | null;
    child<K extends NamedChildKinds<M, T>>(nth: number): RefineNode<M, K> | null;
    ancestors(): Array<SgNode<M>>;
    next: NodeMethod<M>;
    nextAll(): Array<SgNode<M>>;
    prev: NodeMethod<M>;
    prevAll(): Array<SgNode<M>>;
    /** An edit that replaces this node with `text` or a node from `root.builder`. */
    replace(text: string | Built): Edit;
    /**
     * The node's text with `edits` applied. Two edits that overlap throw,
     * except an edit inside a node a `codemod/ast-edit` template copied, which
     * lands in the copy, and the same edit made twice. Skip matches inside
     * another match (`.inside()`), or pass `{ overlaps: "first-wins" }` to keep
     * the first of two edits that overlap, as before 2.1.
     */
    commitEdits(edits: Array<Edit>, options?: { overlaps?: "error" | "first-wins" }): string;
    /**
     * The root node of this file with `edits` applied, parsed again. This
     * tree stays as it was, so its nodes stay valid; `commitEdits` on it
     * refuses edits made from the result's nodes.
     *
     * @example
     * ```ts
     * const next = root.edited(edits);
     * if (next.find("dayjs($X)")) ...
     * ```
     *
     * @experimental
     */
    edited(edits: Array<Edit>, options?: { overlaps?: "error" | "first-wins" }): SgNode<M>;

    /**
     * A string naming this node across answers and roots: its file, range and
     * kind. Each semantic query wraps nodes in new objects (and other files in
     * new roots), so `===` and `id()` do not match across queries; keys do.
     * Use it in a `Set` or `Map` to dedupe or remember nodes.
     *
     * @example
     * ```ts
     * const seen = new Set<string>();
     * for (const caller of callGraph("typescript").callers.get(fn) ?? []) {
     *   if (seen.has(caller.node.key())) continue; // one edit per function
     *   seen.add(caller.node.key());
     * }
     * ```
     *
     * @experimental
     */
    key(): string;

    /**
     * The node in JSON: its key. A node a step returns is its key in the
     * step's result; analyses in later steps take the key where they take a
     * node, and `root.nodeByKey(key)` makes it a node again.
     *
     * @experimental
     */
    toJSON(): string;

    /**
     * Whether `other` is the same syntax node (same file, range and kind),
     * even when it comes from another query or root. Same as comparing `key()`.
     *
     * @experimental
     */
    equals(other: SgNode<M>): boolean;

    /**
     * Whether `other` is this node or inside it: same file, and its range
     * within this one's. Works across queries and roots, like `equals()`.
     *
     * @example
     * ```ts
     * // Uses of a name inside this function only
     * const uses = symbols("typescript").references.get(name) ?? [];
     * const own = uses.filter((edge) => fn.contains(edge.node));
     * ```
     *
     * @experimental
     */
    contains(other: SgNode<M>): boolean;
  }
  /** Represents the parsed tree of code. */
  export class SgRoot<M extends TypesMap = TypesMap> {
    /** Returns the root SgNode of the ast-grep instance. */
    root(): SgNode<M, RootKind<M>>;
    /**
     * Node builders for this root's language, which print in the style of
     * its file: its quotes, semicolons and indentation, the spacing between
     * each pair of children, where it breaks lines before braces, trailing
     * commas and member separators. Each builder is named after a node kind
     * in camelCase, and takes the kind's fields, its children, and optional
     * keywords such as `async: true`. Parentheses are added where the
     * parser would read the code another way. Every language built into the
     * CLI has builders; languages it downloads parsers for (less, xml, toml)
     * throw.
     *
     * @example
     * ```ts
     * const b = root.builder;
     * const fn = b.functionDeclaration({
     *   async: true,
     *   name: "load",
     *   body: b.statementBlock([b.returnStatement([b.awaitExpression([call])])]),
     * });
     * node.replace(fn);
     * ```
     */
    readonly builder: Builders<M>;
    /**
     * Returns the path of the file if it is discovered by ast-grep's `findInFiles`.
     * Returns `"anonymous"` if the instance is created by `lang.parse(source)`.
     */
    filename(): string;
    /**
     * Returns the file path relative to the current target directory.
     */
    relativeFilename(): string;
    /**
     * Returns the source code of the file.
     */
    source(): string;
    /**
     * Write content to this file.
     *
     * This method is only valid for files reached through `symbols(lang).definition` or
     * `.references` (or another analysis), not the file being processed.
     * It cannot be called on the current file being processed - for that, return the
     * modified content from the `transform()` function instead.
     *
     * After writing, the semantic provider's cache is automatically updated with the new content.
     *
     * @param content - The new content to write to the file
     * @throws Error if called on the current file being processed
     * @throws Error if the file has no path
     * @throws Error if the write operation fails
     *
     * @example
     * ```ts
     * export default function transform(root) {
     *   const node = root.root().find({ rule: { pattern: "myVar" } });
     *   const def = symbols("typescript").definition.get(node)?.[0];
     *   const other = def?.node.getRoot();
     *
     *   if (other && other.filename() !== root.filename()) {
     *     // Edit the other file
     *     const edits = [def.node.replace("newVar")];
     *     other.write(other.root().commitEdits(edits));
     *   }
     *
     *   // Return changes for the current file
     *   return root.root().commitEdits([...]);
     * }
     * ```
     */
    write(content: string, options?: WriteOptions): void;

    /**
     * The node a `node.key()` names, in this root; null when the key names
     * another file, or this file has no node of that range and kind any more.
     * Keys are plain strings, so a step can return them (in `forEachFile`
     * outputs, JSON) and a later step can turn them back into nodes.
     *
     * @throws a TypeError when `key` is not a `node.key()`.
     * @example
     * ```ts
     * // Step 1 collects keys; step 2, in each file:
     * const call = parse(file).nodeByKey(plan.key);
     * if (call) file.write(parse(file).root().commitEdits([call.replace("fixed()")]));
     * ```
     *
     * @experimental
     */
    nodeByKey(key: string): SgNode<M> | null;
    /**
     * Rename the current file to a new path.
     *
     * If the path is relative, it is resolved against the current file's parent directory.
     * If absolute, it is used as-is.
     *
     * The rename is applied after the transform function returns:
     * - If the transform returns a string, the file is renamed and its content is updated.
     * - If the transform returns null, the file is renamed with its original content.
     *
     * @param newPath - The new file path (relative or absolute)
     * @throws Error if the path is empty
     *
     * @example
     * ```ts
     * // Rename .less to .css
     * export default function transform(root) {
     *   root.rename(root.filename().replace('.less', '.css'));
     *   return transformedContent;
     * }
     * ```
     */
    rename(newPath: string): void;
  }

  interface NodeMethod<M extends TypesMap, Args extends unknown[] = []> {
    (...args: Args): SgNode<M> | null;
    <K extends NamedKinds<M>>(...args: Args): RefineNode<M, K> | null;
  }

  /**
   * if K contains string, return general SgNode. Otherwise,
   * if K is a literal union, return a union of SgNode of each kind.
   */
  type RefineNode<M extends TypesMap, K> = string extends K
    ? SgNode<M>
    : K extends Kinds<M>
      ? SgNode<M, K>
      : never;

  /**
   * return the SgNode of the field in the node.
   */
  // F extends string is used to prevent noisy TS hover info
  type FieldNode<
    M extends TypesMap,
    K extends Kinds<M>,
    F extends FieldNames<M[K]>,
  > = F extends string ? FieldNodeImpl<M, ExtractField<M[K], F>> : never;

  type FieldNodeImpl<M extends TypesMap, I extends NodeFieldInfo> = I extends {
    required: true;
  }
    ? RefineNode<M, TypesInField<M, I>>
    : RefineNode<M, TypesInField<M, I>> | null;

  /**
   * Rule configuration similar to YAML
   * See https://ast-grep.github.io/reference/yaml.html
   */
  export interface RuleConfig<M extends TypesMap = TypesMap> {
    /** The rule object, see https://ast-grep.github.io/reference/rule.html */
    rule: Rule<M>;
    /** See https://ast-grep.github.io/guide/rule-config.html#constraints */
    constraints?: Record<string, Rule<M>>;
    /** Builtin Language or custom language */
    language?: string;
    /**
     * transform is NOT useful in JavaScript. You can use JS code to directly transform the result.
     * https://ast-grep.github.io/reference/yaml.html#transform
     */
    transform?: unknown;
    /** https://ast-grep.github.io/guide/rule-config/utility-rule.html */
    utils?: Record<string, Rule<M>>;
  }

  export interface FileOption {
    paths: Array<string>;
    languageGlobs: Record<string, Array<string>>;
  }

  export interface FindConfig<M extends TypesMap = TypesMap> {
    /** specify the file paths to recursively find files */
    paths: Array<string>;
    /** a Rule object to find what nodes will match */
    matcher: RuleConfig<M>;
    /**
     * An list of pattern globs to treat of certain files in the specified language.
     * eg. ['*.vue', '*.svelte'] for html.findFiles, or ['*.ts'] for tsx.findFiles.
     * It is slightly different from https://ast-grep.github.io/reference/sgconfig.html#languageglobs
     */
    languageGlobs?: Array<string>;
  }

  export type Strictness = "cst" | "smart" | "ast" | "relaxed" | "signature";

  export interface PatternObject<M extends TypesMap = TypesMap> {
    context: string;
    selector?: NamedKinds<M>; // only named node types
    strictness?: Strictness;
  }

  export type PatternStyle<M extends TypesMap = TypesMap> = string | PatternObject<M>;

  export interface Relation<M extends TypesMap = TypesMap> extends Rule<M> {
    /**
     * Specify how relational rule will stop relative to the target node.
     */
    stopBy?: "neighbor" | "end" | Rule<M>;
    /** Specify the tree-sitter field in parent node. Only available in has/inside rule. */
    field?: string;
  }

  export interface NthChildObject<M extends TypesMap = TypesMap> {
    /** The position in nodes' sibling list. It can be a number of An+B string */
    position: string | number;
    ofRule?: Rule<M>;
    reverse?: boolean;
  }

  /**
   * NthChild can have these types:
   * * number: the position of the node in the sibling list.
   * * string: An + B style string like CSS nth-child selector.
   * * object: An object with `position` and `ofRule` fields.
   */
  export type NthChild<M extends TypesMap = TypesMap> = number | string | NthChildObject<M>;

  export interface Rule<M extends TypesMap = TypesMap> {
    /** A pattern string or a pattern object. */
    pattern?: PatternStyle<M>;
    /** The kind name of the node to match. You can look up code's kind names in playground. */
    kind?: NamedKinds<M>;
    /** The exact range of the node in the source code. */
    range?: Range;
    /** A Rust regular expression to match the node's text. https://docs.rs/regex/latest/regex/#syntax */
    regex?: string;
    /**
     * `nthChild` accepts number, string or object.
     * It specifies the position in nodes' sibling list. */
    nthChild?: NthChild<M>;

    // relational
    /**
     * `inside` accepts a relational rule object.
     * the target node must appear inside of another node matching the `inside` sub-rule. */
    inside?: Relation<M>;
    /**
     * `has` accepts a relational rule object.
     * the target node must has a descendant node matching the `has` sub-rule. */
    has?: Relation<M>;
    /**
     * `precedes` accepts a relational rule object.
     * the target node must appear before another node matching the `precedes` sub-rule. */
    precedes?: Relation<M>;
    /**
     * `follows` accepts a relational rule object.
     * the target node must appear after another node matching the `follows` sub-rule. */
    follows?: Relation<M>;
    // composite
    /**
     * A list of sub rules and matches a node if all of sub rules match.
     * The meta variables of the matched node contain all variables from the sub-rules. */
    all?: Array<Rule<M>>;
    /**
     * A list of sub rules and matches a node if any of sub rules match.
     * The meta variables of the matched node only contain those of the matched sub-rule. */
    any?: Array<Rule<M>>;
    /** A single sub-rule and matches a node if the sub rule does not match. */
    not?: Rule<M>;
    /** A utility rule id and matches a node if the utility rule matches. */
    matches?: string;
  }

  type Separator = "caseChange" | "dash" | "dot" | "slash" | "space" | "underscore";

  type StringCase =
    | "lowerCase"
    | "upperCase"
    | "capitalize"
    | "camelCase"
    | "snakeCase"
    | "kebabCase"
    | "pascalCase";

  interface Substring {
    endChar?: number | null;
    source: string;
    startChar?: number | null;
  }

  interface Replace {
    by: string;
    replace: string;
    source: string;
  }

  type Transformation =
    | { substring: Substring }
    | { replace: Replace }
    | { convert: Convert }
    | { rewrite: Rewrite };

  interface Rewrite {
    joinBy?: string | null;
    rewriters: string[];
    source: string;
  }

  interface SerializableFixConfig {
    expandEnd?: Relation;
    expandStart?: Relation;
    template: string;
  }

  type SerializableFixer = string | SerializableFixConfig;

  export type Severity = "hint" | "info" | "warning" | "error" | "off";

  export interface CompleteRuleConfig<M extends TypesMap = TypesMap> extends RuleConfig<M> {
    id: string;
    fix?: SerializableFixer;
    transform?: Record<string, Transformation>;
    severity?: Severity;
    note?: string;
    message?: string;
    ignores?: string[];
    url?: string;
  }

  // Definitions
  interface Convert {
    separatedBy?: Separator[] | null;
    source: string;
    toCase: StringCase;
  }

  export interface Edit {
    /** The start position of the edit */
    startPos: number;
    /** The end position of the edit */
    endPos: number;
    /** The text to be inserted */
    insertedText: string;
  }
  export interface WriteOptions {
    /**
     * Refuse text with syntax errors the file didn't have (default true).
     * Pass false for syntax the language's grammar doesn't know yet.
     */
    check?: boolean;
  }
  export interface Position {
    /** line number starting from 0 */
    line: number;
    /** column number starting from 0 */
    column: number;
    /** byte offset of the position */
    index: number;
  }
  export interface Range {
    /** starting position of the range */
    start: Position;
    /** ending position of the range */
    end: Position;
  }

  /**
   * Reference
   * https://tree-sitter.github.io/tree-sitter/using-parsers#static-node-types
   * Rust CLI Impl
   * https://github.com/tree-sitter/tree-sitter/blob/f279d10aa2aca37c0004d84b2261685739f3cab8/cli/generate/src/node_types.rs#L35-L47
   */

  /** A node a builder made. It goes into `replace()`, or a template string as its text. */
  export interface Built<K extends string = string> {
    kind(): K;
    text(): string;
    toString(): string;
  }

  /** How builders print. `root.builder` reads it from the root's file. */
  export interface BuilderStyle {
    /** Quote for new string literals. */
    quote: string;
    /** `";"` to end statements with a semicolon, `""` to leave it out. */
    semicolon: string;
    /** Whitespace of one indent level. */
    indentUnit: string;
  }

  /** What every `root.builder` has besides its node kinds. */
  export interface BuilderExtras {
    /** Text used as it is. With no `kind` it fits any slot; nothing checks it. */
    raw(text: string, kind?: string): Built<never>;
    /** Builds a node by kind name, in camelCase or as the grammar spells it. */
    build(kind: string, input?: unknown): Built;
    /** The same builders with another style. */
    withStyle(style: Partial<BuilderStyle>): this;
    /** The same builders printing like another file. */
    learnStyle(root: SgNode): this;
    readonly style: BuilderStyle;
  }

  /** `function_declaration` → `functionDeclaration`. */
  type CamelCase<S extends string> = S extends `${infer Head}_${infer Tail}`
    ? `${Head}${Capitalize<CamelCase<Tail>>}`
    : S;

  /** Kinds with no fields and no children: identifiers, numbers, keywords. */
  type IsLeaf<N> = N extends { subtypes: unknown }
    ? false
    : N extends { children: unknown }
      ? false
      : N extends { fields: infer F }
        ? keyof F extends never
          ? true
          : false
        : true;

  type LeafKinds<M extends TypesMap> = {
    [K in keyof M & string]: IsLeaf<M[K]> extends true ? K : never;
  }[keyof M & string];

  /** Kinds a builder makes: not supertypes, not hidden rules. */
  type BuildableKinds<M extends TypesMap> = {
    [K in keyof M & string]: M[K] extends { subtypes: unknown }
      ? never
      : K extends `_${string}`
        ? never
        : K;
  }[keyof M & string];

  /**
   * What fills a slot of kinds `K`: a built node, a node from a file, or text
   * for a leaf such as an identifier. A built leaf fits any slot its text
   * fits (an `identifier` where the grammar renames it `property_identifier`).
   */
  export type BuilderChild<M extends TypesMap, K extends string = string> =
    | Built<K>
    | Built<LeafKinds<M>>
    | SgNode<M>
    | string;

  type SlotKinds<M extends TypesMap, I extends NodeFieldInfo> = Extract<TypesInField<M, I>, string>;

  type FieldInput<M extends TypesMap, I extends NodeFieldInfo> = I["multiple"] extends true
    ? BuilderChild<M, SlotKinds<M, I>> | BuilderChild<M, SlotKinds<M, I>>[]
    : BuilderChild<M, SlotKinds<M, I>>;

  type ChildrenOf<M extends TypesMap, N extends NodeType> = N extends {
    children: infer C extends NodeFieldInfo;
  }
    ? BuilderChild<M, SlotKinds<M, C>>
    : never;

  /** A builder's input: fields by camelCase name, `children`, and optional keywords. */
  export type BuilderInput<M extends TypesMap, N extends NodeType> = {
    [F in FieldNames<N> & string as CamelCase<F>]?: FieldInput<M, ExtractField<N, F>>;
  } & {
    children?: ChildrenOf<M, N>[];
    /** Optional keywords the grammar has for the kind: `async`, `static`, `export`. */
    [keyword: string]: unknown;
  };

  type NodeBuilder<M extends TypesMap, K extends keyof M & string> =
    IsLeaf<M[K]> extends true
      ? (text?: string) => Built<K>
      : (input?: BuilderInput<M, M[K]> | ChildrenOf<M, M[K]>[]) => Built<K>;

  /**
   * Languages whose `string` builder takes the string's value and quotes it:
   * JavaScript, TypeScript and TSX (they have `template_string`) and Python
   * (`string_start`). Elsewhere `string` builds the node from its parts.
   */
  type StringFromValue<M extends TypesMap> = "template_string" extends keyof M
    ? true
    : "string_start" extends keyof M
      ? true
      : false;

  /**
   * `root.builder`: a builder per node kind of the language, and the extras.
   * A language from `codemod/ast-grep/langs/*` brings its own, generated from
   * its grammar, under a symbol key of its node types: they list each kind's
   * fields and keywords. Other node types get builders derived from them.
   */
  export type Builders<M extends TypesMap = TypesMap> = string extends keyof M
    ? UntypedBuilders
    : [LanguageBuilders<M>] extends [never]
      ? TypedBuilders<M>
      : LanguageBuilders<M>;

  /** The builders a language's node types keep under a symbol key, if any. */
  type LanguageBuilders<M> = {
    [K in keyof M]: K extends symbol ? M[K] : never;
  }[keyof M];

  /**
   * Builders of a root parsed without its language's node types
   * (`parse(src, { language })` with no type argument): every kind, untyped.
   * `build(kind, input)` needs no `!` where indexed access may be undefined.
   */
  export interface UntypedBuilders extends BuilderExtras {
    // oxlint-disable-next-line typescript/no-explicit-any
    readonly [kind: string]: any;
  }

  type TypedBuilders<M extends TypesMap> = {
    [K in StringFromValue<M> extends true
      ? Exclude<BuildableKinds<M>, "string">
      : BuildableKinds<M> as CamelCase<K>]: NodeBuilder<M, K>;
  } & (StringFromValue<M> extends true
    ? {
        /** A string literal of `value`, quoted with `options.quote` or the file's quote. */
        string(value: string, options?: { quote?: string }): Built<"string">;
      }
    : unknown) &
    BuilderExtras;

  export interface NodeBasicInfo {
    type: string;
    named: boolean;
  }

  export interface NodeFieldInfo {
    multiple: boolean;
    required: boolean;
    types: NodeBasicInfo[];
  }

  export interface NodeType extends NodeBasicInfo {
    root?: boolean;
    fields?: {
      [fieldName: string]: NodeFieldInfo;
    };
    children?: NodeFieldInfo;
    subtypes?: NodeBasicInfo[];
  }

  /**
   * A map of key to NodeType.
   * Note, the key is not necessary node's kind.
   * it can be a rule representing a category of syntax nodes
   * (e.g. “expression”, “type”, “declaration”).
   * See reference above for more details.
   */
  export interface TypesMap {
    [key: string]: NodeType;
  }

  export type FieldNames<N extends NodeType> = N extends { fields: infer F } ? keyof F : string;

  export type ExtractField<N extends NodeType, F extends FieldNames<N>> =
    N["fields"] extends Record<F, NodeFieldInfo> ? N["fields"][F] : NodeFieldInfo;

  // in case of empty types array, return string as fallback
  type NoNever<T, Fallback> = [T] extends [never] ? Fallback : T;

  export type TypesInField<M extends TypesMap, I extends NodeFieldInfo> = NoNever<
    ResolveType<M, I["types"][number]["type"]>,
    Kinds<M>
  >;

  export type NamedChildKinds<M extends TypesMap, T extends Kinds<M>> = M[T] extends {
    children: infer C extends NodeFieldInfo;
  }
    ? TypesInField<M, C>
    : NamedKinds<M>;
  export type ChildKinds<M extends TypesMap, T extends Kinds<M>> =
    | NamedChildKinds<M, T>
    | LowPriorityKey;

  /**
   * resolve subtypes alias. see tree-sitter's reference
   * e.g. like `expression` => `binary_expression` | `unary_expression` | ...
   */
  type ResolveType<M extends TypesMap, K> = K extends keyof M
    ? M[K] extends { subtypes: infer S extends NodeBasicInfo[] }
      ? ResolveType<M, S[number]["type"]>
      : K
    : K;

  /**
   * All named nodes' kinds that are usable in ast-grep rule
   * NOTE: SgNode can return kind not in this list
   */
  export type NamedKinds<M extends TypesMap> = ResolveType<M, keyof M & string>;

  /**
   * See open-ended unions / string literal completion in TypeScript
   * https://github.com/microsoft/TypeScript/issues/26277
   * https://github.com/microsoft/TypeScript/issues/33471
   */
  type LowPriorityKey = string & {};

  /**
   * A union of all named node kinds and a low priority key
   * tree-sitter Kinds also include unnamed nodes which is not usable in rule
   * NOTE: SgNode can return a string type if it is not a named node
   */
  export type Kinds<M extends TypesMap = TypesMap> = NamedKinds<M> | LowPriorityKey;

  /**
   * The root node kind of the tree.
   */
  export type RootKind<M extends TypesMap> = NoNever<
    Extract<M[keyof M & string], { root: true }>["type"],
    Kinds<M>
  >;

  /** Something to parse along with its path, such as a workflow `forEachFile` file. */
  export interface ParseSource {
    readonly text: string;
    /** Becomes the root's `filename()`; relative paths are against the target. */
    readonly path?: string;
    readonly language?: string;
  }

  export interface ParseOptions {
    language?: string;
  }

  /** Parse `src` as `lang`. */
  export function parse<M extends TypesMap = TypesMap>(lang: string, src: string): SgRoot<M>;
  /**
   * Parse a file, such as the one a workflow `forEachFile` callback receives.
   * The language comes from `options`, then the file, then the step's
   * selector, then the file extension.
   */
  export function parse<M extends TypesMap = TypesMap>(
    file: ParseSource,
    options?: ParseOptions,
  ): SgRoot<M>;
  /**
   * Parse text. Without `options.language`, uses the language of the
   * `forEachFile` step it runs in, when the step's selector names one.
   */
  export function parse<M extends TypesMap = TypesMap>(
    text: string,
    options?: ParseOptions,
  ): SgRoot<M>;
  /**
   * ast-grep rules for `forEachFile`: an object of the shape of an ast-grep
   * YAML rule (or an array of them), written in the workflow or built at run
   * time, or a YAML rule file imported as its content
   * (`import rules from "./rules/config.yml"`; several documents give an
   * array). It is not a step on its own: `forEachFile(selector,
   * astGrep(rules))` runs the rules on the selected files, in the engine.
   * The rules are part of the step: a changed rule runs the step again on
   * resume. For workflows: transforms run by `codemod jssg` don't have it.
   *
   * The step's result counts matches and fixes per rule (`matchesByRule`);
   * `{ byFile: true }` also counts them per file (`matchesByFile`), and
   * `{ findings: true }` lists the matches. Give a reducer after it to fold
   * the per-file counts: `forEachFile(selector, astGrep(rules), reducer, initial)`.
   *
   * @example
   * ```ts
   * import { forEachFile, step } from "codemod/workflow";
   * import { astGrep } from "codemod/ast-grep";
   * import rules from "./rules/config.yml";
   *
   * await step(forEachFile(astGrep(rules)));
   * await step(forEachFile("src/**\/*.js", astGrep({
   *   id: "no-var",
   *   language: "javascript",
   *   rule: { pattern: "var $A = $B" },
   *   fix: "let $A = $B;",
   * })));
   * ```
   */
  export function astGrep(
    rules: import("codemod:workflow").AstGrepRules,
    options: import("codemod:workflow").AstGrepOptions & { findings: true; byFile: true },
  ): import("codemod:workflow").AstGrepHandler<true, true>;
  export function astGrep(
    rules: import("codemod:workflow").AstGrepRules,
    options: import("codemod:workflow").AstGrepOptions & { findings: true; byFile?: false },
  ): import("codemod:workflow").AstGrepHandler<true, false>;
  export function astGrep(
    rules: import("codemod:workflow").AstGrepRules,
    options: import("codemod:workflow").AstGrepOptions & { findings?: false; byFile: true },
  ): import("codemod:workflow").AstGrepHandler<false, true>;
  export function astGrep(
    rules: import("codemod:workflow").AstGrepRules,
    options?: import("codemod:workflow").AstGrepOptions & { findings?: false; byFile?: false },
  ): import("codemod:workflow").AstGrepHandler<false, false>;
  export function astGrep(
    rules: import("codemod:workflow").AstGrepRules,
    options: import("codemod:workflow").AstGrepOptions,
  ): import("codemod:workflow").AstGrepHandler;

  export function parseAsync<M extends TypesMap = TypesMap>(
    lang: string,
    src: string,
  ): Promise<SgRoot<M>>;
  export function parseAsync<M extends TypesMap = TypesMap>(
    source: ParseSource | string,
    options?: ParseOptions,
  ): Promise<SgRoot<M>>;

  export type TransformOptions<T extends TypesMap> = {
    params: Record<string, string>;
    matches?: SgNode<T>[];
    language: string;
    matrixValues?: Record<string, any>;
    dryRun?: boolean;
    targetDir: string;
  };

  /**
   * @deprecated Use `Codemod` type instead. The name `Transform` is misleading as it implies the function must return a transformed string, but in fact it can also return null for detection purposes.
   */
  export type Transform<T extends TypesMap> = Codemod<T>;

  /**
   * Any JSON a transform reports about its file. Run from a workflow, a
   * `forEachFile` callback returns it, and the step lists it in `outputs`
   * (or folds it with the step's reducer). Explicit `null` is reported;
   * missing or `undefined` data is omitted.
   *
   * @example
   * ```ts
   * return { edit: null, data: { props: props.map((p) => p.text()) } };
   * ```
   */
  export type TransformData =
    | string
    | number
    | boolean
    | null
    | readonly TransformData[]
    | { readonly [key: string]: TransformData };

  /** The new text (`edit`, or `null` for no change), and data to report. */
  export type TransformResult = { edit?: string | null; data?: TransformData };

  export type Codemod<T extends TypesMap> = (
    root: SgRoot<T>,
    options: TransformOptions<T>,
  ) => Promise<string | null | TransformResult>;

  export type GetSelectorOptions<_T extends TypesMap> = {
    params: Record<string, string>;
  };

  export type GetSelector<T extends TypesMap> = ({
    params,
  }: GetSelectorOptions<T>) => RuleConfig<T>;

  // `jssgTransform` (codemod 1.x) is declared by `codemod/compat` only
  // (types/compat.d.ts): 2.0 workflows do not have it.
}
