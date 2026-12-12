import type { SgNode } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";
import { FRAME_ATTRIBUTES } from "./frame-attributes.ts";

export type Node = SgNode<Python>;

/**
 * What an expression is known to hold. `pandas` is a DataFrame or a Series without
 * knowing which, `window` a groupby, rolling or resample object, `none` only None,
 * and `unknown` anything else, including values that may or may not be pandas objects.
 */
export type Kind = "none" | "DataFrame" | "Series" | "pandas" | "Index" | "window" | "unknown";

export const isFrameLike = (kind: Kind) =>
  kind === "DataFrame" || kind === "Series" || kind === "pandas";

export function join(a: Kind, b: Kind): Kind {
  if (a === b || b === "none") return a;
  if (a === "none") return b;
  if (isFrameLike(a) && isFrameLike(b)) return "pandas";
  return "unknown";
}

/** How the file refers to pandas and numpy. */
export interface PandasNames {
  /** Local names bound to the pandas module: `pd` for `import pandas as pd`, `pandas`. */
  modules: string[];
  /** Local name -> pandas name, for `from pandas import X [as Y]`. */
  names: Map<string, string>;
  /** The local name of numpy, if imported as a module. */
  numpy?: string;
  /** Top-level `import pandas ...` and `from pandas import ...` statements. */
  statements: Node[];
}

export function pandasNames(root: Node): PandasNames {
  const found: PandasNames = { modules: [], names: new Map(), statements: [] };
  for (const statement of root.findAll({ rule: { kind: "import_statement" } })) {
    for (const item of statement.children()) {
      const dotted = item.is("aliased_import") ? fieldOf(item, "name") : item;
      if (!dotted?.is("dotted_name")) continue;
      const module = dotted.text();
      const alias = item.is("aliased_import") ? fieldOf(item, "alias")?.text() : undefined;
      if (module === "pandas" || (!alias && module.startsWith("pandas."))) {
        if (!found.modules.includes(alias ?? "pandas")) found.modules.push(alias ?? "pandas");
        if (statement.parent()?.is("module")) found.statements.push(statement);
      }
      if (module === "numpy") found.numpy ??= alias ?? "numpy";
    }
  }
  for (const statement of root.findAll({ rule: { kind: "import_from_statement" } })) {
    if (fieldOf(statement, "module_name")?.text() !== "pandas") continue;
    if (statement.parent()?.is("module")) found.statements.push(statement);
    for (const name of fieldsOf(statement, "name")) {
      if (name.is("aliased_import")) {
        const imported = fieldOf(name, "name")?.text();
        const alias = fieldOf(name, "alias")?.text();
        if (imported && alias) found.names.set(alias, imported);
      } else found.names.set(name.text(), name.text());
    }
  }
  return found;
}

/** The pandas name an expression refers to: `DataFrame` for `pd.DataFrame` or an imported `DataFrame`. */
export function pandasRef(node: Node | null, names: PandasNames): string | undefined {
  if (!node) return undefined;
  if (node.is("identifier")) return names.names.get(node.text());
  if (node.is("attribute")) {
    const object = fieldOf(node, "object");
    if (object?.is("identifier") && names.modules.includes(object.text())) {
      return fieldOf(node, "attribute")?.text();
    }
  }
  return undefined;
}

const SCOPE_KINDS = new Set(["function_definition", "lambda"]);
const COMPREHENSIONS = new Set([
  "list_comprehension",
  "set_comprehension",
  "dictionary_comprehension",
  "generator_expression",
]);

const READERS = new Set([
  "read_csv",
  "read_table",
  "read_fwf",
  "read_excel",
  "read_json",
  "read_parquet",
  "read_feather",
  "read_orc",
  "read_spss",
  "read_clipboard",
  "read_gbq",
  "read_xml",
  "read_sql",
  "read_sql_query",
  "read_sql_table",
  "read_stata",
]);
const FRAME_FUNCTIONS = new Set([
  "merge",
  "merge_asof",
  "merge_ordered",
  "pivot",
  "pivot_table",
  "crosstab",
  "json_normalize",
  "get_dummies",
  "melt",
  "wide_to_long",
]);
const INDEX_FUNCTIONS = new Set([
  "Index",
  "DatetimeIndex",
  "RangeIndex",
  "MultiIndex",
  "CategoricalIndex",
  "PeriodIndex",
  "TimedeltaIndex",
  "IntervalIndex",
  "Int64Index",
  "UInt64Index",
  "Float64Index",
  "date_range",
  "bdate_range",
  "period_range",
  "timedelta_range",
  "interval_range",
]);

