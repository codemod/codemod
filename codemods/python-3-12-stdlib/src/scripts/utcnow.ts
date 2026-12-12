import type { Edit } from "codemod/ast-grep";
import {
  type Change,
  fromImports,
  importEntries,
  line,
  localName,
  moduleAliases,
  type Node,
  rewriteFromImport,
} from "./imports.ts";

export interface UtcnowOptions {
  /** Python 3 minor version the code must run on: `datetime.UTC` needs 3.11. */
  minor: number;
  /** Write aware datetimes everywhere instead of keeping the naive values utcnow() returned. */
  aware: boolean;
}

const METHODS = new Set(["utcnow", "utcfromtimestamp"]);

// Reading these gives the same answer from an aware UTC datetime as from the naive one
// utcnow() returned, so the `.replace(tzinfo=None)` can go.
const SAME_WHEN_AWARE = new Set([
  "year",
  "month",
  "day",
  "hour",
  "minute",
  "second",
  "microsecond",
  "date",
  "time",
  "weekday",
  "isoweekday",
  "isocalendar",
  "toordinal",
]);

/** An expression that names UTC: `timezone.utc`, `UTC`, `pytz.utc`, `tz.tzutc()`. */
const UTC_EXPRESSION = /^(?:[A-Za-z_]\w*\.)*(?:utc|UTC|tzutc\(\))$/;

const same = (a: Node | null | undefined, b: Node) =>
  !!a &&
  a.range().start.index === b.range().start.index &&
  a.range().end.index === b.range().end.index;

interface Context {
  root: Node;
  options: UtcnowOptions;
  /** Local names bound to the `datetime` class by `from datetime import datetime [as X]`. */
  classes: Set<string>;
  /** Local names bound to the `datetime` module. */
  modules: Set<string>;
  /** Names `from datetime import` already brings in, by their datetime name. */
  imported: Map<string, string>;
  /** Every identifier in the file. */
  identifiers: Set<string>;
  /** Names to add to `from datetime import ...`. */
  needs: Set<string>;
  django: boolean;
  changes: Change[];
}

/** The `datetime` class expression `node` names, and how to spell UTC next to it. */
function datetimeClass(
  node: Node,
  ctx: Context,
): { cls: string; utc: string | undefined } | undefined {
  if (node.kind() === "identifier" && ctx.classes.has(node.text())) {
    return { cls: node.text(), utc: utcName(ctx) };
  }
  if (node.kind() === "attribute" && node.field("attribute")?.text() === "datetime") {
    const module = node.field("object");
    if (module?.kind() === "identifier" && ctx.modules.has(module.text())) {
      const utc =
        ctx.options.minor >= 11 ? `${module.text()}.UTC` : `${module.text()}.timezone.utc`;
      return { cls: node.text(), utc };
    }
  }
  return undefined;
}

/** How a file that imports the datetime class names UTC, or undefined where the names are taken. */
function utcName(ctx: Context): string | undefined {
  const free = (name: string) => ctx.imported.has(name) || !ctx.identifiers.has(name);
  const spell = (name: string) => ctx.imported.get(name) ?? name;
  if (ctx.options.minor >= 11 && free("UTC")) return spell("UTC");
  if (free("timezone")) return `${spell("timezone")}.utc`;
  const module = [...ctx.modules][0];
  if (module) return ctx.options.minor >= 11 ? `${module}.UTC` : `${module}.timezone.utc`;
  return undefined;
}

function usesName(utc: string, ctx: Context) {
  if (utc === "UTC" && !ctx.imported.has("UTC")) ctx.needs.add("UTC");
  if (utc === "timezone.utc" && !ctx.imported.has("timezone")) ctx.needs.add("timezone");
}

function onlyArgument(call: Node): Node | undefined {
  const args = call.field("arguments");
  if (args?.kind() !== "argument_list") return undefined;
  const named = args.children().filter((c) => c.isNamed() && c.kind() !== "comment");
  if (named.length !== 1) return undefined;
  const kind = named[0]!.kind();
  if (kind === "keyword_argument" || kind === "list_splat" || kind === "dictionary_splat") {
    return undefined;
  }
  return named[0];
}

