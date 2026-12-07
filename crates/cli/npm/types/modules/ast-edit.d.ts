// oxlint-disable triple-slash-reference
/// <reference path="ast-grep.d.ts" />

/**
 * Edits written as templates, for any language the engine parses.
 * Everything here makes plain `Edit` objects: commit them with
 * `root.commitEdits(edits)` as usual. To build nodes, use `root.builder`
 * from `codemod/ast-grep`: a built node goes wherever a string does here.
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
  import type { Built, Edit, SgNode } from "codemod:ast-grep";

  /**
   * What fills a hole or replaces a node: a node, a node `root.builder` made,
   * a template, text, or a list of them.
   */
  export type Value = SgNode | Built | Code | string | null | undefined | readonly Value[];

  /** A template; it becomes text when an edit is made from it. */
  export interface Code {
    readonly template: string;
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
   * // a built node fills a hole like text does
   * replace(node, code("await $X", { X: root.builder.callExpression({ function: "load", arguments: [] }) }));
   * ```
   */
  export function code(template: string, values?: Record<string, Value>): Code;
  export function code(template: TemplateStringsArray, ...values: Value[]): Code;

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
}
