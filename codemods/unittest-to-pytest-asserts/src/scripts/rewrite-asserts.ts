import { parse } from "codemod/ast-grep";
import type { Edit, SgNode } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";
import type { FileCallback } from "codemod/workflow";

type Node = SgNode<Python>;

/** One entry per rewritten or skipped call, so the workflow can count them by kind. */
export interface AssertChange {
  kind: string;
  method: string;
  line: number;
  skipped?: string;
}

// Expressions that bind looser than a comparison, so they need parentheses as an operand.
const LOOSER_THAN_COMPARISON = new Set([
  "boolean_operator",
  "not_operator",
  "comparison_operator",
  "conditional_expression",
  "lambda",
  "named_expression",
  "generator_expression",
]);
// Expressions that need parentheses after `not`, or as the whole condition of an `assert`.
const LOOSER_THAN_NOT = new Set([
  "boolean_operator",
  "conditional_expression",
  "lambda",
  "named_expression",
  "generator_expression",
]);
const NEEDS_PARENS_ALONE = new Set(["named_expression", "generator_expression", "lambda"]);
// Line breaks inside these stay inside brackets, so the text needs no extra parentheses.
const BRACKETED = new Set([
  "parenthesized_expression",
  "call",
  "list",
  "tuple",
  "dictionary",
  "set",
  "list_comprehension",
  "set_comprehension",
  "dictionary_comprehension",
  "generator_expression",
]);

type Builder = (args: string[]) => string;

interface AssertSpec {
  /** Number of positional operands before the optional `msg`. */
  arity: number;
  build: Builder;
  kind: string;
}

function operand(node: Node, looser: Set<string>): string {
  const text = node.text();
  return looser.has(node.kind()) ? `(${text})` : text;
}

const compare =
  (op: string): Builder =>
  ([a, b]) =>
    `${a} ${op} ${b}`;

const BINARY: Record<string, string> = {
  assertEqual: "==",
  assertEquals: "==",
  failUnlessEqual: "==",
  assertDictEqual: "==",
  assertListEqual: "==",
  assertTupleEqual: "==",
  assertSetEqual: "==",
  assertSequenceEqual: "==",
  assertMultiLineEqual: "==",
  assertNotEqual: "!=",
  assertNotEquals: "!=",
  failIfEqual: "!=",
  assertIs: "is",
  assertIsNot: "is not",
  assertIn: "in",
  assertNotIn: "not in",
  assertGreater: ">",
  assertGreaterEqual: ">=",
  assertLess: "<",
  assertLessEqual: "<=",
};

const SPECS: Record<string, AssertSpec> = {
  ...Object.fromEntries(
    Object.entries(BINARY).map(([name, op]) => [
      name,
      { arity: 2, build: compare(op), kind: "compare" },
    ]),
  ),
  assertTrue: { arity: 1, build: ([a]) => a!, kind: "truthy" },
  assert_: { arity: 1, build: ([a]) => a!, kind: "truthy" },
  failUnless: { arity: 1, build: ([a]) => a!, kind: "truthy" },
  assertFalse: { arity: 1, build: ([a]) => `not ${a}`, kind: "falsy" },
  failIf: { arity: 1, build: ([a]) => `not ${a}`, kind: "falsy" },
  assertIsNone: { arity: 1, build: ([a]) => `${a} is None`, kind: "none" },
  assertIsNotNone: { arity: 1, build: ([a]) => `${a} is not None`, kind: "none" },
  assertIsInstance: { arity: 2, build: ([a, b]) => `isinstance(${a}, ${b})`, kind: "isinstance" },
  assertNotIsInstance: {
    arity: 2,
    build: ([a, b]) => `not isinstance(${a}, ${b})`,
    kind: "isinstance",
  },
  assertRegex: { arity: 2, build: ([s, r]) => `re.search(${r}, ${s})`, kind: "regex" },
  assertRegexpMatches: { arity: 2, build: ([s, r]) => `re.search(${r}, ${s})`, kind: "regex" },
  assertNotRegex: { arity: 2, build: ([s, r]) => `not re.search(${r}, ${s})`, kind: "regex" },
  assertNotRegexpMatches: {
    arity: 2,
    build: ([s, r]) => `not re.search(${r}, ${s})`,
    kind: "regex",
  },
};

const ALMOST: Record<string, "==" | "!="> = {
  assertAlmostEqual: "==",
  assertAlmostEquals: "==",
  failUnlessAlmostEqual: "==",
  assertNotAlmostEqual: "!=",
  assertNotAlmostEquals: "!=",
  failIfAlmostEqual: "!=",
};

