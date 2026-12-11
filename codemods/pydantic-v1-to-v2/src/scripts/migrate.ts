import { parse } from "codemod/ast-grep";
import type { Edit } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";
import type { FileCallback, WorkflowFile } from "codemod/workflow";
import {
  baseNames,
  importBindings,
  pydanticName,
  pydanticNames,
  type Node,
  type PydanticNames,
} from "./imports.ts";
import { resolveProject, SETTINGS, type FileModels, type Kind } from "./project.ts";

export interface Change {
  rule: string;
  line: number;
  /** Why the code was left as it is, for a person to finish. */
  skipped?: string;
}

// v1 `class Config` keys with a new name in `ConfigDict`.
const CONFIG_RENAMED: Record<string, string> = {
  orm_mode: "from_attributes",
  allow_population_by_field_name: "populate_by_name",
  anystr_strip_whitespace: "str_strip_whitespace",
  anystr_lower: "str_to_lower",
  anystr_upper: "str_to_upper",
  min_anystr_length: "str_min_length",
  max_anystr_length: "str_max_length",
  validate_all: "validate_default",
  schema_extra: "json_schema_extra",
  keep_untouched: "ignored_types",
};

const CONFIG_SAME = new Set([
  "title",
  "extra",
  "frozen",
  "arbitrary_types_allowed",
  "use_enum_values",
  "validate_assignment",
  "json_encoders",
  "alias_generator",
  "allow_inf_nan",
]);

// pydantic-settings keys that keep their name in `SettingsConfigDict`.
const SETTINGS_SAME = new Set([
  "env_prefix",
  "env_file",
  "env_file_encoding",
  "env_nested_delimiter",
  "case_sensitive",
  "secrets_dir",
]);

const FIELD_FUNCTIONS = new Set(["Field", "constr", "conlist", "conset", "confrozenset"]);
const FIELD_RENAMED: Record<string, string> = {
  regex: "pattern",
  min_items: "min_length",
  max_items: "max_length",
};
// Field options with no keyword of the same meaning in v2.
const FIELD_REMOVED = new Set(["const", "unique_items"]);

// Network types whose `build()` took `user=` in v1 and takes `username=` in v2.
const URL_TYPES =
  /^(AnyUrl|AnyHttpUrl|HttpUrl|FileUrl|WebsocketUrl|AnyWebsocketUrl|FtpUrl|\w+Dsn)$/;

const CLASS_METHODS: Record<string, string> = {
  parse_obj: "model_validate",
  from_orm: "model_validate",
  validate: "model_validate",
  construct: "model_construct",
  schema: "model_json_schema",
  parse_raw: "model_validate_json",
  update_forward_refs: "model_rebuild",
};
const CLASS_METHODS_LEFT = new Set(["parse_file", "schema_json"]);

const DUMP_OPTIONS = [
  "include",
  "exclude",
  "by_alias",
  "exclude_unset",
  "exclude_defaults",
  "exclude_none",
];
const INSTANCE_METHODS: Record<string, { to: string; options: Set<string> }> = {
  dict: { to: "model_dump", options: new Set(DUMP_OPTIONS) },
  json: { to: "model_dump_json", options: new Set([...DUMP_OPTIONS, "indent"]) },
  copy: { to: "model_copy", options: new Set(["update", "deep"]) },
};
const ATTRIBUTES: Record<string, string> = {
  __fields__: "model_fields",
  __fields_set__: "model_fields_set",
};

// Names the migration can make unused; their imports are dropped when nothing refers to them.
const DROPPABLE = new Set(["validator", "root_validator", "Extra"]);

interface State {
  edits: Edit[];
  changes: Change[];
  names: PydanticNames;
  models: FileModels;
  /** pydantic names the rewritten code refers to by their bare name. */
  needs: Set<string>;
  /** pydantic_settings names the rewritten code refers to. */
  settingsNeeds: Set<string>;
  /** Refer to new pydantic names as `<module>.<name>` rather than importing them. */
  qualifyWith?: string;
}

