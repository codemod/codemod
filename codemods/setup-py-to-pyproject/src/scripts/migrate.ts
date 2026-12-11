import { type Edit, parse, type SgNode } from "codemod/ast-grep";
import { createFile, deleteFile, files } from "codemod/files";
import { type FileCallback, commitChanges } from "codemod/workflow";
import { type Arg, type Change, Skip, build } from "./build.ts";
import { Scope, isDocstring, isMainGuard, named } from "./evaluate.ts";
import { type CfgArg, type Entry, cfgArgs, parseCfg, removeFromCfg } from "./setup-cfg.ts";
import { render } from "./toml.ts";

type Node = SgNode;

const SETUP = new Set(["setup", "setuptools.setup", "distutils.core.setup"]);

const migrate: FileCallback<Change[]> = (file) => {
  const dir = file.path.includes("/") ? file.path.slice(0, file.path.lastIndexOf("/") + 1) : "";
  const root = parse(file).root();
  const scope = new Scope(dir);

  // Run the module up to setup(), which has to be at the top level or under `if __name__ == "__main__":`.
  let call: Node | undefined;
  let statement: Node | undefined;
  const asSetup = (node: Node | undefined) => {
    const inner = node?.kind() === "expression_statement" ? named(node)[0] : undefined;
    return inner?.kind() === "call" && SETUP.has(scope.qualify(inner.field("function")) ?? "")
      ? inner
      : undefined;
  };
  for (const top of named(root)) {
    call = asSetup(top);
    if (!call && top.kind() === "if_statement" && isMainGuard(top)) {
      for (const inner of named(top.field("consequence"))) {
        call = asSetup(inner);
        if (call) break;
        scope.run(inner);
      }
    }
    if (call) {
      statement = top;
      break;
    }
    scope.run(top);
  }
  // `def main(): setup(...)` called under the main guard: the whole module has run by then.
  let wrapper: string | undefined;
  for (const top of call ? [] : named(root)) {
    if (top.kind() !== "function_definition" || named(top.field("parameters")).length) continue;
    const body = named(top.field("body")).filter(
      (node) => node.kind() !== "comment" && !isDocstring(node),
    );
    const inner = body.length === 1 ? asSetup(body[0]) : undefined;
    if (inner) {
      call = inner;
      statement = body[0];
      wrapper = top.field("name")!.text();
      break;
    }
  }
  if (!call || !statement) {
    const nested = root.find({
      rule: { kind: "call", has: { field: "function", regex: "^(setuptools\\.)?setup$" } },
    });
    return nested
      ? [{ rule: "setup.py", line: line(nested), skipped: "setup-call-not-top-level" }]
      : undefined;
  }

  const pyprojectPath = `${dir}pyproject.toml`;
  const pyproject = files.exists(pyprojectPath) ? files.read(pyprojectPath) : undefined;
  const kwargs = named(call.field("arguments")).filter((node) => node.kind() !== "comment");
  const names = new Set(kwargs.map((node) => node.field("name")?.text()));

  // Already moved: a setup() shim without a name next to a pyproject.toml with [project].
  if (pyproject !== undefined && PROJECT.test(pyproject) && !names.has("name")) return undefined;

  if (kwargs.some((node) => node.kind() !== "keyword_argument")) {
    return [
      {
        rule: "setup.py",
        line: line(call),
        skipped: "setup-call-has-positional-or-unpacked-arguments",
      },
    ];
  }

  const args = new Map<string, Arg & { node?: Node; cfg?: CfgArg }>();
  for (const node of kwargs) {
    args.set(node.field("name")!.text(), {
      value: scope.eval(node.field("value")!),
      from: "setup.py",
      line: line(node),
      node,
    });
  }

  // setup.cfg: setup.py's keywords win where both give one, as they do in setuptools.
  const cfgPath = `${dir}setup.cfg`;
  const cfg = files.exists(cfgPath) ? parseCfg(files.read(cfgPath)) : undefined;
  const fromCfg = cfg ? cfgArgs(cfg) : undefined;
  const overridden: CfgArg[] = [];
  const changes: Change[] = [];
  for (const [kw, arg] of fromCfg?.args ?? []) {
    if (args.has(kw)) overridden.push(arg);
    else args.set(kw, { value: arg.value, from: "setup.cfg", line: arg.line, cfg: arg });
  }

  if (pyproject !== undefined) {
    const problem = pyprojectProblem(pyproject);
    if (problem) return [{ rule: "pyproject.toml", line: 1, skipped: problem }];
  }

  let built: ReturnType<typeof build>;
  try {
    built = build(args, dir);
  } catch (error) {
    if (error instanceof Skip)
      return [{ rule: "setup.py", line: line(call), skipped: error.message }];
    throw error;
  }

  const tables = render(built.tables);
  let pyprojectText: string;
  if (pyproject === undefined) {
    pyprojectText = `${buildSystem(built.setuptools)}\n\n${tables}\n`;
  } else {
    const merged = mergePyproject(pyproject, tables, built.setuptools);
    if (typeof merged !== "string")
      return [{ rule: "pyproject.toml", line: 1, skipped: merged.skip }];
    pyprojectText = merged;
  }

  const edits = [];
  edits.push(
    pyproject === undefined
      ? createFile(pyprojectPath, pyprojectText)
      : parse({ text: pyproject, path: pyprojectPath, language: "toml" })
          .root()
          .replace(pyprojectText),
  );
  changes.push({
    rule: pyproject === undefined ? "pyproject.toml: created" : "pyproject.toml: [project] added",
  });

  // setup.cfg loses what moved.
  if (cfg && fromCfg) {
    const moved: Entry[] = [];
    const sections: string[] = [];
    for (const [kw, arg] of args) {
      if (!arg.cfg || built.kept.has(kw)) continue;
      moved.push(...arg.cfg.entries);
      sections.push(...arg.cfg.sections);
    }
    for (const arg of overridden) {
      const kw = [...fromCfg.args].find(([, a]) => a === arg)![0];
      if (built.kept.has(kw)) continue;
      moved.push(...arg.entries);
      sections.push(...arg.sections);
      changes.push({ rule: `setup.cfg ${kw}: setup.py value used`, line: arg.line });
    }
    for (const entry of fromCfg.unknown) {
      changes.push({
        rule: `setup.cfg ${entry.key}`,
        line: entry.start + 1,
        skipped: "kept in setup.cfg",
      });
    }
    if (moved.length || sections.length) {
      const text = removeFromCfg(cfg, moved, sections);
      if (!text) {
        edits.push(deleteFile(cfgPath));
        changes.push({ rule: "setup.cfg: removed" });
      } else {
        edits.push(
          parse({ text: cfg.lines.join("\n"), path: cfgPath, language: "toml" })
            .root()
            .replace(text),
        );
      }
    }
  }

  // setup.py keeps what can't move, or goes.
  const keptNodes = kwargs.filter((node) => built.kept.has(node.field("name")!.text()));
  const shim = rewriteSetupPy(root, call, keptNodes, wrapper);
  commitChanges(edits, { check: false });
  if (shim.trivial) {
    file.delete();
    changes.push({ rule: "setup.py: removed" });
  } else {
    file.write(shim.text);
    if (shim.other)
      changes.push({ rule: "setup.py", line: shim.other, skipped: "other-code-kept" });
  }
  return [...built.changes, ...changes];
};
export default migrate;

