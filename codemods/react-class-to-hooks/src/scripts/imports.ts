import type { Edit } from "codemod/ast-grep";
import { type Node, findKind, identifiers, named, unquote } from "./ast.ts";

/** One `import ... from "react"` or `const ... = require("react")`. */
interface Binding {
  statement: Node;
  /** `import React`, `import * as React` or `const React = require("react")`. */
  namespace: string | null;
  /** `import React, ...` (not `* as`), which can take a `{ ... }` beside it. */
  hasDefault: boolean;
  /** The `{ ... }` of named imports, or the object pattern of a `require`. */
  list: Node | null;
  /** Imported name, local name and the text of the specifier. */
  names: { imported: string; local: string; node: Node }[];
  style: "esm" | "cjs";
}

export interface ReactImports {
  bindings: Binding[];
  /** Local name of a React export, such as `Component` → `Component`. */
  local(name: string): string | null;
  /** A namespace (`React`) to write `React.useState` with, when no named import can be added. */
  namespace: string | null;
}

const isReact = (source: string | null): boolean => source === "react";

function requireSource(value: Node | null): string | null {
  if (!value || value.kind() !== "call_expression") return null;
  if (value.field("function")?.text() !== "require") return null;
  const [arg] = named(value.field("arguments"));
  return unquote(arg);
}

export function reactImports(root: Node): ReactImports {
  const bindings: Binding[] = [];
  for (const statement of named(root)) {
    if (statement.kind() === "import_statement") {
      if (!isReact(unquote(statement.field("source")))) continue;
      if (statement.children().some((c) => !c.isNamed() && c.text() === "type")) continue;
      const clause = statement.children().find((c) => c.kind() === "import_clause");
      const binding: Binding = {
        statement,
        namespace: null,
        hasDefault: false,
        list: null,
        names: [],
        style: "esm",
      };
      for (const part of named(clause)) {
        if (part.kind() === "identifier") {
          binding.namespace = part.text();
          binding.hasDefault = true;
        } else if (part.kind() === "namespace_import") {
          binding.namespace = named(part)[0]?.text() ?? null;
        } else if (part.kind() === "named_imports") {
          binding.list = part;
          for (const spec of named(part).filter((c) => c.kind() === "import_specifier")) {
            const imported = spec.field("name")!.text();
            binding.names.push({
              imported,
              local: spec.field("alias")?.text() ?? imported,
              node: spec,
            });
          }
        }
      }
      bindings.push(binding);
    } else if (
      statement.kind() === "lexical_declaration" ||
      statement.kind() === "variable_declaration"
    ) {
      const declarators = named(statement).filter((c) => c.kind() === "variable_declarator");
      if (declarators.length !== 1) continue;
      const declarator = declarators[0]!;
      if (!isReact(requireSource(declarator.field("value")))) continue;
      const pattern = declarator.field("name");
      const binding: Binding = {
        statement,
        namespace: null,
        hasDefault: false,
        list: null,
        names: [],
        style: "cjs",
      };
      if (pattern?.kind() === "identifier") binding.namespace = pattern.text();
      else if (pattern?.kind() === "object_pattern") {
        binding.list = pattern;
        for (const part of named(pattern)) {
          if (part.kind() === "shorthand_property_identifier_pattern")
            binding.names.push({ imported: part.text(), local: part.text(), node: part });
          else if (part.kind() === "pair_pattern" && part.field("value")?.kind() === "identifier")
            binding.names.push({
              imported: part.field("key")!.text(),
              local: part.field("value")!.text(),
              node: part,
            });
          else binding.list = null;
        }
        if (!binding.list) continue;
      } else continue;
      bindings.push(binding);
    }
  }
  return {
    bindings,
    local: (name) =>
      bindings.flatMap((b) => b.names).find((n) => n.imported === name)?.local ?? null,
    namespace: bindings.find((b) => b.namespace)?.namespace ?? null,
  };
}