const line = (node: Node) => node.range().start.line + 1;
const insertAt = (index: number, text: string): Edit => ({
  startPos: index,
  endPos: index,
  insertedText: text,
});
const namedChildren = (node: Node | null) =>
  (node?.children() ?? []).filter((c) => c.isNamed() && c.kind() !== "comment");

function skip(state: State, node: Node, rule: string, reason: string) {
  state.changes.push({ rule, line: line(node), skipped: reason });
}

/** How the rewritten code names a pydantic export, recording the import it needs. */
function ref(state: State, name: string): string {
  for (const [local, canonical] of state.names.local) if (canonical === name) return local;
  if (state.qualifyWith) return `${state.qualifyWith}.${name}`;
  state.needs.add(name);
  return name;
}

/** Whether a name as written (`User`, `schemas.User`) refers to a model, and which kind. */
function kindOf(text: string, models: FileModels): Kind | undefined {
  if (Object.hasOwn(models.names, text)) return models.names[text];
  const dot = text.lastIndexOf(".");
  if (dot < 0) return undefined;
  const module = models.modules[text.slice(0, dot)];
  const name = text.slice(dot + 1);
  return module && Object.hasOwn(module, name) ? module[name] : undefined;
}

function modelClasses(root: Node, state: State): { node: Node; settings: boolean }[] {
  const found: { node: Node; settings: boolean }[] = [];
  for (const node of root.findAll({ rule: { kind: "class_definition" } })) {
    const kind = kindOf(node.field("name")?.text() ?? "", state.models);
    if (kind) found.push({ node, settings: kind === "settings" });
  }
  return found;
}

function bodyStatements(classNode: Node): Node[] {
  return namedChildren(classNode.field("body"));
}

/** Splits `text` on `separator` outside brackets and strings. */
function splitTopLevel(text: string, separator: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let quote = "";
  let start = 0;
  for (let i = 0; i < text.length; i++) {
    const c = text[i]!;
    if (quote) {
      if (c === "\\") i++;
      else if (c === quote) quote = "";
    } else if (c === '"' || c === "'") quote = c;
    else if ("([{".includes(c)) depth++;
    else if (")]}".includes(c)) depth--;
    else if (c === separator && depth === 0) {
      parts.push(text.slice(start, i).trim());
      start = i + 1;
    }
  }
  parts.push(text.slice(start).trim());
  return parts;
}

function bracketed(text: string, head: RegExp): string | undefined {
  const match = head.exec(text);
  if (!match || !text.endsWith("]")) return undefined;
  return text.slice(match[0].length, -1);
}

