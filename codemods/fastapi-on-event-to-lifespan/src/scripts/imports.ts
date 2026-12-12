import type { Edit } from "codemod/ast-grep";
import { end, same, start, type Node } from "./names.ts";

// Top-level stdlib modules an import block in a FastAPI app is likely to start with.
const STDLIB = new Set(
  (
    "abc argparse ast asyncio base64 collections concurrent contextlib contextvars copy csv " +
    "dataclasses datetime decimal enum functools glob hashlib hmac http importlib inspect io " +
    "itertools json logging math multiprocessing operator os pathlib pickle platform pprint queue " +
    "random re secrets shutil signal socket sqlite3 string subprocess sys tempfile textwrap " +
    "threading time traceback types typing unittest urllib uuid warnings weakref zoneinfo"
  ).split(" "),
);

const NAME = "asynccontextmanager";
const IMPORT = `from contextlib import ${NAME}`;

const moduleOf = (statement: Node) =>
  statement.kind() === "import_from_statement"
    ? (statement.field("module_name")?.text() ?? "")
    : (statement
        .children()
        .find((c) => c.kind() === "dotted_name" || c.kind() === "aliased_import")
        ?.text() ?? "");

// isort's and ruff's default order inside `from m import ...`: constants, classes, then the rest.
const nameKey = (name: string) => {
  const rank = /^[A-Z0-9_]+$/.test(name) && name.length > 1 ? 0 : /^[A-Z]/.test(name) ? 1 : 2;
  return `${rank}${name.toLowerCase()}`;
};

/** The edit that makes `asynccontextmanager` importable at module level, if one is needed. */
export function importAsynccontextmanager(root: Node): Edit | undefined {
  const text = root.text();
  const statements = root
    .children()
    .filter((c) => c.kind() === "import_statement" || c.kind() === "import_from_statement");
  const fromContextlib = statements.find(
    (s) => s.kind() === "import_from_statement" && s.field("module_name")?.text() === "contextlib",
  );
  if (fromContextlib) {
    const names = fromContextlib
      .children()
      .filter((c) => c.kind() === "dotted_name" || c.kind() === "aliased_import")
      .slice(1);
    if (names.some((n) => n.text() === NAME)) return undefined;
    const keys = names.map((n) =>
      nameKey(n.kind() === "aliased_import" ? (n.field("name")?.text() ?? "") : n.text()),
    );
    const sorted = keys.every((k, i) => i === 0 || keys[i - 1]! <= k);
    const multiline = fromContextlib.text().includes("\n");
    const before = sorted ? names.find((_, i) => keys[i]! > nameKey(NAME)) : undefined;
    if (before) {
      const lineStart = text.lastIndexOf("\n", start(before)) + 1;
      const indent = text.slice(lineStart, start(before));
      const separator = multiline && /^\s*$/.test(indent) ? `,\n${indent}` : ", ";
      return { startPos: start(before), endPos: start(before), insertedText: NAME + separator };
    }
    const last = names[names.length - 1]!;
    if (multiline) {
      const lineStart = text.lastIndexOf("\n", start(last)) + 1;
      const indent = text.slice(lineStart, start(last));
      const comma = text[end(last)] === ",";
      return {
        startPos: end(last) + (comma ? 1 : 0),
        endPos: end(last) + (comma ? 1 : 0),
        insertedText: comma ? `\n${indent}${NAME},` : `,\n${indent}${NAME}`,
      };
    }
    return { startPos: end(last), endPos: end(last), insertedText: `, ${NAME}` };
  }

  // Runs of imports with no blank line between them, after any `from __future__` import.
  const groups: Node[][] = [];
  for (const s of statements) {
    if (moduleOf(s) === "__future__") continue;
    const group = groups[groups.length - 1];
    const previous = group?.[group.length - 1];
    const adjacent =
      previous &&
      same(previous.next(), s) &&
      s.range().start.line === previous.range().end.line + 1;
    if (group && adjacent) group.push(s);
    else groups.push([s]);
  }
  const stdlib = groups.find((g) => g.every((s) => STDLIB.has(moduleOf(s).split(".")[0]!)));
  if (stdlib) {
    // `import x` lines come first, then `from x import y`, each sorted by module.
    const after = stdlib.find(
      (s) => s.kind() === "import_from_statement" && moduleOf(s).toLowerCase() > "contextlib",
    );
    if (after) return { startPos: start(after), endPos: start(after), insertedText: `${IMPORT}\n` };
    const last = stdlib[stdlib.length - 1]!;
    return { startPos: end(last), endPos: end(last), insertedText: `\n${IMPORT}` };
  }
  const first = groups[0]?.[0];
  if (first) return { startPos: start(first), endPos: start(first), insertedText: `${IMPORT}\n\n` };
  return { startPos: 0, endPos: 0, insertedText: `${IMPORT}\n\n` };
}
