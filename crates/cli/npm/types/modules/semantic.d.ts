/**
 * Semantic analysis over the target: what a name refers to, where a value
 * flows, who calls a function, what changes a variable. Every answer is a
 * "may" answer: see https://docs.codemod.com/community/jssg/dataflow.
 *
 * ```ts
 * import { parse } from "codemod/ast-grep";
 * import { symbols, mutations } from "codemod/semantic";
 * ```
 *
 * The analyses need the codemod CLI's semantic provider: on the Node.js host
 * (`codemod/host`, `codemod/testing` without `{ host: "quickjs" }`) and in
 * the WebAssembly build each throws when called. Importing `types` turns
 * the TypeScript checker on for the step.
 *
 * @experimental
 */
declare module "codemod:semantic" {
  import type { Rule, SgNode, SgRoot, TypesMap } from "codemod:ast-grep";

  /** A language an analysis covers. @experimental */
  export type AnalysisLanguage = "typescript" | "tsx" | "javascript" | "jsx" | "python" | "rust";

  /** One edge of a lookup: the node it reaches, and what the lookup knows about the hop. @experimental */
  export type Edge<To = SgNode, Meta = {}> = { node: To } & Meta;

  /**
   * A node's key, `node.key()`. Across steps, a node is its key: anywhere an
   * analysis takes a node, its key works too.
   *
   * @experimental
   */
  export type NodeKey = string;

  /** A lookup row in JSON: `[from, to, meta]` for edges, `[node, edge | null]` for a crawl. @experimental */
  export type LookupRow = ReadonlyArray<NodeKey | { readonly [field: string]: unknown } | null>;

  /**
   * A lookup as a step's result, nodes as keys: `lookup` holds
   * `[from, to, meta]` edges and `nodeFields` names the meta fields that
   * held nodes. `lookup(json)` in a later step makes it a lookup again.
   *
   * @experimental
   */
  export interface LookupJSON {
    readonly lookup: ReadonlyArray<LookupRow>;
    readonly nodeFields: ReadonlyArray<string>;
  }

  /** A crawl's result as a step's result: `[node, edge | null]` rows. @experimental */
  export interface ReachedJSON {
    readonly reached: ReadonlyArray<LookupRow>;
    readonly nodeFields: ReadonlyArray<string>;
  }

  /**
   * A read-only map from a node to the edges that leave it. Nodes match by
   * syntax node (`node.key()`), not by object, so a node from another query,
   * or its key, finds its edges. `get(node)` is `undefined` when no edge
   * leaves it.
   *
   * Built-in lookups (`callGraph`, `dataflow`, `symbols`) are answered node
   * by node and can't be listed: `size`, `keys()` and iteration throw.
   * Lookups from `lookup()` and `join()` list their edges, as a Map does,
   * and can be a step's result (`toJSON()`).
   *
   * @experimental
   */
  export interface Lookup<From = SgNode, To = SgNode, Meta = {}> extends ReadonlyMap<
    From,
    ReadonlyArray<Edge<To, Meta>>
  > {
    get(node: From | NodeKey): ReadonlyArray<Edge<To, Meta>> | undefined;
    has(node: From | NodeKey): boolean;
    toJSON(): LookupJSON;
    readonly [Symbol.toStringTag]: "Lookup";
  }

  /** Where a call is: the call expression. @experimental */
  export interface SiteMeta {
    site: SgNode;
  }

  /** `callGraph(lang)`: who calls a function, and whom it calls (resolved calls only). @experimental */
  export function callGraph(language: AnalysisLanguage): {
    callers: Lookup<SgNode, SgNode, SiteMeta & { via: CallEdgeKind }>;
    callees: Lookup<SgNode, SgNode, SiteMeta & { via: CallEdgeKind }>;
  };

  /**
   * One hop of a value: what kind of node, and how it got there.
   * `name` is set for parameters, variables, imports, references, globals
   * and calls (a call's name is the callee text, `"db.query"`); `index` is a
   * parameter's position, or the argument's for `via: "argument"`.
   * `boundary` (sources only): the value comes from outside the analyzed
   * code (a parameter, an import, a global, `this`, a call result), so the
   * trail ends here. "Unknown", not "safe".
   * `stop` (uses only): an argument the called function neither returns nor
   * keeps, so the call's result doesn't carry the value; `crawl` keeps the
   * edge and goes no further.
   * `crossing` (`calls` and `returns` only): `"into"` a called function, or
   * `"out"` of a function to its callers.
   * `statement` (`via: "return"`, `"assign"`, `"store"`): the statement that
   * returns or assigns the value, when it is written in one: the `return`
   * statement (one of several), the assignment (`x = v`, `x += v`,
   * `o.p = v`, `const x = v`). `node` stays what it was: the function for a
   * return, the name for a variable. A variable assigned in several places
   * is one `variable` edge (no `statement`); the values assigned to it are
   * its own `sources`, one `assign` edge each, each with its assignment.
   *
   * @experimental
   */
  export interface FlowMeta {
    kind: FlowNodeKind;
    via: FlowEdgeKind;
    name: string | null;
    index: number | null;
    boundary: boolean;
    stop?: true;
    crossing?: "into" | "out";
    statement?: SgNode;
  }

