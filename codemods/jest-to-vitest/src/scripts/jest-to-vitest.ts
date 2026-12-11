import { parse } from "codemod/ast-grep";
import type { Edit, SgNode } from "codemod/ast-grep";
import type TSX from "codemod/ast-grep/langs/tsx";
import type { FileCallback } from "codemod/workflow";

type Node = SgNode<TSX>;

export interface Change {
  api: string;
  line: number;
  /** Why the call was left as it is, for a person to finish. */
  skipped?: string;
}

// `jest.<name>` calls that exist on `vi` under the same name and behave the same.
const SAME_NAME = new Set([
  "fn",
  "spyOn",
  "mock",
  "doMock",
  "unmock",
  "doUnmock",
  "mocked",
  "isMockFunction",
  "clearAllMocks",
  "resetAllMocks",
  "restoreAllMocks",
  "resetModules",
  "useRealTimers",
  "runAllTimers",
  "runAllTimersAsync",
  "runOnlyPendingTimers",
  "runOnlyPendingTimersAsync",
  "runAllTicks",
  "advanceTimersByTime",
  "advanceTimersByTimeAsync",
  "advanceTimersToNextTimer",
  "advanceTimersToNextTimerAsync",
  "clearAllTimers",
  "getTimerCount",
  "setSystemTime",
  "getRealSystemTime",
]);

const AWAITED: Record<string, string> = {
  requireActual: "importActual",
  requireMock: "importMock",
};

// `jest.<name>` with no `vi` equivalent that keeps the same meaning.
const UNSUPPORTED = new Set([
  "isolateModules",
  "isolateModulesAsync",
  "retryTimes",
  "createMockFromModule",
  "genMockFromModule",
  "enableAutomock",
  "disableAutomock",
  "autoMockOn",
  "autoMockOff",
  "setMock",
  "deepUnmock",
  "replaceProperty",
  "now",
  "getSeed",
  "isEnvironmentTornDown",
]);

const FOCUS_AND_SKIP: Record<string, string> = {
  fit: "it.only",
  fdescribe: "describe.only",
  ftest: "test.only",
  xit: "it.skip",
  xdescribe: "describe.skip",
  xtest: "test.skip",
};

const GLOBALS = new Set([
  "describe",
  "it",
  "test",
  "expect",
  "beforeAll",
  "beforeEach",
  "afterAll",
  "afterEach",
  "vi",
]);

// Functions whose callback may become `async` without changing what the caller sees.
const ASYNC_CALLBACK_CALLEES = new Set([
  "vi.mock",
  "vi.doMock",
  "jest.mock",
  "jest.doMock",
  "it",
  "test",
  "beforeAll",
  "beforeEach",
  "afterAll",
  "afterEach",
]);

const FUNCTIONS = [
  "arrow_function",
  "function_expression",
  "function_declaration",
  "method_definition",
  "generator_function",
];

// The callback's arguments in `@types/jest` are `<Return, Args>`; Vitest takes one function type.
const FUNCTION_TYPE_ARGS: Record<string, string> = {
  Mock: "Mock",
  MockInstance: "MockInstance",
  SpyInstance: "MockInstance",
};

const SAME_TYPE: Record<string, string> = {
  Mocked: "Mocked",
  MockedClass: "MockedClass",
  MockedFunction: "MockedFunction",
  MockedObject: "MockedObject",
  // `jest.Mock<Fn>` and `jest.SpiedFunction<Fn>` from `@jest/globals` already take a function type.
  Spied: "MockInstance",
  SpiedFunction: "MockInstance",
};

const VALUE_TYPES: Record<string, string> = {
  It: "it",
  Describe: "describe",
  Expect: "expect",
};

interface State {
  edits: Edit[];
  changes: Change[];
  values: Set<string>;
  types: Set<string>;
  asyncFunctions: Map<number, Node>;
}

const line = (node: Node) => node.range().start.line + 1;

function skip(state: State, node: Node, api: string, reason: string) {
  state.changes.push({ api, line: line(node), skipped: reason });
}

function calleeName(call: Node): string | null {
  const fn = call.field("function");
  if (!fn) return null;
  if (fn.kind() === "identifier") return fn.text();
  if (fn.kind() === "member_expression") {
    const object = fn.field("object");
    const property = fn.field("property");
    if (object?.kind() === "identifier" && property) return `${object.text()}.${property.text()}`;
  }
  return null;
}