const PROJECT = /^\s*\[\s*project\s*[\].]/m;

function line(node: Node): number {
  return node.range().start.line + 1;
}

function buildSystem(setuptools: string): string {
  return `[build-system]\nrequires = ["setuptools>=${setuptools}"]\nbuild-backend = "setuptools.build_meta"`;
}

function pyprojectProblem(text: string): string | undefined {
  if (PROJECT.test(text)) return "pyproject-has-project-table";
  if (/^\s*\[\s*tool\.setuptools\s*[\].]/m.test(text)) return "pyproject-has-tool-setuptools";
  const backend = /^\s*build-backend\s*=\s*["']([^"']*)["']/m.exec(text)?.[1];
  if (backend && !backend.startsWith("setuptools.build_meta")) return "other-build-backend";
  return undefined;
}

function versionAtLeast(spec: string, minimum: string): boolean {
  const have = spec.split(".").map(Number);
  const want = minimum.split(".").map(Number);
  for (let i = 0; i < Math.max(have.length, want.length); i++) {
    const a = have[i] ?? 0;
    const b = want[i] ?? 0;
    if (a !== b) return a > b;
  }
  return true;
}

/** Existing pyproject.toml with the new tables after `[build-system]`, which gets setuptools it can use. */
function mergePyproject(
  text: string,
  tables: string,
  setuptools: string,
): string | { skip: string } {
  const header = /^[ \t]*\[\s*build-system\s*\][^\n]*$/m.exec(text);
  if (!header) {
    return `${buildSystem(setuptools)}\n\n${tables}\n\n${text.replace(/^\s+/, "")}`;
  }
  const start = header.index;
  const next = /^[ \t]*\[/m.exec(text.slice(start + header[0].length));
  const end = next ? start + header[0].length + next.index : text.length;
  let section = text.slice(start, end);
  const requires = /^([ \t]*requires\s*=\s*)\[([\s\S]*?)\]/m.exec(section);
  if (!requires) return { skip: "build-system-without-requires" };
  let items = requires[2]!;
  let found = false;
  for (const match of items.matchAll(/(["'])(.*?)\1/g)) {
    const requirement = match[2]!;
    const name = /^[A-Za-z0-9._-]+/.exec(requirement)?.[0].toLowerCase().replace(/[._]/g, "-");
    if (name !== "setuptools") continue;
    found = true;
    const spec = requirement.slice(name.length).split(";")[0]!.trim();
    if (/<|==|!=|~=/.test(spec)) return { skip: "setuptools-pinned-in-build-system" };
    const lowest = /^>=?\s*([\d.]+)/.exec(spec)?.[1];
    if (lowest && versionAtLeast(lowest, setuptools)) continue;
    items = items.replace(match[0], `"setuptools>=${setuptools}"`);
  }
  if (!found)
    items = items.trim()
      ? `"setuptools>=${setuptools}", ${items.replace(/^\s+/, "")}`
      : `"setuptools>=${setuptools}"`;
  section = section.replace(requires[0], `${requires[1]}[${items}]`);
  const before = text.slice(0, start) + section.replace(/\s+$/, "");
  const after = text.slice(end).replace(/^\s+/, "");
  return `${before}\n\n${tables}\n${after ? `\n${after}` : ""}`;
}

/** Names a top-level statement binds, when removing it unused changes nothing else; undefined when it must stay. */
function binds(statement: Node): string[] | undefined {
  const kind = statement.kind();
  if (kind === "function_definition" || kind === "class_definition")
    return [statement.field("name")!.text()];
  if (kind === "decorated_definition") return binds(statement.field("definition")!);
  if (kind === "with_statement") {
    const out: string[] = [];
    for (const item of statement.findAll({ rule: { kind: "as_pattern_target" } }))
      out.push(item.text());
    for (const inner of named(statement.field("body"))) {
      if (inner.kind() === "comment") continue;
      const bound = binds(inner);
      if (!bound) return undefined;
      out.push(...bound);
    }
    return out;
  }
  if (kind !== "expression_statement") return undefined;
  const inner = named(statement)[0];
  if (inner?.kind() === "assignment" || inner?.kind() === "augmented_assignment") {
    const left = inner.field("left")!;
    const targets = left.kind() === "identifier" ? [left] : named(left);
    return targets.every((target) => target.kind() === "identifier")
      ? targets.map((t) => t.text())
      : undefined;
  }
  if (inner?.kind() === "call" && inner.field("function")?.text() === "exec") {
    const target = named(inner.field("arguments"))[1];
    return target?.kind() === "identifier" ? [target.text()] : undefined;
  }
  return undefined;
}

/** Identifiers a node reads, leaving out attribute and keyword names. */
function references(node: Node, into: Set<string>, skip?: Node) {
  const [from, to] = skip ? [skip.range().start.index, skip.range().end.index] : [0, -1];
  for (const id of [node, ...node.findAll({ rule: { kind: "identifier" } })]) {
    if (id.kind() !== "identifier") continue;
    if (id.range().start.index >= from && id.range().end.index <= to) continue;
    const parent = id.parent();
    if (parent?.kind() === "attribute" && parent.field("attribute")?.id() === id.id()) continue;
    if (parent?.kind() === "keyword_argument" && parent.field("name")?.id() === id.id()) continue;
    into.add(id.text());
  }
}

/** Comment lines directly above a statement, which go with it. */
function leadingComments(statement: Node): Node[] {
  const out: Node[] = [];
  let previous = statement.prev();
  let row = statement.range().start.line;
  while (previous?.kind() === "comment" && previous.range().end.line === row - 1) {
    out.push(previous);
    row = previous.range().start.line;
    previous = previous.prev();
  }
  return out;
}

function rewriteSetupPy(
  root: Node,
  call: Node,
  kept: Node[],
  wrapper: string | undefined,
): { text: string; trivial: boolean; other?: number } {
  const edits: Edit[] = [];

  // setup(...) with only the kept keywords, and the comments just above them.
  const argumentList = call.field("arguments")!;
  const parts: { text: string; comment: boolean }[] = [];
  let comments: Node[] = [];
  for (const child of named(argumentList)) {
    if (child.kind() === "comment") comments.push(child);
    else {
      if (kept.some((node) => node.id() === child.id())) {
        parts.push(
          ...comments.map((c) => ({ text: c.text(), comment: true })),
          { text: child.text(), comment: false },
        );
      }
      comments = [];
    }
  }
  const first = named(argumentList)[0];
  const multiline =
    first !== undefined && first.range().start.line !== argumentList.range().start.line;
  const lineStart = root.text().lastIndexOf("\n", call.range().start.index) + 1;
  const callIndent = /^[ \t]*/.exec(root.text().slice(lineStart))![0];
  let list: string;
  if (!parts.length) list = "()";
  else if (multiline) {
    const indent = `${callIndent}    `;
    list = `(\n${parts.map((p) => `${indent}${p.text}${p.comment ? "" : ","}`).join("\n")}\n${callIndent})`;
  } else list = `(${parts.map((p) => p.text).join(", ")})`;
  edits.push(argumentList.replace(list));

  // Drop top-level code that only fed the keywords that moved.
  // The top-level statement holding setup(): itself, the main guard, or `def main()`.
  const container = named(root).find(
    (node) =>
      node.range().start.index <= call.range().start.index &&
      node.range().end.index >= call.range().end.index,
  )!;
  const statements = named(root).filter(
    (node) => node.kind() !== "comment" && node.id() !== container.id(),
  );
  const refs = new Set<string>();
  references(call.field("function")!, refs);
  for (const node of kept) references(node.field("value")!, refs);
  references(container, refs, call);
  const isImport = (node: Node) =>
    node.kind() === "import_statement" || node.kind() === "import_from_statement";
  const removable = new Map<Node, string[]>();
  for (const node of statements) {
    if (isImport(node) || isDocstring(node)) continue;
    const bound = binds(node);
    if (bound) removable.set(node, bound);
    else references(node, refs);
  }
  let changed = true;
  while (changed) {
    changed = false;
    for (const [node, bound] of removable) {
      if (!bound.some((name) => refs.has(name))) continue;
      removable.delete(node);
      references(node, refs);
      changed = true;
    }
  }
  // Byte offsets, as edits use: a removed statement takes its line ending with it.
  const bytes = new TextEncoder().encode(root.text());
  const removeLine = (node: Node) => {
    const { start, end } = node.range();
    const endPos = bytes[end.index] === 10 ? end.index + 1 : end.index;
    edits.push({ startPos: start.index, endPos, insertedText: "" });
  };
  const remove = (node: Node) => {
    for (const comment of leadingComments(node)) removeLine(comment);
    removeLine(node);
  };
  for (const node of removable.keys()) remove(node);

  for (const node of statements.filter(isImport)) {
    const module = node.field("module_name");
    if (module?.text() === "__future__") continue;
    const items = named(node).filter(
      (item) => item.id() !== module?.id() && item.kind() !== "comment",
    );
    const used = items.filter((item) => {
      const local =
        item.kind() === "aliased_import" ? item.field("alias")!.text() : item.text().split(".")[0]!;
      return refs.has(local);
    });
    if (used.length === items.length) continue;
    if (!used.length) remove(node);
    else if (node.kind() === "import_statement")
      edits.push(node.replace(`import ${used.map((i) => i.text()).join(", ")}`));
    else
      edits.push(
        node.replace(`from ${module!.text()} import ${used.map((i) => i.text()).join(", ")}`),
      );
  }

  const text = `${root
    .commitEdits(edits)
    .replace(/[ \t]+$/gm, "")
    .replace(/\n{3,}/g, "\n\n\n")
    .replace(/^\n+/, "")
    .trimEnd()}\n`;

  // Nothing but imports, comments and setup() left: setup.py can go.
  const isSetup = (node: Node): boolean => {
    const body = (block: Node | null) =>
      named(block).filter((n) => n.kind() !== "comment" && !isDocstring(n));
    if (node.kind() === "expression_statement") {
      const text = node.text();
      return /^[\w.]*setup\s*\(/.test(text) || (wrapper !== undefined && text === `${wrapper}()`);
    }
    if (node.kind() === "function_definition") {
      return node.field("name")?.text() === wrapper && body(node.field("body")).every(isSetup);
    }
    return (
      node.kind() === "if_statement" &&
      isMainGuard(node) &&
      body(node.field("consequence")).every(isSetup)
    );
  };
  const left = named(parse("python", text).root()).filter(
    (node) => node.kind() !== "comment" && !isImport(node) && !isDocstring(node),
  );
  const other = left.find((node) => !isSetup(node));
  const trivial = !kept.length && !other;
  return { text, trivial, other: other ? other.range().start.line + 1 : undefined };
}