  /** Options for `dataflow(lang, options)`. @experimental */
  export interface DataflowOptions {
    /**
     * Which calls a value goes through, from an argument or the receiver to
     * the call's result:
     * - `true` (default): every call a function summary does not rule out;
     *   a call nothing is known about carries everything it is given.
     * - `"values"`: only calls that pass the value on: string methods and
     *   formatting (`.lower()`, `.strip()`, `", ".join(x)`, `"{}".format(x)`,
     *   `.toLowerCase()`, `.trim()`), `str()` / `String()` / `repr()`,
     *   container builders (`list()`, `dict()`, `Array.from`, `Object.assign`),
     *   reads out of a container (`d.get(k, default)`, `m.get(k)`), and
     *   workspace functions whose summary says the parameter comes back out
     *   (`def clean(x): return x.strip()`). Not constructors (`new X(…)`,
     *   `CustomerProfile(…)`) and not calls nothing is known about
     *   (`Order.objects.create(…)`): those are reported, with `stop`, and
     *   not walked past. A value added to a container by a method that
     *   changes it (`items.append(x)`, `arr.push(x)`) goes on to the
     *   container (`via: "mutate"`).
     * - `false`: no call; a call the value reaches is reported with `stop`.
     */
    throughCalls?: boolean | "values";
  }

  /**
   * `dataflow(lang)`: where a value comes from one hop back, and where it goes
   * one hop on. `sources` and `uses` stay in the function, except for
   * `via: "field"` hops between a property's stores and its reads in other
   * functions; `calls` (with `uses`) and `returns` (with `sources`) are the
   * hops across calls:
   *
   * ```ts
   * const { uses, calls } = dataflow("typescript");
   * // Into the functions the value is passed to, and back only to the call
   * // it went in by.
   * const reached = await crawl([uses, calls], node);
   * ```
   *
   * `{ throughCalls }` picks the calls a value goes through, from an argument
   * or the receiver to the call's result (see {@link DataflowOptions}).
   *
   * @experimental
   */
  export function dataflow(
    language: AnalysisLanguage,
    options?: DataflowOptions,
  ): {
    sources: Lookup<SgNode, SgNode, FlowMeta>;
    uses: Lookup<SgNode, SgNode, FlowMeta>;
    calls: Lookup<SgNode, SgNode, FlowMeta>;
    returns: Lookup<SgNode, SgNode, FlowMeta>;
  };

  /**
   * How a file names a module:
   * - 'import': `import … from "m"`, `import "m"`; Python `import m`, `from m import x`
   * - 'export': `export … from "m"`, `export * from "m"`
   * - 'require': `require("m")`
   * - 'dynamic': `import("m")`; Python `importlib.import_module("m")`, `__import__("m")`
   * - 'mock': `jest.mock("m")`, `vi.mock("m")`, ...; Python `mock.patch("m.x")`, `monkeypatch.setattr("m.x", …)`
   * - 'type': `import("m")` in a type (`type T = import("m").Foo`, `typeof import("m")`): type-only
   *
   * @experimental
   */
  export type ModuleRefKind = "import" | "export" | "require" | "dynamic" | "mock" | "type";

  /** Where a module is named (`site`: the statement or call), how, and with what specifier. @experimental */
  export interface ModuleMeta extends SiteMeta {
    kind: ModuleRefKind;
    specifier: string;
  }

  /** Options for `symbols(lang, options)`. @experimental */
  export interface SymbolsOptions {
    /**
     * A directory of the target, relative to it: the lookups answer only
     * for nodes in files under it. The analysis still sees the whole
     * target, so a definition outside `root` is found, then left out.
     */
    root?: string;
  }

