import { parse } from "codemod/ast-grep";
import type { Edit, SgNode } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";
import type { FileCallback, WorkflowFile } from "codemod/workflow";
import { DEFAULT_MINOR } from "./target.ts";

type Node = SgNode<Python>;

export interface Change {
  rule: string;
  line: number;
  /** Why the code was left as it is, for a person to finish. */
  skipped?: string;
}

interface Replacement {
  /** The new name, e.g. `list` or `Iterable`. */
  name: string;
  /** Where the new name comes from; undefined for builtins. */
  module?: string;
  /** Python 3 minor version that can subscript the new name at runtime. */
  runtime: number;
}

const builtin = (name: string): Replacement => ({ name, runtime: 9 });
const abc = (name: string, runtime = 9): Replacement => ({
  name,
  module: "collections.abc",
  runtime,
});

// PEP 585: the typing aliases deprecated in 3.9 and what replaces them.
const REPLACEMENTS: Record<string, Replacement> = {
  List: builtin("list"),
  Dict: builtin("dict"),
  Set: builtin("set"),
  FrozenSet: builtin("frozenset"),
  Tuple: builtin("tuple"),
  Type: builtin("type"),
  Text: { name: "str", runtime: 0 },
  Deque: { name: "deque", module: "collections", runtime: 9 },
  DefaultDict: { name: "defaultdict", module: "collections", runtime: 9 },
  OrderedDict: { name: "OrderedDict", module: "collections", runtime: 9 },
  Counter: { name: "Counter", module: "collections", runtime: 9 },
  ChainMap: { name: "ChainMap", module: "collections", runtime: 9 },
  Awaitable: abc("Awaitable"),
  Coroutine: abc("Coroutine"),
  AsyncIterable: abc("AsyncIterable"),
  AsyncIterator: abc("AsyncIterator"),
  AsyncGenerator: abc("AsyncGenerator"),
  Iterable: abc("Iterable"),
  Iterator: abc("Iterator"),
  Generator: abc("Generator"),
  Reversible: abc("Reversible"),
  Container: abc("Container"),
  Collection: abc("Collection"),
  // collections.abc.Callable flattens `Callable[[int], str]` wrongly before 3.9.2 and
  // takes ParamSpec only from 3.10, so it waits for 3.10 like ruff's UP035.
  Callable: abc("Callable", 10),
  MutableSet: abc("MutableSet"),
  Mapping: abc("Mapping"),
  MutableMapping: abc("MutableMapping"),
  Sequence: abc("Sequence"),
  MutableSequence: abc("MutableSequence"),
  MappingView: abc("MappingView"),
  KeysView: abc("KeysView"),
  ItemsView: abc("ItemsView"),
  ValuesView: abc("ValuesView"),
  Hashable: abc("Hashable"),
  Sized: abc("Sized"),
};

const UNIONS = new Set(["Optional", "Union"]);

// Libraries that read annotations at runtime (models, CLIs, validators, ORMs). Python
// older than the new syntax can't evaluate it there, even with postponed annotations.
const RUNTIME_TYPING =
  /^(pydantic|pydantic_settings|fastapi|typer|attr|attrs|cattrs|msgspec|sqlmodel|sqlalchemy|beartype|typeguard|strawberry|marshmallow_dataclass|dacite|dataclasses_json|jsons|typedload|apischema|desert|litestar|starlite|flask_pydantic|django_ninja|ninja|cyclopts|tyro|chz)(\.|$)/;

interface TypingNames {
  /** Local name -> typing name, for `from typing import X [as Y]`. */
  local: Map<string, string>;
  /** Local names bound to the module by `import typing [as t]`. */
  modules: Set<string>;
  star: boolean;
}

interface Candidate {
  node: Node;
  /** The typing name, e.g. `List` or `Optional`. */
  name: string;
  /** The local name the code uses: `List`, `L` or `t`. */
  local: string;
  subscripted: boolean;
  reason?: string;
}

interface State {
  file: WorkflowFile;
  minor: number;
  deferred: boolean;
  runtimeLibrary: boolean;
  names: TypingNames;
  candidates: Map<string, Candidate>;
  changes: Change[];
  needs: Map<string, Set<string>>;
  bindings: Map<string, Set<string>>;
  imports: Map<string, string>;
  /** Typing names that may go once unused, besides the ones the file stopped using. */
  droppable: Set<string>;
  /** Typing imports whose every use now names the collections class of the same name. */
  sameName: Set<string>;
}

const line = (node: Node) => node.range().start.line + 1;
const key = (node: Node) => `${node.range().start.index}:${node.range().end.index}:${node.kind()}`;
const insertAt = (index: number, text: string): Edit => ({
  startPos: index,
  endPos: index,
  insertedText: text,
});