// Context managers: unittest method -> pytest function and the keyword its regex becomes.
const CONTEXT: Record<string, { fn: string; regex: boolean }> = {
  assertRaises: { fn: "pytest.raises", regex: false },
  failUnlessRaises: { fn: "pytest.raises", regex: false },
  assertRaisesRegex: { fn: "pytest.raises", regex: true },
  assertRaisesRegexp: { fn: "pytest.raises", regex: true },
  assertWarns: { fn: "pytest.warns", regex: false },
  assertWarnsRegex: { fn: "pytest.warns", regex: true },
};

// Methods with no plain-assert equivalent that keeps the same meaning: reported, not rewritten.
const UNSUPPORTED = new Set([
  "assertCountEqual",
  "assertItemsEqual",
  "assertDictContainsSubset",
  "assertLogs",
  "assertNoLogs",
]);

interface Args {
  positional: Node[];
  keywords: Map<string, Node>;
}

function readArgs(argumentList: Node): Args | string {
  const positional: Node[] = [];
  const keywords = new Map<string, Node>();
  for (const child of argumentList.children()) {
    if (!child.isNamed()) continue;
    const kind = child.kind();
    if (kind === "comment") return "comment-in-arguments";
    if (kind === "list_splat" || kind === "dictionary_splat") return "star-arguments";
    if (kind === "keyword_argument") {
      const name = child.field("name")?.text();
      const value = child.field("value");
      if (!name || !value) return "unreadable-argument";
      keywords.set(name, value);
    } else {
      positional.push(child);
    }
  }
  return { positional, keywords };
}

/** `self.<name>(...)` inside a method whose first parameter is `self`. */
function selfMethod(call: Node): string | null {
  const fn = call.field("function");
  if (!fn || fn.kind() !== "attribute") return null;
  if (fn.field("object")?.text() !== "self") return null;
  return fn.field("attribute")?.text() ?? null;
}

function assertStatement(condition: string, msg: Node | undefined): string {
  // A condition over several lines needs parentheses to stay one statement.
  const cond = condition.includes("\n") ? `(${condition})` : condition;
  if (!msg) return `assert ${cond}`;
  const message = operand(msg, NEEDS_PARENS_ALONE);
  const wrap = message.includes("\n") && !BRACKETED.has(msg.kind());
  return `assert ${cond}, ${wrap ? `(${message})` : message}`;
}

function rewriteAssert(name: string, args: Args): string | { skipped: string } {
  const almost = ALMOST[name];
  if (almost) {
    const [a, b, placesArg, msgArg] = args.positional;
    if (!a || !b) return { skipped: "missing-operands" };
    const places = args.keywords.get("places") ?? placesArg;
    const delta = args.keywords.get("delta");
    const msg = args.keywords.get("msg") ?? msgArg;
    if (args.keywords.size > [places, delta, args.keywords.get("msg")].filter(Boolean).length) {
      return { skipped: "unknown-keyword" };
    }
    if (places && delta) return { skipped: "places-and-delta" };
    const diff = `abs(${operand(a, LOOSER_THAN_COMPARISON)} - ${operand(b, LOOSER_THAN_COMPARISON)})`;
    const condition = delta
      ? `${diff} ${almost === "==" ? "<=" : ">"} ${operand(delta, LOOSER_THAN_COMPARISON)}`
      : `round(${diff}, ${places ? places.text() : "7"}) ${almost} 0`;
    return assertStatement(condition, msg);
  }

  const spec = SPECS[name];
  if (!spec) return { skipped: "unsupported-method" };
  for (const key of args.keywords.keys()) {
    if (key !== "msg") return { skipped: "unknown-keyword" };
  }
  const operands = args.positional.slice(0, spec.arity);
  if (operands.length < spec.arity) return { skipped: "missing-operands" };
  if (args.positional.length > spec.arity + 1) return { skipped: "too-many-arguments" };
  const msg = args.keywords.get("msg") ?? args.positional[spec.arity];
  const looser =
    spec.kind === "falsy"
      ? LOOSER_THAN_NOT
      : spec.kind === "truthy"
        ? NEEDS_PARENS_ALONE
        : LOOSER_THAN_COMPARISON;
  // isinstance()/re.search() take their operands as call arguments, which need no parentheses.
  const texts = operands.map((node) =>
    spec.kind === "isinstance" || spec.kind === "regex" ? node.text() : operand(node, looser),
  );
  return assertStatement(spec.build(texts), msg);
}

