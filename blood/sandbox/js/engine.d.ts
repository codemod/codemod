// What the engine library gives the sandbox's own modules
// (crates/engines/src/js/modules.rs). No other code may import it.

declare module "codemod-internal:engine" {
  /** Call the program: `Sandbox.answer` in sandbox.blood says what it knows. */
  export function host(name: string, ...args: unknown[]): any;
  /** The exports of a module of the program's, at once. */
  export function load(name: string): Record<string, unknown>;
  /** Load a module and what it imports, without running it. Throws when it cannot. */
  export function declare(name: string): void;
  export function parse(
    language: string,
    text: string,
    path?: string | null,
    relative?: string | null,
  ): SgRoot;
  export function kind(language: string, kind: string): number;
  /** The language that a node or root is in, `TypeScript`. */
  export function language(of: SgNode | SgRoot): string;
  /** A number that trees of the same text share. */
  export function textId(of: SgNode | SgRoot): number;
  export interface SgRoot {
    root(): SgNode;
    filename(): string;
    source(): string;
  }
  export interface SgNode {
    /** The same for every object that stands for this node. */
    key(): string;
    kind(): string;
    is(kind: string): boolean;
    contains(other: SgNode): boolean;
    text(): string;
    range(): { start: Position; end: Position };
    parent(): SgNode | null;
    ancestors(): SgNode[];
    children(): SgNode[];
    field(name: string): SgNode | null;
    findAll(matcher: unknown): SgNode[];
    getMatch(name: string): SgNode | null;
    getRoot(): SgRoot;
  }
  export interface Position {
    line: number;
    column: number;
    index: number;
  }
  export const SgRoot: { prototype: SgRoot };
  /** The prototype itself: nodes have no constructor. */
  export const SgNode: SgNode;
}

declare module "codemod-internal:builders" {
  export function createRootBuilder(
    parse: (language: string, text: string) => unknown,
    table: (language: string) => string | null,
  ): (root: unknown, language: string) => unknown;
}

declare module "codemod-internal:ast-edit" {
  export function install(native: {
    grammar(language: string): string | null;
    debug(message: string): void;
    language(node: unknown): string;
    rootId(node: unknown): number;
  }): Record<string, unknown>;
}
