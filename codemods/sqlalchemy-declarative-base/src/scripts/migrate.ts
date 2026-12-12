import { parse } from "codemod/ast-grep";
import type { Edit } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";
import type { FileCallback, WorkflowFile } from "codemod/workflow";
import {
  baseNodes,
  decoratorExpression,
  decorators,
  isBaseClass,
  isTypeChecking,
  keywordArgs,
  namedChildren,
  positionalArgs,
  runtimeStatements,
  scanFile,
  sqlaCall,
  sqlaName,
  sqlaNames,
  statementBindings,
  stringValue,
  type Node,
  type SqlaNames,
} from "./names.ts";
import { resolveProject, type FileNames, type Kind, type Tables } from "./project.ts";
import type { ScannedImport } from "./project.ts";
import { columnTypeArg, sqlTypePython } from "./types.ts";

export interface Change {
  rule: string;
  line: number;
  /** Why the code was left as it is, for a person to finish. */
  skipped?: string;
}

export interface Options {
  /** Bases and mapped classes the file can name, from the whole project. */
  project?: FileNames;
  /** Column types of mapped tables, for foreign keys without a type. */
  tables?: Tables;
  /** The oldest Python 3 minor version the code supports, when known. */
  minor?: number;
  /** Top-level packages of the project, so a new import goes above the project's own. */
  local?: readonly string[];
}

// `declarative_base()` and `as_declarative()` keywords that a `DeclarativeBase` class attribute
// takes over as they are.
const CLASS_ATTRIBUTES = new Set(["metadata", "type_annotation_map"]);

// `Column()` keywords that `mapped_column()` takes too.
const MAPPED_COLUMN_KEYWORDS = new Set([
  "type_",
  "nullable",
  "primary_key",
  "autoincrement",
  "default",
  "insert_default",
  "doc",
  "key",
  "index",
  "unique",
  "info",
  "onupdate",
  "server_default",
  "server_onupdate",
  "quote",
  "system",
  "comment",
]);
// Dialect options such as `postgresql_using`, which `mapped_column()` passes on to `Column`.
const DIALECT_KEYWORD = /^(postgresql|mysql|mariadb|sqlite|mssql|oracle)_\w+$/;

// Mapper properties that keep working without an annotation and are left for review.
const PROPERTIES = new Set([
  "relationship",
  "column_property",
  "deferred",
  "synonym",
  "composite",
  "query_expression",
  "dynamic_loader",
  "association_proxy",
]);

const IMPORTS = new Set(["import_statement", "import_from_statement"]);

const BUILTINS = new Set(["int", "str", "bool", "float", "bytes"]);

type Binding = ScannedImport | { other: true };

interface State {
  edits: Edit[];
  changes: Change[];
  names: SqlaNames;
  options: Options;
  /** Module-level names and what binds them. */
  bindings: Map<string, Binding[]>;
  /** Identifiers the file uses anywhere, so a new import can't clash with one. */
  used: Set<string>;
  /** `from module import name` to add, by module. */
  addFrom: Map<string, Set<string>>;
  /** `import module` to add. */
  addModules: Set<string>;
  /** Local names that the rewrite may have left unused, and so may drop from their import. */
  maybeUnused: Set<string>;
  /** Annotations of the `Base = declarative_base()` lines that became classes. */
  converted: Node[];
  indent: string;
}

const line = (node: Node) => node.range().start.line + 1;

function skip(state: State, node: Node, rule: string, reason: string) {
  state.changes.push({ rule, line: line(node), skipped: reason });
}

const literal = (node: Node | undefined) =>
  node === undefined
    ? undefined
    : node.text() === "True"
      ? true
      : node.text() === "False"
        ? false
        : null;

function moduleBindings(root: Node): Map<string, Binding[]> {
  const bindings = new Map<string, Binding[]>();
  const add = (name: string, binding: Binding) => {
    if (!bindings.has(name)) bindings.set(name, []);
    bindings.get(name)!.push(binding);
  };
  // Names that only type checkers see still name something, so they count as taken.
  const typeOnly = root
    .children()
    .filter(isTypeChecking)
    .flatMap((s) => s.field("consequence")?.children() ?? []);
  for (const [statements, runtime] of [
    [runtimeStatements(root), true],
    [typeOnly, false],
  ] as const) {
    for (const statement of statements) {
      if (IMPORTS.has(statement.kind())) {
        for (const binding of statementBindings(statement))
          add(binding.local, runtime ? binding : { other: true });
        continue;
      }
      const definition =
        statement.kind() === "decorated_definition" ? statement.field("definition") : statement;
      if (
        definition?.kind() === "class_definition" ||
        definition?.kind() === "function_definition"
      ) {
        const name = definition.field("name")?.text();
        if (name) add(name, { other: true });
        continue;
      }
      for (const target of assignedNames(statement)) add(target, { other: true });
    }
  }
  return bindings;
}

