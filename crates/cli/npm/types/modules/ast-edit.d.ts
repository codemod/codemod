// oxlint-disable triple-slash-reference
/// <reference path="ast-grep.d.ts" />
/// <reference path="ast-edit/bash.d.ts" />
/// <reference path="ast-edit/c.d.ts" />
/// <reference path="ast-edit/cpp.d.ts" />
/// <reference path="ast-edit/csharp.d.ts" />
/// <reference path="ast-edit/css.d.ts" />
/// <reference path="ast-edit/dart.d.ts" />
/// <reference path="ast-edit/elixir.d.ts" />
/// <reference path="ast-edit/go.d.ts" />
/// <reference path="ast-edit/haskell.d.ts" />
/// <reference path="ast-edit/hcl.d.ts" />
/// <reference path="ast-edit/html.d.ts" />
/// <reference path="ast-edit/java.d.ts" />
/// <reference path="ast-edit/javascript.d.ts" />
/// <reference path="ast-edit/json.d.ts" />
/// <reference path="ast-edit/kotlin.d.ts" />
/// <reference path="ast-edit/lua.d.ts" />
/// <reference path="ast-edit/nix.d.ts" />
/// <reference path="ast-edit/php.d.ts" />
/// <reference path="ast-edit/python.d.ts" />
/// <reference path="ast-edit/ruby.d.ts" />
/// <reference path="ast-edit/rust.d.ts" />
/// <reference path="ast-edit/scala.d.ts" />
/// <reference path="ast-edit/solidity.d.ts" />
/// <reference path="ast-edit/swift.d.ts" />
/// <reference path="ast-edit/tsx.d.ts" />
/// <reference path="ast-edit/typescript.d.ts" />
/// <reference path="ast-edit/yaml.d.ts" />

/**
 * Edits written as templates or built from a grammar, for any language the
 * engine parses. Everything here makes plain `Edit` objects: commit them
 * with `root.commitEdits(edits)` as usual.
 *
 * ```ts
 * import { parse } from "codemod/ast-grep";
 * import { code, replace, ensureImport } from "codemod/ast-edit";
 *
 * const root = parse(file).root();
 * const call = root.find("ReactDOM.render($APP, $EL)");
 * const { name, edit } = ensureImport(root, { from: "react-dom/client", name: "createRoot" });
 * file.write(root.commitEdits([edit, replace(call, code(`${name}($EL).render($APP)`))]));
 * ```
 *
 * - A template's `$NAME` holes take the matched nodes (or `values`). An edit
 *   inside a node a hole copies lands in the copy, so edits compose.
 * - The result is re-indented to where it goes, and fixed up so it stays
 *   valid there: parentheses around a value that would come apart, braces
 *   around statements in a one-statement place, the file's semicolon style,
 *   Rust's tail expression. `--verbose` logs each fix-up.
 * - A hole filled with a node its place can't take throws, naming the
 *   template's line.
 *
 * @experimental
 */
declare module "codemod:ast-edit" {
  import type { Edit, SgNode } from "codemod:ast-grep";

  /** What fills a hole or replaces a node: a node, a template, text, or a list of them. */
  export type Value = SgNode | Code | string | null | undefined | readonly Value[];

  /** A template or a built node; it becomes text when an edit is made from it. */
  export interface Code {
    readonly template: string | null;
  }

  /**
   * A template. `$NAME` and `$$$NAME` take the node (or nodes) the
   * enclosing match captured under that name, or `values[NAME]`. A tagged
   * template takes values in place: `` code`f(${node})` ``.
   *
   * @example
   * ```ts
   * replace(call, code("createRoot($EL).render($APP)"));
   * replace(node, code("$X * 2", { X: other }));
   * ```
   */
  export function code(template: string, values?: Record<string, Value>): Code;
  export function code(template: TemplateStringsArray, ...values: Value[]): Code;

  /**
   * Builders for `lang`'s nodes, named and typed as in its grammar: each
   * takes the node's fields (and `children`, its children without a field),
   * or its text.
   *
   * @example
   * ```ts
   * const b = builders("javascript");
   * replace(call, b.call_expression({ function: "f", arguments: b.arguments({ children: ["a", "b"] }) }));
   * ```
   */
  export function builders<L extends keyof BuilderMap>(lang: L): BuilderMap[L];
  export function builders(
    lang: string,
  ): Record<string, (input: string | Record<string, Value>) => Code>;

  /** One entry for each built-in language, from `types/modules/ast-edit/*.d.ts`. */
  export interface BuilderMap {}

  export interface ReplaceOptions {
    /**
     * `"keep"` (the default) keeps the node's comments: those directly above
     * it with no blank line between, and one after it on its line.
     * `"drop"` replaces them too.
     */
    comments?: "keep" | "drop";
  }

  /**
   * Replace `node` with `value`. Statements in a place that takes one get
   * braces (or their own lines in Python); a value that would come apart
   * gets parentheses.
   *
   * @throws when `value` is a node of a kind `node`'s place can't take.
   */
  export function replace(node: SgNode, value: Value, options?: ReplaceOptions): Edit;

  /**
   * Remove `node` with its comments. In a list, the separator goes too and
   * the list keeps its layout; a Python block left empty gets `pass`.
   */
  export function remove(node: SgNode): Edit;

  /** Insert `value` before `node`: as a list item in a list, otherwise as a statement on its own line. */
  export function insertBefore(node: SgNode, value: Value): Edit;

  /** Insert `value` after `node`: as a list item in a list, otherwise as a statement on its own line. */
  export function insertAfter(node: SgNode, value: Value): Edit;

  export interface ImportRequest {
    /** The module: `"react-dom/client"`, `"os.path"`, `"std::collections"`. */
    from: string;
    /** A named import. */
    name?: string;
    /** A default import's local name (JavaScript and TypeScript). */
    default?: string;
    /** A namespace import's local name (`import * as x`, `import x`). */
    namespace?: string;
  }

  /**
   * Make an import available in `node`'s file, for JavaScript, TypeScript,
   * Python and Rust. Returns the local name to use and the edit to commit
   * (null when the file already imports it). A new import takes a fresh name
   * when the file uses the name already, and imports asked for in one file
   * merge into one statement per module.
   *
   * @throws for a language other than those.
   */
  export function ensureImport(
    node: SgNode,
    request: ImportRequest,
  ): { name: string; edit: Edit | null };

  /** `name`, or `name2`, `name3`... whichever `node`'s file doesn't use yet. */
  export function freshName(node: SgNode, name: string): string;

  /** A whole-file change for `commitChanges()` from `codemod/workflow`. */
  export type FileChange =
    | { readonly op: "create"; readonly path: string; readonly text: string }
    | { readonly op: "move"; readonly from: string; readonly to: string }
    | { readonly op: "delete"; readonly path: string };

  /**
   * A new file, for `commitChanges()`. Paths are relative to the target. The file
   * must not exist, unless the same commit deletes it.
   */
  export function createFile(path: string, text: string): FileChange;
  /**
   * Move a file, for `commitChanges()`. Edits in the same commit, made on the file
   * at `from`, land at `to`.
   */
  export function moveFile(from: string, to: string): FileChange;
  /** Delete a file, for `commitChanges()`. The same commit can't edit it. */
  export function deleteFile(path: string): FileChange;
}