// Methods that return an object of the same kind as their receiver.
const SAME_KIND = new Set([
  "abs",
  "add_prefix",
  "add_suffix",
  "append",
  "asfreq",
  "astype",
  "backfill",
  "bfill",
  "clip",
  "combine_first",
  "convert_dtypes",
  "copy",
  "cummax",
  "cummin",
  "cumprod",
  "cumsum",
  "describe",
  "diff",
  "drop",
  "drop_duplicates",
  "droplevel",
  "dropna",
  "explode",
  "ffill",
  "fillna",
  "filter",
  "head",
  "infer_objects",
  "interpolate",
  "isin",
  "isna",
  "isnull",
  "mask",
  "mode",
  "nlargest",
  "notna",
  "notnull",
  "nsmallest",
  "pad",
  "pct_change",
  "rank",
  "reindex",
  "reindex_like",
  "rename",
  "rename_axis",
  "reorder_levels",
  "replace",
  "round",
  "sample",
  "set_axis",
  "shift",
  "sort_index",
  "sort_values",
  "swaplevel",
  "tail",
  "truncate",
  "tz_convert",
  "tz_localize",
  "where",
]);
const FRAME_METHODS = new Set([
  "assign",
  "corr",
  "cov",
  "join",
  "melt",
  "merge",
  "pivot",
  "pivot_table",
  "query",
  "select_dtypes",
  "set_index",
  "transpose",
]);
// DataFrame methods that reduce to a Series.
const REDUCTIONS = new Set([
  "all",
  "any",
  "count",
  "idxmax",
  "idxmin",
  "max",
  "mean",
  "median",
  "min",
  "nunique",
  "prod",
  "product",
  "sem",
  "std",
  "sum",
  "var",
]);
const WINDOWS = new Set(["groupby", "rolling", "expanding", "ewm", "resample"]);
const WINDOW_RESULTS = new Set([
  "agg",
  "aggregate",
  "apply",
  "count",
  "cumcount",
  "cumsum",
  "describe",
  "first",
  "get_group",
  "last",
  "max",
  "mean",
  "median",
  "min",
  "nth",
  "nunique",
  "ohlc",
  "prod",
  "quantile",
  "sem",
  "size",
  "std",
  "sum",
  "transform",
  "value_counts",
  "var",
]);

interface Binding {
  key: string;
  value?: Node;
  annotation?: Node;
  /** Bound by something whose value isn't followed: a loop, `with`, an import, unpacking. */
  opaque?: boolean;
  /** A `def`, whose calls return what its `return` statements return. */
  function?: Node;
}

export function fieldOf(node: Node | null | undefined, name: string): Node | null {
  return node ? (node.field(name as never) as Node | null) : null;
}

export function fieldsOf(node: Node | null | undefined, name: string): Node[] {
  return node ? (node.fieldChildren(name as never) as Node[]) : [];
}

const keyOf = (node: Node) => `${node.range().start.index}`;

export function kwarg(call: Node, name: string): Node | undefined {
  const argument = fieldOf(call, "arguments")
    ?.children()
    .find((a) => a.is("keyword_argument") && fieldOf(a, "name")?.text() === name);
  return fieldOf(argument, "value") ?? undefined;
}

/**
 * Works out which names hold DataFrames, Series and Index objects, from what each
 * name is assigned and how parameters and return values are annotated. A name is only
 * known when every assignment to it in its scope agrees.
 */
export class Kinds {
  private bindings: Binding[] = [];
  /** scope key -> names bound there. */
  private scopes = new Map<string, Map<string, Binding[]>>();
  /** scope key -> names declared `global` or `nonlocal` there. */
  private globals = new Map<string, Set<string>>();
  /** class key -> attribute -> bindings of `self.attribute`. */
  private attributes = new Map<string, Map<string, Binding[]>>();
  /** class key -> method name -> its `def`. */
  private methods = new Map<string, Map<string, Node>>();
  private table = new Map<string, Kind>();
  private resolved = new Map<string, string | null>();

  private root: Node;
  readonly names: PandasNames;

