import type { SgNode } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";

import { MODEL, SETTINGS, type ScannedImport } from "./project.ts";

export type Node = SgNode<Python>;

// Modules a v1 codebase imports pydantic names from.
const PYDANTIC_MODULES = new Set([
  "pydantic",
  "pydantic.main",
  "pydantic.fields",
  "pydantic.class_validators",
  "pydantic.generics",
  "pydantic.env_settings",
  "pydantic_settings",
]);

export interface PydanticNames {
  /** Local name -> pydantic name, for `from pydantic import X [as Y]`. */
  local: Map<string, string>;
  /** Local names of `import pydantic [as pd]`. */
  modules: Set<string>;
  /** The file imports from `pydantic.v1`, the v1 API kept inside v2. */
  usesV1Shim: boolean;
}

export function pydanticNames(root: Node): PydanticNames {
  const names: PydanticNames = { local: new Map(), modules: new Set(), usesV1Shim: false };
  for (const statement of root.findAll({ rule: { kind: "import_from_statement" } })) {
    const moduleNode = statement.field("module_name");
    const module = moduleNode?.text() ?? "";
    if (module === "pydantic.v1" || module.startsWith("pydantic.v1.")) names.usesV1Shim = true;
    if (!PYDANTIC_MODULES.has(module)) continue;
    for (const imported of statement.children()) {
      if (imported.range().start.index === moduleNode?.range().start.index) continue;
      if (imported.kind() === "dotted_name") names.local.set(imported.text(), imported.text());
      if (imported.kind() === "aliased_import") {
        const name = imported.field("name")?.text();
        const alias = imported.field("alias")?.text();
        if (name && alias) names.local.set(alias, name);
        if (name === "v1") names.usesV1Shim = true;
      }
    }
    if (module === "pydantic" && names.local.get("v1") === "v1") names.usesV1Shim = true;
  }
  for (const statement of root.findAll({ rule: { kind: "import_statement" } })) {
    for (const imported of statement.children()) {
      if (imported.kind() === "dotted_name" && imported.text() === "pydantic")
        names.modules.add("pydantic");
      if (imported.kind() === "dotted_name" && imported.text().startsWith("pydantic.v1"))
        names.usesV1Shim = true;
      if (imported.kind() === "aliased_import" && imported.field("name")?.text() === "pydantic") {
        const alias = imported.field("alias")?.text();
        if (alias) names.modules.add(alias);
      }
    }
  }
  return names;
}

/** The pydantic name `node` refers to (`BaseModel`, `pydantic.BaseModel`, an alias), if any. */
export function pydanticName(
  node: Node | null | undefined,
  names: PydanticNames,
): string | undefined {
  if (!node) return undefined;
  if (node.kind() === "identifier") return names.local.get(node.text());
  if (node.kind() === "attribute") {
    const object = node.field("object");
    if (object?.kind() === "identifier" && names.modules.has(object.text()))
      return node.field("attribute")?.text();
  }
  return undefined;
}

/** A class's bases as written (`Base`, `schemas.Base`), with pydantic's own bases as `MODEL` / `SETTINGS`. */
export function baseNames(classNode: Node, names: PydanticNames): string[] {
  const superclasses = classNode.field("superclasses");
  if (!superclasses) return [];
  const bases: string[] = [];
  for (const base of superclasses.children()) {
    if (!base.isNamed() || base.kind() === "keyword_argument" || base.kind() === "comment")
      continue;
    const target = base.kind() === "subscript" ? base.field("value") : base;
    if (!target) continue;
    const pydantic = pydanticName(target, names);
    if (pydantic === "BaseModel" || pydantic === "GenericModel") bases.push(MODEL);
    else if (pydantic === "BaseSettings") bases.push(SETTINGS);
    else if (/^[\w.]+$/.test(target.text())) bases.push(target.text());
  }
  return bases;
}

export function importBindings(root: Node): ScannedImport[] {
  const bindings: ScannedImport[] = [];
  for (const statement of root.findAll({
    rule: { any: [{ kind: "import_from_statement" }, { kind: "import_statement" }] },
  })) {
    const moduleNode = statement.field("module_name");
    for (const imported of statement.children()) {
      if (imported.range().start.index === moduleNode?.range().start.index) continue;
      const name =
        imported.kind() === "aliased_import"
          ? imported.field("name")?.text()
          : imported.kind() === "dotted_name"
            ? imported.text()
            : undefined;
      if (!name) continue;
      const alias =
        imported.kind() === "aliased_import" ? imported.field("alias")?.text() : undefined;
      if (moduleNode) bindings.push({ local: alias ?? name, module: moduleNode.text(), name });
      // `import a.b` binds `a`.
      else bindings.push({ local: alias ?? name.split(".")[0]!, module: name, name: null });
    }
  }
  return bindings;
}
