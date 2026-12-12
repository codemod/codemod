import { parse } from "codemod/ast-grep";
import type Python from "codemod/ast-grep/langs/python";
import type { FileCallback, WorkflowFile } from "codemod/workflow";
import { distutils } from "./distutils.ts";
import { type Change, insertHelper, insertImport, type Node } from "./imports.ts";
import { removed } from "./removed.ts";
import { DEFAULT_MINOR } from "./target.ts";
import { utcnow } from "./utcnow.ts";

export type { Change } from "./imports.ts";

export interface Options {
  minor: number;
  aware: boolean;
}

const RELEVANT =
  /\b(utcnow|utcfromtimestamp|distutils|imp|asynchat|asyncore|smtpd|wrap_socket|readfp|SafeConfigParser|assert\w*|fail\w*)\b/;

/** Dedupes reports a repeated pass found again. */
function report(changes: Change[], found: Change[]) {
  for (const change of found) {
    if (
      change.skipped &&
      changes.some(
        (c) => c.rule === change.rule && c.line === change.line && c.skipped === change.skipped,
      )
    )
      continue;
    changes.push(change);
  }
}

export function migrate(file: WorkflowFile, options: Options): Change[] | undefined {
  if (!RELEVANT.test(file.text)) return;
  let root: Node = parse<Python>(file).root();
  const changes: Change[] = [];

  // A call nested in another one is rewritten on the next pass.
  for (let pass = 0; pass < 3; pass++) {
    const found: Change[] = [];
    const edits = utcnow(root, options, found);
    report(changes, found);
    if (!edits.length) break;
    root = root.edited(edits);
  }

  const result = distutils(root, options.minor, changes);
  if (result.edits.length) root = root.edited(result.edits);
  for (const helper of result.helpers) root = root.edited([insertHelper(root, helper)]);
  for (const module of [...result.modules].sort()) {
    root = root.edited([insertImport(root, `import ${module}`, module)]);
  }
  for (const [module, names] of result.from) {
    root = root.edited([
      insertImport(root, `from ${module} import ${[...names].sort().join(", ")}`, module),
    ]);
  }

  const edits = removed(root, changes);
  if (edits.length) root = root.edited(edits);

  // The module node starts at the first token; the source keeps blank lines above it.
  let text = root.getRoot().source();
  // Removing the first imports can leave the blank line after them at the top, so the
  // file keeps the blank lines it started with and no more.
  text = /^\n*/.exec(file.text)![0] + text.replace(/^\n+/, "");
  if (text !== file.text) file.write(text);
  changes.sort((a, b) => a.line - b.line);
  return changes.length ? changes : undefined;
}

const migrateFile: FileCallback<Change[]> = (file) =>
  migrate(file, { minor: DEFAULT_MINOR, aware: false });

export default migrateFile;
