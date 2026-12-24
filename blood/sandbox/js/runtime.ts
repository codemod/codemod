// `codemod/runtime`: what running code tells whoever started it.

import { host } from "codemod-internal:engine";
import { text } from "codemod-internal:arguments";

const json = (meta: unknown): string | null =>
  meta === undefined || meta === null ? null : (JSON.stringify(meta) ?? null);

const event = (kind: string, name: string) =>
  ({
    [name](message: unknown, meta?: unknown): void {
      host("event", kind, text(message), json(meta));
    },
  })[name] as (message: string, meta?: unknown) => void;

const failure = (kind: string, name: string) =>
  ({
    [name](message: unknown, meta?: unknown): never {
      host("failure", kind, text(message), json(meta));
      throw new Error(message as string);
    },
  })[name] as (message: string, meta?: unknown) => never;

export const progress = event("progress", "progress");
export const warn = event("warn", "warn");
export const setCurrentUnit = event("unit", "setCurrentUnit");
export const failFile = failure("file", "failFile");
export const failStep = failure("step", "failStep");
export function isCanceled(): boolean {
  return host("canceled");
}
export default { progress, warn, setCurrentUnit, failFile, failStep, isCanceled };