function typingNames(root: Node): TypingNames {
  const names: TypingNames = { local: new Map(), modules: new Set(), star: false };
  for (const statement of root.findAll({ rule: { kind: "import_from_statement" } })) {
    if (statement.field("module_name")?.text() !== "typing") continue;
    if (statement.find({ rule: { kind: "wildcard_import" } })) names.star = true;
    for (const entry of importEntries(statement))
      names.local.set(entry.alias ?? entry.name, entry.name);
  }
  for (const statement of root.findAll({ rule: { kind: "import_statement" } })) {
    for (const child of statement.children()) {
      if (child.kind() === "dotted_name" && child.text() === "typing") names.modules.add("typing");
      if (child.kind() === "aliased_import" && child.field("name")?.text() === "typing") {
        names.modules.add(child.field("alias")!.text());
      }
    }
  }
  return names;
}

// ---------------------------------------------------------------------------------------------
// Where a node sits: an annotation the interpreter never evaluates, one it evaluates, or code.

type Position = "deferred" | "annotation" | "base" | "runtime";

const isScope = (node: Node) =>
  ["function_definition", "class_definition", "lambda", "module"].includes(node.kind());

function within(node: Node, container: Node | null | undefined): boolean {
  if (!container) return false;
  const a = node.range();
  const b = container.range();
  return a.start.index >= b.start.index && a.end.index <= b.end.index;
}

/** The annotation `node` is part of, if any, and the statement or definition that owns it. */
function annotationOf(node: Node): { annotation: Node; owner: Node } | undefined {
  let current: Node | null = node;
  while (current) {
    const parent: Node | null = current.parent();
    if (!parent) return undefined;
    const kind = parent.kind();
    if (
      (kind === "typed_parameter" || kind === "typed_default_parameter" || kind === "assignment") &&
      parent.field("type") &&
      within(current, parent.field("type"))
    ) {
      return { annotation: parent.field("type")!, owner: parent };
    }
    if (kind === "function_definition" && within(current, parent.field("return_type"))) {
      return { annotation: parent.field("return_type")!, owner: parent };
    }
    if (kind === "type_alias_statement" && within(current, parent.field("value"))) {
      return { annotation: parent.field("value")!, owner: parent };
    }
    if (isScope(parent) || kind.endsWith("_statement") || kind === "block") return undefined;
    current = parent;
  }
  return undefined;
}

function enclosingFunction(node: Node): Node | undefined {
  return node.ancestors().find((a) => a.kind() === "function_definition");
}

/** A function body's variable annotations, which Python never evaluates (PEP 526). */
function isLocalVariable(owner: Node): boolean {
  if (owner.kind() !== "assignment") return false;
  const fn = enclosingFunction(owner);
  if (!fn) return false;
  const cls = owner.ancestors().find((a) => a.kind() === "class_definition");
  return !cls || within(cls, fn);
}

function positionOf(node: Node, state: State): Position {
  const found = annotationOf(node);
  if (found) {
    if (found.owner.kind() === "type_alias_statement") return "deferred";
    // Function-local annotations are never evaluated, but type checkers still hold them
    // to the target version unless annotations are postponed.
    return state.deferred ? "deferred" : "annotation";
  }
  const superclasses = node
    .ancestors()
    .find((a) => a.kind() === "argument_list" && a.parent()?.kind() === "class_definition");
  if (
    superclasses &&
    superclasses.parent()!.field("superclasses")?.range().start.index ===
      superclasses.range().start.index
  ) {
    return "base";
  }
  return "runtime";
}

/** Whether something reads this annotation at runtime with the target's interpreter. */
function readAtRuntime(node: Node, state: State): boolean {
  const found = annotationOf(node);
  if (found && isLocalVariable(found.owner)) return false;
  if (found?.owner.kind() === "type_alias_statement") return false;
  if (state.runtimeLibrary) return true;
  // functools.singledispatch's register() reads the first parameter's annotation.
  const fn = found?.owner.kind() === "function_definition" ? found.owner : enclosingFunction(node);
  const decorated = fn?.parent();
  return (
    decorated?.kind() === "decorated_definition" &&
    decorated.children().some((d) => d.kind() === "decorator" && /\.register\b/.test(d.text()))
  );
}

// ---------------------------------------------------------------------------------------------
// Names a scope binds, to avoid turning `List` into a `list` that a variable shadows.