  constructor(root: Node, names: PandasNames) {
    this.root = root;
    this.names = names;
    this.collect(root, "mod");
    for (const fn of root.findAll({ rule: { kind: "function_definition" } })) {
      this.collect(fn, keyOf(fn));
    }
    this.solve();
  }

  /** What `node` is known to hold. */
  of(node: Node | null | undefined): Kind {
    if (!node) return "unknown";
    return this.evaluate(node);
  }

  /** The `def` an identifier refers to, if it names a function in this file. */
  functionFor(identifier: Node): Node | undefined {
    const binding = this.bindingsFor(identifier);
    if (binding?.length === 1) return binding[0]?.function;
    return undefined;
  }

  /** Whether a name can be used at `at` without clashing with a binding in the file. */
  /** True when no scope in the file binds the name, so it is the builtin. */
  isUnbound(name: string): boolean {
    for (const scope of this.scopes.values()) if (scope.has(name)) return false;
    return true;
  }

  isFree(name: string): boolean {
    for (const scope of this.scopes.values()) if (scope.has(name)) return false;
    return !this.root.findAll({ rule: { kind: "identifier" } }).some((identifier) => {
      if (identifier.text() !== name) return false;
      const parent = identifier.parent();
      if (parent?.is("attribute") && fieldOf(parent, "attribute")?.equals(identifier)) return false;
      if (parent?.is("keyword_argument") && fieldOf(parent, "name")?.equals(identifier))
        return false;
      return true;
    });
  }

  // ---- collection ----

  private add(scope: string, name: string, binding: Omit<Binding, "key">) {
    let names = this.scopes.get(scope);
    if (!names) this.scopes.set(scope, (names = new Map()));
    const full: Binding = { key: `${scope}:${name}`, ...binding };
    names.set(name, [...(names.get(name) ?? []), full]);
    this.bindings.push(full);
  }

  private collect(owner: Node, scope: string) {
    if (owner.is("function_definition")) {
      const params = fieldOf(owner, "parameters")?.children() ?? [];
      const method = this.classOf(owner);
      let first = true;
      for (const param of params) {
        if (!param.isNamed() || param.is("comment")) continue;
        if (param.is("list_splat_pattern") || param.is("dictionary_splat_pattern")) {
          const splat = param.children().find((c) => c.is("identifier"));
          if (splat) this.add(scope, splat.text(), { opaque: true });
          first = false;
          continue;
        }
        const name = param.is("identifier")
          ? param
          : param.is("typed_parameter")
            ? param.children().find((c) => c.is("identifier"))
            : fieldOf(param, "name");
        const isSelf = first && method && !this.isStatic(owner);
        first = false;
        if (!name?.is("identifier")) continue;
        if (isSelf) continue;
        const annotation = fieldOf(param, "type") as Node | null;
        this.add(scope, name.text(), annotation ? { annotation } : { opaque: true });
      }
      const ret = fieldOf(owner, "return_type");
      const retKey = `ret${scope}`;
      if (ret) this.bindings.push({ key: retKey, annotation: ret });
      else if (
        owner.findAll({ rule: { kind: "yield" } }).some((y) =>
          y
            .ancestors()
            .find((a) => a.is("function_definition"))
            ?.equals(owner),
        )
      ) {
        this.bindings.push({ key: retKey, opaque: true });
      }
    }
    const body = owner.is("module") ? owner : fieldOf(owner, "body");
    if (body) this.walk(body as Node, scope, owner);
  }

  private walk(node: Node, scope: string, owner: Node) {
    for (const child of node.children()) {
      if (child.is("function_definition")) {
        this.add(scope, fieldOf(child, "name")?.text() ?? "", { function: child });
        const cls = this.classOf(child);
        if (cls) {
          let methods = this.methods.get(keyOf(cls));
          if (!methods) this.methods.set(keyOf(cls), (methods = new Map()));
          methods.set(fieldOf(child, "name")?.text() ?? "", child);
        }
        // Decorators and defaults belong to this scope; the body is collected on its own.
        continue;
      }
      if (child.is("class_definition")) {
        this.add(scope, fieldOf(child, "name")?.text() ?? "", { opaque: true });
        // The class body is its own scope; only its methods' bodies are collected.
        this.walkClass(child);
        continue;
      }
      if (child.is("lambda") || COMPREHENSIONS.has(child.kind())) continue;
      this.bind(child, scope, owner);
      this.walk(child, scope, owner);
    }
  }

