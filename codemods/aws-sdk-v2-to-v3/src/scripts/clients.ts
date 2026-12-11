import {
  type Kind,
  type Node,
  type Ref,
  findKinds,
  kindOf,
  namedChildren,
  refOf,
  refOfPath,
} from "./v2.ts";

/**
 * Which names hold a v2 client: `s3` for a variable or parameter, `this.s3` for a class field.
 * A name that holds different kinds of client in one file maps to null and is left alone.
 */
export type Clients = Map<string, Kind | null>;

/** The kind of client a `new` expression creates, such as `new AWS.S3()`. */
export function constructed(node: Node | null | undefined, names: Map<string, Ref>): Kind | null {
  if (node?.kind() === "parenthesized_expression")
    return constructed(namedChildren(node)[0], names);
  if (node?.kind() !== "new_expression") return null;
  return kindOf(refOf(node.field("constructor"), names));
}

/** The kind of client a type annotation names, such as `AWS.S3` or `DocumentClient`. */
export function annotated(
  annotation: Node | null | undefined,
  names: Map<string, Ref>,
): Kind | null {
  const type = namedChildren(annotation)[0];
  if (!type) return null;
  if (type.kind() === "type_identifier") return kindOf(names.get(type.text()) ?? null);
  if (type.kind() === "nested_type_identifier")
    return kindOf(refOfPath(type.text().split("."), names));
  return null;
}

function set(clients: Clients, key: string, kind: Kind | null) {
  if (!kind) return;
  const known = clients.get(key);
  clients.set(key, known === undefined || known === kind ? kind : null);
}

/** The key a receiver expression is known by, such as `s3` or `this.s3`. */
export function keyOf(node: Node | null | undefined): string | null {
  if (!node) return null;
  if (node.kind() === "identifier") return node.text();
  if (node.kind() === "member_expression" && node.field("object")?.kind() === "this") {
    return `this.${node.field("property")!.text()}`;
  }
  if (node.kind() === "non_null_expression" || node.kind() === "parenthesized_expression") {
    return keyOf(namedChildren(node)[0]);
  }
  return null;
}

export function findClients(
  root: Node,
  names: Map<string, Ref>,
  imported: Record<string, Kind> = {},
): Clients {
  const clients: Clients = new Map();
  for (const [local, kind] of Object.entries(imported)) set(clients, local, kind);

  // Twice, so a client copied from another one (`this.db = db`) is found after the first.
  for (let pass = 0; pass < 2; pass++) {
    const kindOfValue = (value: Node | null | undefined): Kind | null => {
      const key = keyOf(value);
      return constructed(value, names) ?? (key ? (clients.get(key) ?? null) : null);
    };
    for (const declarator of root.findAll({ rule: { kind: "variable_declarator" } })) {
      const name = declarator.field("name");
      if (name?.kind() !== "identifier") continue;
      set(
        clients,
        name.text(),
        kindOfValue(declarator.field("value")) ?? annotated(declarator.field("type"), names),
      );
    }
    for (const assignment of root.findAll({ rule: { kind: "assignment_expression" } })) {
      const key = keyOf(assignment.field("left"));
      if (key) set(clients, key, kindOfValue(assignment.field("right")));
    }
    for (const field of findKinds(root, ["public_field_definition", "field_definition"])) {
      const name = field.field("name" as never) as Node | null;
      const property = name ?? (field.field("property" as never) as Node | null);
      if (!property) continue;
      const type = field.children().find((c) => c.kind() === "type_annotation");
      set(
        clients,
        `this.${property.text()}`,
        kindOfValue(field.field("value" as never)) ?? annotated(type, names),
      );
    }
    for (const parameter of findKinds(root, ["required_parameter", "optional_parameter"])) {
      const pattern = parameter.field("pattern");
      if (pattern?.kind() !== "identifier") continue;
      const kind = annotated(parameter.field("type"), names);
      set(clients, pattern.text(), kind);
      if (
        parameter
          .children()
          .some((c) => c.kind() === "accessibility_modifier" || c.kind() === "readonly")
      ) {
        set(clients, `this.${pattern.text()}`, kind);
      }
    }
  }
  return clients;
}