/** The names an assignment statement binds. */
function assignedNames(statement: Node): string[] {
  const assignment = statement.kind() === "expression_statement" ? statement.child(0) : null;
  if (assignment?.kind() !== "assignment") return [];
  const left = assignment.field("left");
  if (left?.kind() === "identifier") return [left.text()];
  return (left?.findAll({ rule: { kind: "identifier" } }) ?? []).map((n) => n.text());
}

/** The only import that binds `name` at module level, if that is how it is bound. */
function importOf(state: State, name: string): ScannedImport | undefined {
  const found = state.bindings.get(name);
  if (!found?.length) return undefined;
  const first = found[0]!;
  if ("other" in first) return undefined;
  return found.every((b) => !("other" in b) && b.module === first.module && b.name === first.name)
    ? first
    : undefined;
}

/** Marks the name a removed reference used (`Column`, or `orm` of `orm.Column`) as maybe unused. */
function noteUse(state: State, reference: Node) {
  let head: Node | null = reference;
  while (head?.kind() === "attribute") head = head.field("object");
  if (head?.kind() === "identifier") state.maybeUnused.add(head.text());
}

const isFree = (state: State, name: string) => !state.bindings.has(name) && !state.used.has(name);

function plan(state: State, binding: ScannedImport) {
  state.bindings.set(binding.local, [binding]);
  if (binding.name === null) state.addModules.add(binding.module);
  else {
    if (!state.addFrom.has(binding.module)) state.addFrom.set(binding.module, new Set());
    state.addFrom.get(binding.module)!.add(binding.name);
  }
}

const hasFromImport = (root: Node, module: string) =>
  root
    .children()
    .some(
      (s) =>
        s.kind() === "import_from_statement" &&
        s.field("module_name")?.text() === module &&
        !s.children().some((c) => c.kind() === "wildcard_import"),
    );

/**
 * How the file can name `module.attr` at module level: an existing import of it or of its module,
 * else a new import that doesn't clash with a name in the file.
 */
function ref(state: State, root: Node, module: string, attr: string): string | undefined {
  for (const [local] of state.bindings) {
    const binding = importOf(state, local);
    if (binding?.module === module && binding.name === attr) return local;
  }
  for (const [local] of state.bindings) {
    const binding = importOf(state, local);
    if (
      binding?.module === module &&
      binding.name === null &&
      (local === module || local !== module.split(".")[0])
    )
      return `${local}.${attr}`;
  }
  const preferFrom =
    module === "typing" || module.startsWith("sqlalchemy") || hasFromImport(root, module);
  if (preferFrom && isFree(state, attr)) {
    plan(state, { local: attr, module, name: attr });
    return attr;
  }
  if (!module.includes(".") && isFree(state, module)) {
    plan(state, { local: module, module, name: null });
    return `${module}.${attr}`;
  }
  if (isFree(state, attr)) {
    plan(state, { local: attr, module, name: attr });
    return attr;
  }
  return undefined;
}

/** How the file names a Python type such as `int` or `datetime.date`, or why it can't. */
function pythonRef(state: State, root: Node, python: string): string | undefined {
  if (BUILTINS.has(python)) return state.bindings.has(python) ? undefined : python;
  const qualified = /^(datetime|decimal|uuid)\.(\w+)$/.exec(python);
  if (qualified) return ref(state, root, qualified[1]!, qualified[2]!);
  // An enum class, as the column's `Enum(...)` names it.
  const head = python.split(".")[0]!;
  return state.bindings.has(head) ? python : undefined;
}

/** Names bound in a class body, which an annotation in it can't use for something else. */
function classNames(body: Node | null): Set<string> {
  const names = new Set<string>();
  for (const statement of namedChildren(body)) {
    const definition =
      statement.kind() === "decorated_definition" ? statement.field("definition") : statement;
    const name =
      definition?.kind() === "class_definition" || definition?.kind() === "function_definition"
        ? definition.field("name")?.text()
        : undefined;
    if (name) names.add(name);
    if (IMPORTS.has(statement.kind()))
      for (const b of statementBindings(statement)) names.add(b.local);
    for (const target of assignedNames(statement)) names.add(target);
  }
  return names;
}