/** `self.assertRaises(E, ...)` as a context manager: `pytest.raises(E, ...)`. */
function rewriteContextCall(name: string, args: Args): string | { skipped: string } {
  const spec = CONTEXT[name]!;
  if (args.keywords.size > 0) return { skipped: "keyword-in-context-manager" };
  const [expected, regex, ...rest] = args.positional;
  if (!expected || rest.length > 0) return { skipped: "unexpected-arguments" };
  if (spec.regex) {
    if (!regex) return { skipped: "missing-operands" };
    return `${spec.fn}(${expected.text()}, match=${regex.text()})`;
  }
  if (regex) return { skipped: "unexpected-arguments" };
  return `${spec.fn}(${expected.text()})`;
}

/** `self.assertRaises(E, fn, *args)` as a statement: a `with pytest.raises(E):` block. */
function rewriteCallableForm(
  name: string,
  args: Args,
  indent: string,
): string | { skipped: string } {
  const spec = CONTEXT[name]!;
  if ([...args.keywords.keys()].some((key) => key === "msg"))
    return { skipped: "msg-not-supported" };
  const count = spec.regex ? 3 : 2;
  if (args.positional.length < count) return { skipped: "missing-operands" };
  const [expected, second, third, ...callArgs] = args.positional;
  const regex = spec.regex ? second : undefined;
  const callee = spec.regex ? third! : second!;
  const passed = [
    ...(spec.regex ? callArgs : [third, ...callArgs].filter((n): n is Node => !!n)),
  ].map((n) => n.text());
  for (const [key, value] of args.keywords) passed.push(`${key}=${value.text()}`);
  const manager = regex
    ? `${spec.fn}(${expected!.text()}, match=${regex.text()})`
    : `${spec.fn}(${expected!.text()})`;
  return `with ${manager}:\n${indent}    ${operand(callee, NEEDS_PARENS_ALONE)}(${passed.join(", ")})`;
}

function insideMethod(node: Node): boolean {
  const fn = node.ancestors().find((a) => a.kind() === "function_definition");
  if (!fn) return false;
  const first = fn
    .field("parameters")
    ?.children()
    .find((c) => c.isNamed());
  return first?.text() === "self";
}

/** One edit that adds `import <name>` lines after the module's last top-level import. */
function ensureImports(program: Node, names: string[]): Edit | null {
  const statements = program.children();
  const imported = new Set(
    statements
      .filter((s) => s.kind() === "import_statement")
      .flatMap((s) =>
        s
          .children()
          .filter((c) => c.kind() === "dotted_name")
          .map((c) => c.text()),
      ),
  );
  const missing = names.filter((name) => !imported.has(name));
  if (missing.length === 0) return null;
  const lines = missing.map((name) => `import ${name}`).join("\n");
  const imports = statements.filter((s) =>
    ["import_statement", "import_from_statement", "future_import_statement"].includes(s.kind()),
  );
  // Zero-width inserts, so they never overlap an edit inside the statement next to them.
  const insertAt = (index: number, text: string): Edit => ({
    startPos: index,
    endPos: index,
    insertedText: text,
  });
  const last = imports.at(-1);
  if (last) return insertAt(last.range().end.index, `\n${lines}`);
  const first = statements.find((s) => s.isNamed() && s.kind() !== "comment");
  if (!first) return null;
  // Keep a module docstring first.
  if (first.kind() === "expression_statement" && first.child(0)?.kind() === "string") {
    return insertAt(first.range().end.index, `\n\n${lines}`);
  }
  return insertAt(first.range().start.index, `${lines}\n\n`);
}

interface Pass {
  edits: Edit[];
  changes: AssertChange[];
  needs: Set<string>;
}

function selfCalls(root: Node): { call: Node; name: string }[] {
  return root
    .findAll({
      rule: {
        kind: "call",
        has: { field: "function", kind: "attribute", has: { field: "object", regex: "^self$" } },
      },
    })
    .flatMap((call) => {
      const name = selfMethod(call);
      return name && /^(assert|fail)/.test(name) && insideMethod(call) ? [{ call, name }] : [];
    });
}

function record(
  pass: Pass,
  result: string | { skipped: string },
  target: Node,
  method: string,
  kind: string,
  needed: string[],
) {
  const line = target.range().start.line + 1;
  if (typeof result === "string") {
    pass.edits.push(target.replace(result));
    pass.changes.push({ kind, method, line });
    for (const n of needed) pass.needs.add(n);
  } else {
    pass.changes.push({ kind: "skipped", method, line, skipped: result.skipped });
  }
}

