// What the engine library gives the playground's own modules
// (crates/engines/web/src/js/library.rs). No other code may import it.

declare module "codemod-internal:library" {
  import type { SgNode, SgRoot } from "codemod-internal:engine";

  /** Have the page do something at once. */
  export function ask(name: string, text: string): string;
  /** Call the program: `playground.answer_code` in run.blood says what it knows. */
  export function call(name: string, text: string): string;
  /** Give the page values, with `instead` for those that cannot leave. */
  export function tell(name: string, instead: string, ...values: unknown[]): void;
  /** What gets the answers that the page has later. */
  export function waker(wake: (call: number, worked: boolean, said: string) => void): void;
  export function hasParser(): boolean;
  /** A number that no other root of the session has. */
  export function rootId(of: SgNode | SgRoot): number;
  /** What the builders of a language are made from, as JSON. */
  export function table(language: string): string | undefined;
  export { kind, language, load, parse, SgNode, SgRoot, textId } from "codemod-internal:engine";
}
