// The page's side of `sandbox.wasm`, which is written in Blood. It gives the
// module syntax trees, from web-tree-sitter, and what else only a page has.
//
// A message to the module, or from it, is a line of JSON, and after its line
// break whatever text it is about.

import { Language, Parser, type TreeCursor } from "web-tree-sitter";
import { fetch } from "./capabilities.js";
import { readValues } from "./values.js";

/** What the module exports. Addresses and sizes of 64 bits are `bigint`s. */
interface Exports {
  memory: WebAssembly.Memory;
  __wasm_call_ctors(): void;
  blood_alloc(size: number, align: number): number;
  blood_free(address: number, size: number): void;
  playground_start(): void;
  playground_room(size: bigint): bigint;
  playground_ask(address: number, size: number): bigint;
}

interface Answer {
  head: Record<string, unknown>;
  body: Uint8Array<ArrayBuffer>;
}

/** A module that runs, and the requests that it waits for. */
interface Run {
  waiting: number;
  answers: { call: number; worked: boolean; said: string }[];
  /** Goes on when there is an answer. */
  wake?: () => void;
}

const encoder = new TextEncoder();
// A byte order mark is part of a text.
const decoder = new TextDecoder("utf-8", { ignoreBOM: true });

/** How many numbers `flattened` gives for a node. */
const FIELDS = 10;
const NAMED = 1 << 16;
const MISSING = 1 << 17;
const NO_PARENT = 0xffffffff;

export class Playground {
  private exports!: Exports;
  private parser: Parser | undefined;
  /** What the rules and patterns of the page are for. */
  private language = "javascript";
  /** Whose code runs right now. */
  private run: Run | undefined;
  /** Why the module gave up, when it did. */
  private panic: string | undefined;

  /** What the module imports. */
  readonly imports = {
    playground: {
      ask: (name: number, nameSize: number, data: number, size: number): number => {
        const bytes = this.bytes(data, size);
        try {
          this.answer(this.do(decoder.decode(this.bytes(name, nameSize)), bytes));
          return 1;
        } catch (error) {
          this.answer(encoder.encode(error instanceof Error ? error.message : String(error)));
          return 0;
        }
      },
    },
  };

  /** Take the instance made with `imports`. */
  start(instance: WebAssembly.Instance): void {
    this.exports = instance.exports as unknown as Exports;
    this.exports.__wasm_call_ctors();
    this.exports.playground_start();
  }

  initializeTreeSitter(options?: { locateFile?: (path: string) => string }): Promise<void> {
    return Parser.init(options);
  }

  /** Use this parser from now on. */
  setupParser = async (language: string, path: string): Promise<void> => {
    this.ask({ do: "language", language });
    this.language = language;
    const parser = named("Parser error", () => new Parser());
    let loaded: Language;
    try {
      loaded = await Language.load(path);
    } catch (error) {
      parser.delete();
      throw wrong("Language error", error);
    }
    named("Language error", () => parser.setLanguage(loaded));
    this.parser?.delete();
    this.parser = parser;
    const names = {
      kinds: Array.from(loaded.types, (kind) => kind || "ERROR"),
      fields: Array.from(loaded.fields, (field) => field ?? ""),
    };
    this.ask({ do: "parser" }, JSON.stringify(names));
  };

  /** What rules match, by their ids. */
  scanFind = (source: string, rules: unknown[]): Map<string, unknown[]> => {
    const found: [string, { env: [string, unknown][] }[]][] = this.read({
      head: { do: "find", language: this.language, rules: rules.map(plain) },
      body: source,
    });
    return new Map(
      found.map(([rule, matches]) => [
        rule,
        matches.map((match) => ({ ...match, env: new Map(match.env) })),
      ]),
    );
  };

  /** The source with the fixes of rules. */
  scanFix = (source: string, rules: unknown[]): string => {
    const head = { do: "fix", language: this.language, rules: rules.map(plain) };
    return decoder.decode(this.ask(head, source).body);
  };

  dumpASTNodes = (source: string): unknown =>
    withoutNulls(this.read({ head: { do: "nodes" }, body: source }));