/** Whether an annotation lets the field be None, which made it optional with a None default in v1. */
function allowsNone(annotation: string): boolean {
  const text = annotation.trim();
  if (bracketed(text, /^(typing\.)?Optional\[/) !== undefined) return true;
  const union = bracketed(text, /^(typing\.)?Union\[/);
  if (union !== undefined) return splitTopLevel(union, ",").includes("None");
  const annotated = bracketed(text, /^(typing\.|typing_extensions\.)?Annotated\[/);
  if (annotated !== undefined) return allowsNone(splitTopLevel(annotated, ",")[0] ?? "");
  return splitTopLevel(text, "|").length > 1 && splitTopLevel(text, "|").includes("None");
}

/**
 * v1 gave `x: Optional[int]` a default of None; v2 makes it required.
 * Runs on its own pass: the inserts sit where other rules edit `Field(...)` keywords.
 */
function optionalDefaults(root: Node, state: State) {
  for (const { node } of modelClasses(root, state)) {
    for (const statement of bodyStatements(node)) {
      const assignment = statement.kind() === "expression_statement" ? statement.child(0) : null;
      if (assignment?.kind() !== "assignment") continue;
      const type = assignment.field("type");
      const left = assignment.field("left");
      if (!type || left?.kind() !== "identifier" || left.text().startsWith("_")) continue;
      if (type.child(0)?.kind() === "string" || !allowsNone(type.text())) continue;
      const right = assignment.field("right");
      if (!right) {
        state.edits.push(insertAt(type.range().end.index, " = None"));
        state.changes.push({ rule: "optional-default", line: line(statement) });
        continue;
      }
      if (right.kind() !== "call" || pydanticName(right.field("function"), state.names) !== "Field")
        continue;
      const args = namedChildren(right.field("arguments"));
      const hasDefault = args.some(
        (a) =>
          a.kind() !== "keyword_argument" ||
          ["default", "default_factory"].includes(a.field("name")?.text() ?? ""),
      );
      if (hasDefault) continue;
      const open = right.field("arguments")!.range().start.index + 1;
      state.edits.push(insertAt(open, args.length ? "None, " : "None"));
      state.changes.push({ rule: "optional-default", line: line(statement) });
    }
  }
}

function literalBool(node: Node | null | undefined): boolean | undefined {
  if (node?.kind() === "true") return true;
  if (node?.kind() === "false") return false;
  return undefined;
}

function configValue(key: string, value: Node, state: State): [string, string] | string {
  if (key === "extra") {
    if (
      value.kind() === "attribute" &&
      pydanticName(value.field("object"), state.names) === "Extra"
    ) {
      return ["extra", `"${value.field("attribute")!.text()}"`];
    }
    return ["extra", value.text()];
  }
  if (key === "allow_mutation") {
    const allowed = literalBool(value);
    if (allowed === undefined) return "allow_mutation-not-a-literal";
    return ["frozen", allowed ? "False" : "True"];
  }
  if (CONFIG_RENAMED[key]) return [CONFIG_RENAMED[key], value.text()];
  if (CONFIG_SAME.has(key)) return [key, value.text()];
  return `config-key:${key}`;
}

function formatCall(indent: string, head: string, args: string[]): string {
  const oneLine = `${head}(${args.join(", ")})`;
  if (indent.length + oneLine.length <= 88 && !oneLine.includes("\n")) return oneLine;
  return `${head}(\n${args.map((a) => `${indent}    ${a},\n`).join("")}${indent})`;
}

function configClasses(root: Node, state: State) {
  for (const { node: model, settings } of modelClasses(root, state)) {
    const statements = bodyStatements(model);
    const config = statements.find(
      (s) => s.kind() === "class_definition" && s.field("name")?.text() === "Config",
    );
    if (!config) continue;
    if (statements.some((s) => /^model_config\b/.test(s.text()))) {
      skip(state, config, "Config", "model_config-already-set");
      continue;
    }
    if (config.field("superclasses")) {
      skip(state, config, "Config", "config-inherits");
      continue;
    }
    const args: string[] = [];
    let reason: string | undefined;
    for (const statement of config.field("body")?.children() ?? []) {
      if (!statement.isNamed() || statement.kind() === "pass_statement") continue;
      const assignment = statement.kind() === "expression_statement" ? statement.child(0) : null;
      const key = assignment?.kind() === "assignment" ? assignment.field("left") : null;
      const value = assignment?.field("right");
      if (!key || key.kind() !== "identifier" || !value) {
        reason = statement.kind() === "comment" ? "comment-in-config" : "config-statement";
        break;
      }
      if (settings && SETTINGS_SAME.has(key.text())) {
        args.push(`${key.text()}=${value.text()}`);
        continue;
      }
      const mapped = configValue(key.text(), value, state);
      if (typeof mapped === "string") {
        reason = mapped;
        break;
      }
      args.push(`${mapped[0]}=${mapped[1]}`);
    }
    if (reason) {
      skip(state, config, "Config", reason);
      continue;
    }
    const indent = " ".repeat(config.range().start.column);
    let dict: string;
    if (settings) {
      state.settingsNeeds.add("SettingsConfigDict");
      dict = "SettingsConfigDict";
    } else dict = ref(state, "ConfigDict");
    state.edits.push(config.replace(`model_config = ${formatCall(indent, dict, args)}`));
    state.changes.push({ rule: "Config", line: line(config) });
  }
}

function decorators(decorated: Node): { decorator: Node; expression: Node }[] {
  return decorated
    .children()
    .filter((c) => c.kind() === "decorator")
    .map((decorator) => ({ decorator, expression: namedChildren(decorator)[0]! }))
    .filter((d) => d.expression);
}

function parameterName(parameter: Node): string | undefined {
  if (parameter.kind() === "identifier") return parameter.text();
  if (parameter.kind() === "typed_parameter") return namedChildren(parameter)[0]?.text();
  return parameter.field("name")?.text();
}

interface Options {
  positional: string[];
  keywords: Map<string, Node>;
  splat: boolean;
}

function options(call: Node): Options {
  const result: Options = { positional: [], keywords: new Map(), splat: false };
  for (const arg of namedChildren(call.field("arguments"))) {
    if (arg.kind() === "keyword_argument")
      result.keywords.set(arg.field("name")!.text(), arg.field("value")!);
    else if (arg.kind() === "list_splat" || arg.kind() === "dictionary_splat") result.splat = true;
    else result.positional.push(arg.text());
  }
  return result;
}

/** Adds `@classmethod` right above the def unless it is there; v1 validators were implicit class methods. */
function addClassmethod(decorated: Node, fn: Node, state: State) {
  if (decorators(decorated).some((d) => d.expression.text() === "classmethod")) return;
  const indent = " ".repeat(decorated.range().start.column);
  state.edits.push(insertAt(fn.range().start.index, `@classmethod\n${indent}`));
}

function fieldValidator(decorated: Node, fn: Node, call: Node, state: State) {
  const { positional, keywords, splat } = options(call);
  if (splat) return skip(state, call, "validator", "splat-arguments");
  const args = [...positional];
  for (const [key, value] of keywords) {
    if (key === "pre") {
      const pre = literalBool(value);
      if (pre === undefined) return skip(state, call, "validator", "pre-not-a-literal");
      if (pre) args.push('mode="before"');
    } else if (key === "always" || key === "each_item") {
      if (literalBool(value) !== false) return skip(state, call, "validator", key);
    } else if (key === "check_fields") args.push(`check_fields=${value.text()}`);
    else if (key !== "allow_reuse") return skip(state, call, "validator", `option:${key}`);
  }
  const parameters = namedChildren(fn.field("parameters"));
  const extra = parameters.slice(2);
  if (parameters.length < 2) return skip(state, call, "validator", "signature");
  const values = extra[0];
  if (extra.length > 1 || (values && parameterName(values) !== "values")) {
    return skip(state, call, "validator", "signature");
  }
  const body = fn.field("body")!;
  if (values) {
    if (body.find({ rule: { kind: "identifier", regex: "^info$" } })) {
      return skip(state, call, "validator", "info-name-taken");
    }
    state.edits.push(values.replace(`info: ${ref(state, "ValidationInfo")}`));
    const uses = body.findAll({
      rule: {
        kind: "identifier",
        regex: "^values$",
        not: {
          any: [
            { inside: { kind: "attribute", field: "attribute" } },
            { inside: { kind: "keyword_argument", field: "name" } },
          ],
        },
      },
    });
    for (const use of uses) state.edits.push(use.replace("info.data"));
  }
  state.edits.push(call.replace(`${ref(state, "field_validator")}(${args.join(", ")})`));
  addClassmethod(decorated, fn, state);
  state.changes.push({ rule: "validator", line: line(call) });
}

function modelValidator(decorated: Node, fn: Node, expression: Node, state: State) {
  const pre = expression.kind() === "call" ? options(expression).keywords.get("pre") : undefined;
  if (literalBool(pre) !== true)
    return skip(state, expression, "root_validator", "after-validator");
  state.edits.push(expression.replace(`${ref(state, "model_validator")}(mode="before")`));
  addClassmethod(decorated, fn, state);
  state.changes.push({ rule: "root_validator", line: line(expression) });
}

function validators(root: Node, state: State) {
  for (const { node: model } of modelClasses(root, state)) {
    for (const decorated of bodyStatements(model)) {
      if (decorated.kind() !== "decorated_definition") continue;
      const fn = decorated.field("definition");
      if (fn?.kind() !== "function_definition") continue;
      for (const { expression } of decorators(decorated)) {
        const callee = expression.kind() === "call" ? expression.field("function") : expression;
        const name = pydanticName(callee, state.names);
        if (name === "validator" && expression.kind() === "call")
          fieldValidator(decorated, fn, expression, state);
        if (name === "root_validator") modelValidator(decorated, fn, expression, state);
      }
    }
  }
}

function fieldOptions(root: Node, state: State) {
  for (const call of root.findAll({ rule: { kind: "call" } })) {
    if (!FIELD_FUNCTIONS.has(pydanticName(call.field("function"), state.names) ?? "")) continue;
    for (const arg of namedChildren(call.field("arguments"))) {
      if (arg.kind() !== "keyword_argument") continue;
      const name = arg.field("name")!;
      const key = name.text();
      if (FIELD_REMOVED.has(key)) skip(state, arg, key, "no-v2-option");
      else if (FIELD_RENAMED[key]) {
        state.edits.push(name.replace(FIELD_RENAMED[key]));
        state.changes.push({ rule: key, line: line(arg) });
      } else if (key === "allow_mutation") {
        const allowed = literalBool(arg.field("value"));
        if (allowed === undefined) skip(state, arg, key, "not-a-literal");
        else {
          state.edits.push(arg.replace(`frozen=${allowed ? "False" : "True"}`));
          state.changes.push({ rule: key, line: line(arg) });
        }
      }
    }
  }
}

function urlBuilds(root: Node, state: State) {
  for (const call of root.findAll({
    rule: { kind: "call", has: { field: "function", kind: "attribute", regex: "\\.build$" } },
  })) {
    const type = pydanticName(call.field("function")!.field("object"), state.names);
    if (!type || !URL_TYPES.test(type)) continue;
    for (const arg of namedChildren(call.field("arguments"))) {
      if (arg.kind() !== "keyword_argument") continue;
      const name = arg.field("name")!;
      if (name.text() === "user") {
        state.edits.push(name.replace("username"));
        state.changes.push({ rule: `${type}.build`, line: line(arg) });
      }
      // v2 adds the slash itself, so a leading one doubles it.
      if (name.text() === "path" && /^f?["']\//.test(arg.field("value")!.text())) {
        skip(state, arg, `${type}.build`, "path-starts-with-slash");
      }
    }
  }
}

/** The model a type annotation names: `M`, `"M"`, `Optional[M]`, `M | None`. */
function annotatedModel(annotation: string, models: FileModels): boolean {
  const text = annotation.trim().replace(/^["']|["']$/g, "");
  if (/^[\w.]+$/.test(text) && kindOf(text, models)) return true;
  const optional = bracketed(text, /^(typing\.)?Optional\[/);
  if (optional !== undefined) return annotatedModel(optional, models);
  const parts = splitTopLevel(text, "|");
  return (
    parts.length === 2 &&
    parts.includes("None") &&
    parts.some((p) => /^[\w.]+$/.test(p) && !!kindOf(p, models))
  );
}

const CONSTRUCTORS = new Set([
  ...Object.keys(CLASS_METHODS),
  "model_validate",
  "model_validate_json",
  "model_construct",
]);

/** `User` or `schemas.User`, where `User` is a model. */
function isModelClass(node: Node | null | undefined, models: FileModels): boolean {
  if (node?.kind() !== "identifier" && node?.kind() !== "attribute") return false;
  return /^[\w.]+$/.test(node.text()) && !!kindOf(node.text(), models);
}

function makesModel(value: Node | null | undefined, models: FileModels): boolean {
  if (value?.kind() !== "call") return false;
  const fn = value.field("function");
  if (isModelClass(fn, models)) return true;
  if (fn?.kind() !== "attribute") return false;
  return (
    isModelClass(fn.field("object"), models) &&
    CONSTRUCTORS.has(fn.field("attribute")?.text() ?? "")
  );
}

function enclosingFunction(node: Node): Node | undefined {
  return node.ancestors().find((a) => a.kind() === "function_definition");
}

/** Whether `receiver` is known to hold a model instance: `self` in a model, or a name bound to one in scope. */
function isModelInstance(receiver: Node, state: State, modelNodes: Node[]): boolean {
  if (makesModel(receiver, state.models)) return true;
  if (receiver.kind() !== "identifier") return false;
  const fn = enclosingFunction(receiver);
  const name = receiver.text();
  if (name === "self" && fn) {
    const owner = fn.parent()?.kind() === "decorated_definition" ? fn.parent()! : fn;
    const classNode = owner.parent()?.parent();
    if (
      !classNode ||
      !modelNodes.some((m) => m.range().start.index === classNode.range().start.index)
    )
      return false;
    return !(
      owner.kind() === "decorated_definition" &&
      decorators(owner).some((d) => /^(classmethod|staticmethod)$/.test(d.expression.text()))
    );
  }
  const scope = fn ?? receiver.getRoot().root();
  if (fn) {
    for (const parameter of namedChildren(fn.field("parameters"))) {
      if (parameterName(parameter) !== name) continue;
      const type = parameter.field("type");
      return !!type && annotatedModel(type.text(), state.models);
    }
  }
  return scope
    .findAll({
      rule: { kind: "assignment", has: { field: "left", kind: "identifier", regex: `^${name}$` } },
    })
    .some((assignment) => {
      const type = assignment.field("type");
      if (type) return annotatedModel(type.text(), state.models);
      return makesModel(assignment.field("right"), state.models);
    });
}

function methods(root: Node, state: State) {
  const modelNodes = modelClasses(root, state).map((m) => m.node);
  for (const attribute of root.findAll({ rule: { kind: "attribute" } })) {
    const object = attribute.field("object")!;
    const member = attribute.field("attribute")!;
    const method = member.text();
    const parent = attribute.parent();
    const call =
      parent?.kind() === "call" &&
      parent.field("function")?.range().start.index === attribute.range().start.index
        ? parent
        : undefined;
    const isClass = isModelClass(object, state.models);

    if (ATTRIBUTES[method] && (isClass || isModelInstance(object, state, modelNodes))) {
      state.edits.push(member.replace(ATTRIBUTES[method]));
      state.changes.push({ rule: method, line: line(attribute) });
      continue;
    }
    if (!call) continue;
    const { positional, keywords, splat } = options(call);
    if (isClass && CLASS_METHODS_LEFT.has(method)) {
      skip(state, call, method, "no-direct-equivalent");
      continue;
    }
    if (isClass && CLASS_METHODS[method]) {
      if (method === "parse_raw" && (positional.length !== 1 || keywords.size > 0 || splat)) {
        skip(state, call, method, "parse-options");
        continue;
      }
      if (
        method === "update_forward_refs" &&
        (positional.length > 0 || keywords.size > 0 || splat)
      ) {
        skip(state, call, method, "namespace-arguments");
        continue;
      }
      state.edits.push(member.replace(CLASS_METHODS[method]));
      state.changes.push({ rule: method, line: line(call) });
      continue;
    }
    const instance = INSTANCE_METHODS[method];
    if (!instance || isClass || !isModelInstance(object, state, modelNodes)) continue;
    const unknown = [...keywords.keys()].find((k) => !instance.options.has(k));
    if (splat || positional.length > 0 || unknown) {
      skip(
        state,
        call,
        `.${method}()`,
        unknown ? `option:${unknown}` : "positional-or-splat-arguments",
      );
      continue;
    }
    state.edits.push(member.replace(instance.to));
    state.changes.push({ rule: `.${method}()`, line: line(call) });
  }
}

function renamedDecorators(root: Node, state: State) {
  // `validate_arguments` is `validate_call` in v2; the import is renamed with the others.
  for (const [local, canonical] of state.names.local) {
    if (canonical !== "validate_arguments" || local !== canonical) continue;
    for (const use of root.findAll({
      rule: {
        kind: "identifier",
        regex: "^validate_arguments$",
        not: { inside: { kind: "import_from_statement", stopBy: "end" } },
      },
    })) {
      state.edits.push(use.replace("validate_call"));
      state.changes.push({ rule: "validate_arguments", line: line(use) });
    }
  }
  for (const module of state.names.modules) {
    for (const use of root.findAll({ rule: { pattern: `${module}.validate_arguments` } })) {
      state.edits.push(use.field("attribute")!.replace("validate_call"));
      state.changes.push({ rule: "validate_arguments", line: line(use) });
    }
  }
}

function reports(root: Node, state: State) {
  for (const { node } of modelClasses(root, state)) {
    const custom = bodyStatements(node).find((s) => /^__root__\s*:/.test(s.text()));
    if (custom) skip(state, custom, "__root__", "custom-root-type");
    if (baseNames(node, state.names).includes(SETTINGS) && state.names.modules.size > 0) {
      const base = node.field("superclasses")!;
      if (/\bBaseSettings\b/.test(base.text()) && !state.names.local.has("BaseSettings")) {
        skip(state, base, "BaseSettings", "settings-via-module-attribute");
      }
    }
  }
  for (const [local, canonical] of state.names.local) {
    if (canonical !== "GenericModel") continue;
    const use = root.find({ rule: { kind: "identifier", regex: `^${local}$` } });
    if (use) skip(state, use, "GenericModel", "use-BaseModel-with-Generic");
  }
}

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

function importText(module: string, entries: ImportEntry[], multiline: boolean): string {
  const oneLine = `from ${module} import ${entries.map(entryText).join(", ")}`;
  if (!multiline && oneLine.length <= 88) return oneLine;
  return `from ${module} import (\n${entries.map((e) => `    ${entryText(e)},\n`).join("")})`;
}

function fromImports(root: Node, module: string): Node[] {
  return root
    .children()
    .filter(
      (s) => s.kind() === "import_from_statement" && s.field("module_name")?.text() === module,
    );
}

function afterImports(root: Node, text: string): Edit | undefined {
  const statements = root.children().filter((s) => s.isNamed());
  const imports = statements.filter((s) =>
    ["import_statement", "import_from_statement", "future_import_statement"].includes(s.kind()),
  );
  const last = imports.at(-1);
  if (last) return insertAt(last.range().end.index, `\n${text}`);
  const first = statements.find((s) => s.kind() !== "comment");
  if (!first) return undefined;
  if (first.kind() === "expression_statement" && first.child(0)?.kind() === "string") {
    return insertAt(first.range().end.index, `\n\n${text}`);
  }
  return insertAt(first.range().start.index, `${text}\n\n`);
}

/** Rewrites the `from pydantic import ...` lines to match the migrated code. */
function imports(root: Node, state: State): Edit[] {
  const edits: Edit[] = [];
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
  const moved: ImportEntry[] = [];
  const pydanticStatements = fromImports(root, "pydantic");
  const missing = new Set([...state.needs].filter((n) => used.has(n)));
  pydanticStatements.forEach((statement, index) => {
    const original = importEntries(statement);
    const kept: ImportEntry[] = [];
    for (const entry of original) {
      const local = entry.alias ?? entry.name;
      missing.delete(local);
      if (entry.name === "BaseSettings") moved.push(entry);
      else if (DROPPABLE.has(entry.name) && !used.has(local)) continue;
      else if (entry.name === "validate_arguments") kept.push({ ...entry, name: "validate_call" });
      else kept.push(entry);
    }
    if (index === 0) {
      for (const name of [...missing].sort()) kept.push({ name });
      if (isSorted(original)) kept.sort(compareEntries);
    }
    if (index === 0) missing.clear();
    if (kept.map(entryText).join() === original.map(entryText).join()) return;
    const text = kept.length ? importText("pydantic", kept, statement.text().includes("\n")) : "";
    edits.push(statement.replace(text));
    if (moved.length) state.changes.push({ rule: "BaseSettings import", line: line(statement) });
  });
  if (missing.size) {
    const edit = afterImports(
      root,
      importText(
        "pydantic",
        [...missing].sort().map((name) => ({ name })),
        false,
      ),
    );
    if (edit) edits.push(edit);
  }

  const settingsWanted: ImportEntry[] = [
    ...moved,
    ...[...state.settingsNeeds].map((name) => ({ name })),
  ];
  if (settingsWanted.length) {
    const existing = fromImports(root, "pydantic_settings")[0];
    const entries = existing ? importEntries(existing) : [];
    const have = new Set(entries.map((e) => e.alias ?? e.name));
    const added = settingsWanted.filter((e) => !have.has(e.alias ?? e.name));
    if (added.length) {
      const all = [...entries, ...added];
      if (existing)
        edits.push(
          existing.replace(importText("pydantic_settings", all, existing.text().includes("\n"))),
        );
      else {
        const text = importText("pydantic_settings", all, false);
        const anchor = pydanticStatements[0];
        const anchorEdit = anchor && edits.find((e) => e.startPos === anchor.range().start.index);
        if (anchorEdit)
          anchorEdit.insertedText = anchorEdit.insertedText
            ? `${anchorEdit.insertedText}\n${text}`
            : text;
        else if (anchor) edits.push(insertAt(anchor.range().end.index, `\n${text}`));
        else {
          const edit = afterImports(root, text);
          if (edit) edits.push(edit);
        }
      }
    }
  }
  return edits;
}

export function migrate(file: WorkflowFile, project?: FileModels): Change[] | undefined {
  if (!file.text.includes("pydantic") && !project) return;
  let root = parse<Python>(file).root();
  const names = pydanticNames(root);
  if (names.usesV1Shim) return;
  const models = project ??
    resolveProject([
      {
        path: file.path,
        classes: root
          .findAll({ rule: { kind: "class_definition" } })
          .map((c) => ({ name: c.field("name")?.text() ?? "", bases: baseNames(c, names) })),
        imports: importBindings(root),
      },
    ])[file.path] ?? { names: {}, modules: {} };
  const hasFromImport = fromImports(root, "pydantic").length > 0;
  const state: State = {
    edits: [],
    changes: [],
    names,
    models,
    needs: new Set(),
    settingsNeeds: new Set(),
    qualifyWith: !hasFromImport && names.modules.size > 0 ? [...names.modules][0] : undefined,
  };

  optionalDefaults(root, state);
  if (state.edits.length) root = root.edited(state.edits);
  state.edits = [];

  configClasses(root, state);
  validators(root, state);
  fieldOptions(root, state);
  urlBuilds(root, state);
  methods(root, state);
  renamedDecorators(root, state);
  reports(root, state);
  if (state.edits.length) root = root.edited(state.edits);

  const importEdits = imports(root, state);
  if (importEdits.length) root = root.edited(importEdits);

  if (root.text() !== file.text) file.write(root.text());
  return state.changes.length ? state.changes : undefined;
}

/** The transform on its own, finding models in the file only. The workflow passes models found project-wide. */
const migrateFile: FileCallback<Change[]> = (file) => migrate(file);

export default migrateFile;