function isBinding(id: Node): boolean {
  const parent = id.parent();
  if (!parent) return false;
  const kind = parent.kind();
  const is = (field: string) => parent.field(field)?.range().start.index === id.range().start.index;
  if (kind === "function_definition" || kind === "class_definition") return is("name");
  if (kind === "parameters" || kind === "lambda_parameters") return true;
  if (kind === "typed_parameter")
    return parent.child(0)?.range().start.index === id.range().start.index;
  if (kind === "default_parameter" || kind === "typed_default_parameter") return is("name");
  if (kind === "list_splat_pattern" || kind === "dictionary_splat_pattern") return true;
  if (kind === "assignment" || kind === "augmented_assignment" || kind === "for_statement") {
    return is("left");
  }
  if (kind === "named_expression") return is("name");
  if (
    kind === "as_pattern_target" ||
    kind === "global_statement" ||
    kind === "nonlocal_statement"
  ) {
    return true;
  }
  if (kind === "aliased_import") return is("alias");
  if (kind === "pattern_list" || kind === "tuple_pattern" || kind === "list_pattern") return true;
  if (kind === "dotted_name") {
    const statement = parent.parent();
    if (statement?.kind() === "import_from_statement") {
      return statement.field("module_name")?.range().start.index !== parent.range().start.index;
    }
    return (
      statement?.kind() === "import_statement" &&
      parent.child(0)?.range().start.index === id.range().start.index
    );
  }
  return false;
}

const inImport = (node: Node) => node.ancestors().some((a) => a.kind().startsWith("import"));

/** Module-level imports: local name -> `module:name`, or the module for `import x`. */
function importSources(root: Node): Map<string, string> {
  const sources = new Map<string, string>();
  for (const statement of root.children()) {
    if (statement.kind() === "import_from_statement") {
      const module = statement.field("module_name")?.text() ?? "";
      for (const e of importEntries(statement))
        sources.set(e.alias ?? e.name, `${module}:${e.name}`);
    } else if (statement.kind() === "import_statement") {
      for (const c of statement.children()) {
        if (c.kind() === "dotted_name") sources.set(c.text().split(".")[0]!, c.text());
        if (c.kind() === "aliased_import")
          sources.set(c.field("alias")!.text(), c.field("name")!.text());
      }
    }
  }
  return sources;
}

function scopeOf(node: Node): Node {
  return node.ancestors().find(isScope) ?? node;
}

function bindingsOf(scope: Node, state: State): Set<string> {
  const cacheKey = key(scope);
  let names = state.bindings.get(cacheKey);
  if (names) return names;
  names = new Set();
  for (const id of scope.findAll({ rule: { kind: "identifier" } })) {
    if (!isBinding(id) || inImport(id)) continue;
    let owner = scopeOf(id);
    // A definition's name and its parameters' defaults belong to the scope around it.
    if (
      (owner.kind() === "function_definition" || owner.kind() === "class_definition") &&
      owner.field("name")?.range().start.index === id.range().start.index
    ) {
      owner = scopeOf(owner);
    }
    if (owner.kind() === "comprehension") continue;
    if (key(owner) === cacheKey) names.add(id.text());
  }
  state.bindings.set(cacheKey, names);
  return names;
}

/** Whether `name` at `node` resolves to something other than the builtin or module name. */
function shadowed(node: Node, name: string, state: State): boolean {
  let skipClass = false;
  let current = node;
  for (const scope of node.ancestors()) {
    const kind = scope.kind();
    if (kind === "function_definition") {
      if (within(current, scope.field("body"))) {
        if (bindingsOf(scope, state).has(name)) return true;
        skipClass = true;
      }
    } else if (kind === "lambda") {
      if (within(current, scope.field("body")) && bindingsOf(scope, state).has(name)) return true;
    } else if (kind === "class_definition") {
      if (
        within(current, scope.field("body")) &&
        !skipClass &&
        bindingsOf(scope, state).has(name)
      ) {
        return true;
      }
      if (within(current, scope.field("body"))) skipClass = true;
    } else if (kind === "module") {
      return bindingsOf(scope, state).has(name);
    }
    current = scope;
  }
  return false;
}

// ---------------------------------------------------------------------------------------------
// Finding the typing names the file uses.

function typingNameOf(node: Node, state: State): { name: string; local: string } | undefined {
  if (node.kind() === "identifier") {
    const name = state.names.local.get(node.text());
    return name ? { name, local: node.text() } : undefined;
  }
  if (node.kind() === "attribute") {
    const object = node.field("object");
    if (object?.kind() === "identifier" && state.names.modules.has(object.text())) {
      return { name: node.field("attribute")!.text(), local: object.text() };
    }
  }
  return undefined;
}