  dumpPattern = (pattern: string, selector?: string | null): unknown =>
    withoutNulls(
      this.read({
        head: { do: "pattern", language: this.language, selector: selector ?? null },
        body: pattern,
      }),
    );

  /** Call a function of a module, and wait for what it returns. */
  async runModule(
    invocation: string,
    method: string,
    name: string,
    modules: Record<string, unknown>,
    code: string,
    input: string,
  ): Promise<any> {
    const sources = Object.entries(modules).map(([name, source]) => [
      name,
      typeof source === "string" ? source : "",
    ]);
    const run: Run = { waiting: 0, answers: [] };
    let answer = this.during(
      run,
      { do: "run", invocation, method, name, modules: sources, input },
      code,
    );
    const { session } = answer.head;
    let result = answer.head.waits ? undefined : answer;
    try {
      // What was asked for is waited for, even after the function returned.
      while (run.waiting > 0 || run.answers.length > 0) {
        const next = run.answers.shift();
        if (!next) {
          await new Promise<void>((resolve) => (run.wake = resolve));
          continue;
        }
        const { said, ...head } = next;
        answer = this.during(run, { do: "wake", session, ...head }, said);
        if (!result && !answer.head.waits) result = answer;
      }
    } finally {
      this.ask({ do: "close", session });
    }
    if (!result) {
      throw new Error(
        "The promise that the module returned can never settle: nothing is left to run.",
      );
    }
    if (typeof result.head.thrown === "string") throw new Error(result.head.thrown);
    return readValues(result.body);
  }

  /** Send a message for a run, whose code may ask for things meanwhile. */
  private during(run: Run, head: object, body: string): Answer {
    const before = this.run;
    this.run = run;
    try {
      return this.ask(head, body);
    } finally {
      this.run = before;
    }
  }

  private read<T>(message: { head: object; body: string }): T {
    return JSON.parse(decoder.decode(this.ask(message.head, message.body).body));
  }

  /** Send a message. Throws when the answer is an error. */
  private ask(head: object, body = ""): Answer {
    const message = encoder.encode(`${wellFormed(JSON.stringify(head))}\n${body}`);
    const address = this.exports.blood_alloc(message.length, 16) >>> 0;
    if (address === 0) throw new Error("There is no memory left");
    this.bytes(address, message.length).set(message);
    let place: bigint;
    try {
      place = this.exports.playground_ask(address, message.length);
    } catch (error) {
      const why = this.panic;
      this.panic = undefined;
      throw why === undefined ? error : new WebAssembly.RuntimeError(`unreachable: ${why}`);
    }
    const packed = BigInt.asUintN(64, place);
    const answer = this.bytes(Number(packed >> 32n), Number(packed & 0xffffffffn)).slice();
    this.exports.blood_free(address, message.length);
    const end = answer.indexOf(10);
    const said = JSON.parse(decoder.decode(answer.subarray(0, end)));
    if (typeof said.error === "string") throw new Error(said.error);
    return { head: said, body: answer.subarray(end + 1) };
  }

  /** Memory of the module, which moves when it grows: look again each time. */
  private bytes(address: number, size: number): Uint8Array<ArrayBuffer> {
    return new Uint8Array(this.exports.memory.buffer as ArrayBuffer, address >>> 0, size >>> 0);
  }

  private answer(bytes: Uint8Array): void {
    const address = Number(this.exports.playground_room(BigInt(bytes.length)));
    this.bytes(address, bytes.length).set(bytes);
  }

  /** What the module asks of the page. */
  private do(what: string, data: Uint8Array<ArrayBuffer>): Uint8Array {
    const text = () => decoder.decode(data);
    switch (what) {
      case "parse":
        return this.parse(text());
      case "kind":
        return number(this.parser?.language?.idForNodeType(text(), true));
      case "field":
        return number(this.parser?.language?.fieldIdForName(text()));
      case "atob":
        return encoder.encode(globalThis.atob(text()));
      case "btoa":
        return encoder.encode(globalThis.btoa(text()));
      case "console.log":
      case "console.warn":
      case "console.error":
        globalThis.console[what.slice("console.".length) as "log"](
          ...(readValues(data) as unknown[]),
        );
        return new Uint8Array();
      case "fetch":
        this.fetch(text());
        return new Uint8Array();
      case "panic":
        this.panic = text();
        return new Uint8Array();
    }
    throw new Error(`internal error: the page does no ${what}`);
  }