/** Names the file declares or imports at any level, so a new import doesn't clash. */
export function declaredNames(root: Node): Set<string> {
  const names = new Set<string>();
  const declares = (id: Node): boolean => {
    const up = id.parent();
    if (!up) return false;
    const kind = up.kind();
    if (
      [
        "import_specifier",
        "import_clause",
        "namespace_import",
        "formal_parameters",
        "required_parameter",
        "optional_parameter",
      ].includes(kind)
    )
      return true;
    if (
      ["variable_declarator", "function_declaration", "class_declaration", "pair_pattern"].includes(
        kind,
      )
    )
      return (up.field("name") ?? up.field("value"))?.id() === id.id();
    return ["array_pattern", "object_pattern", "rest_pattern", "assignment_pattern"].includes(kind);
  };
  for (const id of findKind(root, "identifier")) if (declares(id)) names.add(id.text());
  for (const id of findKind(root, "shorthand_property_identifier_pattern")) names.add(id.text());
  return names;
}

/**
 * Edits that add `add` (React exports such as `useState`) to the React import and drop the
 * `drop` ones (such as `Component`, once no class uses it). Returns the local name to write
 * for each added export, or null when it can't be added.
 */
export function updateImports(
  imports: ReactImports,
  add: string[],
  drop: string[],
): { edits: Edit[]; names: Record<string, string> } | null {
  const names: Record<string, string> = {};
  const missing: string[] = [];
  for (const name of add) {
    const local = imports.local(name);
    if (local) names[name] = local;
    else missing.push(name);
  }
  const target =
    imports.bindings.find((b) => b.list) ?? imports.bindings.find((b) => b.hasDefault) ?? null;
  const edits: Edit[] = [];
  if (missing.length && !target) {
    if (!imports.namespace) return null;
    for (const name of missing) names[name] = `${imports.namespace}.${name}`;
  } else for (const name of missing) names[name] = name;

  for (const binding of imports.bindings) {
    const kept = binding.names.filter((n) => !drop.includes(n.imported));
    const added = binding === target ? missing : [];
    if (kept.length === binding.names.length && !added.length) continue;
    const specs = [...kept.map((n) => n.node.text()), ...added];
    if (binding.list) {
      const text = specs.length ? `{ ${specs.join(", ")} }` : "";
      if (text) {
        edits.push(binding.list.replace(text));
        continue;
      }
      if (binding.style === "esm" && binding.hasDefault) {
        // `import React, { Component } from "react"` → `import React from "react"`
        const clause = binding.list.parent()!;
        edits.push(clause.replace(binding.namespace!));
        continue;
      }
      edits.push(removeStatement(binding.statement));
    } else {
      // `import React from "react"` → `import React, { useState } from "react"`
      const clause = binding.statement.children().find((c) => c.kind() === "import_clause")!;
      edits.push(clause.replace(`${binding.namespace}, { ${specs.join(", ")} }`));
    }
  }
  return { edits, names };
}

/** An edit that removes a top-level statement and the line break before it. */
export function removeStatement(statement: Node): Edit {
  const prev = statement.prev();
  const next = statement.next();
  if (prev)
    return {
      startPos: prev.range().end.index,
      endPos: statement.range().end.index,
      insertedText: "",
    };
  return {
    startPos: statement.range().start.index,
    endPos: next ? next.range().start.index : statement.range().end.index,
    insertedText: "",
  };
}

/** Uses of `name` as a value or type outside `except` (identifiers only, not property names). */
export function usesOutside(root: Node, name: string, except: Node[]): number {
  const inside = (n: Node) =>
    except.some(
      (e) =>
        e.range().start.index <= n.range().start.index &&
        n.range().end.index <= e.range().end.index,
    );
  return [...identifiers(root), ...findKind(root, "type_identifier")].filter(
    (n) => n.text() === name && !inside(n),
  ).length;
}