/** Pass 1: `with self.assertRaises(E) as cm:` becomes `with pytest.raises(E) as cm:`, and `cm.exception` `cm.value`. */
function contextManagers(root: Node, pass: Pass) {
  for (const { call, name } of selfCalls(root)) {
    if (!CONTEXT[name]) continue;
    const parent = call.parent();
    const asPattern = parent?.kind() === "as_pattern" ? parent : null;
    const withItem = asPattern ? asPattern.parent() : parent;
    if (withItem?.kind() !== "with_item") continue;
    const argumentList = call.field("arguments");
    const args = argumentList ? readArgs(argumentList) : "unreadable-argument";
    if (typeof args === "string") {
      record(pass, { skipped: args }, call, name, "raises", []);
      continue;
    }
    const alias = asPattern?.field("alias")?.text();
    if (alias && CONTEXT[name]!.fn === "pytest.warns") {
      // pytest.warns records warnings differently from assertWarns' context object.
      record(pass, { skipped: "warns-context-object" }, call, name, "raises", []);
      continue;
    }
    const result = rewriteContextCall(name, args);
    record(pass, result, call, name, "raises", ["pytest"]);
    if (typeof result !== "string" || !alias) continue;
    const method = call.ancestors().find((a) => a.kind() === "function_definition");
    const uses =
      method?.findAll({
        rule: { kind: "attribute", has: { field: "object", regex: `^${alias}$` } },
      }) ?? [];
    for (const use of uses) {
      const attribute = use.field("attribute");
      if (attribute?.text() === "exception") pass.edits.push(attribute.replace("value"));
    }
  }
}

/** Pass 2: statement-level assertions, `self.fail()`, and the callable form of `assertRaises`. */
function statements(root: Node, pass: Pass) {
  for (const { call, name } of selfCalls(root)) {
    const parent = call.parent();
    const statement = parent?.kind() === "expression_statement" ? parent : null;
    const inWith = parent?.kind() === "with_item" || parent?.kind() === "as_pattern";
    if (CONTEXT[name] && inWith) continue;
    const known =
      name === "fail" || CONTEXT[name] || SPECS[name] || ALMOST[name] || UNSUPPORTED.has(name);
    if (!known) continue;
    if (UNSUPPORTED.has(name)) {
      record(pass, { skipped: "no-plain-assert-equivalent" }, call, name, "unsupported", []);
      continue;
    }
    if (!statement) {
      record(pass, { skipped: "not-a-statement" }, call, name, "assert", []);
      continue;
    }
    const argumentList = call.field("arguments");
    const args = argumentList ? readArgs(argumentList) : "unreadable-argument";
    if (typeof args === "string") {
      record(pass, { skipped: args }, call, name, "assert", []);
      continue;
    }
    if (name === "fail") {
      const text = argumentList!.text();
      record(pass, `pytest.fail(${text.slice(1, -1).trim()})`, call, name, "fail", ["pytest"]);
    } else if (CONTEXT[name]) {
      const indent = " ".repeat(statement.range().start.column);
      record(pass, rewriteCallableForm(name, args, indent), statement, name, "raises", ["pytest"]);
    } else {
      const kind = ALMOST[name] ? "almost" : SPECS[name]!.kind;
      record(
        pass,
        rewriteAssert(name, args),
        statement,
        name,
        kind,
        kind === "regex" ? ["re"] : [],
      );
    }
  }
}

const rewriteAsserts: FileCallback<AssertChange[]> = (file) => {
  // Token gate: only files that call a unittest assertion through self.
  if (!/\bself\.(assert|fail)/.test(file.text)) return;
  let root = parse<Python>(file).root();
  const pass: Pass = { edits: [], changes: [], needs: new Set() };

  contextManagers(root, pass);
  let changed = pass.edits.length > 0;
  // Assertions inside a `with` body may read `cm.exception`: edit them on the renamed tree.
  if (changed) root = root.edited(pass.edits);
  pass.edits = [];
  statements(root, pass);
  changed ||= pass.edits.length > 0;

  if (!changed) return pass.changes.length ? pass.changes : undefined;
  const importEdit = ensureImports(root, [...pass.needs].sort());
  if (importEdit) pass.edits.push(importEdit);
  file.write(root.commitEdits(pass.edits));
  return pass.changes;
};

export default rewriteAsserts;
