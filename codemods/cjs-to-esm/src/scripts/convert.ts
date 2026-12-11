import { parse } from "codemod/ast-grep";
import type { Edit } from "codemod/ast-grep";
import type JS from "codemod/ast-grep/langs/javascript";
import { files } from "codemod/files";
import type { WorkflowFile } from "codemod/workflow";
import { planExports, stemOf } from "./exports.ts";
import { describeModule } from "./scan.ts";
import {
  type Change,
  type ModuleInfo,
  type Node,
  type Project,
  Names,
  allIdentifiers,
  declaredNames,
  esmSpecifier,
  insideFunction,
  isBuiltin,
  isMember,
  isRelative,
  line,
  named,
  renamedPath,
  requireCall,
  resolveRelative,
  stringValue,
  topStatement,
} from "./shared.ts";

const CONTROL = new Set([
  "if_statement",
  "for_statement",
  "for_in_statement",
  "while_statement",
  "do_statement",
  "try_statement",
  "switch_statement",
  "labeled_statement",
  "statement_block",
  "throw_statement",
  "with_statement",
]);

interface Target {
  /** The specifier the ES module uses. */
  spec: string;
  /** How `module.exports` of the target is imported. */
  style: "default" | "namespace" | "json";
  /** Names the target exports, or every name for builtins. */
  names: Set<string> | "all";
  /** A local module this run converts to `export default`. */
  convertedDefault?: boolean;
  unresolved?: boolean;
}

function target(fromFile: string, spec: string, project: Project): Target {
  if (isBuiltin(spec)) return { spec, style: "default", names: "all" };
  if (!isRelative(spec)) return { spec, style: "default", names: new Set() };
  const resolved = resolveRelative(fromFile, spec);
  if (!resolved) return { spec, style: "default", names: new Set(), unresolved: true };
  const info: ModuleInfo | undefined = project[resolved];
  const path = info?.keep ? renamedPath(resolved) : resolved;
  const esmSpec = esmSpecifier(fromFile, spec, path);
  if (resolved.endsWith(".json")) return { spec: esmSpec, style: "json", names: new Set() };
  if (!info || info.kind === "commonjs")
    return { spec: esmSpec, style: "default", names: new Set() };
  if (info.kind === "default") {
    return { spec: esmSpec, style: "default", names: new Set(info.names), convertedDefault: true };
  }
  return { spec: esmSpec, style: "namespace", names: new Set(info.names) };
}

function isBarrier(statement: Node) {
  if (CONTROL.has(statement.kind())) return true;
  if (statement.kind() !== "expression_statement") return false;
  const expression = named(statement)[0];
  if (!expression) return false;
  if (expression.kind() === "string" || requireCall(expression) !== undefined) return false;
  if (expression.kind() === "assignment_expression") {
    let left = expression.field("left");
    while (left?.kind() === "member_expression" && !isMember(left, "module", "exports"))
      left = left.field("object");
    if (
      left &&
      (isMember(left, "module", "exports") ||
        (left.kind() === "identifier" && left.text() === "exports"))
    ) {
      return false;
    }
  }
  return true;
}

/** Why a require can't become an import, or undefined when it can. */
function whyNotHoisted(call: Node, statement: Node, afterCode: boolean): string | undefined {
  if (insideFunction(call)) return "require-in-function";
  if (CONTROL.has(statement.kind())) return "conditional-require";
  for (const ancestor of call.ancestors()) {
    if (ancestor.id() === statement.id()) break;
    const kind = ancestor.kind();
    if (kind === "ternary_expression" || kind === "statement_block") return "conditional-require";
    if (
      kind === "binary_expression" &&
      /^(&&|\|\||\?\?)$/.test(ancestor.field("operator")?.text() ?? "")
    ) {
      return "conditional-require";
    }
  }
  if (afterCode) return "require-after-code";
  return undefined;
}

function reassigned(root: Node, name: string) {
  return root
    .findAll({
      rule: {
        any: [
          { kind: "assignment_expression" },
          { kind: "augmented_assignment_expression" },
          { kind: "update_expression" },
        ],
      },
    })
    .some((node) => {
      const left = node.kind() === "update_expression" ? named(node)[0] : node.field("left");
      return left?.kind() === "identifier" && left.text() === name;
    });
}

/** The names a destructuring pattern binds. */
function patternNames(pattern: Node) {
  return pattern
    .findAll({
      rule: { any: [{ kind: "identifier" }, { kind: "shorthand_property_identifier_pattern" }] },
    })
    .map((node) => node.text());
}

interface Style {
  semi: string;
}