function noArguments(call: Node): boolean {
  const args = call.field("arguments");
  return args?.kind() === "argument_list" && !args.children().some((c) => c.isNamed());
}

/** `.replace(tzinfo=X)` with nothing else: the X expression. */
function tzinfoArgument(call: Node): Node | undefined {
  const args = call.field("arguments");
  const named = args?.children().filter((c) => c.isNamed() && c.kind() !== "comment") ?? [];
  if (named.length !== 1 || named[0]!.kind() !== "keyword_argument") return undefined;
  if (named[0]!.field("name")?.text() !== "tzinfo") return undefined;
  return named[0]!.field("value") ?? undefined;
}

function rewriteCall(
  call: Node,
  method: string,
  cls: string,
  utc: string,
  ctx: Context,
): Edit | undefined {
  const rule = `datetime.${method}()`;
  const at = line(call);
  let argument = "";
  if (method === "utcfromtimestamp") {
    const arg = onlyArgument(call);
    if (!arg) {
      ctx.changes.push({ rule, line: at, skipped: "unexpected-arguments" });
      return undefined;
    }
    argument = `${arg.text()}, `;
  } else if (!noArguments(call)) {
    ctx.changes.push({ rule, line: at, skipped: "unexpected-arguments" });
    return undefined;
  }
  const aware = (tz: string) =>
    method === "utcnow" ? `${cls}.now(${tz})` : `${cls}.fromtimestamp(${argument}${tz})`;
  const naive = `${aware(utc)}.replace(tzinfo=None)`;

  const parent = call.parent();
  if (parent?.kind() === "attribute" && same(parent.field("object"), call)) {
    const name = parent.field("attribute")?.text() ?? "";
    const outer = parent.parent();
    const called =
      outer?.kind() === "call" && same(outer.field("function"), parent) ? outer : undefined;
    if (name === "replace" && called) {
      const tz = tzinfoArgument(called);
      if (tz && UTC_EXPRESSION.test(tz.text())) {
        ctx.changes.push({ rule, line: at });
        if (tz.text() === utc) usesName(utc, ctx);
        return called.replace(aware(tz.text()));
      }
      if (tz?.text() === "None") {
        ctx.changes.push({ rule, line: at });
        usesName(utc, ctx);
        return called.replace(naive);
      }
    }
    if (name === "timestamp" && called && noArguments(called)) {
      // A naive datetime's timestamp() reads it as local time, so this was only right
      // on machines set to UTC.
      ctx.changes.push({
        rule: `${rule}.timestamp()`,
        line: at,
        changes: "now-correct-off-utc",
      });
      usesName(utc, ctx);
      return call.replace(aware(utc));
    }
    const strftime =
      name === "strftime" && called && onlyArgument(called)?.kind() === "string"
        ? !/%[zZ:]/.test(onlyArgument(called)!.text())
        : false;
    if (SAME_WHEN_AWARE.has(name) || strftime) {
      ctx.changes.push({ rule, line: at });
      usesName(utc, ctx);
      return call.replace(aware(utc));
    }
  }
  if (parent?.kind() === "argument_list") {
    // pytz.utc.localize(datetime.utcnow()) and the like: an aware UTC datetime.
    const outer = parent.parent();
    const fn = outer?.field("function");
    if (
      outer &&
      fn?.kind() === "attribute" &&
      fn.field("attribute")?.text() === "localize" &&
      UTC_EXPRESSION.test(fn.field("object")?.text() ?? "") &&
      same(onlyArgument(outer), call)
    ) {
      ctx.changes.push({ rule, line: at });
      return outer.replace(aware(fn.field("object")!.text()));
    }
  }
  ctx.changes.push({ rule, line: at });
  usesName(utc, ctx);
  return call.replace(ctx.options.aware ? aware(utc) : naive);
}

const LAMBDA_FITS = new Set([
  "keyword_argument",
  "argument_list",
  "assignment",
  "return_statement",
  "pair",
  "expression_list",
]);