/** Whether an identifier is a reference to a name, not a definition, keyword or attribute. */
function isReference(id: Node): boolean {
  const parent = id.parent();
  if (!parent) return true;
  const kind = parent.kind();
  if (kind === "attribute")
    return parent.field("object")?.range().start.index === id.range().start.index;
  if (kind === "keyword_argument")
    return parent.field("value")?.range().start.index === id.range().start.index;
  if (kind.startsWith("import") || kind === "aliased_import" || kind === "dotted_name")
    return false;
  return !isBinding(id);
}

function findCandidates(root: Node, state: State) {
  const seen = new Set<string>();
  const add = (candidate: Candidate) => {
    const k = key(candidate.node);
    if (seen.has(k)) return;
    seen.add(k);
    state.candidates.set(k, candidate);
  };
  for (const node of root.findAll({
    rule: { any: [{ kind: "identifier" }, { kind: "attribute" }] },
  })) {
    if (node.kind() === "identifier" && !isReference(node)) continue;
    if (node.kind() === "identifier" && node.parent()?.kind() === "attribute") {
      if (
        node.parent()!.field("object")?.range().start.index === node.range().start.index &&
        state.names.modules.has(node.text())
      )
        continue;
    }
    if (inImport(node)) continue;
    const found = typingNameOf(node, state);
    if (!found) continue;
    if (!REPLACEMENTS[found.name] && !UNIONS.has(found.name)) continue;
    const parent = node.parent();
    const subscripted =
      (parent?.kind() === "subscript" || parent?.kind() === "generic_type") &&
      headOf(parent).range().start.index === node.range().start.index &&
      headOf(parent).range().end.index === node.range().end.index;
    if (UNIONS.has(found.name) && !subscripted) continue;
    if (state.names.modules.has(found.local) && shadowed(node, found.local, state)) continue;
    if (state.names.local.has(found.local) && shadowed(node, found.local, state)) continue;
    add({ node: subscripted ? parent! : node, name: found.name, local: found.local, subscripted });
  }
}

// ---------------------------------------------------------------------------------------------
// Deciding what may change.

function comparedAtRuntime(node: Node): boolean {
  const parent = node.parent();
  return parent?.kind() === "comparison_operator";
}

function stringOperands(candidate: Candidate): Node[] {
  return typeArguments(candidate.node).filter((a) => unwrap(a).kind() === "string");
}

/** `List` in `List[int]`: the subscript's value, or an annotation's generic type name. */
function headOf(node: Node): Node {
  return node.kind() === "generic_type" ? node.child(0)! : node.field("value")!;
}

/** Annotations wrap each type in a `type` node. */
function unwrap(node: Node): Node {
  return node.kind() === "type" && node.child(0) ? node.child(0)! : node;
}

/** The arguments inside `X[...]`. */
function typeArguments(node: Node): Node[] {
  const head = headOf(node).range().start.index;
  const holder =
    node.kind() === "generic_type"
      ? node.children().find((c) => c.kind() === "type_parameter")
      : node;
  return (holder?.children() ?? []).filter(
    (c) => c.isNamed() && c.kind() !== "comment" && c.range().start.index !== head,
  );
}

function needed(candidate: Candidate): number {
  if (UNIONS.has(candidate.name)) return 10;
  const replacement = REPLACEMENTS[candidate.name]!;
  return candidate.subscripted ? replacement.runtime : 0;
}