function importLine(clause: string | undefined, quote: string, t: Target, style: Style) {
  const attrs = t.style === "json" ? ' with { type: "json" }' : "";
  const from = `${quote}${t.spec}${quote}`;
  return clause
    ? `import ${clause} from ${from}${attrs}${style.semi}`
    : `import ${from}${attrs}${style.semi}`;
}

function quoteOf(call: Node) {
  return named(call.field("arguments"))[0]!.text()[0]!;
}

/** `{ a, b: c }` as import specifiers, when every property is a plain rename. */
function specifiers(pattern: Node, names: Set<string> | "all"): string | undefined {
  const parts: string[] = [];
  for (const property of named(pattern)) {
    if (property.kind() === "shorthand_property_identifier_pattern") {
      parts.push(property.text());
    } else if (property.kind() === "pair_pattern") {
      const key = property.field("key");
      const value = property.field("value");
      if (key?.kind() !== "property_identifier" || value?.kind() !== "identifier") return undefined;
      parts.push(key.text() === value.text() ? key.text() : `${key.text()} as ${value.text()}`);
    } else return undefined;
  }
  const imported = parts.map((part) => part.split(" as ")[0]!);
  if (names !== "all" && !imported.every((name) => names.has(name))) return undefined;
  return parts.length ? `{ ${parts.join(", ")} }` : undefined;
}

function fileStyle(root: Node): Style {
  const statements = named(root).filter((statement) =>
    ["expression_statement", "lexical_declaration", "variable_declaration"].includes(
      statement.kind(),
    ),
  );
  const withSemi = statements.filter((statement) =>
    statement.text().trimEnd().endsWith(";"),
  ).length;
  return { semi: withSemi * 2 >= statements.length ? ";" : "" };
}