/** `default=datetime.utcnow` and other uses of the method as a value. */
function rewriteReference(
  node: Node,
  method: string,
  cls: string,
  utc: string,
  ctx: Context,
): Edit | undefined {
  const rule = `datetime.${method}`;
  const at = line(node);
  const parent = node.parent();
  if (parent?.kind() === "assignment" && same(parent.field("left"), node)) {
    ctx.changes.push({ rule, line: at, skipped: "assigned" });
    return undefined;
  }
  // A lambda in a class body becomes a method and gets `self`; the builtin didn't.
  if (
    parent?.kind() === "assignment" &&
    parent.parent()?.parent()?.parent()?.kind() === "class_definition"
  ) {
    ctx.changes.push({ rule, line: at, skipped: "class-attribute" });
    return undefined;
  }
  if (ctx.django && parent?.kind() === "keyword_argument") {
    // makemigrations can't serialize a lambda.
    ctx.changes.push({ rule, line: at, skipped: "django-field-default" });
    return undefined;
  }
  const value =
    method === "utcnow" ? `${cls}.now(${utc})` : `${cls}.fromtimestamp(timestamp, ${utc})`;
  const body = ctx.options.aware ? value : `${value}.replace(tzinfo=None)`;
  const lambda = method === "utcnow" ? `lambda: ${body}` : `lambda timestamp: ${body}`;
  // The lambda looks `datetime` up when called, so freezegun and mock.patch now reach it;
  // the bound method used to keep the real clock.
  ctx.changes.push({ rule, line: at, changes: "follows-patched-clock" });
  usesName(utc, ctx);
  return node.replace(parent && LAMBDA_FITS.has(parent.kind()) ? lambda : `(${lambda})`);
}

/** `mock_datetime.utcnow.return_value = ...`: a test stub the new code will bypass. */
function isStub(node: Node): boolean {
  const parent = node.parent();
  if (parent?.kind() === "attribute" && same(parent.field("object"), node)) {
    return ["return_value", "side_effect"].includes(parent.field("attribute")?.text() ?? "");
  }
  return parent?.kind() === "assignment" && same(parent.field("left"), node);
}

export function utcnow(root: Node, options: UtcnowOptions, changes: Change[]): Edit[] {
  if (!/\butc(now|fromtimestamp)\b/.test(root.text())) return [];
  const statements = fromImports(root, "datetime");
  const imported = new Map<string, string>();
  const classes = new Set<string>();
  for (const statement of statements) {
    for (const entry of importEntries(statement)) {
      imported.set(entry.name, localName(entry));
      if (entry.name === "datetime") classes.add(localName(entry));
    }
  }
  const ctx: Context = {
    root,
    options,
    classes,
    modules: moduleAliases(root, "datetime"),
    imported,
    identifiers: new Set(root.findAll({ rule: { kind: "identifier" } }).map((id) => id.text())),
    needs: new Set(),
    django: /^\s*(from|import)\s+django\b/m.test(root.text()),
    changes,
  };

  const edits: Edit[] = [];
  const inEdit = (node: Node) =>
    edits.some((e) => e.startPos <= node.range().start.index && node.range().end.index <= e.endPos);
  for (const node of root.findAll({ rule: { kind: "attribute" } })) {
    const method = node.field("attribute")?.text() ?? "";
    // A call inside one rewritten already is left for the next pass.
    if (!METHODS.has(method) || inEdit(node)) continue;
    const object = node.field("object")!;
    const found = datetimeClass(object, ctx);
    if (!found) {
      if (isStub(node)) {
        changes.push({ rule: `datetime.${method}`, line: line(node), skipped: "stubbed-in-tests" });
      }
      continue;
    }
    if (!found.utc) {
      changes.push({ rule: `datetime.${method}`, line: line(node), skipped: "utc-name-taken" });
      continue;
    }
    const parent = node.parent();
    const edit =
      parent?.kind() === "call" && same(parent.field("function"), node)
        ? rewriteCall(parent, method, found.cls, found.utc, ctx)
        : rewriteReference(node, method, found.cls, found.utc, ctx);
    if (edit) edits.push(edit);
  }

  if (ctx.needs.size) {
    for (const statement of statements) {
      const entries = importEntries(statement);
      if (!entries.some((e) => e.name === "datetime")) continue;
      edits.push(
        rewriteFromImport(statement, "datetime", [
          ...entries,
          ...[...ctx.needs].map((name) => ({ name })),
        ]),
      );
    }
  }
  return edits;
}