  /**
   * `symbols(lang)`: an identifier's definition and a name's references
   * across the target, and module resolution.
   *
   * `imports` and `importers` are keyed by a file's root node
   * (`parse(file).root()`) and land on root nodes: the workspace modules a
   * file imports (installed packages left out), and the files that import
   * it, statically, dynamically or in test mocks. Crawl `importers` for
   * every file that depends on a module, directly or not. A module no
   * analysis covers (a CSS module, JSON) has no `imports`, and its
   * `importers` are the code files that import it. An import of one is an
   * edge like any other, landing on its root, so a crawl reaches it and
   * walks on.
   *
   * `{ root }` narrows the answers to files under a directory of the target.
   *
   * @experimental
   */
  export function symbols(
    language: AnalysisLanguage,
    options?: SymbolsOptions,
  ): {
    /**
     * The declaration a name means, through imports (to the import binding
     * when the module does not resolve). JS/TS follow any chain of
     * re-exports (`export *`, `export { a as b } from`, default re-exports),
     * `import { x as y }`, `const y = x`, and module namespaces (`x` in
     * `ns.x`, `ns["x"]`, `ns.sub.x` through `import * as` / `export * as`).
     * A name two `export *` forward differently, or a re-export cycle, stays
     * on the import binding. One edge: `node` is the
     * declaration (the name, the declarator or the whole `export default`
     * statement), `nameNode` its name, `exportName` how its module exports it.
     * On the property of a call's result (`knex(t).whereRaw`,
     * `new Model(d).save`), the member of what the call returns or builds,
     * when there is exactly one. On `this.x` in a class body, or `s.x` where
     * `s` holds a `new Svc()` or is declared `Svc`, the class member (or the
     * inherited one it means). TypeScript declared types go on through
     * members: `this.repo.find` (`repo: Repo` a field, parameter property or
     * getter), `Svc | null` and optional `s?: Svc`, a `type S = Svc` alias,
     * `box.v` of `box: Box<Svc>` (`class Box<T> { v: T }`), `xs[0]` and
     * `for (const s of xs)` with `xs: Svc[]`, a subclass of `Box<Svc>`
     * (`class SvcBox extends Box<Svc>`, also through `A<T> extends B<T>`),
     * `Readonly`/`Partial`/`Required`/`NonNullable<Svc>` and a `Pick` or
     * `Omit` that keeps the member, the result of a call
     * (`this.getSvc().run`, `makeSvc().run`, `Svc.create().run`) whose
     * function declares `Svc` or returns a `Svc` from every `return`, a
     * `static get` typed `Svc`, and `await` of a `Promise<Svc>`
     * (`(await loadSvc()).run`). An interface receiver (`s: ISvc`) lands on
     * the interface's member. A union of two classes, returns of two
     * classes, `any` or a type parameter with no argument gives none.
     * Python members come from ty; where it has none, the same declared
     * types are followed (`self.repo.find`, a typed `@property`,
     * `Optional[Svc]`, `typing.cast`, `Box[Svc]`, a classmethod returning
     * `cls()` or `Self`, `await` of an `async def -> Svc`), and a
     * well-known ORM call's model (`db.session.scalar(select(M))`). A
     * `Protocol` or `ABC` with one concrete subclass is read like an
     * interface with one implementation.
     *
     * @example
     * ```ts
     * // <Modal /> → export default function Modal() in ./modal.tsx
     * const def = symbols("typescript").definition.get(tag)?.[0];
     * def?.exportName; // "default"
     * def?.nameNode?.text(); // "Modal"
     * def?.node.getRoot().filename(); // ".../modal.tsx"
     * ```
     */
    definition: Lookup<
      SgNode,
      SgNode,
      { nameNode: SgNode | null; kind: DefinitionKind; exportName: string | null }
    >;
    /**
     * Every use of the name, one edge per reference, across files in
     * workspace scope, through re-exports, `import { x as y }` and module
     * namespaces (the uses of a `const y = x` alias are its own). At a use (`add` in `add(1, 2)`), the uses of the
     * declaration it names. On a class member (field, method, accessor or
     * constructor parameter property), its `this.x` uses in the class and
     * its subclasses and `s.x` where `s` is known to be an instance,
     * including through the declared types `definition` follows. An
     * interface member and the member of the one class that implements the
     * interface answer for each other (each other's uses, and the other
     * declaration); with several implementations each keeps its own.
     * Python: ty's references, plus the uses ty leaves unresolved whose
     * receiver is one class by those declared types; a `Protocol` or `ABC`
     * member and its one concrete subclass's answer for each other.
     */
    references: Lookup<SgNode, SgNode>;
    /**
     * The file `specifier` resolves to from `file`, or null. Follows
     * tsconfig/jsconfig `paths` (with `extends`), package `exports`, and
     * index files. For Python, relative imports and absolute ones from the
     * workspace root, `src/`, the importing package's root and pytest's
     * `pythonpath`.
     *
     * @throws when semantic analysis is off for the step, or `file` has no path.
     * @example
     * ```ts
     * symbols("typescript").resolveModule(file, "@/components"); // "/repo/src/components/index.ts"
     * ```
     */
    resolveModule(file: ModuleFile, specifier: string): string | null;
    /**
     * A specifier `file` can import `target` with, checked by resolving it;
     * null when none reaches it. Across workspace packages, only what the
     * target's package makes public (its `exports`, or its entry).
     *
     * @throws as `resolveModule()` does, and on an unknown option.
     * @example
     * ```ts
     * const { specifierFor } = symbols("typescript");
     * specifierFor(file, modal.root, { like: "@/components" }); // "@/components/modal"
     * specifierFor(file, modal.root, { like: "../components" }); // "../components/modal"
     * ```
     */
    specifierFor(file: ModuleFile, target: ModuleFile, options?: SpecifierOptions): string | null;
    imports: Lookup<SgNode, SgNode, ModuleMeta>;
    importers: Lookup<SgNode, SgNode, ModuleMeta>;
  };

