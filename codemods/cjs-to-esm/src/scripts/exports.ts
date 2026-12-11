import type { Edit } from "codemod/ast-grep";
import {
  type Change,
  type Node,
  declaredNames,
  declarations,
  insideFunction,
  isIdentifierName,
  isMember,
  line,
  Names,
  allIdentifiers,
  named,
  topLevelNames,
  camelCase,
} from "./shared.ts";

/** How a file's `module.exports` / `exports` become ES exports. */
export interface ExportsPlan {
  kind: "default" | "named" | "none";
  /** Named exports the file will have. */
  names: string[];
  /** Why the file has to stay CommonJS. */
  keep?: string;
  edits: Edit[];
  /** Appended at the end of the file. */
  tail: string[];
  changes: Change[];
}

interface Ref {
  /** `module.exports` or `exports`. */
  node: Node;
  start: number;
  /** For `<ref>.name` */
  member?: Node;
  name?: string;
  /** The assignment when the ref (or `ref.name`) is written. */
  write?: Node;
  /** The write is a whole statement of the program. */
  topLevelWrite?: boolean;
}

function exportRefs(root: Node): Ref[] {
  const refs: Ref[] = [];
  const nodes = root.findAll({
    rule: {
      any: [
        {
          kind: "member_expression",
          has: { field: "object", kind: "identifier", regex: "^module$" },
        },
        { kind: "identifier", regex: "^exports$" },
      ],
    },
  });
  for (const node of nodes) {
    if (node.kind() === "member_expression" && !isMember(node, "module", "exports")) continue;
    if (node.kind() === "identifier") {
      const parent = node.parent();
      if (parent && isMember(parent, "module", "exports")) continue;
    }
    const ref: Ref = { node, start: node.range().start.index };
    const parent = node.parent();
    let target = node;
    if (parent?.kind() === "member_expression" && parent.field("object")?.id() === node.id()) {
      ref.member = parent;
      ref.name = parent.field("property")?.text();
      target = parent;
    }
    const holder = target.parent();
    if (
      holder &&
      (holder.kind() === "assignment_expression" ||
        holder.kind() === "augmented_assignment_expression") &&
      holder.field("left")?.id() === target.id()
    ) {
      ref.write = holder;
      const statement = holder.parent();
      ref.topLevelWrite =
        holder.kind() === "assignment_expression" &&
        statement?.kind() === "expression_statement" &&
        statement.parent()?.kind() === "program";
    } else if (holder?.kind() === "update_expression") {
      ref.write = holder;
    }
    refs.push(ref);
  }
  return refs;
}

function semi(statement: Node) {
  return statement.text().trimEnd().endsWith(";") ? ";" : "";
}

/** The module's `module` uses other than `module.exports`, and other things ESM can't express. */
export function keepReason(root: Node): string | undefined {
  const declared = declaredNames(root);
  for (const name of ["require", "module", "exports"]) {
    if (declared.has(name)) return `declares-${name}`;
  }
  for (const node of root.findAll({ rule: { kind: "identifier", regex: "^module$" } })) {
    const parent = node.parent();
    if (parent && isMember(parent, "module", "exports")) continue;
    if (parent?.kind() === "member_expression" && parent.field("object")?.id() === node.id()) {
      return `module.${parent.field("property")?.text()}`;
    }
    const compared =
      parent?.kind() === "binary_expression" && parent.text().includes("require.main");
    return compared ? "require.main === module" : "module-as-value";
  }
  for (const node of root.findAll({ rule: { kind: "this" } })) {
    if (!insideFunction(node)) {
      return "top-level-this";
    }
  }
  return undefined;
}

function isTopLevel(node: Node) {
  return node.parent()?.kind() === "program";
}

