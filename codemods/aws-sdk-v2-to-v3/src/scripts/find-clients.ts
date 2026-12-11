import { parse } from "codemod/ast-grep";
import type TSX from "codemod/ast-grep/langs/tsx";
import type { FileCallback } from "codemod/workflow";
import { findClients, keyOf } from "./clients.ts";
import type { ScannedFile, ScannedImport } from "./project.ts";
import { type Kind, type Node, namedChildren, requireSource, unquote, v2Bindings } from "./v2.ts";

const relative = (source: string | null): source is string => !!source && source.startsWith(".");

/** Relative imports, so a client created in one module can be followed into the ones that import it. */
function relativeImports(root: Node): ScannedImport[] {
  const imports: ScannedImport[] = [];
  for (const statement of root.findAll({ rule: { kind: "import_statement" } })) {
    const source = unquote(statement.field("source"));
    if (!relative(source)) continue;
    const clause = statement.children().find((c) => c.kind() === "import_clause");
    for (const part of namedChildren(clause)) {
      if (part.kind() === "identifier")
        imports.push({ local: part.text(), source, name: "default" });
      if (part.kind() !== "named_imports") continue;
      for (const spec of part.children().filter((c) => c.kind() === "import_specifier")) {
        const name = spec.field("name")!.text();
        imports.push({ local: spec.field("alias")?.text() ?? name, source, name });
      }
    }
  }
  for (const declarator of root.findAll({ rule: { kind: "variable_declarator" } })) {
    const value = declarator.field("value");
    const source = requireSource(value);
    const pattern = declarator.field("name");
    if (!relative(source) || !pattern) continue;
    if (pattern.kind() === "identifier")
      imports.push({ local: pattern.text(), source, name: "default" });
    if (pattern.kind() !== "object_pattern") continue;
    for (const part of namedChildren(pattern)) {
      if (part.kind() === "shorthand_property_identifier_pattern") {
        imports.push({ local: part.text(), source, name: part.text() });
      } else if (part.kind() === "pair_pattern" && part.field("value")?.kind() === "identifier") {
        imports.push({
          local: part.field("value")!.text(),
          source,
          name: part.field("key")!.text(),
        });
      }
    }
  }
  return imports;
}

/** Exported names that hold a client created in this file. */
function clientExports(root: Node): Record<string, Kind> {
  const { names } = v2Bindings(root);
  const clients = findClients(root, names);
  const exports: Record<string, Kind> = {};
  const add = (name: string, value: Node | null | undefined) => {
    const key = keyOf(value);
    const kind = key ? clients.get(key) : null;
    if (kind) exports[name] = kind;
  };
  for (const assignment of root.findAll({ rule: { kind: "assignment_expression" } })) {
    const left = assignment.field("left")?.text().replace(/\s/g, "");
    const right = assignment.field("right");
    if (left === "module.exports" || left === "exports.default") {
      if (right?.kind() === "object") {
        for (const item of namedChildren(right)) {
          if (item.kind() === "shorthand_property_identifier") add(item.text(), item);
          if (item.kind() === "pair") add(item.field("key")!.text(), item.field("value"));
        }
      } else add("default", right);
    } else if (left?.startsWith("exports.") || left?.startsWith("module.exports.")) {
      add(left.split(".").pop()!, right);
    }
  }
  for (const statement of root.findAll({ rule: { kind: "export_statement" } })) {
    const declaration = statement.field("declaration");
    const value = statement.field("value");
    if (value) add("default", value);
    for (const declarator of declaration?.findAll({ rule: { kind: "variable_declarator" } }) ??
      []) {
      const name = declarator.field("name");
      if (name?.kind() === "identifier") add(name.text(), name);
    }
    const clause = statement.children().find((c) => c.kind() === "export_clause");
    if (clause && !statement.field("source")) {
      for (const spec of clause.children().filter((c) => c.kind() === "export_specifier")) {
        add((spec.field("alias") ?? spec.field("name"))!.text(), spec.field("name"));
      }
    }
  }
  return exports;
}

const findClientFiles: FileCallback<ScannedFile> = (file) => {
  const exports = file.text.includes("aws-sdk") ? clientExports(parse<TSX>(file).root()) : {};
  const imports = /require\(\s*["']\.|from\s*["']\./.test(file.text)
    ? relativeImports(parse<TSX>(file).root())
    : [];
  if (Object.keys(exports).length === 0 && imports.length === 0) return;
  return { path: file.path, exports, imports };
};

export default findClientFiles;