  /**
   * A file for `symbols(lang).resolveModule` and `.specifierFor`: an
   * absolute path or one relative to the target, a workflow file
   * (`{ path }`), an SgRoot, or a node in one.
   *
   * @experimental
   */
  export type ModuleFile = string | { readonly path: string } | SgRoot | SgNode;

  /**
   * `types(lang)`: an expression's type, or `undefined`: from the
   * TypeScript 7 checker for JavaScript and TypeScript, from ty (Ruff's
   * checker) for Python. Importing `types` turns them on for the step, and
   * `callGraph(lang)` then also resolves method calls by the receiver's type.
   *
   * A type with a part the checker could not work out (`Unknown`, `Any` or
   * `any`, as in `Unknown & ~None` or `Record<string, any>`) is no type:
   * `get` gives `undefined`, so it rules nothing in or out.
   * `typeOf.get(node, { partial: true })` gives it as the checker wrote it.
   *
   * Python: where ty has no type (the library is not installed, a stub says
   * `Any`), the type is worked out from the code: what a workspace function
   * returns, the element of an annotated list a loop walks, and well-known
   * SQLAlchemy and Django ORM calls whose model class is in the call
   * (`session.scalar(select(M))` is `"M"`, `M.objects.filter()` is
   * `"QuerySet[M]"`). These are inferred, not checked; the string does not
   * say which.
   *
   * @experimental
   */
  export function types(language: AnalysisLanguage): {
    typeOf: TypeOfLookup;
  };

  /** `types(lang).typeOf`. @experimental */
  export interface TypeOfLookup extends ReadonlyMap<SgNode, string> {
    get(node: SgNode | NodeKey, options?: { partial?: boolean }): string | undefined;
  }

  /** Why a function is an entry point. @experimental */
  export interface EntryPoint {
    /** `"export"` for the package's public API, else the declaring rule's `kind`. */
    kind: string;
    /** What reaches it: `"@acme/ui#Button"`, `"GET app/api/users/[id]/route.ts"`. */
    label: string;
  }

  /** `entryPoints(lang)` as a step's result: `[function, reasons]` rows. @experimental */
  export interface EntryPointsJSON {
    readonly entryPoints: ReadonlyArray<readonly [NodeKey, ReadonlyArray<EntryPoint>]>;
  }

  /**
   * Every function in the workspace something outside its code calls, mapped
   * to why. Pass it as `crawl()`'s start to walk from all of them.
   *
   * @experimental
   */
  export interface EntryPoints extends ReadonlyMap<SgNode, ReadonlyArray<EntryPoint>> {
    get(fn: SgNode | NodeKey): ReadonlyArray<EntryPoint> | undefined;
    has(fn: SgNode | NodeKey): boolean;
    toJSON(): EntryPointsJSON;
  }

  /**
   * Functions matching this rule are entry points of its `kind`. A rule
   * names `exports`, `decorators` or both (a function must match both).
   *
   * ```ts
   * { files: "app/**&#47;route.ts", exports: ["GET", "POST"], kind: "http" }
   * { decorators: ["*.route", "shared_task"], kind: "handler" }
   * ```
   *
   * @experimental
   */
  export interface EntryPointRule {
    /**
     * A glob over the path relative to the workspace root. `**` crosses
     * directories; brackets are literal (`[id]`). Absent: any file.
     */
    files?: string;
    /** Export names (`"default"` for the default export). */
    exports?: string[];
    /** Decorator names without arguments; `*` matches any run of characters. */
    decorators?: string[];
    kind: string;
  }

  /** Options for `entryPoints(lang, options)`. @experimental */
  export interface EntryPointsOptions {
    /**
     * Functions that count as entry points besides the package's exports.
     * Every call in one step passes the same rules (or none after the
     * first); other rules throw.
     */
    rules?: readonly EntryPointRule[];
  }