  private walkClass(cls: Node) {
    const body = fieldOf(cls, "body");
    if (!body) return;
    for (const statement of body.children()) {
      const assignment = statement.is("expression_statement") ? statement.child(0) : null;
      if (assignment?.is("assignment")) {
        const left = fieldOf(assignment, "left");
        if (left?.is("identifier")) this.addAttribute(cls, left.text(), assignment);
      }
      const def = statement.is("decorated_definition")
        ? fieldOf(statement, "definition")
        : statement;
      if (def?.is("function_definition")) {
        let methods = this.methods.get(keyOf(cls));
        if (!methods) this.methods.set(keyOf(cls), (methods = new Map()));
        methods.set(fieldOf(def, "name")?.text() ?? "", def);
      }
    }
  }

  private addAttribute(cls: Node, name: string, assignment: Node) {
    let attributes = this.attributes.get(keyOf(cls));
    if (!attributes) this.attributes.set(keyOf(cls), (attributes = new Map()));
    const type = fieldOf(assignment, "type");
    const right = valueOf(assignment);
    const binding: Binding = {
      key: `cls${keyOf(cls)}.${name}`,
      ...(type ? { annotation: type } : right ? { value: right } : { opaque: true }),
    };
    attributes.set(name, [...(attributes.get(name) ?? []), binding]);
    this.bindings.push(binding);
  }

  private bind(node: Node, scope: string, owner: Node) {
    if (node.is("assignment")) {
      const left = fieldOf(node, "left");
      const type = fieldOf(node, "type");
      const right = valueOf(node);
      if (left?.is("identifier")) {
        this.add(
          scope,
          left.text(),
          type ? { annotation: type } : right ? { value: right } : { opaque: true },
        );
      } else if (left?.is("attribute")) {
        const self = this.selfName(owner);
        const object = fieldOf(left, "object");
        const cls = owner.is("function_definition") ? this.classOf(owner) : undefined;
        if (cls && self && object?.is("identifier") && object.text() === self) {
          this.addAttribute(cls, fieldOf(left, "attribute")?.text() ?? "", node);
        }
      } else if (left) {
        for (const id of left.findAll({ rule: { kind: "identifier" } })) {
          if (!id.inside({ rule: { any: [{ kind: "subscript" }, { kind: "attribute" }] } })) {
            this.add(scope, id.text(), { opaque: true });
          }
        }
      }
      return;
    }
    if (node.is("named_expression")) {
      const name = fieldOf(node, "name");
      if (name) this.add(scope, name.text(), { value: fieldOf(node, "value") ?? undefined });
      return;
    }
    if (node.is("for_statement")) {
      for (const id of fieldOf(node, "left")?.findAll({ rule: { kind: "identifier" } }) ?? []) {
        this.add(scope, id.text(), { opaque: true });
      }
      return;
    }
    if (node.is("as_pattern_target") || node.is("as_pattern")) {
      const target = node.is("as_pattern") ? fieldOf(node, "alias") : node;
      for (const id of target?.findAll({ rule: { kind: "identifier" } }) ?? []) {
        this.add(scope, id.text(), { opaque: true });
      }
      return;
    }
    if (node.is("import_statement") || node.is("import_from_statement")) {
      const items = node.is("import_statement")
        ? node.children().filter((c) => c.is("dotted_name") || c.is("aliased_import"))
        : fieldsOf(node, "name");
      for (const item of items) {
        const local = item.is("aliased_import")
          ? fieldOf(item, "alias")?.text()
          : item.text().split(".")[0];
        if (local) this.add(scope, local, { opaque: true });
      }
      return;
    }
    if (node.is("global_statement") || node.is("nonlocal_statement")) {
      let names = this.globals.get(scope);
      if (!names) this.globals.set(scope, (names = new Set()));
      for (const id of node.findAll({ rule: { kind: "identifier" } })) names.add(id.text());
      return;
    }
    if (node.is("return_statement") && owner.is("function_definition")) {
      if (fieldOf(owner, "return_type")) return;
      const value = node.children().find((c) => c.isNamed() && !c.is("comment"));
      this.bindings.push(value ? { key: `ret${scope}`, value } : { key: `ret${scope}` });
    }
  }

  private classOf(fn: Node): Node | undefined {
    let parent = fn.parent();
    if (parent?.is("decorated_definition")) parent = parent.parent();
    const cls = parent?.parent();
    return parent?.is("block") && cls?.is("class_definition") ? cls : undefined;
  }