  /** Start one: a number, the invocation, and the inputs, each on a line. */
  private fetch(request: string): void {
    const run = this.run;
    if (!run) throw new Error("internal error: nothing runs");
    const [call, invocation, ...inputs] = request.split("\n");
    const settle = (worked: boolean, said: string) => {
      run.waiting -= 1;
      run.answers.push({ call: Number(call), worked, said });
      run.wake?.();
    };
    run.waiting += 1;
    fetch(invocation as never, inputs.join("\n")).then(
      (said: unknown) => settle(true, typeof said === "string" ? said : ""),
      (error: unknown) => settle(false, error instanceof Error ? error.message : String(error)),
    );
  }

  private parse(source: string): Uint8Array {
    const { parser } = this;
    if (!parser) {
      throw new Error(
        "Tree-sitter parser not initialized. Call setupParser() first before using any parsing functions.",
      );
    }
    const tree = named("Parser error", () => parser.parse(source));
    if (!tree) throw new Error("Failed to parse");
    const cursor = tree.walk();
    try {
      return flattened(cursor, tree.rootNode.descendantCount);
    } finally {
      cursor.delete();
      tree.delete();
    }
  }
}

/**
 * The nodes of a tree, each before its children: the kind with what else the
 * node is, the field, the id, the number of the parent, the first and last
 * code unit, and the line and column of both.
 */
function flattened(cursor: TreeCursor, count: number): Uint8Array {
  const words = new Uint32Array(count * FIELDS);
  const parents: number[] = [];
  let number = 0;
  while (true) {
    const { startPosition: start, endPosition: end } = cursor;
    const flags = (cursor.nodeIsNamed ? NAMED : 0) | (cursor.nodeIsMissing ? MISSING : 0);
    words.set(
      [
        cursor.nodeTypeId | flags,
        cursor.currentFieldId,
        cursor.nodeId,
        parents.at(-1) ?? NO_PARENT,
        cursor.startIndex,
        cursor.endIndex,
        start.row,
        start.column,
        end.row,
        end.column,
      ],
      number * FIELDS,
    );
    if (cursor.gotoFirstChild()) {
      parents.push(number);
    } else {
      while (!cursor.gotoNextSibling()) {
        if (!cursor.gotoParent()) return new Uint8Array(words.buffer);
        parents.pop();
      }
    }
    number += 1;
  }
}

/** The number of a kind or field; 0 for none. */
function number(id: number | null | undefined): Uint8Array {
  return new Uint8Array(new Uint16Array([id ?? 0]).buffer);
}

function wrong(where: string, error: unknown): Error {
  return new Error(`${where}: ${error instanceof Error ? error.message : String(error)}`);
}

function named<T>(where: string, call: () => T): T {
  try {
    return call();
  } catch (error) {
    throw wrong(where, error);
  }
}

/** A rule as JSON has it: its maps can be `Map`s. */
function plain(value: unknown): unknown {
  if (value instanceof Map) {
    return Object.fromEntries(Array.from(value, ([key, item]) => [key, plain(item)]));
  }
  if (Array.isArray(value)) return value.map(plain);
  if (typeof value !== "object" || value === null) return value;
  return Object.fromEntries(Object.entries(value).map(([key, item]) => [key, plain(item)]));
}

/**
 * `null` says that a node of a tree has no such thing, which is `undefined`
 * here. Trees can be deep, so this does not call itself.
 */
function withoutNulls(tree: { children: any[] }): unknown {
  const left: Record<string, any>[] = [tree];
  for (let node = left.pop(); node; node = left.pop()) {
    for (const key in node) if (node[key] === null) node[key] = undefined;
    left.push(...node.children);
  }
  return tree;
}

/**
 * JSON whose texts can be UTF-8. Half of a surrogate pair is no character:
 * `JSON.stringify` writes one as an escape.
 */
function wellFormed(json: string): string {
  return json.replace(/\\(?:ud[89a-f][0-9a-f]{2}|.)/g, (escape) =>
    escape.startsWith("\\ud") ? "\ufffd" : escape,
  );
}