  /**
   * `entryPoints(lang)`: every function in the workspace something outside
   * its code calls, and why: its package exports it (`kind: "export"`), or
   * one of `rules` declares it (the rule's `kind`).
   *
   * @example
   * ```ts
   * const outside = entryPoints("typescript");
   * outside.get(button); // [{ kind: "export", label: "@acme/ui#Button" }]
   * const live = await crawl(callGraph("typescript").callees, outside);
   *
   * const routes = entryPoints("typescript", {
   *   rules: [{ files: "app/**&#47;route.ts", exports: ["GET", "POST"], kind: "http" }],
   * });
   * ```
   *
   * @experimental
   */
  export function entryPoints(
    language: AnalysisLanguage,
    options?: EntryPointsOptions,
  ): EntryPoints;

  /**
   * A lookup from `[from, to, meta?]` edges. Both ends are nodes or their
   * keys (a key resolves against this step's files); the error names the
   * edge that is neither. Built once, read-only.
   *
   * @example
   * ```ts
   * const renders = lookup(pages.map((page) => [page, page.find("<$C $$$/>")!, { via: "jsx" }]));
   * ```
   *
   * @experimental
   */
  export function lookup<Meta extends object = {}>(
    edges: Iterable<
      | readonly [SgNode | NodeKey, SgNode | NodeKey]
      | readonly [SgNode | NodeKey, SgNode | NodeKey, Meta]
    >,
  ): Lookup<SgNode, SgNode, Meta>;
  /**
   * A lookup an earlier step returned, made a lookup again: its keys name
   * nodes in this step's files, and fail if the file changed since.
   *
   * @example
   * ```ts
   * const routes = await step(() => join({ ... }));
   * await step(async () => crawl([lookup(routes), callees], start));
   * ```
   *
   * @experimental
   */
  export function lookup<Meta extends object = any>(json: LookupJSON): Lookup<SgNode, SgNode, Meta>;
  /** A crawl's result an earlier step returned, made one again. @experimental */
  export function lookup<Meta extends object = any>(json: ReachedJSON): ReachedMap<Meta>;
  /** `entryPoints(lang)` an earlier step returned, as entry points again. @experimental */
  export function lookup(json: EntryPointsJSON): EntryPoints;

  /** One side of a `join`. @experimental */
  export interface JoinSide<M extends TypesMap = TypesMap> {
    /** A pattern, or a rule as `findAll()` takes. */
    find: string | { rule: Rule<M> };
    /** The metavariable whose captured text joins the two sides, like "$NAME". */
    on: string;
    /** Which node the edge holds: the match (default), or the function around it. */
    anchor?: "match" | "function";
  }

  /**
   * A lookup from two patterns matched across the workspace: an edge from
   * each `from` match to each `to` match whose `on` metavariables captured
   * the same thing. Built in Rust, in one pass. Each edge has `site` (the
   * `from` match), `name` (the captured text) and `meta`.
   *
   * By default, two captures that both resolve (an imported function, a
   * variable) join when they resolve to the same declaration; when either
   * doesn't (a string, a property without types), when their text is equal.
   * So results get more precise with types on: a tRPC client's
   * `trpc.user.getUser` resolves only through the TypeScript 7 checker.
   * `by: "text"` compares text only; `by: symbols(lang).definition` (or any
   * lookup) resolves only, and drops what doesn't resolve. For text that
   * needs normalizing, build the edges with `lookup()`.
   *
   * @example
   * ```ts
   * // tRPC: a client call reaches the procedure it names.
   * const procedures = join({
   *   from: { find: "trpc.$R.$P.$M($$$)", anchor: "function", on: "$P" },
   *   to: { find: { rule: { pattern: { context: "({ $P: publicProcedure.$M($$$) })", selector: "pair" } } }, on: "$P" },
   *   meta: { via: "trpc" },
   * });
   * ```
   *
   * @experimental
   */
  export function join<Meta extends object = {}>(spec: {
    from: JoinSide;
    to: JoinSide;
    meta?: Meta;
    /** How captures are compared; see above. */
    by?: "text" | Lookup<SgNode, SgNode, any>;
    /** The language to match; the step's language when it has one. */
    language?: AnalysisLanguage;
  }): Lookup<SgNode, SgNode, SiteMeta & { name: string } & Meta>;

  /** How `crawl` reached a node: the edge, and the node it left from. @experimental */
  export type Reached<Meta = {}> = Edge<SgNode, Meta> & { from: SgNode };

