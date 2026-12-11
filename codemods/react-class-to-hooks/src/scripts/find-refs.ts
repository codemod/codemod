import { parse } from "codemod/ast-grep";
import type TSX from "codemod/ast-grep/langs/tsx";
import type { FileCallback } from "codemod/workflow";
import { findKind, named, unquote } from "./ast.ts";
import type { ScannedFile } from "./project.ts";

/**
 * The components this file renders with a `ref`, and the class components it exports.
 * A parent that holds a ref to a class gets its instance, which a function component doesn't have.
 */
const findRefs: FileCallback<ScannedFile> = (file) => {
  const root = parse<TSX>(file).root();
  const refTags = new Set<string>();
  for (const attribute of findKind(root, "jsx_attribute")) {
    if (named(attribute)[0]?.text() !== "ref") continue;
    const element = attribute.parent()!;
    const tag = element.field("name") ?? named(element)[0];
    if (tag?.kind() === "identifier" && /^[A-Z]/.test(tag.text())) refTags.add(tag.text());
  }

  const imports: ScannedFile["imports"][number][] = [];
  for (const statement of root.findAll({ rule: { kind: "import_statement" } })) {
    const source = unquote(statement.field("source"));
    if (!source) continue;
    const clause = statement.children().find((c) => c.kind() === "import_clause");
    for (const part of named(clause)) {
      if (part.kind() === "identifier" && refTags.has(part.text()))
        imports.push({ local: part.text(), source, name: "default" });
      if (part.kind() !== "named_imports") continue;
      for (const spec of named(part).filter((c) => c.kind() === "import_specifier")) {
        const name = spec.field("name")!.text();
        const local = spec.field("alias")?.text() ?? name;
        if (refTags.has(local)) imports.push({ local, source, name });
      }
    }
  }

  const exports: Record<string, string> = {};
  for (const statement of named(root)) {
    if (statement.kind() !== "export_statement") continue;
    const declaration = statement.field("declaration");
    const isDefault = statement.children().some((c) => c.text() === "default");
    if (declaration?.kind() === "class_declaration") {
      const name = declaration.field("name")!.text();
      exports[isDefault ? "default" : name] = name;
    } else if (isDefault) {
      const value = named(statement).find((c) => c.kind() === "identifier");
      if (value) exports.default = value.text();
    } else {
      for (const spec of named(named(statement).find((c) => c.kind() === "export_clause")))
        if (spec.kind() === "export_specifier")
          exports[spec.field("alias")?.text() ?? spec.field("name")!.text()] = spec
            .field("name")!
            .text();
    }
  }
  return { path: file.path, refTags: [...refTags], imports, exports };
};

export default findRefs;