/** Plans the export edits; `stem` names a binding when one is needed. */
export function planExports(root: Node, stem: string): ExportsPlan {
  const plan: ExportsPlan = { kind: "none", names: [], edits: [], tail: [], changes: [] };
  const refs = exportRefs(root);
  if (!refs.length) return plan;
  const keep = (reason: string): ExportsPlan => ({
    ...plan,
    keep: reason,
    edits: [],
    tail: [],
    changes: [],
  });

  const reassignments = refs.filter((ref) => !ref.member && ref.write);
  const moduleReassignments = reassignments.filter(
    (ref) => ref.node.kind() === "member_expression",
  );
  if (moduleReassignments.length > 1) return keep("module.exports-reassigned");
  const topNames = topLevelNames(root);
  const names = new Names(allIdentifiers(root));
  const ending = (statement: Node) => semi(statement);

  if (moduleReassignments.length === 1) {
    plan.kind = "default";
    const assignment = moduleReassignments[0]!.write!;
    // `exports = module.exports = X` or `module.exports = exports = X` re-point `exports` too.
    let outer = assignment;
    let right = assignment.field("right")!;
    let aliasesExports = false;
    const parent = assignment.parent();
    if (
      parent?.kind() === "assignment_expression" &&
      parent.field("right")?.id() === assignment.id() &&
      parent.field("left")?.kind() === "identifier" &&
      parent.field("left")?.text() === "exports"
    ) {
      outer = parent;
      aliasesExports = true;
    }
    if (right.kind() === "assignment_expression" && right.field("left")?.text() === "exports") {
      aliasesExports = true;
      right = right.field("right")!;
    }
    const holder = outer.parent();
    let statement: Node;
    let declaredAs: string | undefined;
    if (holder?.kind() === "expression_statement" && isTopLevel(holder)) {
      statement = holder;
    } else if (
      holder?.kind() === "variable_declarator" &&
      holder.field("value")?.id() === outer.id() &&
      holder.field("name")?.kind() === "identifier" &&
      holder.parent() &&
      isTopLevel(holder.parent()!) &&
      named(holder.parent()).length === 1
    ) {
      statement = holder.parent()!;
      declaredAs = holder.field("name")!.text();
    } else {
      return keep("module.exports-assigned-inside-code");
    }

    const otherExportsReassigned = reassignments.some(
      (ref) =>
        ref.node.kind() === "identifier" &&
        ref.write!.id() !== outer.id() &&
        ref.write!.id() !== right.parent()?.id(),
    );
    if (otherExportsReassigned) return keep("exports-reassigned");
    const statementStart = statement.range().start.index;
    const statementEnd = statement.range().end.index;
    const inStatement = (ref: Ref) => ref.start >= statementStart && ref.start < statementEnd;
    const others = refs.filter(
      (ref) =>
        ref !== moduleReassignments[0] &&
        !(
          ref.node.kind() === "identifier" &&
          ref.write &&
          (ref.write.id() === outer.id() || ref.write.id() === right.parent()?.id())
        ),
    );
    for (const ref of others) {
      if (ref.node.kind() === "identifier" && !aliasesExports && !inStatement(ref))
        return keep("mixed-exports");
    }

    // The binding that stands for `module.exports` from here on.
    let binding: string | undefined =
      declaredAs ?? (right.kind() === "identifier" ? right.text() : undefined);
    const fnName =
      right.kind() === "function_expression" ||
      right.kind() === "class" ||
      right.kind() === "generator_function"
        ? right.children().find((child) => child.kind() === "identifier")
        : undefined;
    const namedDeclaration =
      !declaredAs && fnName && !topNames.has(fnName.text()) ? fnName.text() : undefined;
    binding ??= namedDeclaration;

    const before = others.filter((ref) => ref.start < statementStart);
    const after = others.filter((ref) => ref.start >= statementStart);
    for (const ref of before) {
      // `module.exports.x = X.x` before `module.exports = X` only matters for the old object.
      const value = ref.write?.field("right");
      const selfCopy = ref.topLevelWrite && binding && value?.text() === `${binding}.${ref.name}`;
      if (!selfCopy) return keep("exports-before-reassignment");
    }
    const needsBinding = after.length > 0 || before.length > 0;
    if (!binding && needsBinding) binding = names.fresh(stem);

    // Rewrite the statement itself.
    const prefixEnd = right.range().start.index;
    if (declaredAs) {
      // `const X = module.exports = E` → `const X = E` + `export default X`
      plan.edits.push({ startPos: outer.range().start.index, endPos: prefixEnd, insertedText: "" });
      plan.edits.push({
        startPos: statementEnd,
        endPos: statementEnd,
        insertedText: `\nexport default ${declaredAs}${ending(statement)}`,
      });
    } else if (right.kind() === "identifier" || namedDeclaration || !needsBinding) {
      plan.edits.push({
        startPos: statementStart,
        endPos: prefixEnd,
        insertedText: "export default ",
      });
      // `export default function f() {}` is a declaration: a `;` after it would be an empty statement.
      const declares = ["function_expression", "generator_function", "class"].includes(
        right.kind(),
      );
      const tail = statement.text().slice(right.range().end.index - statementStart);
      if (declares && /^\s*;$/.test(tail)) {
        plan.edits.push({
          startPos: right.range().end.index,
          endPos: statementEnd,
          insertedText: "",
        });
      }
    } else {
      plan.edits.push({
        startPos: statementStart,
        endPos: prefixEnd,
        insertedText: `const ${binding} = `,
      });
      plan.edits.push({
        startPos: statementEnd,
        endPos: statementEnd,
        insertedText: `\nexport default ${binding}${ending(statement)}`,
      });
    }
    plan.changes.push({ rule: "module.exports =", line: line(statement) });

    // Object literal: its shorthand and `key: binding` properties become named exports too.
    const exported = new Map<string, string>();
    const properties = new Map<string, string>();
    for (const property of named(objectOf(root, right))) {
      if (property.kind() === "shorthand_property_identifier" && topNames.has(property.text())) {
        properties.set(property.text(), property.text());
      } else if (property.kind() === "pair") {
        const key = property.field("key");
        const value = property.field("value");
        if (
          key?.kind() === "property_identifier" &&
          value?.kind() === "identifier" &&
          topNames.has(value.text())
        ) {
          properties.set(key.text(), value.text());
        }
      }
    }
    if (right.kind() === "object")
      for (const [name, local] of properties) exported.set(name, local);
    const newNames = new Set<string>();
    for (const ref of before) {
      plan.edits.push(removeStatement(ref.write!.parent()!));
      if (ref.name) newNames.add(ref.name);
    }
    for (const ref of after) {
      if (inStatement(ref) && ref.node.kind() === "identifier" && ref.write) continue;
      // `module.exports.x = X.x` after `module.exports = X` copies a property onto itself.
      if (
        ref.topLevelWrite &&
        ref.name &&
        ref.write!.field("right")?.text() === `${binding}.${ref.name}`
      ) {
        plan.edits.push(removeStatement(ref.write!.parent()!));
        newNames.add(ref.name);
        continue;
      }
      plan.edits.push(ref.node.replace(binding!));
      if (ref.topLevelWrite && ref.name) {
        const value = ref.write!.field("right")!;
        if (value.kind() === "identifier" && topNames.has(value.text()))
          exported.set(ref.name, value.text());
        else newNames.add(ref.name);
      }
    }
    for (const name of newNames) {
      if (exported.has(name)) continue;
      // The binding's object literal says which top-level name the export is.
      const local = properties.get(name);
      if (local) {
        exported.set(name, local);
        continue;
      }
      if (isIdentifierName(name) && !topNames.has(name)) {
        plan.tail.push(`export const ${name} = ${binding}.${name}`);
        plan.names.push(name);
      } else if (isIdentifierName(name) || name === "default") {
        plan.changes.push({
          rule: "named export",
          line: line(statement),
          skipped: `name-taken:${name}`,
        });
      }
    }
    const specifiers = [...exported]
      .filter(([name]) => name !== "default")
      .map(([name, local]) => (name === local ? name : `${local} as ${name}`));
    if (specifiers.length) plan.tail.push(`export { ${specifiers.join(", ")} }`);
    plan.names.push(...[...exported.keys()].filter((name) => name !== "default"));
    return plan;
  }

  // No reassignment: `exports.x = …` / `module.exports.x = …` become named exports.
  plan.kind = "named";
  if (reassignments.length) return keep("exports-reassigned");
  const first = new Map<string, Ref>();
  for (const ref of refs) {
    if (!ref.member)
      return keep(
        ref.node.parent()?.kind() === "subscript_expression"
          ? "computed-exports"
          : "exports-as-value",
      );
    if (!ref.name) return keep("computed-exports");
    const right = ref.write?.field("right");
    if (right?.kind() === "assignment_expression") return keep("chained-exports");
    if (ref.topLevelWrite && !first.has(ref.name)) first.set(ref.name, ref);
  }
  for (const ref of refs) {
    if (!first.has(ref.name!)) return keep(`export-assigned-inside-code:${ref.name}`);
  }
  // A name declared inside a function would shadow the new binding there.
  const inner = new Set(
    declarations(root)
      .filter((node) => insideFunction(node))
      .map((node) => node.text()),
  );
  const local = new Map<string, string>();
  for (const [name, ref] of first) {
    const statement = ref.write!.parent()!;
    const value = ref.write!.field("right")!;
    const rewritten = refs.filter((other) => other.name === name && other !== ref);
    const written = rewritten.some((other) => other.write);
    const shadowed = inner.has(name) && rewritten.some((other) => insideFunction(other.node));
    if (shadowed) return keep(`export-name-shadowed:${name}`);
    if (value.kind() === "identifier" && topNames.has(value.text()) && !written) {
      local.set(name, value.text());
      const spec = value.text() === name ? name : `${value.text()} as ${name}`;
      plan.edits.push(statement.replace(`export { ${spec} }${ending(statement)}`));
    } else if (isIdentifierName(name) && !topNames.has(name)) {
      local.set(name, name);
      plan.edits.push({
        startPos: statement.range().start.index,
        endPos: value.range().start.index,
        insertedText: `export ${written ? "let" : "const"} ${name} = `,
      });
    } else {
      if (value.kind() === "identifier" && topNames.has(value.text()))
        return keep(`export-reassigned:${name}`);
      const alias = names.fresh(isIdentifierName(name) ? `${name}Export` : name);
      local.set(name, alias);
      plan.edits.push({
        startPos: statement.range().start.index,
        endPos: value.range().start.index,
        insertedText: `${written ? "let" : "const"} ${alias} = `,
      });
      plan.tail.push(
        `export { ${alias} as ${/^[A-Za-z_$][\w$]*$/.test(name) ? name : JSON.stringify(name)} }`,
      );
    }
    plan.names.push(name);
    plan.changes.push({ rule: "exports.name =", line: line(statement) });
    for (const other of rewritten) plan.edits.push(other.member!.replace(local.get(name)!));
  }
  return plan;
}

/** The object literal `node` is, or that the top-level `const node = {…}` holds. */
function objectOf(root: Node, node: Node): Node | undefined {
  if (node.kind() === "object") return node;
  if (node.kind() !== "identifier") return undefined;
  for (const statement of named(root)) {
    if (statement.kind() !== "lexical_declaration" && statement.kind() !== "variable_declaration")
      continue;
    for (const declarator of named(statement)) {
      if (
        declarator.field("name")?.text() === node.text() &&
        declarator.field("value")?.kind() === "object"
      ) {
        return declarator.field("value")!;
      }
    }
  }
  return undefined;
}

function removeStatement(statement: Node): Edit {
  const next = statement.next();
  const end = next ? next.range().start.index : statement.range().end.index;
  return { startPos: statement.range().start.index, endPos: end, insertedText: "" };
}

export function stemOf(path: string) {
  const file = path
    .split("/")
    .pop()!
    .replace(/\.[cm]?js$/, "");
  return camelCase(file === "index" ? (path.split("/").slice(-2, -1)[0] ?? "module") : file);
}
