// What nodes and roots have besides ast-grep's own methods: edits, renames
// and builders. Loaded before any other code of an isolate.

import { host, language, load, parse, SgNode, SgRoot, textId } from "codemod-internal:engine";
import { maybeFlag, text, typeName } from "codemod-internal:arguments";

type Node = SgNode;
type Root = SgRoot;

/** Put methods on a prototype, out of sight of code that lists its keys. */
export function extend(prototype: object, methods: object): void {
  for (const [name, method] of Object.entries(Object.getOwnPropertyDescriptors(methods))) {
    Object.defineProperty(prototype, name, { ...method, enumerable: false });
  }
}

/** The members of an edit or a file change that mean something. */
const MEMBERS = [
  "startPos",
  "endPos",
  "insertedText",
  "astEdit",
  "__codemodTree",
  "__codemodFile",
  "op",
  "path",
  "text",
  "from",
  "to",
];

/** Edits as the program reads them, which does not see hidden members. */
export function plainEdits(edits: unknown): unknown {
  if (!Array.isArray(edits)) return edits;
  return edits.map((edit) => {
    if (typeof edit !== "object" || edit === null) return edit;
    const plain: Record<string, unknown> = {};
    for (const name of MEMBERS) {
      const value = edit[name];
      if (value !== undefined) plain[name] = value;
    }
    return plain;
  });
}

let builderOf: ((root: unknown, language: string) => unknown) | undefined;

extend(SgRoot.prototype, {
  /** Node builders for the root's language, in its file's style. Made once per root. */
  get builder(): unknown {
    builderOf ??= (
      load("codemod-internal:builders") as unknown as typeof import("codemod-internal:builders")
    ).createRootBuilder(
      (language, source) => parseText(language, source),
      (language) => host("grammar.data", "builders", language),
    );
    return builderOf(this, language(this as unknown as Root));
  },
  rename(this: Root, path: unknown): void {
    host("root.rename", this, text(path));
  },
  write(this: Root, content: unknown, options?: unknown): void {
    text(content);
    let check: boolean | null = null;
    if (options !== undefined && options !== null) {
      if (typeof options !== "object" && typeof options !== "function") {
        throw new TypeError("write(text, options): options must be an object");
      }
      check = maybeFlag((options as { check?: unknown }).check) ?? true;
    }
    host("root.write", this, content, check);
  },
});

/** Parse a text, with the message of `parse()` for a language that is not one. */
export function parseText(
  language: string,
  source: string,
  path?: string | null,
  relative?: string | null,
): Root {
  try {
    return parse(language, source, path, relative);
  } catch (error) {
    throw new Error(`Failed to parse: ${unsupported(language, error)}`);
  }
}

function unsupported(language: string, error: unknown): string {
  return `Unsupported language: ${language}. Error: ${(error as Error).message}`;
}

/** The text that `replace()` puts in: a string, or that of a built node. */
function replacement(value: unknown): string {
  if (typeof value === "string") return value;
  if ((typeof value === "object" && value !== null) || typeof value === "function") {
    const method = (value as { text?: unknown }).text;
    if (typeof method === "function") {
      const made = method.call(value);
      if (typeof made === "string") return made;
    }
  }
  throw new TypeError(
    `replace() expects a string or a node from root.builder, got ${typeName(value)}`,
  );
}

/** What 2.1 had, which only its compatibility mode still has. */
const removed = (name: "definition" | "references") =>
  function (this: Node, options?: unknown): unknown {
    if (host("semantic.compat")) {
      const { [name]: answer } = load(
        "codemod-internal:compat-nodes",
      ) as unknown as typeof import("codemod-internal:compat-nodes");
      return answer(this, options);
    }
    throw new TypeError(
      `node.${name}() was removed in 2.2: use symbols(lang).${name}.get(node) from codemod/semantic (\`codemod workflow upgrade\` rewrites it)`,
    );
  };

extend(SgNode, {
  replace(this: Node, value: unknown): object {
    const range = this.range();
    const edit = {
      startPos: range.start.index,
      endPos: range.end.index,
      insertedText: replacement(value),
    };
    // Which text the edit is of, and which file: out of sight, for the
    // checks when edits are committed.
    const file = this.getRoot().filename();
    Object.defineProperty(edit, "__codemodTree", { value: textId(this) });
    if (file) Object.defineProperty(edit, "__codemodFile", { value: file });
    return edit;
  },
  commitEdits(this: Node, edits: unknown, options?: unknown): string {
    const root = this.parent() === null;
    // The root node starts at its first token: its text leaves out what is
    // before that, which must stay in the file.
    const old = root ? this.getRoot().source() : this.text();
    const offset = root ? 0 : this.range().start.index;
    return host("edits.commit", old, offset, root, textId(this), plainEdits(edits), options);
  },
  edited(this: Node, edits: unknown, options?: unknown): Node {
    if (this.parent() !== null) {
      throw new Error("edited() is a method of the root node: root.edited(edits)");
    }
    const source = (this as unknown as { commitEdits(e: unknown, o: unknown): string }).commitEdits(
      edits,
      options,
    );
    return (host("root.reparsed", this.getRoot(), source) as Root).root();
  },
  definition: removed("definition"),
  references: removed("references"),
});