function decide(candidate: Candidate, state: State): string | undefined {
  const { node } = candidate;
  const position = positionOf(node, state);
  const version = needed(candidate);
  if (position === "base") return "base-class";
  if (!candidate.subscripted && position === "runtime" && comparedAtRuntime(node)) {
    return "compared-at-runtime";
  }
  if (position === "deferred") {
    if (state.minor < version && readAtRuntime(node, state)) return "read-at-runtime";
  } else if (state.minor < version) {
    return `needs-python-3.${version}`;
  }
  if (UNIONS.has(candidate.name)) {
    const args = typeArguments(node);
    if (candidate.name === "Optional" && args.length !== 1) return "unexpected-arguments";
    if (args.length === 0) return "unexpected-arguments";
    if (node.text().includes("#")) return "comment-inside";
    for (const arg of args.map(unwrap)) {
      if (
        ![
          "identifier",
          "attribute",
          "subscript",
          "generic_type",
          "member_type",
          "union_type",
          "none",
          "string",
          "binary_operator",
          "call",
        ].includes(arg.kind())
      ) {
        return "unusual-operand";
      }
      if (arg.kind() === "binary_operator" && arg.child(1)?.text() !== "|")
        return "unusual-operand";
      if (arg.kind() === "string" && !simpleString(arg)) return "string-operand";
    }
    if (stringOperands(candidate).length && position !== "deferred") {
      if (position === "runtime" || !wholeAnnotation(node)) return "string-operand";
      // The annotation becomes one string, so nested forward references lose their quotes.
      if (/["'#\\]/.test(unquoteNames(node.text().slice(headOf(node).text().length)))) {
        return "string-operand";
      }
    }
  }
  const replacement = REPLACEMENTS[candidate.name];
  if (replacement) {
    const source = state.imports.get(replacement.name);
    const allowed = [`typing:${candidate.name}`, `${replacement.module}:${replacement.name}`];
    if (shadowed(node, replacement.name, state) || (source && !allowed.includes(source))) {
      return `${replacement.name}-shadowed`;
    }
  }
  return undefined;
}

/** `"Foo"` or `"pkg.Foo[int]"`: a forward reference that reads the same without its quotes. */
function simpleString(node: Node): boolean {
  const content = stringContent(node);
  return content !== undefined && /^[A-Za-z_][\w.]*(\[[\w., [\]]*\])?$/.test(content);
}

function stringContent(node: Node): string | undefined {
  const parts = node.children();
  if (parts.length !== 3 || parts[1]!.kind() !== "string_content") {
    return parts.length === 2 ? "" : undefined;
  }
  if (!/^["']$/.test(parts[0]!.text())) return undefined;
  return parts[1]!.text();
}

const unquoteNames = (text: string) =>
  text.replace(/(["'])([A-Za-z_][\w.]*(?:\[[\w., [\]]*\])?)\1/g, "$2");

/** Whether the subscript is the whole annotation, so the annotation can be quoted as one string. */
function wholeAnnotation(node: Node): boolean {
  const found = annotationOf(node);
  return (
    !!found &&
    found.annotation.range().start.index === node.range().start.index &&
    found.annotation.range().end.index === node.range().end.index
  );
}

// ---------------------------------------------------------------------------------------------
// Writing the new text.

function render(node: Node, state: State): string {
  const candidate = state.candidates.get(key(node));
  if (candidate && !candidate.reason) return transform(candidate, state);
  return splice(node, state);
}

/** The node's text with each child rendered. */
function splice(node: Node, state: State): string {
  const children = node.children();
  if (!children.length) return node.text();
  const start = node.range().start.index;
  const text = node.text();
  let out = "";
  let at = start;
  for (const child of children) {
    const range = child.range();
    out += text.slice(at - start, range.start.index - start) + render(child, state);
    at = range.end.index;
  }
  return out + text.slice(at - start);
}

function useName(candidate: Candidate, state: State): string {
  const replacement = REPLACEMENTS[candidate.name]!;
  if (replacement.module) {
    let names = state.needs.get(replacement.module);
    if (!names) state.needs.set(replacement.module, (names = new Set()));
    names.add(replacement.name);
  }
  return replacement.name;
}

function transform(candidate: Candidate, state: State): string {
  const { node } = candidate;
  state.changes.push({ rule: `typing.${candidate.name}`, line: line(node) });
  if (!candidate.subscripted) return useName(candidate, state);
  if (!UNIONS.has(candidate.name)) {
    const value = headOf(node);
    const rest = splice(node, state).slice(value.range().end.index - node.range().start.index);
    return useName(candidate, state) + rest;
  }
  const deferred = positionOf(node, state) === "deferred";
  const operands: string[] = [];
  let quoted = false;
  for (const arg of typeArguments(node)) {
    if (unwrap(arg).kind() === "string") {
      operands.push(stringContent(unwrap(arg))!);
      if (!deferred) quoted = true;
    } else {
      operands.push(render(arg, state));
    }
  }
  if (candidate.name === "Optional" && !operands.some(isNone)) operands.push("None");
  const flat = [
    ...new Set(
      operands.flatMap((o) =>
        o.split(/\s*\|\s*/).length > 1 && !/[[(]/.test(o) ? o.split(/\s*\|\s*/) : [o],
      ),
    ),
  ];
  let text = flat.join(" | ");
  if (quoted) {
    text = unquoteNames(text);
    const quote = typeArguments(node)
      .map(unwrap)
      .find((a) => a.kind() === "string")!
      .text()[0]!;
    text = `${quote}${text}${quote}`;
  } else if (flat.length > 1 && needsParens(node)) {
    text = `(${text})`;
  }
  return text;
}

const isNone = (operand: string) => operand === "None" || /\|\s*None$/.test(operand);

function needsParens(node: Node): boolean {
  const parent = node.parent();
  if (!parent) return false;
  const first = (field: string) =>
    parent.field(field)?.range().start.index === node.range().start.index;
  if (parent.kind() === "attribute") return first("object");
  if (parent.kind() === "call") return first("function");
  if (parent.kind() === "subscript") return first("value");
  return (
    ["unary_operator", "await", "binary_operator", "comparison_operator"].includes(parent.kind()) &&
    !(parent.kind() === "binary_operator" && parent.child(1)?.text() === "|")
  );
}

// ---------------------------------------------------------------------------------------------
// Imports.

interface ImportEntry {
  name: string;
  alias?: string;
}

const entryText = (e: ImportEntry) => (e.alias ? `${e.name} as ${e.alias}` : e.name);

function importEntries(statement: Node): ImportEntry[] {
  const moduleStart = statement.field("module_name")?.range().start.index;
  return statement
    .children()
    .filter(
      (c) =>
        (c.kind() === "dotted_name" || c.kind() === "aliased_import") &&
        c.range().start.index !== moduleStart,
    )
    .map((c) =>
      c.kind() === "aliased_import"
        ? { name: c.field("name")!.text(), alias: c.field("alias")!.text() }
        : { name: c.text() },
    );
}

// isort's and ruff's default order inside one import: CONSTANTS, then Classes, then functions.
function compareEntries(a: ImportEntry, b: ImportEntry): number {
  const rank = (name: string) => (/^[A-Z0-9_]+$/.test(name) ? 0 : /^[A-Z]/.test(name) ? 1 : 2);
  return rank(a.name) - rank(b.name) || a.name.toLowerCase().localeCompare(b.name.toLowerCase());
}

function isSorted(entries: ImportEntry[]): boolean {
  return entries.every((entry, i) => i === 0 || compareEntries(entries[i - 1]!, entry) <= 0);
}

function importText(
  module: string,
  entries: ImportEntry[],
  multiline: boolean,
  indent = "",
): string {
  const oneLine = `from ${module} import ${entries.map(entryText).join(", ")}`;
  if (!multiline && indent.length + oneLine.length <= 88) return oneLine;
  return `from ${module} import (\n${entries.map((e) => `${indent}    ${entryText(e)},\n`).join("")}${indent})`;
}

/** Names the file still refers to, in code or in string annotations. */
function referencedNames(root: Node): { code: Set<string>; strings: string[] } {
  const code = new Set<string>();
  for (const id of root.findAll({ rule: { kind: "identifier" } })) {
    if (inImport(id)) continue;
    if (isReference(id)) code.add(id.text());
  }
  const strings = root
    .findAll({ rule: { kind: "string" } })
    .map((s) => s.text())
    .filter((s) => s.length < 300);
  return { code, strings };
}

function stillUsed(local: string, refs: { code: Set<string>; strings: string[] }): boolean {
  if (refs.code.has(local)) return true;
  const word = new RegExp(`(^|[^\\w.])${local}\\b`);
  return refs.strings.some((s) => word.test(s.slice(1, -1)));
}

function indentOf(statement: Node): string {
  const column = statement.range().start.column;
  return " ".repeat(column);
}

/** Drops typing imports the file no longer uses and adds what the new names need. */
function imports(root: Node, state: State): Edit[] {
  const edits: Edit[] = [];
  const refs = referencedNames(root);
  const changed = new Set(state.changes.filter((c) => !c.skipped).map((c) => c.rule.slice(7)));
  const droppable = (name: string) => changed.has(name) || state.droppable.has(name);

  const typingStatements = root
    .findAll({ rule: { kind: "import_from_statement" } })
    .filter((s) => s.field("module_name")?.text() === "typing");
  const removed = new Set<string>();
  for (const statement of typingStatements) {
    const original = importEntries(statement);
    const kept = original.filter((e) => {
      const local = e.alias ?? e.name;
      const drop = droppable(e.name) && (state.sameName.has(local) || !stillUsed(local, refs));
      if (drop) removed.add(key(statement));
      return !drop;
    });
    if (kept.length === original.length) continue;
    if (kept.length) {
      const multiline = statement.text().includes("\n");
      edits.push(statement.replace(importText("typing", kept, multiline, indentOf(statement))));
    } else {
      edits.push(removeStatement(statement, state));
    }
  }
  for (const statement of root.findAll({ rule: { kind: "import_statement" } })) {
    const aliases = statement
      .children()
      .filter(
        (c) =>
          (c.kind() === "dotted_name" && c.text() === "typing") ||
          (c.kind() === "aliased_import" && c.field("name")?.text() === "typing"),
      );
    if (aliases.length !== 1 || statement.children().filter((c) => c.isNamed()).length !== 1)
      continue;
    const alias =
      aliases[0]!.kind() === "aliased_import" ? aliases[0]!.field("alias")!.text() : "typing";
    if (
      state.changes.some((c) => !c.skipped) &&
      !stillUsed(alias, refs) &&
      state.names.modules.has(alias)
    ) {
      edits.push(removeStatement(statement, state));
    }
  }

  for (const [module, names] of [...state.needs].sort(([a], [b]) => a.localeCompare(b))) {
    const existing = root
      .children()
      .find(
        (s) => s.kind() === "import_from_statement" && s.field("module_name")?.text() === module,
      );
    const entries = existing ? importEntries(existing) : [];
    const have = new Set(entries.filter((e) => !e.alias).map((e) => e.name));
    const added = [...names].filter((n) => !have.has(n)).map((name) => ({ name }));
    if (!added.length) continue;
    if (existing) {
      const all = [...entries, ...added];
      if (isSorted(entries)) all.sort(compareEntries);
      edits.push(existing.replace(importText(module, all, existing.text().includes("\n"))));
      continue;
    }
    edits.push(
      ...insertImport(root, importText(module, added.sort(compareEntries), false), module, edits),
    );
  }
  return edits;
}

function removeStatement(statement: Node, state: State): Edit {
  const parent = statement.parent();
  const siblings = parent?.children().filter((c) => c.isNamed() && c.kind() !== "comment") ?? [];
  if (parent?.kind() === "block" && siblings.length === 1) {
    const guard = parent.parent();
    if (
      guard?.kind() === "if_statement" &&
      /^(typing\.)?TYPE_CHECKING$/.test(guard.field("condition")?.text() ?? "") &&
      !guard.children().some((c) => c.kind() === "elif_clause" || c.kind() === "else_clause")
    ) {
      state.droppable.add("TYPE_CHECKING");
      return removeStatement(guard, state);
    }
    return statement.replace("pass");
  }
  const range = statement.range();
  const text = statement.getRoot().source();
  let end = range.end.index;
  // A comment after the statement on its line goes with it.
  end += /^[ \t]*#[^\n]*/.exec(text.slice(end))?.[0].length ?? 0;
  if (text[end] === "\n") end += 1;
  let start = range.start.index;
  while (start > 0 && (text[start - 1] === " " || text[start - 1] === "\t")) start -= 1;
  // Between two blank lines, the statement takes one of them with it.
  const blankBefore = text.slice(0, start).endsWith("\n\n");
  if (blankBefore && (end >= text.length || text[end] === "\n")) start -= 1;
  return { startPos: start, endPos: end, insertedText: "" };
}

const moduleKey = (statement: Node) => (statement.field("module_name")?.text() ?? "").toLowerCase();

/** Puts `from module import ...` in sorted place among the file's top-level `from` imports. */
function insertImport(root: Node, text: string, module: string, edits: Edit[]): Edit[] {
  const statements = root.children().filter((s) => s.isNamed());
  const fromImports = statements.filter(
    (s) => s.kind() === "import_from_statement" && !s.text().startsWith("from ."),
  );
  // Prefer the block of standard-library imports, where `typing` lives.
  const anchor =
    fromImports.find((s) => moduleKey(s) === "typing") ??
    statements.find((s) => s.kind() === "import_statement" && /\btyping\b/.test(s.text())) ??
    fromImports[0];
  if (!anchor) {
    const last = statements.filter((s) => s.kind().includes("import")).at(-1);
    if (last) return [insertAt(last.range().end.index, `\n${text}`)];
    const first = statements.find((s) => s.kind() !== "comment");
    if (!first) return [];
    if (first.kind() === "expression_statement" && first.child(0)?.kind() === "string") {
      return [insertAt(first.range().end.index, `\n\n${text}`)];
    }
    return [insertAt(first.range().start.index, `${text}\n\n`)];
  }
  // Range indexes count from the start of the file; the module node starts at its first token.
  const source = root.getRoot().source();
  const block = [anchor];
  for (let i = statements.indexOf(anchor) - 1; i >= 0; i--) {
    const s = statements[i]!;
    if (
      !s.kind().startsWith("import") ||
      /\n\s*\n/.test(source.slice(s.range().end.index, block[0]!.range().start.index))
    )
      break;
    block.unshift(s);
  }
  for (let i = statements.indexOf(anchor) + 1; i < statements.length; i++) {
    const s = statements[i]!;
    const prev = block.at(-1)!;
    if (
      !s.kind().startsWith("import") ||
      /\n\s*\n/.test(source.slice(prev.range().end.index, s.range().start.index))
    )
      break;
    block.push(s);
  }
  const after = block.find(
    (s) => s.kind() === "import_from_statement" && moduleKey(s) > module.toLowerCase(),
  );
  if (after) {
    const start = after.range().start.index;
    // The statement we insert before may itself be replaced or removed (with the blank line above it).
    const clash = edits.find(
      (e) => e.startPos <= start && start < Math.max(e.endPos, e.startPos + 1),
    );
    if (clash) {
      clash.insertedText = `${source.slice(clash.startPos, start)}${text}\n${clash.insertedText}`;
      return [];
    }
    return [insertAt(start, `${text}\n`)];
  }
  const last = block.at(-1)!;
  const end = last.range().end.index;
  const clash = edits.find((e) => e.endPos === end || e.endPos === end + 1);
  if (clash && clash.startPos <= last.range().start.index) {
    clash.insertedText = clash.insertedText ? `${clash.insertedText}\n${text}` : `${text}\n`;
    return [];
  }
  return [insertAt(end, `\n${text}`)];
}

// ---------------------------------------------------------------------------------------------

export function modernize(file: WorkflowFile, minor = DEFAULT_MINOR): Change[] | undefined {
  if (!/\btyping\b/.test(file.text)) return;
  let root = parse<Python>(file).root();
  const names = typingNames(root);
  if (!names.local.size && !names.modules.size) return;
  const state: State = {
    file,
    minor,
    deferred: root
      .findAll({ rule: { kind: "future_import_statement" } })
      .some((s) => /\bannotations\b/.test(s.text())),
    runtimeLibrary: root
      .findAll({ rule: { any: [{ kind: "import_from_statement" }, { kind: "import_statement" }] } })
      .some((s) =>
        s
          .findAll({ rule: { kind: "dotted_name" } })
          .some((d) => RUNTIME_TYPING.test(d.text()) && !d.text().startsWith(".")),
      ),
    names,
    candidates: new Map(),
    changes: [],
    needs: new Map(),
    bindings: new Map(),
    imports: importSources(root),
    droppable: new Set(),
    sameName: new Set(),
  };
  if (names.star) {
    return [{ rule: "typing", line: 1, skipped: "star-import" }];
  }

  findCandidates(root, state);
  for (const candidate of state.candidates.values()) candidate.reason = decide(candidate, state);

  // A name that keeps its typing import can't also be imported under the same name from
  // collections, so all its uses stay.
  const refs = referencedNames(root);
  for (const [local, name] of names.local) {
    const replacement = REPLACEMENTS[name];
    if (!replacement?.module || replacement.name !== local) continue;
    const uses = [...state.candidates.values()].filter((c) => c.local === local);
    const blocked =
      uses.some((c) => c.reason) ||
      refs.strings.some((s) => new RegExp(`(^|[^\\w.])${local}\\b`).test(s.slice(1, -1)));
    if (blocked) for (const c of uses) c.reason ??= "typing-import-kept";
    else if (uses.length) state.sameName.add(local);
  }

  const outermost = [...state.candidates.values()]
    .filter((c) => !c.node.ancestors().some((a) => state.candidates.has(key(a))))
    .sort((a, b) => a.node.range().start.index - b.node.range().start.index);
  const edits: Edit[] = [];
  for (const candidate of outermost) {
    const text = render(candidate.node, state);
    if (text !== candidate.node.text()) edits.push(candidate.node.replace(text));
  }
  for (const candidate of state.candidates.values()) {
    if (candidate.reason && candidate.reason !== "typing-import-kept") {
      state.changes.push({
        rule: `typing.${candidate.name}`,
        line: line(candidate.node),
        skipped: candidate.reason,
      });
    }
  }
  if (edits.length) root = root.edited(edits);
  // Removing an `if TYPE_CHECKING:` block can leave TYPE_CHECKING itself unused.
  for (let pass = 0; pass < 2; pass++) {
    const before = state.droppable.size;
    const importEdits = imports(root, state);
    if (importEdits.length) root = root.edited(importEdits);
    if (state.droppable.size === before) break;
    state.needs.clear();
  }

  let text = root.getRoot().source();
  // Removing the first imports can leave the blank line after them at the top, so the
  // file keeps the blank lines it started with and no more.
  text = /^\n*/.exec(file.text)![0] + text.replace(/^\n+/, "");
  if (text !== file.text) file.write(text);
  const changes = state.changes.sort((a, b) => a.line - b.line);
  return changes.length ? changes : undefined;
}

const modernizeFile: FileCallback<Change[]> = (file) => modernize(file);

export default modernizeFile;