  /** What `crawl` reached: each node, and the edge that reached it (null for a start). @experimental */
  export interface ReachedMap<Meta = {}> extends ReadonlyMap<SgNode, Reached<Meta> | null> {
    get(node: SgNode | NodeKey): Reached<Meta> | null | undefined;
    has(node: SgNode | NodeKey): boolean;
    toJSON(): ReachedJSON;
  }

  /**
   * Every node reached from `start` through the lookups' edges, breadth
   * first, each once. Maps each node to the edge that reached it first, and
   * each start node to `null`. Never walks past a node in `stopAt` (it is
   * still reached). Takes lookups only: make a Map into one with `lookup()`,
   * and a lookup an earlier step returned with `lookup(result)`. Start and
   * `stopAt` take nodes or their keys; a lookup, a crawl's result or
   * `entryPoints(lang)` as the start means its nodes.
   *
   * A crawl walks from at most 10,000 nodes; past that it throws, naming
   * the limit and the start it was crawling from, since a real trace stays
   * far below it. `maxSteps` raises the limit; `maxDepth` stops on purpose
   * at that many edges from the start, and returns what it reached.
   *
   * @experimental
   */
  export function crawl<Meta = {}>(
    lookups: Lookup<SgNode, SgNode, Meta> | ReadonlyArray<Lookup<SgNode, SgNode, any>>,
    start: SgNode | NodeKey | Iterable<SgNode | NodeKey> | ReadonlyMap<SgNode, unknown>,
    options?: CrawlOptions,
  ): Promise<ReachedMap<Meta>>;

  /** @experimental */
  export interface CrawlOptions {
    /** Nodes the crawl reaches but does not walk past. */
    stopAt?: Iterable<SgNode | NodeKey>;
    /** How many nodes the crawl may walk from before it throws (10,000 by default). */
    maxSteps?: number;
    /** How many edges from the start the crawl goes; it returns normally there. */
    maxDepth?: number;
  }

  // ---- Definitions and module resolution ----------------------------------

  /**
   * The kind of definition that was found.
   * - 'local': Definition is in the same file (local variable, function, class, etc.)
   * - 'import': Definition traced to an import statement but module couldn't be resolved
   * - 'external': Definition resolved to a different file in the workspace
   * @experimental
   */
  export type DefinitionKind = "local" | "import" | "external";

  /** @experimental */
  export interface SpecifierOptions {
    /**
     * The specifier being replaced: its style (relative or alias), alias
     * prefix and extension are kept when a specifier like it reaches the file.
     * Takes precedence over `prefer`.
     */
    like?: string;
    /** Which kind to choose when both reach the file. */
    prefer?: "relative" | "alias";
  }

  /** What `root.resolveExport()` finds: the declaration an export lands on. @experimental */
  export interface DefinitionResult<M extends TypesMap = TypesMap> {
    /**
     * The SgNode at the definition location. Depending on the declaration
     * this is the name, the whole declarator (`LIMIT: number = 10`) or the
     * whole `export default function ...` statement; use `nameNode` for the name.
     */
    node: SgNode<M>;
    /** The SgRoot for the file containing the definition */
    root: SgRoot<M>;
    /** The kind of definition (local, import, or external) */
    kind: DefinitionKind;
    /**
     * The declared name's identifier inside `node` (`format` in
     * `function format() {}`, `Modal` in `export default function Modal`).
     * Null for an anonymous declaration.
     */
    nameNode: SgNode<M> | null;
    /**
     * The name the declaration is exported under from its module:
     * `"default"` for a default export, `"formatValue"` for
     * `export { format as formatValue }`. Null when it is not exported.
     * A declaration exported under several names reports one of them.
     */
    exportName: string | null;
  }

  // ---- Data flow ----------------------------------------------------------

  /**
   * What a step of a data-flow answer is.
   * - 'variable': a local binding (`const`, `let`, `var`, function or class name)
   * - 'parameter': a function parameter; the value comes from the callers (boundary)
   * - 'import': an imported binding (boundary)
   * - 'reference': a read of a binding
   * - 'function' / 'class': a function, arrow function or class value
   * - 'call': a call or `new`; its result is a boundary
   * - 'member': a property read (`a.b`, `a[b]`) or a property write's target
   * - 'literal', 'object', 'array', 'jsx', 'expression': values built in place
   * - 'global': a name with no binding in the module (boundary)
   * - 'this': `this` (boundary)
   * - 'jsx-attribute': a JSX attribute
   *
   * @experimental
   */
  export type FlowNodeKind =
    | "variable"
    | "parameter"
    | "import"
    | "reference"
    | "function"
    | "class"
    | "call"
    | "member"
    | "literal"
    | "global"
    | "this"
    | "object"
    | "array"
    | "jsx"
    | "jsx-attribute"
    | "expression";