/** The kind of a base class as written (`Base`, `models.Base`), if the project knows it. */
function kindOfText(text: string, project: FileNames): Kind | undefined {
  if (Object.hasOwn(project.names, text)) return project.names[text];
  const dot = text.lastIndexOf(".");
  if (dot < 0) return undefined;
  return project.modules[text.slice(0, dot)]?.[text.slice(dot + 1)];
}

/** The text of an argument list without one argument, and the comma and space that went with it. */
function withoutArg(args: Node, arg: Node): string {
  const siblings = namedChildren(args);
  const index = siblings.findIndex((s) => s.range().start.index === arg.range().start.index);
  const base = args.range().start.index;
  const text = args.text();
  const next = siblings[index + 1];
  const previous = siblings[index - 1];
  let start: number;
  let end: number;
  if (next) {
    start = arg.range().start.index;
    end = next.range().start.index;
  } else if (previous) {
    start = previous.range().end.index;
    end = arg.range().end.index;
  } else return "()";
  return text.slice(0, start - base) + text.slice(end - base);
}

function convertColumn(
  state: State,
  root: Node,
  assignment: Node,
  call: Node,
  shadowed: Set<string>,
) {
  const { names } = state;
  const args = call.field("arguments")!;
  const rule = "Column";
  if (args.children().some((c) => c.kind() === "list_splat" || c.kind() === "dictionary_splat"))
    return skip(state, call, rule, "splat-arguments");
  const positional = positionalArgs(args);
  const keywords = keywordArgs(args);
  if (positional[0]?.kind() === "string" || keywords.has("name"))
    return skip(state, call, rule, "column-name-argument");
  for (const keyword of keywords.keys())
    if (!MAPPED_COLUMN_KEYWORDS.has(keyword) && !DIALECT_KEYWORD.test(keyword))
      return skip(state, call, rule, `keyword ${keyword}`);
  const primaryKey = literal(keywords.get("primary_key"));
  const nullable = literal(keywords.get("nullable"));
  if (primaryKey === null) return skip(state, call, rule, "primary_key-not-literal");
  if (nullable === null) return skip(state, call, rule, "nullable-not-literal");
  if (primaryKey && nullable) return skip(state, call, rule, "nullable-primary-key");

  const foreignKey = positional.find((a) => sqlaCall(a, names) === "ForeignKey");
  const typeArg = columnTypeArg(call, names);
  let python: string;
  let dropType = false;
  if (typeArg) {
    const found = sqlTypePython(typeArg, names);
    if ("reason" in found) return skip(state, call, rule, found.reason);
    python = found.python;
    // With a foreign key and no type, `mapped_column()` copies the referenced column's type, which
    // can differ from the one `Mapped[]` gives, so the type stays.
    dropType = found.isDefault && !foreignKey;
  } else if (foreignKey) {
    const target = stringValue(positionalArgs(foreignKey.field("arguments"))[0]);
    const parts = target?.split(".") ?? [];
    const found =
      parts.length >= 2 ? state.options.tables?.[parts.at(-2)!]?.[parts.at(-1)!] : undefined;
    if (!found) return skip(state, call, rule, "foreign-key-type-unknown");
    python = found;
  } else return skip(state, call, rule, "no-type");

  const optional = !primaryKey && nullable !== false;
  const mapped = ref(state, root, "sqlalchemy.orm", "Mapped");
  const mappedColumn = ref(state, root, "sqlalchemy.orm", "mapped_column");
  if (!mapped) return skip(state, call, rule, "name-Mapped-taken");
  if (!mappedColumn) return skip(state, call, rule, "name-mapped_column-taken");
  const type = pythonRef(state, root, python);
  if (!type) return skip(state, call, rule, `name-${python.split(".").at(-1)}-taken`);
  let annotation = type;
  if (optional) {
    if ((state.options.minor ?? 0) >= 10) annotation = `${type} | None`;
    else {
      const optionalRef = ref(state, root, "typing", "Optional");
      if (!optionalRef) return skip(state, call, rule, "name-Optional-taken");
      annotation = `${optionalRef}[${type}]`;
    }
  }
  const full = `${mapped}[${annotation}]`;
  const clash = full
    .match(/[A-Za-z_]\w*(?:\.\w+)*/g)!
    .map((n) => n.split(".")[0]!)
    .find((n) => shadowed.has(n));
  if (clash) return skip(state, call, rule, `name-${clash}-shadowed-in-class`);

  if (dropType) {
    noteUse(state, typeArg!.kind() === "call" ? typeArg!.field("function")! : typeArg!);
  }
  const argsText = dropType
    ? withoutArg(
        args,
        typeArg!.parent()?.kind() === "keyword_argument" ? typeArg!.parent()! : typeArg!,
      )
    : args.text();
  noteUse(state, call.field("function")!);
  const left = assignment.field("left")!.text();
  state.edits.push(assignment.replace(`${left}: ${full} = ${mappedColumn}${argsText}`));
  state.changes.push({ rule, line: line(call) });
}