/** Where `await` can go in front of a call: the module itself, or a callback that may be async. */
function awaitContext(node: Node): "module" | Node | null {
  const fn = node.ancestors().find((a) => FUNCTIONS.includes(a.kind()));
  if (!fn) return "module";
  if (fn.kind() !== "arrow_function" && fn.kind() !== "function_expression") return null;
  const args = fn.parent();
  const call = args?.kind() === "arguments" ? args.parent() : null;
  const name = call ? calleeName(call) : null;
  return name && ASYNC_CALLBACK_CALLEES.has(name) ? fn : null;
}

/** The end of the bracketed text that opens at `start`, skipping strings. */
function closing(text: string, start: number, open: string, close: string): number {
  let depth = 0;
  for (let i = start; i < text.length; i++) {
    const c = text[i]!;
    if (c === '"' || c === "'" || c === "`") {
      const end = text.indexOf(c, i + 1);
      if (end < 0) return -1;
      i = end;
    } else if (c === open) depth++;
    else if (c === close && --depth === 0) return i;
  }
  return -1;
}

/**
 * `jest.requireActual<typeof import("x")>("x")` parses as comparisons, so the call
 * is cut out of the text of the expression the parser made of it.
 */
function misparsedCall(
  member: Node,
): { node: Node; typeArgs: string; args: string; rest: string } | null {
  let top = member;
  while (top.parent()?.kind() === "binary_expression") top = top.parent()!;
  if (top.id() === member.id() || top.range().start.index !== member.range().start.index)
    return null;
  const text = top.text();
  let i = member.text().length;
  let typeArgs = "";
  if (text[i] === "<") {
    const end = closing(text, i, "<", ">");
    if (end < 0) return null;
    typeArgs = text.slice(i, end + 1);
    i = end + 1;
  }
  if (text[i] !== "(") return null;
  const end = closing(text, i, "(", ")");
  if (end < 0) return null;
  return { node: top, typeArgs, args: text.slice(i, end + 1), rest: text.slice(end + 1) };
}

function rewriteAwaited(state: State, member: Node, name: string): boolean {
  const parent = member.parent();
  const call =
    parent?.kind() === "call_expression" && parent.field("function")?.id() === member.id()
      ? parent
      : null;
  const misparsed = call ? null : misparsedCall(member);
  const target = call ?? misparsed?.node;
  if (!target) {
    skip(state, member, `jest.${name}`, "not-a-call");
    return false;
  }
  const context = awaitContext(target);
  if (context === null) {
    skip(state, target, `jest.${name}`, "needs-await-in-sync-function");
    return false;
  }
  if (context !== "module" && !context.children().some((c) => c.kind() === "async")) {
    state.asyncFunctions.set(context.range().start.index, context);
  }
  if (misparsed) {
    const { typeArgs, args, rest } = misparsed;
    state.edits.push(target.replace(`(await vi.${AWAITED[name]}${typeArgs}${args})${rest}`));
  } else {
    const typeArgs = call!.field("type_arguments")?.text() ?? "";
    const args = call!.field("arguments")!.text();
    const outer = call!.parent();
    const operand =
      outer?.kind() === "member_expression" ||
      outer?.kind() === "subscript_expression" ||
      (outer?.kind() === "call_expression" && outer.field("function")?.id() === call!.id());
    const text = `await vi.${AWAITED[name]}${typeArgs}${args}`;
    state.edits.push(call!.replace(operand ? `(${text})` : text));
  }
  state.changes.push({ api: `jest.${name}`, line: line(target) });
  return true;
}