  /**
   * How a value gets from one step to the next.
   * - 'assign': initializer or assignment into a variable
   * - 'read': a variable read by a reference
   * - 'alias': the same value under another expression (`(x)`, `a ?? b`, `c ? a : b`)
   * - 'property' / 'element': part of the value (`x.p`, `const { p } = x`, `x[i]`)
   * - 'argument' / 'receiver': the value is passed to, or is the receiver of, a call
   * - 'derive': computed from the value (`x + 1`, a template literal, `await x`)
   * - 'capture': stored in a new object or array (`{ p: x }`, `[x]`)
   * - 'store': written to a property (`o.p = x`); forward answers stop here,
   *   unless the property is read in another function ('field')
   * - 'field': across functions, through one object's property: a read
   *   `o.p` and the stores into it elsewhere (`o.p = v`, a field initializer,
   *   an object literal's own property), when the receiver is known to be the
   *   same object: `this` in one class (and its subclasses), a receiver
   *   declared as the class (`x: Svc`, `this.repo` with `repo: Repo`, and
   *   the other declared types `symbols(lang).definition` follows), a
   *   module-level binding or object.
   *   Unknown receivers (an untyped parameter, `any`) and computed keys
   *   (`o[k]`) do not link
   * - 'jsx-attribute' / 'jsx-child': the value is passed to a JSX element
   * - 'return': the value is returned from the function; forward answers stop here
   * - 'parameter' (`calls` and `returns`): an argument and the callee's parameter
   * - 'mutate' (`throughCalls: "values"` only): added to a container by a
   *   method that changes it (`items.append(x)`, `arr.push(x)`, `m.set(k, x)`):
   *   forward, the value to the container's variable; backward, the variable
   *   to the values added to it
   *
   * @experimental
   */
  export type FlowEdgeKind =
    | "assign"
    | "read"
    | "alias"
    | "property"
    | "element"
    | "argument"
    | "receiver"
    | "derive"
    | "capture"
    | "store"
    | "jsx-attribute"
    | "jsx-child"
    | "return"
    | "parameter"
    | "field"
    | "mutate";

  // ---- Call graph ---------------------------------------------------------

  /**
   * Why the call graph has an edge.
   * - 'direct': `f()`
   * - 'method': `o.m()`, `this.m()`, `ns.f()`
   * - 'constructor': `new C()`
   * - 'callback': the function is passed to a call the analysis cannot see
   *   into (`items.map(f)`, `setTimeout(f)`) and is assumed to be called
   * - 'jsx': `<Component />`
   * - 'type': `x.m()` resolved by the type of `x` (TypeScript checker), when
   *   the values alone did not resolve it. For an interface member: the
   *   class members that implement it. Experimental.
   * - 'queue': the call queues the function to run later, not during the
   *   call: Celery's `task.delay(x)`, `task.apply_async(...)`, `task.s(x)`,
   *   `task.si(x)`, `task.signature(...)`; FastAPI / Starlette
   *   `background_tasks.add_task(fn, x)`; `setTimeout(fn)`, `setInterval`,
   *   `setImmediate`, `queueMicrotask`, `requestAnimationFrame`,
   *   `process.nextTick`. The arguments still flow into the function's
   *   parameters; the call's result is not what it returns. `crawl` follows
   *   these edges like any other: filter on `via` for "what runs during
   *   this call".
   *
   * @experimental
   */
  export type CallEdgeKind =
    | "direct"
    | "method"
    | "constructor"
    | "callback"
    | "jsx"
    | "type"
    | "queue";

  // ---- Mutations ----------------------------------------------------------

  /** @experimental */
  export interface MutationOptions<M extends TypesMap = TypesMap> {
    /**
     * Only mutations that can run after this node (same file). Uses text
     * order, plus "inside the same loop", plus every deferred mutation.
     */
    after?: SgNode<M>;
  }

  /**
   * How a variable, or the value it holds, is changed.
   * - 'reassign': `x = ...`
   * - 'update': `x++`, `x.p--`
   * - 'property-write': `x.p = ...`
   * - 'delete': `delete x.p`
   * - 'method-call': `x.m(...)`
   * - 'escape': `f(x)`, the callee may change it
   *
   * @experimental
   */
  export type MutationKind =
    | "reassign"
    | "update"
    | "property-write"
    | "delete"
    | "method-call"
    | "escape";

  /**
   * How sure the analysis is that a mutation happens.
   * - 'definite': a write in the syntax
   * - 'likely': a method known to mutate its receiver (`push`, `set`, ...)
   * - 'maybe': a call the analysis has no summary for
   *
   * @experimental
   */
  export type MutationConfidence = "definite" | "likely" | "maybe";