/** Columns and other mapped attributes of one mapped class. */
function convertModel(state: State, root: Node, classNode: Node) {
  const body = classNode.field("body");
  const statements = namedChildren(body);
  const imperative = statements.find((s) => /^__table__\s*=/.test(s.text()));
  if (imperative) return skip(state, imperative, "__table__", "imperative-table");
  const shadowed = classNames(body);
  for (const statement of statements) {
    if (statement.kind() === "decorated_definition") {
      const declared = statement
        .children()
        .filter((c) => c.kind() === "decorator")
        .some((d) => {
          const expression = decoratorExpression(d);
          const fn = expression?.kind() === "call" ? expression.field("function") : expression;
          const target = fn?.kind() === "attribute" ? fn.field("object") : fn;
          return (
            sqlaName(target, state.names) === "declared_attr" ||
            sqlaName(fn, state.names) === "declared_attr"
          );
        });
      const name = statement.field("definition")?.field("name")?.text() ?? "";
      if (declared && !/^__\w+__$/.test(name))
        skip(state, statement, "declared_attr", "left-as-it-is");
      continue;
    }
    const assignment = statement.kind() === "expression_statement" ? statement.child(0) : null;
    if (assignment?.kind() !== "assignment") continue;
    const right = assignment.field("right");
    const call = sqlaCall(right, state.names);
    if (!call) continue;
    const annotation = assignment.field("type");
    const isMapped = !!annotation && /^([\w.]+\.)?Mapped\[/.test(annotation.text());
    if (call === "Column") {
      if (isMapped) continue;
      if (annotation) skip(state, right!, "Column", "annotated-without-Mapped");
      else if (assignment.field("left")?.kind() !== "identifier")
        skip(state, right!, "Column", "assigned-to-several-names");
      else convertColumn(state, root, assignment, right!, shadowed);
    } else if (PROPERTIES.has(call) && !isMapped) skip(state, right!, call, "not-annotated");
  }
}

/** `metadata = ...` lines for `declarative_base()` and `as_declarative()` keywords, or why not. */
function classAttributes(args: Node | null | undefined): string[] | { reason: string } {
  if (!args) return [];
  if (args.children().some((c) => c.kind() === "list_splat" || c.kind() === "dictionary_splat"))
    return { reason: "splat-arguments" };
  if (positionalArgs(args).length) return { reason: "positional-arguments" };
  const lines: string[] = [];
  for (const [name, value] of keywordArgs(args)) {
    if (!CLASS_ATTRIBUTES.has(name)) return { reason: `keyword ${name}` };
    lines.push(`${name} = ${value.text()}`);
  }
  return lines;
}

/** How the file names `DeclarativeBase`, adding an import if it has to. */
function declarativeBase(state: State): string | undefined {
  for (const [local] of state.bindings) {
    const binding = importOf(state, local);
    if (binding?.module === "sqlalchemy.orm" && binding.name === "DeclarativeBase") return local;
  }
  if (!isFree(state, "DeclarativeBase")) return undefined;
  plan(state, { local: "DeclarativeBase", module: "sqlalchemy.orm", name: "DeclarativeBase" });
  return "DeclarativeBase";
}

/** Blank lines that make two before and after a statement that becomes a class, as PEP 8 has them. */
function classSpacing(statement: Node): { before: string; after: string } {
  const source = statement.getRoot().root().text();
  const previous = statement.prev();
  const next = statement.next();
  const gap = (from: number, to: number) => source.slice(from, to).split("\n").length - 2;
  const before =
    previous && previous.kind() !== "comment"
      ? Math.max(0, 2 - gap(previous.range().end.index, statement.range().start.index))
      : 0;
  const after = next
    ? Math.max(0, 2 - gap(statement.range().end.index, next.range().start.index))
    : 0;
  return { before: "\n".repeat(before), after: "\n".repeat(after) };
}

/** `Base = declarative_base(...)` at module level -> `class Base(DeclarativeBase): ...`. */
function convertBases(state: State, root: Node) {
  const converted = new Set<number>();
  for (const statement of root.children()) {
    if (statement.kind() !== "expression_statement") continue;
    const assignment = statement.child(0);
    if (assignment?.kind() !== "assignment" || statement.children().length !== 1) continue;
    const call = assignment.field("right");
    if (sqlaCall(call, state.names) !== "declarative_base") continue;
    const left = assignment.field("left");
    if (left?.kind() !== "identifier") continue;
    converted.add(call!.range().start.index);
    const attributes = classAttributes(call!.field("arguments"));
    if (!Array.isArray(attributes)) {
      skip(state, call!, "declarative_base", attributes.reason);
      continue;
    }
    const base = declarativeBase(state);
    if (!base) {
      skip(state, call!, "declarative_base", "name-DeclarativeBase-taken");
      continue;
    }
    const annotation = assignment.field("type");
    if (annotation?.kind() === "type") {
      state.converted.push(annotation);
      for (const id of annotation.findAll({ rule: { kind: "identifier" } }))
        state.maybeUnused.add(id.text());
    }
    noteUse(state, call!.field("function")!);
    const body = attributes.length ? attributes : ["pass"];
    const { before, after } = classSpacing(statement);
    state.edits.push(
      statement.replace(
        `${before}class ${left.text()}(${base}):\n${body.map((l) => `${state.indent}${l}`).join("\n")}${after}`,
      ),
    );
    state.changes.push({ rule: "declarative_base", line: line(call!) });
  }
  for (const call of root.findAll({ rule: { kind: "call" } })) {
    if (
      sqlaCall(call, state.names) !== "declarative_base" ||
      converted.has(call.range().start.index)
    )
      continue;
    skip(state, call, "declarative_base", "not-a-module-level-assignment");
  }
}

/** `@as_declarative()` on a class without bases -> `class Base(DeclarativeBase)`. */
function convertAsDeclarative(state: State, root: Node, classNode: Node) {
  const decorator = decorators(classNode).find((d) => {
    const expression = decoratorExpression(d);
    const fn = expression?.kind() === "call" ? expression.field("function") : expression;
    return sqlaName(fn, state.names) === "as_declarative";
  });
  if (!decorator) return;
  const expression = decoratorExpression(decorator)!;
  if (expression.kind() !== "call") return skip(state, decorator, "as_declarative", "not-called");
  const bases = baseNodes(classNode);
  const superclasses = classNode.field("superclasses");
  if (
    namedChildren(superclasses).some((b) => b.kind() === "keyword_argument") ||
    bases.some((b) => b.text() !== "object")
  )
    return skip(state, decorator, "as_declarative", "class-has-bases");
  const attributes = classAttributes(expression.field("arguments"));
  if (!Array.isArray(attributes))
    return skip(state, decorator, "as_declarative", attributes.reason);
  const base = declarativeBase(state);
  if (!base) return skip(state, decorator, "as_declarative", "name-DeclarativeBase-taken");
  noteUse(state, expression.field("function")!);
  const next = decorator.next();
  state.edits.push({
    startPos: decorator.range().start.index,
    endPos: next ? next.range().start.index : decorator.range().end.index,
    insertedText: "",
  });
  const name = classNode.field("name")!;
  state.edits.push(
    superclasses
      ? superclasses.replace(`(${base})`)
      : {
          startPos: name.range().end.index,
          endPos: name.range().end.index,
          insertedText: `(${base})`,
        },
  );
  if (attributes.length) {
    const statements = namedChildren(classNode.field("body"));
    const first = statements[0]!;
    const docstring =
      first.kind() === "expression_statement" && first.child(0)?.kind() === "string"
        ? first
        : undefined;
    const column = first.range().start.column;
    const pad = " ".repeat(column);
    const text = attributes.join(`\n${pad}`);
    state.edits.push(
      docstring
        ? {
            startPos: docstring.range().end.index,
            endPos: docstring.range().end.index,
            insertedText: `\n${pad}${text}`,
          }
        : {
            startPos: first.range().start.index,
            endPos: first.range().start.index,
            insertedText: `${text}\n${pad}`,
          },
    );
  }
  state.changes.push({ rule: "as_declarative", line: line(decorator) });
}

function convertClasses(state: State, root: Node) {
  const project = state.options.project ?? { names: {}, modules: {} };
  for (const classNode of root.findAll({ rule: { kind: "class_definition" } })) {
    if (isBaseClass(classNode, state.names)) {
      convertAsDeclarative(state, root, classNode);
      for (const statement of namedChildren(classNode.field("body"))) {
        const call =
          statement.kind() === "expression_statement" ? statement.child(0)?.field("right") : null;
        if (sqlaCall(call, state.names) === "Column")
          skip(state, call!, "Column", "on-the-base-class");
      }
      continue;
    }
    const mapped = baseNodes(classNode).some((b) => {
      const target = b.kind() === "subscript" ? b.field("value") : b;
      const kind = target ? kindOfText(target.text(), project) : undefined;
      return kind === "base" || kind === "entity";
    });
    if (mapped) {
      convertModel(state, root, classNode);
      continue;
    }
    for (const statement of namedChildren(classNode.field("body"))) {
      const assignment = statement.kind() === "expression_statement" ? statement.child(0) : null;
      if (assignment?.kind() !== "assignment" || assignment.field("type")) continue;
      const call = assignment.field("right");
      if (sqlaCall(call, state.names) === "Column")
        skip(state, call!, "Column", "on-a-class-that-is-not-mapped");
    }
  }
}

// ---- Imports ----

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

const isSorted = (entries: ImportEntry[]) =>
  entries.every((entry, i) => i === 0 || compareEntries(entries[i - 1]!, entry) <= 0);

type ImportLayout = "line" | "one-per-line" | { indent: string; trailingComma: boolean };

/** How an existing import is laid out, so a rewrite keeps it: one line, one name per line, or names packed into lines. */
function importLayout(statement: Node): ImportLayout {
  const text = statement.text();
  if (!text.includes("\n")) return "line";
  const inner = /\(([\s\S]*)\)/.exec(text)?.[1];
  const lines = inner?.split("\n").filter((l) => l.trim() && !l.trim().startsWith("#")) ?? [];
  if (!inner || !lines.some((l) => /,\s*[\w*]/.test(l))) return "one-per-line";
  return { indent: /^\s*/.exec(lines[0]!)![0], trailingComma: /,\s*$/.test(inner) };
}

function importText(module: string, entries: ImportEntry[], layout: ImportLayout): string {
  const names = entries.map(entryText);
  const oneLine = `from ${module} import ${names.join(", ")}`;
  if (layout === "line" && oneLine.length <= 88) return oneLine;
  if (layout === "line" || layout === "one-per-line")
    return `from ${module} import (\n${names.map((n) => `    ${n},\n`).join("")})`;
  const lines: string[] = [];
  for (const [i, name] of names.entries()) {
    const piece = `${name}${i < names.length - 1 || layout.trailingComma ? "," : ""}`;
    const last = lines.at(-1);
    if (last !== undefined && `${last} ${piece}`.length <= 88)
      lines[lines.length - 1] = `${last} ${piece}`;
    else lines.push(`${layout.indent}${piece}`);
  }
  return `from ${module} import (\n${lines.join("\n")}\n)`;
}

// Standard-library modules a file commonly imports above third-party ones.
const STDLIB = new Set(
  (
    "__future__ abc argparse ast asyncio base64 bisect builtins calendar collections contextlib " +
    "contextvars copy csv dataclasses datetime decimal enum errno functools gettext glob gzip " +
    "hashlib heapq hmac html http importlib inspect io ipaddress itertools json logging math " +
    "mimetypes multiprocessing numbers operator os pathlib pickle platform pprint queue random re " +
    "secrets shutil signal socket sqlite3 string struct subprocess sys tempfile textwrap threading " +
    "time timeit traceback types typing unicodedata unittest urllib uuid warnings weakref xml zipfile zoneinfo"
  ).split(" "),
);

/** The module an import statement names: `a.b` for `from a.b import c` and `import a.b`. */
function importedModule(statement: Node): string {
  if (statement.kind() === "import_statement") {
    const name = statement.field("name");
    return (name?.kind() === "aliased_import" ? name.field("name") : name)?.text() ?? "";
  }
  return statement.field("module_name")?.text() ?? "";
}

/** isort's order of statements in one section: `import a` lines, then `from a import b` lines. */
const sortKey = (kind: string, module: string) =>
  `${kind === "import_statement" ? 0 : 1}:${module.toLowerCase()}`;

const exported = (root: Node, name: string) =>
  root
    .children()
    .some((s) => /^__all__\s*[+]?=/.test(s.text()) && new RegExp(`["']${name}["']`).test(s.text()));

/** Adds and drops imports for the rewritten code, on the tree after the other edits. */
function importEdits(state: State, root: Node): Edit[] {
  const used = new Set(
    root
      .findAll({
        rule: {
          kind: "identifier",
          not: {
            inside: {
              any: [{ kind: "import_from_statement" }, { kind: "import_statement" }],
              stopBy: "end",
            },
          },
        },
      })
      .map((n) => n.text()),
  );
  const top = root.children().filter((s) => IMPORTS.has(s.kind()));
  // Statement start -> its new text; "" drops it.
  const replacements = new Map<number, { node: Node; text: string }>();

  // Names to drop: imported from SQLAlchemy, and no longer used.
  const drop = new Set(
    [...state.maybeUnused].filter((n) => {
      const binding = importOf(state, n);
      return (
        binding?.name &&
        binding.module.startsWith("sqlalchemy") &&
        !used.has(n) &&
        !exported(root, n)
      );
    }),
  );
  const addFrom = new Map(
    [...state.addFrom].map(
      ([m, names]) => [m, [...names].filter((n) => used.has(n)).sort()] as const,
    ),
  );
  const addModules = [...state.addModules].filter((m) => used.has(m)).sort();

  for (const statement of top) {
    if (statement.kind() !== "import_from_statement") continue;
    if (statement.children().some((c) => c.kind() === "wildcard_import")) continue;
    const module = statement.field("module_name")?.text() ?? "";
    const original = importEntries(statement);
    let entries = original.filter((e) => !drop.has(e.alias ?? e.name));
    const adding = addFrom.get(module);
    if (adding?.length) {
      entries = [...entries, ...adding.map((name) => ({ name }))];
      if (isSorted(original)) entries.sort(compareEntries);
      addFrom.delete(module);
    }
    if (entries.length === original.length && !adding?.length) continue;
    replacements.set(statement.range().start.index, {
      node: statement,
      text: entries.length ? importText(module, entries, importLayout(statement)) : "",
    });
  }

  const edits: Edit[] = [];
  // New statements around existing ones, by the existing statement's start.
  const anchors = new Map<number, { node: Node; before: string[]; after: string[] }>();
  const at = (node: Node) => {
    const key = node.range().start.index;
    if (!anchors.has(key)) anchors.set(key, { node, before: [], after: [] });
    return anchors.get(key)!;
  };
  const stdlib = top.filter((s) => STDLIB.has(importedModule(s).split(".")[0]!));
  const sqla = top.filter((s) => /^sqlalchemy(\.|$)/.test(importedModule(s)));
  /** Puts `text` where it sorts in `group`; false when the group is empty. */
  const place = (group: Node[], kind: string, module: string, text: string) => {
    const key = sortKey(kind, module);
    const after = group.filter((s) => sortKey(s.kind(), importedModule(s)) <= key).at(-1);
    if (after) at(after).after.push(text);
    else if (group[0]) at(group[0]).before.push(text);
    return group.length > 0;
  };
  const fromText = (module: string, names: string[]) =>
    importText(
      module,
      names.map((name) => ({ name })),
      "line",
    );

  // The standard library's new imports, in isort's order.
  const newStdlib = [
    ...addModules.map((m) => ({ kind: "import_statement", module: m, text: `import ${m}` })),
    ...[...addFrom]
      .filter(([m, names]) => names.length && STDLIB.has(m.split(".")[0]!))
      .map(([m, names]) => ({
        kind: "import_from_statement",
        module: m,
        text: fromText(m, names),
      })),
  ].sort((a, b) => (sortKey(a.kind, a.module) < sortKey(b.kind, b.module) ? -1 : 1));
  const firstCode = root
    .children()
    .find(
      (s) =>
        s.isNamed() &&
        s.kind() !== "comment" &&
        s.kind() !== "future_import_statement" &&
        !(s.kind() === "expression_statement" && s.child(0)?.kind() === "string"),
    );
  if (newStdlib.length && !stdlib.length) {
    // A section of its own above the other imports.
    const block = `${newStdlib.map((i) => i.text).join("\n")}\n`;
    if (firstCode) at(firstCode).before.push(block);
    else
      edits.push({
        startPos: root.range().end.index,
        endPos: root.range().end.index,
        insertedText: `${block}`,
      });
  } else for (const i of newStdlib) place(stdlib, i.kind, i.module, i.text);

  for (const [module, names] of addFrom) {
    if (!names.length || STDLIB.has(module.split(".")[0]!)) continue;
    const text = fromText(module, names);
    if (place(sqla, "import_from_statement", module, text)) continue;
    const local = new Set(state.options.local ?? []);
    const own = top.find((s) => {
      const m = importedModule(s);
      return m.startsWith(".") || local.has(m.split(".")[0]!);
    });
    if (own) at(own).before.push(own === top[0] ? `${text}\n` : text);
    else if (top.at(-1)) at(top.at(-1)!).after.push(text);
    else if (firstCode) at(firstCode).before.push(`${text}\n`);
  }

  for (const { node, before, after } of anchors.values()) {
    const replaced = replacements.get(node.range().start.index);
    if (replaced) {
      replaced.text = [...before, ...(replaced.text ? [replaced.text] : []), ...after].join("\n");
      continue;
    }
    if (before.length) {
      const index = node.range().start.index;
      edits.push({ startPos: index, endPos: index, insertedText: `${before.join("\n")}\n` });
    }
    if (after.length) {
      const index = node.range().end.index;
      edits.push({ startPos: index, endPos: index, insertedText: `\n${after.join("\n")}` });
    }
  }
  const source = root.text();
  for (const { node, text } of replacements.values()) {
    if (text) edits.push(node.replace(text));
    else {
      const end = node.range().end.index;
      edits.push({
        startPos: node.range().start.index,
        endPos: source[end] === "\n" ? end + 1 : end,
        insertedText: "",
      });
    }
  }
  return edits;
}

/** `isinstance(x, DeclarativeMeta)` and the like, which a `DeclarativeBase` class doesn't pass. */
function metaUses(state: State, root: Node, converted: readonly Node[]) {
  const inside = (node: Node) =>
    converted.some(
      (c) =>
        node.range().start.index >= c.range().start.index &&
        node.range().end.index <= c.range().end.index,
    );
  for (const node of root.findAll({
    rule: {
      any: [{ kind: "identifier" }, { kind: "attribute" }],
      not: {
        inside: {
          any: [{ kind: "import_from_statement" }, { kind: "import_statement" }],
          stopBy: "end",
        },
      },
    },
  })) {
    const parent = node.parent();
    // The `x` of `a.x` is part of the attribute, which is checked on its own.
    if (
      parent?.kind() === "attribute" &&
      parent.field("attribute")?.range().start.index === node.range().start.index
    )
      continue;
    if (sqlaName(node, state.names) === "DeclarativeMeta" && !inside(node))
      skip(state, node, "DeclarativeMeta", "DeclarativeBase-classes-are-not-DeclarativeMeta");
  }
}

function fileIndent(root: Node): string {
  const block = root.find({ rule: { kind: "block" } });
  const column = block ? namedChildren(block)[0]?.range().start.column : undefined;
  return column ? " ".repeat(column) : "    ";
}

export function migrate(file: WorkflowFile, options: Options = {}): Change[] | undefined {
  if (!/\b(declarative_base|Column|as_declarative|DeclarativeMeta)\b/.test(file.text)) return;
  let root = parse<Python>(file).root();
  const names = sqlaNames(root);
  if (!names.local.size && !names.modules.size) return;
  const resolved = options.project ? undefined : resolveProject([scanFile(root, file.path)]);
  const state: State = {
    edits: [],
    changes: [],
    names,
    options: {
      ...options,
      project: options.project ?? resolved?.files[file.path] ?? { names: {}, modules: {} },
      tables: options.tables ?? resolved?.tables,
    },
    bindings: moduleBindings(root),
    used: new Set(root.findAll({ rule: { kind: "identifier" } }).map((n) => n.text())),
    addFrom: new Map(),
    addModules: new Set(),
    maybeUnused: new Set(),
    converted: [],
    indent: fileIndent(root),
  };

  const original = root;
  convertBases(state, root);
  convertClasses(state, root);
  metaUses(state, original, state.converted);
  if (state.edits.length) {
    root = root.edited(state.edits);
    const imports = importEdits(state, root);
    if (imports.length) root = root.edited(imports);
  }
  if (root.text() !== file.text) file.write(root.text());
  return state.changes.length ? state.changes.sort((a, b) => a.line - b.line) : undefined;
}

/** The transform on its own, finding bases and mapped classes in the file only. */
const migrateFile: FileCallback<Change[]> = (file) => migrate(file);

export default migrateFile;