function requires(root: Node, path: string, project: Project, changes: Change[]): Edit[] {
  const style = fileStyle(root);
  const names = new Names(allIdentifiers(root));
  const statements = named(root);
  const afterCode = new Map<number, boolean>();
  let seenCode = false;
  for (const statement of statements) {
    afterCode.set(statement.id(), seenCode);
    if (isBarrier(statement)) seenCode = true;
  }
  const calls = root.findAll({
    rule: {
      kind: "call_expression",
      has: { field: "function", kind: "identifier", regex: "^require$" },
    },
  });
  const byStatement = new Map<number, { statement: Node; calls: Node[] }>();
  for (const call of calls) {
    const statement = topStatement(call);
    const group = byStatement.get(statement.id()) ?? { statement, calls: [] };
    group.calls.push(call);
    byStatement.set(statement.id(), group);
  }

  const edits: Edit[] = [];
  for (const { statement, calls: group } of byStatement.values()) {
    const inner: Edit[] = [];
    const imports: string[] = [];
    const hoisted: { call: Node; spec: string; target: Target }[] = [];
    for (const call of group) {
      const spec = requireCall(call);
      if (spec === undefined) {
        changes.push({ rule: "require", line: line(call), skipped: "dynamic-require" });
        continue;
      }
      const t = target(path, spec, project);
      const reason = t.unresolved
        ? "unresolved-require"
        : whyNotHoisted(call, statement, afterCode.get(statement.id()) ?? false);
      if (reason) {
        const fixed = keptRequire(call, t);
        if (fixed) inner.push(fixed);
        changes.push({ rule: "require", line: line(call), skipped: reason });
      } else {
        hoisted.push({ call, spec, target: t });
      }
    }
    if (!hoisted.length) {
      edits.push(...inner);
      continue;
    }

    // `const x = require("x")`, `const { a } = require("x")`, `const a = require("x").a`
    const declaration =
      statement.kind() === "lexical_declaration" || statement.kind() === "variable_declaration";
    const keyword = statement.child(0)!.text();
    if (declaration && !inner.length) {
      const lines: string[] = [];
      let simple = true;
      for (const declarator of named(statement)) {
        const value = declarator.field("value");
        const name = declarator.field("name")!;
        const call = value && hoisted.find((h) => h.call.id() === value.id());
        const member =
          value?.kind() === "member_expression" &&
          value.field("property")?.kind() === "property_identifier" &&
          hoisted.find((h) => h.call.id() === value.field("object")?.id());
        if (call && name.kind() === "identifier" && !reassigned(root, name.text())) {
          const clause = call.target.style === "namespace" ? `* as ${name.text()}` : name.text();
          lines.push(importLine(clause, quoteOf(call.call), call.target, style));
        } else if (call && name.kind() === "object_pattern" && call.target.style !== "json") {
          const clause = specifiers(name, call.target.names);
          if (clause && !patternNames(name).some((bound) => reassigned(root, bound))) {
            lines.push(importLine(clause, quoteOf(call.call), call.target, style));
          } else {
            const local = names.fresh(stemFor(call.spec, call.target));
            const clause2 = call.target.style === "namespace" ? `* as ${local}` : local;
            lines.push(importLine(clause2, quoteOf(call.call), call.target, style));
            lines.push(`${keyword} ${name.text()} = ${local}${style.semi}`);
          }
        } else if (member && name.kind() === "identifier" && !reassigned(root, name.text())) {
          const property = value!.field("property")!.text();
          const t = member.target;
          if (t.style !== "json" && (t.names === "all" || t.names.has(property))) {
            const clause =
              property === name.text() ? `{ ${property} }` : `{ ${property} as ${name.text()} }`;
            lines.push(importLine(clause, quoteOf(member.call), t, style));
          } else {
            const local = names.fresh(stemFor(member.spec, t));
            lines.push(
              importLine(
                t.style === "namespace" ? `* as ${local}` : local,
                quoteOf(member.call),
                t,
                style,
              ),
            );
            lines.push(`${keyword} ${name.text()} = ${local}.${property}${style.semi}`);
          }
        } else {
          simple = false;
          break;
        }
      }
      if (simple && lines.length) {
        edits.push(statement.replace(lines.join("\n")));
        for (const h of hoisted) changes.push({ rule: "require", line: line(h.call) });
        continue;
      }
    }

    // `require("x");`
    const only = named(statement)[0];
    if (
      statement.kind() === "expression_statement" &&
      hoisted.length === 1 &&
      only?.id() === hoisted[0]!.call.id()
    ) {
      const h = hoisted[0]!;
      edits.push(statement.replace(importLine(undefined, quoteOf(h.call), h.target, style)));
      changes.push({ rule: "require", line: line(h.call) });
      continue;
    }

    // Anything else: import under a new name and use the name where the call was.
    for (const h of hoisted) {
      const local = names.fresh(stemFor(h.spec, h.target));
      imports.push(
        importLine(
          h.target.style === "namespace" ? `* as ${local}` : local,
          quoteOf(h.call),
          h.target,
          style,
        ),
      );
      const assignment = h.call.parent();
      if (
        assignment?.kind() === "assignment_expression" &&
        isMember(assignment.field("left")!, "module", "exports") &&
        h.target.names !== "all" &&
        h.target.names.size &&
        h.target.style !== "json"
      ) {
        imports.push(
          `export * from ${quoteOf(h.call)}${h.target.spec}${quoteOf(h.call)}${style.semi}`,
        );
      }
      inner.push(h.call.replace(local));
      changes.push({ rule: "require", line: line(h.call) });
    }
    edits.push(statement.replace(`${imports.join("\n")}\n${statement.commitEdits(inner)}`));
  }
  return edits;
}

