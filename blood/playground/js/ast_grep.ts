// `ast-grep`: trees of source text, from the parser that the page has.

import { kind as kindOf, parse as parsed, SgNode, SgRoot } from "codemod-internal:engine";
import { hasParser } from "codemod-internal:library";
import { maybeText, text } from "codemod-internal:arguments";

function parseText(language: string, source: string, path: string | null = null): SgRoot {
  if (!hasParser()) {
    throw new Error(
      "Failed to parse: Tree-sitter parser not initialized. Call setupParser() first before parsing.",
    );
  }
  try {
    return parsed(language, source, path);
  } catch (error) {
    throw new Error(`Failed to parse: ${(error as Error).message}`);
  }
}

function languageOf(options: unknown): string | null {
  const isObject =
    (typeof options === "object" && options !== null) || typeof options === "function";
  return isObject ? maybeText((options as { language?: unknown }).language) : null;
}

/**
 * - `parse(language, text)`, the first form there was;
 * - `parse(text, { language })`;
 * - `parse(file)` and `parse(file, { language })`, for an object with `text`
 *   and maybe `path` and `language`, whose path the root then has.
 */
export function parse(source: unknown, options?: unknown): SgRoot {
  if (typeof source === "string") {
    if (typeof options === "string") return parseText(source, options);
    const language = languageOf(options);
    if (language === null) {
      throw new Error('parse(text) needs a language: parse(text, { language: "tsx" })');
    }
    return parseText(language, source);
  }
  if ((typeof source !== "object" || source === null) && typeof source !== "function") {
    throw new TypeError(
      "parse() expects source text or a file object, for example parse(file) or parse(text, { language })",
    );
  }
  const file = source as { text?: unknown; path?: unknown; language?: unknown };
  const content = maybeText(file.text);
  if (content === null) {
    throw new TypeError(
      "parse(file) expects an object with a string `text`, such as the file a forEachFile callback receives",
    );
  }
  const path = maybeText(file.path);
  const language = languageOf(options) ?? maybeText(file.language);
  if (language === null) {
    throw new Error(
      `parse(file): no language for '${path ?? "<file>"}'; pass one with parse(file, { language })`,
    );
  }
  return parseText(language, content, path);
}

/** The same: what it once waited for is there from the start. */
export function parseAsync(source: unknown, options?: unknown): SgRoot {
  if (!hasParser()) {
    throw new Error(
      "Tree-sitter parser not initialized. Ensure setupParser() has completed before calling parseAsync.",
    );
  }
  return parse(source, options);
}

export function kind(language: unknown, name: unknown): number {
  return kindOf(text(language), text(name));
}

export { SgNode as SgNodeRjs, SgRoot as SgRootRjs };
export default { SgRootRjs: SgRoot, SgNodeRjs: SgNode, parse, parseAsync, kind };