  private isStatic(fn: Node): boolean {
    const decorated = fn.parent();
    return (
      !!decorated?.is("decorated_definition") &&
      decorated.children().some((d) => d.is("decorator") && /staticmethod/.test(d.text()))
    );
  }

  /** The name of a method's `self` parameter. */
  private selfName(fn: Node): string | undefined {
    if (!fn.is("function_definition") || !this.classOf(fn) || this.isStatic(fn)) return undefined;
    const first = fieldOf(fn, "parameters")
      ?.children()
      .find((p) => p.isNamed() && !p.is("comment"));
    if (first?.is("identifier")) return first.text();
    if (first?.is("typed_parameter")) return first.child(0)?.text();
    return undefined;
  }

  // ---- solving ----

  private solve() {
    // Start every bound name at "none" so that `df = df.append(x)` doesn't make `df` unknown
    // before its other assignments are seen; names bound nowhere stay unknown.
    for (const binding of this.bindings) this.table.set(binding.key, "none");
    for (let round = 0; round < 20; round++) {
      const next = new Map<string, Kind>();
      for (const binding of this.bindings) {
        const kind = binding.function
          ? "unknown"
          : binding.opaque
            ? "unknown"
            : binding.annotation
              ? this.annotation(binding.annotation)
              : binding.value
                ? this.evaluate(binding.value)
                : "none";
        next.set(binding.key, join(next.get(binding.key) ?? "none", kind));
      }
      const same =
        next.size === this.table.size && [...next].every(([k, v]) => this.table.get(k) === v);
      this.table = next;
      if (same) return;
    }
  }

  private bindingsFor(identifier: Node): Binding[] | undefined {
    const id = identifier.key();
    let scope = this.resolved.get(id);
    if (scope === undefined) {
      scope = this.resolve(identifier);
      this.resolved.set(id, scope);
    }
    if (scope === null) return undefined;
    return this.scopes.get(scope)?.get(identifier.text());
  }

  /** The scope key that binds `identifier`, or null for builtins, lambda and comprehension variables. */
  private resolve(identifier: Node): string | null {
    const name = identifier.text();
    for (const ancestor of identifier.ancestors()) {
      if (ancestor.is("lambda")) {
        const params = fieldOf(ancestor, "parameters");
        if (params?.findAll({ rule: { kind: "identifier" } }).some((p) => p.text() === name)) {
          return null;
        }
      }
      if (COMPREHENSIONS.has(ancestor.kind())) {
        const clauses = ancestor.children().filter((c) => c.is("for_in_clause"));
        if (
          clauses.some((c) =>
            fieldOf(c, "left")
              ?.findAll({ rule: { kind: "identifier" } })
              .some((p) => p.text() === name),
          )
        ) {
          return null;
        }
      }
      if (SCOPE_KINDS.has(ancestor.kind()) && ancestor.is("function_definition")) {
        const scope = keyOf(ancestor);
        if (this.globals.get(scope)?.has(name)) continue;
        if (this.scopes.get(scope)?.has(name)) return scope;
      }
    }
    return this.scopes.get("mod")?.has(name) ? "mod" : null;
  }

  private lookup(key: string): Kind {
    const kind = this.table.get(key);
    return kind === undefined ? "unknown" : kind;
  }

  /** The class whose method contains `node`, when `node` is that method's `self`. */
  private selfClass(identifier: Node): Node | undefined {
    const fn = identifier.ancestors().find((a) => a.is("function_definition") || a.is("lambda"));
    if (!fn?.is("function_definition")) return undefined;
    return this.selfName(fn) === identifier.text() ? this.classOf(fn) : undefined;
  }