function stemFor(spec: string, t: Target) {
  const path = t.spec
    .replace(/\/(index)?(\.[cm]?js|\.json)?$/, "")
    .replace(/\.([cm]?js|json)$/, "");
  const last = path
    .split("/")
    .filter((part) => part && part !== "." && part !== "..")
    .pop();
  return last ?? spec.replace(/^@[^/]+\//, "");
}

/** A require that stays (through `createRequire`), pointed at the file's new name. */
function keptRequire(call: Node, t: Target): Edit | undefined {
  const argument = named(call.field("arguments"))[0];
  const spec = stringValue(argument);
  if (!argument || spec === undefined || t.unresolved || !isRelative(spec)) return undefined;
  if (spec === t.spec && !t.convertedDefault) return undefined;
  const quote = argument.text()[0];
  return call.replace(`require(${quote}${t.spec}${quote})${t.convertedDefault ? ".default" : ""}`);
}

function removeStatement(statement: Node): Edit {
  const next = statement.next();
  const end = next ? next.range().start.index : statement.range().end.index;
  return { startPos: statement.range().start.index, endPos: end, insertedText: "" };
}

function globals(root: Node, changes: Change[]): Edit[] {
  const edits: Edit[] = [];
  const declared = declaredNames(root);
  for (const [name, replacement] of [
    ["__dirname", "import.meta.dirname"],
    ["__filename", "import.meta.filename"],
  ] as const) {
    if (declared.has(name)) {
      changes.push({ rule: name, line: 1, skipped: "declared-in-file" });
      continue;
    }
    for (const node of root.findAll({ rule: { kind: "identifier", regex: `^${name}$` } })) {
      edits.push(node.replace(replacement));
      changes.push({ rule: name, line: line(node) });
    }
  }
  const first = named(root)[0];
  if (
    first?.kind() === "expression_statement" &&
    /^["']use strict["'];?$/.test(first.text().trim())
  ) {
    edits.push(removeStatement(first));
    changes.push({ rule: "use strict", line: line(first) });
  }
  return edits;
}

/** `const require = createRequire(import.meta.url)` for requires that stay. */
function createRequireHeader(root: Node, style: Style): Edit | undefined {
  const uses = root.findAll({ rule: { kind: "identifier", regex: "^require$" } });
  if (!uses.length) return undefined;
  const statements = named(root).filter((statement) => statement.kind() !== "hash_bang_line");
  const firstUse = Math.min(
    ...uses.map((use) => statements.findIndex((s) => s.id() === topStatement(use).id())),
  );
  const header = `import { createRequire } from "node:module"${style.semi}\nconst require = createRequire(import.meta.url)${style.semi}`;
  const before = statements.slice(0, firstUse === -1 ? statements.length : firstUse);
  const anchor = [...before].reverse().find((s) => s.kind() === "import_statement");
  if (anchor) {
    const end = anchor.range().end.index;
    return { startPos: end, endPos: end, insertedText: `\n${header}` };
  }
  const start = statements[0]!.range().start.index;
  return { startPos: start, endPos: start, insertedText: `${header}\n\n` };
}

/** Relative requires in a file that stays CommonJS, pointed at what the run made of their targets. */
function commonJsRequires(root: Node, path: string, project: Project, changes: Change[]) {
  const edits: Edit[] = [];
  for (const call of root.findAll({
    rule: {
      kind: "call_expression",
      has: { field: "function", kind: "identifier", regex: "^require$" },
    },
  })) {
    const spec = requireCall(call);
    if (spec === undefined || !isRelative(spec)) continue;
    const edit = keptRequire(call, target(path, spec, project));
    if (edit) {
      edits.push(edit);
      changes.push({ rule: "require in CommonJS file", line: line(call) });
    }
  }
  return edits;
}

export function convert(file: WorkflowFile, project: Project): Change[] | undefined {
  const info = project[file.path];
  if (!info || info.kind === "esm") return undefined;
  const changes: Change[] = [];
  let root = parse<JS>(file).root();

  if (info.kind === "commonjs") {
    const edits = commonJsRequires(root, file.path, project, changes);
    if (edits.length) file.write(root.commitEdits(edits));
    if (info.keep) {
      file.rename(renamedPath(file.path));
      changes.push({ rule: "stays CommonJS, renamed to .cjs", line: 1, skipped: info.keep });
    }
    return changes.length ? changes : undefined;
  }

  const style = fileStyle(root);
  for (const member of root.findAll({
    rule: {
      kind: "member_expression",
      has: { field: "object", kind: "identifier", regex: "^require$" },
    },
  })) {
    changes.push({
      rule: `require.${member.field("property")?.text()}`,
      line: line(member),
      skipped: "kept-through-createRequire",
    });
  }
  const requireEdits = requires(root, file.path, project, changes);
  if (requireEdits.length) root = root.edited(requireEdits);

  const plan = planExports(root, stemOf(file.path));
  if (plan.keep) throw new Error(`exports changed shape while converting: ${plan.keep}`);
  changes.push(...plan.changes);
  const edits = [...plan.edits, ...globals(root, changes)];
  if (edits.length) root = root.edited(edits);
  if (plan.tail.length) {
    const exports = plan.tail.map((tail) => tail + style.semi).join("\n");
    root = parse<JS>(`${root.text().trimEnd()}\n${exports}\n`, { language: "javascript" }).root();
  }

  const header = createRequireHeader(root, style);
  if (header) {
    root = root.edited([header]);
    changes.push({ rule: "createRequire", line: 1 });
  }
  const text = root.text();
  if (text !== file.text) file.write(text);
  return changes.length ? changes : undefined;
}

/**
 * The convert step on its own, for `codemod jssg test --callback`. It maps the
 * target's modules itself from the files as they stand, so a file converted
 * earlier in the same run counts as an ES module; the workflow maps them first.
 */
export default function convertFile(file: WorkflowFile) {
  const project: Project = {};
  for (const path of [...files.list("**/*.js"), ...files.list("**/*.cjs")]) {
    if (path.includes("node_modules/")) continue;
    const info = describeModule(path, () =>
      parse<JS>(files.read(path), { language: "javascript" }).root(),
    );
    if (info) project[path] = info;
  }
  return convert(file, project);
}
