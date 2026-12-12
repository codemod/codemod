// The Python type a SQLAlchemy column type gives in 2.0, and whether `Mapped[]` alone gives the
// same SQL type, so `mapped_column()` can leave it out.

import {
  keywordArgs,
  positionalArgs,
  sqlaName,
  stringValue,
  type Node,
  type SqlaNames,
} from "./names.ts";

interface TypeInfo {
  python: string;
  /** Without arguments this is the type that 2.0's default `type_annotation_map` gives `python`. */
  isDefault?: boolean;
}

const info = (python: string, names: string, isDefault?: string): Record<string, TypeInfo> =>
  Object.fromEntries([
    ...names.split(" ").map((n) => [n, { python }]),
    ...(isDefault ? [[isDefault, { python, isDefault: true }]] : []),
  ]);

const TYPES: Record<string, TypeInfo> = {
  ...info("int", "BigInteger SmallInteger INTEGER INT BIGINT SMALLINT", "Integer"),
  ...info("str", "Text Unicode UnicodeText VARCHAR CHAR NVARCHAR NCHAR TEXT CLOB", "String"),
  ...info("bool", "BOOLEAN", "Boolean"),
  ...info("float", "Double REAL FLOAT DOUBLE DOUBLE_PRECISION", "Float"),
  ...info("decimal.Decimal", "NUMERIC DECIMAL", "Numeric"),
  ...info("datetime.datetime", "DATETIME TIMESTAMP", "DateTime"),
  ...info("datetime.date", "DATE", "Date"),
  ...info("datetime.time", "TIME", "Time"),
  ...info("datetime.timedelta", "INTERVAL", "Interval"),
  ...info("bytes", "BLOB BINARY VARBINARY BYTEA", "LargeBinary"),
  ...info("uuid.UUID", "UUID", "Uuid"),
};

/** Schema items a `Column` takes positionally besides its name and type. */
export const SCHEMA_ITEMS = new Set([
  "ForeignKey",
  "Sequence",
  "Identity",
  "Computed",
  "CheckConstraint",
  "FetchedValue",
  "DefaultClause",
]);

export interface PythonType {
  /** `int`, `datetime.datetime`, or an enum class as written. */
  python: string;
  /** `Mapped[python]` alone gives the same SQL type, so `mapped_column()` can drop it. */
  isDefault: boolean;
}

/** Why a SQL type has no Python type here, as a review reason. */
export type Unknown = { reason: string };

const literal = (node: Node | undefined) =>
  node === undefined
    ? undefined
    : node.text() === "True"
      ? true
      : node.text() === "False"
        ? false
        : null;

/** The Python type of a SQL type expression: `Integer`, `sa.String(50)`, `Enum(Color)`. */
export function sqlTypePython(type: Node, names: SqlaNames): PythonType | Unknown {
  const target = type.kind() === "call" ? type.field("function") : type;
  const name = sqlaName(target, names);
  if (!name) return { reason: "type-not-from-sqlalchemy" };
  const args = type.kind() === "call" ? type.field("arguments") : null;
  const hasArgs = positionalArgs(args).length > 0 || keywordArgs(args).size > 0;
  const positional = positionalArgs(args);
  const keywords = keywordArgs(args);
  if (args?.children().some((c) => /splat/.test(c.kind())))
    return { reason: `type ${name}(*args)` };
  if (name === "Enum" || name === "ENUM") {
    const first = positional[0];
    if (!first) return { reason: `type ${name}` };
    if (first.kind() === "string") return { python: "str", isDefault: false };
    if (/^[\w.]+$/.test(first.text())) return { python: first.text(), isDefault: false };
    return { reason: `type ${name}` };
  }
  const known = TYPES[name];
  if (!known) return { reason: `type ${name}` };
  let python = known.python;
  if (name === "Numeric" || name === "Float" || name === "NUMERIC" || name === "DECIMAL") {
    // `asdecimal` decides between float and Decimal; it is also the 4th or 3rd positional argument.
    if (positional.length > (name === "Float" ? 1 : 2))
      return { reason: `type ${name}(asdecimal)` };
    const asdecimal = literal(keywords.get("asdecimal"));
    if (asdecimal === null) return { reason: `type ${name}(asdecimal)` };
    if (asdecimal !== undefined) python = asdecimal ? "decimal.Decimal" : "float";
  } else if (name === "Uuid" || name === "UUID") {
    if (positional.length) return { reason: `type ${name}(as_uuid)` };
    const asUuid = literal(keywords.get("as_uuid"));
    if (asUuid === null) return { reason: `type ${name}(as_uuid)` };
    if (asUuid === false) python = "str";
  }
  return { python, isDefault: !!known.isDefault && !hasArgs };
}

/** The type argument of a `Column(...)` call: `type_=`, or the first positional one. */
export function columnTypeArg(call: Node, names: SqlaNames): Node | undefined {
  const args = call.field("arguments");
  const typeKeyword = keywordArgs(args).get("type_");
  if (typeKeyword) return typeKeyword;
  const first = positionalArgs(args)[0];
  if (!first || first.kind() === "string") return undefined;
  const fn = first.kind() === "call" ? first.field("function") : first;
  return SCHEMA_ITEMS.has(sqlaName(fn, names) ?? "") ? undefined : first;
}

/** The Python type of a `Column(...)`, for finding the type a foreign key refers to. */
export function columnPythonType(call: Node, names: SqlaNames): string | undefined {
  const args = call.field("arguments");
  let type = columnTypeArg(call, names);
  if (!type) {
    // `Column("name", Integer)`.
    const [first, second] = positionalArgs(args);
    if (stringValue(first) !== undefined && second) type = second;
  }
  if (!type) return undefined;
  const python = sqlTypePython(type, names);
  return "python" in python && /^[a-z.]+(\.[A-Z]\w*)?$/.test(python.python)
    ? python.python
    : undefined;
}

/** The Python type in `Mapped[int]`, `Mapped[Optional[int]]` or `Mapped[int | None]`. */
export function mappedPythonType(annotation: Node): string | undefined {
  const text = annotation.text().replace(/\s+/g, "");
  const match = /^(?:[\w.]+\.)?Mapped\[(?:(?:typing\.)?Optional\[(.+)\]|(.+?)(?:\|None)?)\]$/.exec(
    text,
  );
  const inner = match?.[1] ?? match?.[2];
  if (!inner) return undefined;
  const plain = new Set(["int", "str", "bool", "float", "bytes"]);
  if (plain.has(inner)) return inner;
  const qualified: Record<string, string> = {
    "datetime.datetime": "datetime.datetime",
    "datetime.date": "datetime.date",
    "datetime.time": "datetime.time",
    "datetime.timedelta": "datetime.timedelta",
    "decimal.Decimal": "decimal.Decimal",
    Decimal: "decimal.Decimal",
    "uuid.UUID": "uuid.UUID",
  };
  return qualified[inner];
}