  annotation(type: Node): Kind {
    const text = type.text().replace(/["'\s]/g, "");
    return this.typeText(text);
  }

  private typeText(text: string): Kind {
    const generic = /^(?:[\w.]+\.)?(Optional|Union)\[(.*)\]$/.exec(text);
    if (generic)
      return splitTop(generic[2] ?? "")
        .map((t) => this.typeText(t))
        .reduce(join);
    const union = splitTop(text, "|");
    if (union.length > 1) return union.map((t) => this.typeText(t)).reduce(join);
    if (text === "None") return "none";
    const dot = text.lastIndexOf(".");
    const name =
      dot === -1
        ? this.names.names.get(text)
        : this.names.modules.includes(text.slice(0, dot))
          ? text.slice(dot + 1)
          : undefined;
    if (name === "DataFrame" || name === "Series") return name;
    if (name === "Index") return "Index";
    return "unknown";
  }

  private evaluate(node: Node): Kind {
    switch (node.kind()) {
      case "none":
        return "none";
      case "parenthesized_expression": {
        const inner = node.children().find((c) => c.isNamed() && !c.is("comment"));
        return inner ? this.evaluate(inner) : "unknown";
      }
      case "conditional_expression": {
        const [a, , b] = node.children().filter((c) => c.isNamed() && !c.is("comment"));
        return join(this.of(a), this.of(b));
      }
      case "identifier": {
        const bindings = this.bindingsFor(node);
        if (!bindings?.length) return "unknown";
        if (bindings.some((b) => b.function)) return "unknown";
        return this.lookup(bindings[0]!.key);
      }
      case "attribute":
        return this.attribute(node);
      case "subscript":
        return this.subscript(node);
      case "call":
        return this.call(node);
      case "unary_operator":
        return this.elementwise([fieldOf(node, "argument")]);
      case "binary_operator":
        return this.elementwise([fieldOf(node, "left"), fieldOf(node, "right")]);
      case "comparison_operator": {
        if (
          /\b(in|is)\b/.test(
            node
              .children()
              .map((c) => (c.isNamed() ? "" : c.text()))
              .join(" "),
          )
        ) {
          return "unknown";
        }
        return this.elementwise(node.children().filter((c) => c.isNamed()));
      }
      default:
        return "unknown";
    }
  }

  /** Arithmetic and comparisons, which keep DataFrames and Series. */
  private elementwise(operands: Array<Node | null>): Kind {
    // "none" only appears while solving, for names not worked out yet.
    const kinds = operands.map((o) => this.of(o)).filter((k) => k !== "none");
    if (!kinds.length) return "none";
    if (kinds.includes("DataFrame")) return "DataFrame";
    if (kinds.some(isFrameLike)) return "pandas";
    return "unknown";
  }

  private attribute(node: Node): Kind {
    const object = fieldOf(node, "object");
    const name = fieldOf(node, "attribute")?.text() ?? "";
    if (object?.is("identifier")) {
      const cls = this.selfClass(object);
      if (cls) return this.lookup(`cls${keyOf(cls)}.${name}`);
    }
    const kind = this.of(object);
    if (kind === "none") return "none";
    if (!isFrameLike(kind)) return "unknown";
    if (name === "T") return kind;
    if (name === "index" || name === "columns") return "Index";
    if (kind === "DataFrame" && !FRAME_ATTRIBUTES.has(name)) return "pandas";
    return "unknown";
  }

  private subscript(node: Node): Kind {
    const value = fieldOf(node, "value");
    const keys = fieldsOf(node, "subscript");
    const first = keys[0];
    const sliceLike = (k: Node | undefined) =>
      !!k &&
      (k.is("slice") || k.is("list") || k.is("comparison_operator") || k.is("boolean_operator"));
    if (value?.is("attribute") && /^i?loc$/.test(fieldOf(value, "attribute")?.text() ?? "")) {
      const kind = this.of(fieldOf(value, "object"));
      if (kind === "none") return "none";
      if (kind === "DataFrame") {
        const isIloc = fieldOf(value, "attribute")?.text() === "iloc";
        const integer = (k: Node | undefined) =>
          !!k && (k.is("integer") || (k.is("unary_operator") && /^-\s*\d+$/.test(k.text())));
        if (isIloc && keys.length === 1 && integer(first)) return "Series";
        if (isIloc && keys.length === 1 && (first?.is("slice") || first?.is("list")))
          return "DataFrame";
        if (keys.length === 1) return "pandas";
        return keys.some(sliceLike) ? "pandas" : "unknown";
      }
      if (kind === "Series" && keys.length === 1 && sliceLike(first)) return "Series";
      return "unknown";
    }
    const kind = this.of(value);
    if (kind === "window" || kind === "none") return kind;
    if (keys.length !== 1 || !first) return "unknown";
    if (kind === "DataFrame") return first.is("list") || first.is("slice") ? "DataFrame" : "pandas";
    if (kind === "Series") return sliceLike(first) ? "Series" : "unknown";
    if (kind === "pandas") return sliceLike(first) ? "pandas" : "unknown";
    return "unknown";
  }

  private call(node: Node): Kind {
    const fn = fieldOf(node, "function");
    const ref = pandasRef(fn, this.names);
    if (ref) return this.pandasCall(ref, node);
    if (fn?.is("attribute")) {
      const object = fieldOf(fn, "object");
      const method = fieldOf(fn, "attribute")?.text() ?? "";
      const classRef = pandasRef(object, this.names);
      if (classRef === "DataFrame" && method.startsWith("from_")) return "DataFrame";
      if (classRef && INDEX_FUNCTIONS.has(classRef)) return "Index";
      if (object?.is("identifier")) {
        const cls = this.selfClass(object);
        const def = cls && this.methods.get(keyOf(cls))?.get(method);
        if (def) return this.lookup(`ret${keyOf(def)}`);
      }
      return this.method(this.of(object), method, node);
    }
    if (fn?.is("identifier")) {
      const def = this.functionFor(fn);
      if (def) return this.lookup(`ret${keyOf(def)}`);
    }
    return "unknown";
  }

  private pandasCall(name: string, call: Node): Kind {
    if (name === "DataFrame" || name === "Series") return name;
    if (name === "concat") return this.concat(call);
    if (FRAME_FUNCTIONS.has(name)) return "DataFrame";
    if (INDEX_FUNCTIONS.has(name)) return "Index";
    if (!READERS.has(name)) return "unknown";
    if (kwarg(call, "chunksize") || kwarg(call, "iterator") || kwarg(call, "squeeze")) {
      return "unknown";
    }
    if (name === "read_excel") {
      const sheet = kwarg(call, "sheet_name");
      if (sheet && !sheet.is("string") && !sheet.is("integer")) return "unknown";
    }
    if (name === "read_json") {
      const typ = kwarg(call, "typ");
      if (typ) return /^['"]series['"]$/.test(typ.text()) ? "Series" : "unknown";
    }
    return "DataFrame";
  }

  private concat(call: Node): Kind {
    const first = fieldOf(call, "arguments")
      ?.children()
      .find((c) => c.isNamed());
    if (!first || !(first.is("list") || first.is("tuple"))) return "pandas";
    const kinds = first
      .children()
      .filter((c) => c.isNamed() && !c.is("comment"))
      .map((c) => this.of(c));
    const axis = kwarg(call, "axis")?.text();
    if (axis && !/^(0|['"]index['"])$/.test(axis)) return "DataFrame";
    if (kinds.includes("DataFrame")) return "DataFrame";
    if (kinds.length && kinds.every((k) => k === "none")) return "none";
    if (kinds.every((k) => k === "Series" || k === "none")) return "Series";
    return "pandas";
  }

  private method(kind: Kind, method: string, call: Node): Kind {
    if (kind === "none") return "none";
    if (kind === "window") return WINDOW_RESULTS.has(method) ? "pandas" : "unknown";
    if (!isFrameLike(kind)) return "unknown";
    const inplace = kwarg(call, "inplace");
    if (inplace?.is("true")) return "none";
    if (WINDOWS.has(method)) return "window";
    if (SAME_KIND.has(method)) return kind;
    if (method === "to_frame") return "DataFrame";
    if (method === "value_counts") return "Series";
    if (method === "unstack" || method === "stack") return "pandas";
    if (method === "reset_index") {
      if (kind === "DataFrame") return "DataFrame";
      return kwarg(call, "drop") ? "pandas" : kind === "Series" ? "DataFrame" : "pandas";
    }
    if (kind === "DataFrame" && FRAME_METHODS.has(method)) return "DataFrame";
    if (kwarg(call, "level") && REDUCTIONS.has(method)) return kind;
    if (kind === "DataFrame" && REDUCTIONS.has(method) && !kwarg(call, "axis")) return "Series";
    return "unknown";
  }
}

/** The value of an assignment, following chains like `a = b = value`. */
function valueOf(assignment: Node): Node | undefined {
  let right = fieldOf(assignment, "right");
  while (right?.is("assignment")) right = fieldOf(right, "right");
  return right ?? undefined;
}

/** Splits `a, b[c, d], e` on top-level separators. */
function splitTop(text: string, separator = ","): string[] {
  const parts: string[] = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (c === "[" || c === "(") depth++;
    else if (c === "]" || c === ")") depth--;
    else if (c === separator && depth === 0) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  parts.push(text.slice(start));
  return parts.filter((p) => p.length);
}