function rewriteFakeTimers(state: State, call: Node, object: Node): boolean {
  const args = call.field("arguments")!;
  const [arg, ...rest] = args.children().filter((c) => c.isNamed() && c.kind() !== "comment");
  if (rest.length > 0) {
    skip(state, call, "jest.useFakeTimers", "fake-timer-options");
    return false;
  }
  if (arg) {
    const text = arg.text();
    if (arg.kind() === "string" && /^["']modern["']$/.test(text)) {
      state.edits.push(args.replace("()"));
    } else if (arg.kind() === "object" && /^\{\s*now\s*:/.test(text) && !text.includes(",")) {
      // `{ now }` means the same to Vitest.
    } else {
      skip(
        state,
        call,
        "jest.useFakeTimers",
        arg.kind() === "string" ? "legacy-fake-timers" : "fake-timer-options",
      );
      return false;
    }
  }
  state.edits.push(object.replace("vi"));
  state.changes.push({ api: "jest.useFakeTimers", line: line(call) });
  return true;
}

function jestMembers(root: Node, state: State) {
  const members = root.findAll({
    rule: {
      kind: "member_expression",
      has: { field: "object", kind: "identifier", regex: "^jest$" },
    },
  });
  for (const member of members) {
    const object = member.field("object")!;
    const name = member.field("property")?.text() ?? "";
    const parent = member.parent();
    const call =
      parent?.kind() === "call_expression" && parent.field("function")?.id() === member.id()
        ? parent
        : null;

    if (AWAITED[name]) {
      if (!rewriteAwaited(state, member, name)) continue;
    } else if (call && name === "setTimeout") {
      const args = call.field("arguments")!.text().slice(1, -1).trim();
      state.edits.push(call.replace(`vi.setConfig({ testTimeout: ${args} })`));
      state.changes.push({ api: "jest.setTimeout", line: line(call) });
    } else if (call && name === "useFakeTimers") {
      if (!rewriteFakeTimers(state, call, object)) continue;
    } else if (SAME_NAME.has(name)) {
      state.edits.push(object.replace("vi"));
      state.changes.push({ api: `jest.${name}`, line: line(member) });
    } else {
      skip(
        state,
        member,
        `jest.${name}`,
        UNSUPPORTED.has(name) ? "no-vitest-equivalent" : "unknown-jest-api",
      );
      continue;
    }
    state.values.add("vi");
  }
}

function jestTypes(root: Node, state: State, fromJestGlobals: boolean) {
  const types = root.findAll({
    rule: {
      kind: "nested_type_identifier",
      has: { field: "module", kind: "identifier", regex: "^jest$" },
    },
  });
  for (const type of types) {
    const name = type.field("name")?.text() ?? "";
    const generic = type.parent()?.kind() === "generic_type" ? type.parent()! : null;
    const typeArgs = generic?.field("type_arguments");
    const args = typeArgs?.children().filter((c) => c.isNamed() && c.kind() !== "comment") ?? [];

    if (FUNCTION_TYPE_ARGS[name] && !fromJestGlobals && generic && typeArgs) {
      const target = FUNCTION_TYPE_ARGS[name];
      const [returns, params] = args;
      state.edits.push(
        generic.replace(`${target}<(...args: ${params?.text() ?? "any[]"}) => ${returns!.text()}>`),
      );
      state.types.add(target);
    } else if (FUNCTION_TYPE_ARGS[name] && (!generic || fromJestGlobals)) {
      state.edits.push(type.replace(FUNCTION_TYPE_ARGS[name]));
      state.types.add(FUNCTION_TYPE_ARGS[name]);
    } else if (SAME_TYPE[name]) {
      state.edits.push(type.replace(SAME_TYPE[name]));
      state.types.add(SAME_TYPE[name]);
    } else if (VALUE_TYPES[name] && !generic) {
      state.edits.push(type.replace(`typeof ${VALUE_TYPES[name]}`));
      state.values.add(VALUE_TYPES[name]);
    } else {
      skip(state, type, `jest.${name}`, "unknown-jest-type");
      continue;
    }
    state.changes.push({ api: `jest.${name}`, line: line(type) });
  }
}

function focusAndSkip(root: Node, state: State, bound: Set<string>) {
  const calls = root.findAll({
    rule: {
      kind: "identifier",
      regex: `^(${Object.keys(FOCUS_AND_SKIP).join("|")})$`,
      inside: { kind: "call_expression", field: "function" },
    },
  });
  for (const callee of calls) {
    const name = callee.text();
    if (bound.has(name)) continue;
    const replacement = FOCUS_AND_SKIP[name]!;
    state.edits.push(callee.replace(replacement));
    state.values.add(replacement.split(".")[0]!);
    state.changes.push({ api: name, line: line(callee) });
  }
}

// Jest environment packages and the Vitest environment that replaces each.
const ENVIRONMENTS: Record<string, string> = {
  node: "node",
  jsdom: "jsdom",
  "jest-environment-node": "node",
  "jest-environment-jsdom": "jsdom",
  "@happy-dom/jest-environment": "happy-dom",
  "@edge-runtime/jest-environment": "edge-runtime",
};

/** `@jest-environment <package>` docblocks: Vitest reads only plain names there and ignores the rest. */
function environmentDocblocks(root: Node, state: State) {
  for (const comment of root.findAll({
    rule: { kind: "comment", regex: "@jest-environment\\s" },
  })) {
    const match = /@jest-environment\s+(\S+)/.exec(comment.text());
    const environment = match && ENVIRONMENTS[match[1]!];
    if (!environment) {
      skip(state, comment, "@jest-environment", "unknown-test-environment");
      continue;
    }
    state.edits.push(
      comment.replace(comment.text().replace(match[0], `@vitest-environment ${environment}`)),
    );
    state.changes.push({ api: "@jest-environment", line: line(comment) });
  }
}

/** `it.failing` is `it.fails` in Vitest. */
function failingTests(root: Node, state: State, bound: Set<string>) {
  const members = root.findAll({
    rule: {
      kind: "property_identifier",
      regex: "^failing$",
      inside: {
        kind: "member_expression",
        field: "property",
        has: { field: "object", kind: "identifier", regex: "^(it|test)$" },
      },
    },
  });
  for (const property of members) {
    const object = property.parent()!.field("object")!.text();
    if (bound.has(object)) continue;
    state.edits.push(property.replace("fails"));
    state.changes.push({ api: `${object}.failing`, line: line(property) });
  }
}

/**
 * Jest routes `require` through its own resolver, transform and mock registry.
 * Vitest's `require` is Node's, so a lazy require of a TS module or a mocked module breaks;
 * `await import()` is the replacement, but the surrounding function may need to become async.
 */
function lazyRequires(root: Node, state: State) {
  for (const call of root.findAll({
    rule: { pattern: "require($PATH)", inside: { kind: "statement_block", stopBy: "end" } },
  })) {
    skip(state, call, "require", "require-inside-function");
  }
}

function doneCallbacks(root: Node, state: State, bound: Set<string>) {
  const calls = root.findAll({
    rule: {
      kind: "call_expression",
      has: {
        field: "function",
        kind: "identifier",
        regex: "^(it|test|beforeAll|beforeEach|afterAll|afterEach)$",
      },
    },
  });
  for (const call of calls) {
    if (bound.has(call.field("function")!.text())) continue;
    const callback = call
      .field("arguments")
      ?.children()
      .find((c) => c.kind() === "arrow_function" || c.kind() === "function_expression");
    const params = callback?.field("parameters") ?? callback?.field("parameter");
    if (!params) continue;
    // A `done` callback is a plain name; a pattern such as `({ page })` is a fixture.
    const first =
      params.kind() === "identifier" ? params : params.children().find((c) => c.isNamed());
    const name = first?.kind() === "required_parameter" ? first.field("pattern") : first;
    if (name?.kind() === "identifier") skip(state, call, calleeName(call)!, "done-callback");
  }
}

function usedGlobals(root: Node, state: State, bound: Set<string>) {
  const identifiers = root.findAll({
    rule: { kind: "identifier", regex: `^(${[...GLOBALS].join("|")})$` },
  });
  for (const id of identifiers) {
    const parent = id.parent();
    const kind = parent?.kind();
    if (kind === "import_specifier" || kind === "namespace_import" || kind === "import_clause")
      continue;
    if (
      (kind === "variable_declarator" || kind === "function_declaration") &&
      parent!.field("name")?.id() === id.id()
    )
      continue;
    if (bound.has(id.text())) continue;
    state.values.add(id.text());
  }
}

interface ImportStatement {
  node: Node;
  source: string;
  quote: string;
  semicolon: boolean;
  /** `import x` and `import * as x` names. */
  whole: string[];
  named: { imported: string; local: string; typeOnly: boolean }[];
}

function importStatements(root: Node): ImportStatement[] {
  return root
    .children()
    .filter((c) => c.kind() === "import_statement")
    .map((node) => {
      const sourceNode = node.field("source")!;
      const statementType = node.children().some((c) => c.kind() === "type");
      const clause = node.children().find((c) => c.kind() === "import_clause");
      const whole: string[] = [];
      const named: ImportStatement["named"] = [];
      for (const part of clause?.children() ?? []) {
        if (part.kind() === "identifier") whole.push(part.text());
        if (part.kind() === "namespace_import") {
          const id = part.find({ rule: { kind: "identifier" } });
          if (id) whole.push(id.text());
        }
        if (part.kind() === "named_imports") {
          for (const spec of part.children().filter((c) => c.kind() === "import_specifier")) {
            const imported = spec.field("name")!.text();
            named.push({
              imported,
              local: spec.field("alias")?.text() ?? imported,
              typeOnly: statementType || spec.children().some((c) => c.kind() === "type"),
            });
          }
        }
      }
      return {
        node,
        source: sourceNode.text().slice(1, -1),
        quote: sourceNode.text()[0]!,
        semicolon: node.text().trimEnd().endsWith(";"),
        whole,
        named,
      };
    });
}

function patternNames(pattern: Node): string[] {
  if (pattern.kind() === "identifier") return [pattern.text()];
  return pattern
    .findAll({
      rule: {
        any: [
          { kind: "shorthand_property_identifier_pattern" },
          { kind: "identifier", inside: { kind: "pair_pattern", field: "value" } },
        ],
      },
    })
    .map((n) => n.text());
}

/** Names bound at module level by anything but a `vitest` or `@jest/globals` import. */
function moduleBindings(root: Node, imports: ImportStatement[]): Set<string> {
  const bound = new Set<string>();
  for (const statement of imports) {
    if (statement.source === "vitest" || statement.source === "@jest/globals") continue;
    for (const name of [...statement.whole, ...statement.named.map((s) => s.local)])
      bound.add(name);
  }
  for (const statement of root.children()) {
    const declaration =
      statement.kind() === "export_statement" ? statement.field("declaration") : statement;
    if (!declaration) continue;
    if (
      declaration.kind() === "function_declaration" ||
      declaration.kind() === "class_declaration"
    ) {
      const name = declaration.field("name")?.text();
      if (name) bound.add(name);
    }
    if (
      declaration.kind() === "lexical_declaration" ||
      declaration.kind() === "variable_declaration"
    ) {
      for (const declarator of declaration
        .children()
        .filter((c) => c.kind() === "variable_declarator")) {
        for (const name of patternNames(declarator.field("name")!)) bound.add(name);
      }
    }
  }
  return bound;
}

/** One edit that adds `names` to the file's `vitest` import, or a new import after the last one. */
function vitestImport(
  root: Node,
  imports: ImportStatement[],
  names: [string, boolean][],
): Edit | null {
  if (names.length === 0) return null;
  const spec = ([name, typeOnly]: [string, boolean]) => (typeOnly ? `type ${name}` : name);
  const existing = imports.find(
    (s) =>
      s.source === "vitest" &&
      s.whole.length === 0 &&
      !s.node.children().some((c) => c.kind() === "type"),
  );
  const namedNode = existing?.node.find({ rule: { kind: "named_imports" } });
  if (existing && namedNode) {
    const current = namedNode
      .children()
      .filter((c) => c.kind() === "import_specifier")
      .map((c) => c.text());
    return namedNode.replace(`{ ${[...current, ...names.map(spec)].join(", ")} }`);
  }
  const style = imports[0];
  const q = style?.quote ?? '"';
  const semi = style ? style.semicolon : /;\s*$/m.test(root.text());
  const text = `import { ${names.map(spec).join(", ")} } from ${q}vitest${q}${semi ? ";" : ""}`;
  const last = imports.at(-1);
  if (last) {
    const at = last.node.range().end.index;
    return { startPos: at, endPos: at, insertedText: `\n${text}` };
  }
  // Before the first statement, after leading comments and a "use strict" directive.
  const first = root
    .children()
    .find(
      (c) =>
        c.kind() !== "comment" &&
        c.kind() !== "hash_bang_line" &&
        !(c.kind() === "expression_statement" && c.child(0)?.kind() === "string"),
    );
  const at = first?.range().start.index ?? root.text().length;
  return { startPos: at, endPos: at, insertedText: `${text}\n\n` };
}

const TEST_PATH =
  /(^|\/)(__tests__|__mocks__|tests?)\/|\.(test|spec)\.[cm]?[jt]sx?$|setup[^/]*\.[cm]?[jt]sx?$/i;

const jestToVitest: FileCallback<Change[]> = (file) => {
  const mentionsJest = /\bjest\b/.test(file.text);
  if (!mentionsJest && !TEST_PATH.test(file.path)) return;
  const root = parse<TSX>(file).root();
  const imports = importStatements(root);
  const bound = moduleBindings(root, imports);
  if (bound.has("jest")) return [{ api: "jest", line: 1, skipped: "jest-is-a-local-name" }];

  const jestGlobals = imports.filter((s) => s.source === "@jest/globals");
  if (jestGlobals.some((s) => s.whole.length > 0)) {
    return [
      {
        api: "@jest/globals",
        line: line(jestGlobals[0]!.node),
        skipped: "jest-globals-not-named-import",
      },
    ];
  }
  if (/require\(\s*["']@jest\/globals["']\s*\)/.test(file.text)) {
    return [{ api: "@jest/globals", line: 1, skipped: "jest-globals-required" }];
  }
  if (jestGlobals.some((s) => s.named.some((x) => x.imported === "jest" && x.local !== "jest"))) {
    return [
      {
        api: "@jest/globals",
        line: line(jestGlobals[0]!.node),
        skipped: "jest-imported-under-another-name",
      },
    ];
  }

  const state: State = {
    edits: [],
    changes: [],
    values: new Set(),
    types: new Set(),
    asyncFunctions: new Map(),
  };
  const isTestFile = TEST_PATH.test(file.path) || jestGlobals.length > 0 || mentionsJest;

  jestMembers(root, state);
  if (/\.[cm]?tsx?$/.test(file.path))
    jestTypes(
      root,
      state,
      jestGlobals.some((s) => s.named.some((x) => x.imported === "jest")),
    );
  focusAndSkip(root, state, bound);
  doneCallbacks(root, state, bound);
  environmentDocblocks(root, state);
  failingTests(root, state, bound);
  lazyRequires(root, state);
  for (const fn of state.asyncFunctions.values()) {
    const at = fn.range().start.index;
    state.edits.push({ startPos: at, endPos: at, insertedText: "async " });
  }

  if (state.edits.length === 0 && jestGlobals.length === 0 && !isTestFile) {
    return state.changes.length ? state.changes : undefined;
  }
  if (isTestFile) usedGlobals(root, state, bound);

  // Imports from `@jest/globals` move to `vitest`, with `jest` as `vi`.
  const specifiers = new Map<string, boolean>();
  for (const statement of jestGlobals) {
    for (const s of statement.named) {
      // `vi` is added when a `jest` call is rewritten; a `jest` used only in types needs no `vi`.
      if (s.imported === "jest") continue;
      specifiers.set(s.imported, (specifiers.get(s.imported) ?? true) && s.typeOnly);
    }
  }
  for (const name of state.values) specifiers.set(name, false);
  for (const name of state.types) if (!specifiers.has(name)) specifiers.set(name, true);
  // Names imported from `vitest` already need nothing new.
  for (const statement of imports.filter((s) => s.source === "vitest")) {
    for (const s of statement.named)
      if (!s.typeOnly || specifiers.get(s.imported)) specifiers.delete(s.imported);
  }

  const sorted = [...specifiers.entries()].sort(
    ([a, at], [b, bt]) => Number(at) - Number(bt) || a.localeCompare(b),
  );
  if (jestGlobals.length > 0) {
    const [first, ...others] = jestGlobals;
    const clause = sorted.map(([name, typeOnly]) => (typeOnly ? `type ${name}` : name)).join(", ");
    const q = first!.quote;
    const statement = `import { ${clause} } from ${q}vitest${q}${first!.semicolon ? ";" : ""}`;
    state.edits.push(first!.node.replace(sorted.length > 0 ? statement : ""));
    for (const other of others) state.edits.push(other.node.replace(""));
    state.changes.push({ api: "@jest/globals", line: line(first!.node) });
    if (state.edits.length > 0) file.write(root.commitEdits(state.edits));
    return state.changes.length ? state.changes : undefined;
  }

  // The import goes in on the edited tree, so it never overlaps an edit at the same place.
  let edited: Node = root;
  if (state.edits.length > 0) edited = root.edited(state.edits) as Node;
  const edit = vitestImport(edited, importStatements(edited), sorted);
  if (edit) edited = edited.edited([edit]) as Node;
  if (edited !== root) file.write(edited.text());
  return state.changes.length ? state.changes : undefined;
};

export default jestToVitest;
