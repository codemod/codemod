// What the modules of `sandbox/js` import from the engine, for the page:
// there is no file system, no target and no compatibility mode here.

import {
  ask,
  call,
  kind as kindOf,
  language,
  load,
  parse,
  rootId,
  SgNode,
  SgRoot,
  table,
  textId,
} from "codemod-internal:library";

export { language, load, parse, SgNode, SgRoot, textId };

/** The number of a kind. */
export function kind(language: string, name: string): number {
  return kindOf(language, name);
}

const renamed = new Set<number>();

/** Files are not here to rename: this only checks what the CLI checks. */
function rename(root: SgRoot, path: string): void {
  if (path === "") throw new Error("rename() requires a non-empty path");
  const id = rootId(root);
  if (renamed.has(id)) {
    throw new Error("rename() has already been called for this file. It can only be called once.");
  }
  renamed.add(id);
}

/** The same file with another text. */
function reparsed(root: SgRoot & { relativeFilename(): string }, text: string): SgRoot {
  try {
    return parse(language(root), text, root.filename() || null, root.relativeFilename() || null);
  } catch (error) {
    throw new Error(`Failed to parse: ${(error as Error).message}`);
  }
}

/** Do what a module asks of the program that runs it. */
export function host(name: string, ...args: any[]): unknown {
  switch (name) {
    case "edits.commit":
      return call(name, JSON.stringify(args));
    case "fetch":
      // The page starts one, whose answer `wake` brings.
      return ask(name, args.join("\n"));
    case "grammar.data":
      return table(args[1]) ?? null;
    case "root.rename":
      return rename(args[0], args[1]);
    case "root.reparsed":
      return reparsed(args[0], args[1]);
    case "root.write":
      throw new Error("write() is only available in native mode");
    case "semantic.compat":
      return false;
  }
  throw new Error(`internal error: nothing answers ${name}`);
}