  /** One place that changes a variable or its value, found by `mutations()`. @experimental */
  export interface Mutation<M extends TypesMap = TypesMap> {
    /** The write, update, `delete`, or call (`alias.sort(byPrice)`). */
    node: SgNode<M>;
    root: SgRoot<M>;
    kind: MutationKind;
    confidence: MutationConfidence;
    /** The property or method name (`"sort"`, `"length"`); null for `reassign`, `escape` and `x++`. */
    name: string | null;
    /** In a nested function: runs whenever that function is called, not where it is written. */
    deferred: boolean;
    /** Made through another variable that holds the same value (`const alias = x; alias.sort()`). */
    viaAlias: boolean;
  }

  /**
   * Places that change the variable at this node, or the object it holds:
   * reassignments, `++`/`--`, property writes, `delete`, mutating method
   * calls, and calls it is passed to. Includes changes made through other
   * variables holding the same value (`viaAlias`) and inside nested
   * functions (`deferred`). Stays inside the node's file.
   *
   * Soundness:
   * - `confidence`: `"definite"` is a write in the syntax, `"likely"` a
   *   method known to mutate (`push`, `set`, ...), `"maybe"` a call the
   *   analysis has no summary for (it may or may not change the value).
   * - `after` uses text order plus "same loop", and counts every deferred
   *   mutation as "after": a closure can run at any time.
   *
   * @throws when the query cannot run, rather than answering `[]` (which
   *   would read as "nothing found"): semantic analysis is off for the step,
   *   the file is not JavaScript or TypeScript, the root was parsed from a
   *   string, the host is Node.js or WebAssembly, or an option is unknown;
   *   and (a TypeError naming the node's kind) when the node is not a
   *   variable or a use of one (for `a.b`, ask about `a`).
   *
   * @experimental
   * @example
   * ```ts
   * // Is `items` changed after the audit() call?
   * const changed = mutations(items, { after: auditCall })
   *   .some((m) => m.confidence !== "maybe");
   * ```
   */
  export function mutations<M extends TypesMap = TypesMap>(
    node: SgNode<M>,
    options?: MutationOptions<M>,
  ): Array<Mutation<M>>;

  /**
   * What export `name` (`"default"` for the default export) of `module`
   * lands on, following re-exports through barrels and `export *`. `root`
   * is the file the specifier is resolved from (an SgRoot, or a node in one).
   * `module` is a specifier, resolved from this root's file, or an
   * absolute path (from `symbols(lang).resolveModule()`).
   *
   * @throws when semantic analysis is off for the step, or this root was
   *   parsed from a string.
   * @returns The declaration (`node`, `nameNode`, `root`, `kind`, and
   *   `exportName`: how the declaring module exports it), or null when the
   *   module does not export the name or does not resolve.
   * @experimental
   * @example
   * ```ts
   * const modal = resolveExport(root, "@/components", "Modal");
   * modal?.root.filename(); // ".../components/modal.tsx"
   * modal?.exportName;      // "default"
   * ```
   */
  export function resolveExport<M extends TypesMap = TypesMap>(
    root: SgRoot<M> | SgNode<M>,
    module: string,
    name: string,
  ): DefinitionResult<M> | null;

  /**
   * Whether importing this module runs code: a call made at module top
   * level, an `import "./x"`
   * side-effect import, or a top-level write to an object member
   * (`registry.x = …`). Declarations alone are not effects. A "may" answer:
   * an unresolved call counts even if it is pure, and a side-effect import
   * counts without looking at the imported module.
   *
   * @throws as `resolveExport()` does.
   * @experimental
   * @example
   * ```ts
   * // Skipping a barrel also skips its side effects: keep it when it has some.
   * if (hasTopLevelEffects(barrel)) return null;
   * ```
   */
  export function hasTopLevelEffects(root: SgRoot | SgNode): boolean;

  /**
   * The specifiers another package can import this file with: its
   * package's name (when it is the package's entry) and the `exports`
   * subpaths that resolve to it. Empty when the file is not part of its
   * package's public API, or not in a named package. Each is checked by
   * resolving it; a file named by `main` / `module` / `types` / `source` in
   * a package without `exports` is public by declaration, even when the
   * name does not resolve (no install, no workspace config).
   *
   * @throws as `resolveExport()` does.
   * @experimental
   * @example
   * ```ts
   * // A barrel that is its package's entry point cannot be removed.
   * if (publicSpecifiers(barrel).length > 0) return null;
   * ```
   */
  export function publicSpecifiers(root: SgRoot | SgNode): string[];
}
