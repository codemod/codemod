import type { Edit } from "codemod/ast-grep";
import { type Change, line, type Node } from "./imports.ts";

// TestCase aliases removed in Python 3.12, each an exact alias of the new name.
const UNITTEST_ALIASES: Record<string, string> = {
  assertEquals: "assertEqual",
  assertNotEquals: "assertNotEqual",
  assertAlmostEquals: "assertAlmostEqual",
  assertNotAlmostEquals: "assertNotAlmostEqual",
  assert_: "assertTrue",
  failUnless: "assertTrue",
  failIf: "assertFalse",
  failUnlessEqual: "assertEqual",
  failIfEqual: "assertNotEqual",
  failUnlessAlmostEqual: "assertAlmostEqual",
  failIfAlmostEqual: "assertNotAlmostEqual",
  failUnlessRaises: "assertRaises",
  assertRegexpMatches: "assertRegex",
  assertNotRegexpMatches: "assertNotRegex",
  assertRaisesRegexp: "assertRaisesRegex",
};

// Modules Python 3.12 removed with no drop-in replacement.
const REMOVED_MODULES = new Set(["imp", "asynchat", "asyncore", "smtpd"]);

/** Renames the removed TestCase aliases and lists removed modules for a person. */
export function removed(root: Node, changes: Change[]): Edit[] {
  const edits: Edit[] = [];
  const text = root.text();
  const defined = new Set(
    root.findAll({ rule: { kind: "function_definition" } }).map((f) => f.field("name")?.text()),
  );
  if (/\b(assert|fail)\w*\(/.test(text)) {
    for (const call of root.findAll({ rule: { kind: "call" } })) {
      const fn = call.field("function");
      if (fn?.kind() !== "attribute" || fn.field("object")?.text() !== "self") continue;
      const name = fn.field("attribute")!;
      const rule = `unittest.${name.text()}`;
      if (name.text() === "assertDictContainsSubset") {
        changes.push({ rule, line: line(call), skipped: "no-direct-replacement" });
        continue;
      }
      const replacement = UNITTEST_ALIASES[name.text()];
      // A class that defines the old name keeps it working.
      if (!replacement || defined.has(name.text())) continue;
      edits.push(name.replace(replacement));
      changes.push({ rule, line: line(call) });
    }
  }
  // ConfigParser.readfp() and SafeConfigParser, removed in 3.12, were aliases of read_file()
  // and ConfigParser. Only files that use configparser, since readfp is otherwise just a name.
  if (/^\s*(from|import)\s+configparser\b/m.test(text)) {
    for (const call of root.findAll({ rule: { kind: "call" } })) {
      const fn = call.field("function");
      if (fn?.kind() !== "attribute" || fn.field("attribute")?.text() !== "readfp") continue;
      edits.push(fn.field("attribute")!.replace("read_file"));
      for (const arg of call.field("arguments")?.children() ?? []) {
        if (arg.kind() === "keyword_argument" && arg.field("name")?.text() === "filename") {
          edits.push(arg.field("name")!.replace("source"));
        }
      }
      changes.push({ rule: "configparser.readfp", line: line(call) });
    }
    for (const attribute of root.findAll({ rule: { kind: "attribute" } })) {
      if (attribute.text() !== "configparser.SafeConfigParser") continue;
      edits.push(attribute.field("attribute")!.replace("ConfigParser"));
      changes.push({ rule: "configparser.SafeConfigParser", line: line(attribute) });
    }
    for (const statement of root.findAll({ rule: { kind: "import_from_statement" } })) {
      if (statement.field("module_name")?.text() !== "configparser") continue;
      if (/\bSafeConfigParser\b/.test(statement.text())) {
        changes.push({
          rule: "configparser.SafeConfigParser",
          line: line(statement),
          skipped: "removed-in-3.12",
        });
      }
    }
  }
  for (const statement of root.findAll({
    rule: { any: [{ kind: "import_statement" }, { kind: "import_from_statement" }] },
  })) {
    const modules =
      statement.kind() === "import_from_statement"
        ? [statement.field("module_name")?.text() ?? ""]
        : statement
            .children()
            .filter((c) => c.kind() === "dotted_name" || c.kind() === "aliased_import")
            .map((c) => (c.kind() === "aliased_import" ? c.field("name")!.text() : c.text()));
    for (const module of modules) {
      if (REMOVED_MODULES.has(module.split(".")[0]!)) {
        changes.push({ rule: module, line: line(statement), skipped: "removed-in-3.12" });
      }
    }
  }
  for (const attribute of root.findAll({ rule: { kind: "attribute" } })) {
    if (attribute.text() === "ssl.wrap_socket") {
      changes.push({ rule: "ssl.wrap_socket", line: line(attribute), skipped: "removed-in-3.12" });
    }
  }
  return edits;
}
