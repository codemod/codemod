// Decides whether a codemod package needs `engine: "2.1"` once 2.3 runs
// unmarked packages on the latest engine. A package needs it when its code
// relies on something only 2.1 compatibility mode does:
//
// - node.definition() / node.references() (2.2 nodes don't have them);
// - codemod:metrics (2.2 removed the module);
// - forEachFile's semanticAnalysis or a YAML step's semantic_analysis (2.2
//   ignores both: lookups always see the workspace);
// - lookups that 2.1 kept in the node's file;
// - commitEdits edits that can overlap (2.1 kept the first, 2.2 throws);
// - written text that can have new syntax errors (2.2 fails the file).
//
// The first two are certain from the source. The rest can't be decided from
// source alone, so they are findings with `certain: false`, and the caller
// chooses which way they count (`Lean`).

import { parse } from "codemod/ast-grep";
import type { SgNode, SgRoot } from "codemod/ast-grep";

export type Check =
  | "node-definition-references"
  | "metrics"
  | "semantic-analysis"
  | "file-scoped-lookups"
  | "overlapping-edits"
  | "unchecked-writes";

export interface Finding {
  check: Check;
  /** Decided from the source; otherwise the code may or may not do it. */
  certain: boolean;
  file: string;
  line: number;
  detail: string;
}

/** How findings that can't be decided count: `pin` keeps the package on 2.1. */
export type Lean = "pin" | "latest";

export interface Verdict {
  /** The package directory, relative to the target ("." for the target itself). */
  package: string;
  /** The engine codemod.yaml already names, if any. */
  declared: string | null;
  needsEngine21: boolean;
  findings: Finding[];
  /** Source files read, relative to the target. */
  sources: string[];
}

/** Reads the target: `read` gives undefined for a missing file. */
export interface Target {
  read(path: string): string | undefined;
  list(glob: string): string[];
}

export function decide(findings: readonly Finding[], lean: Lean): boolean {
  return findings.some((finding) => finding.certain || lean === "pin");
}

export function analyzePackage(dir: string, manifest: string, target: Target, lean: Lean): Verdict {
  const declared = topLevelValue(manifest, "engine") ?? null;
  const findings: Finding[] = [];
  const sources = new Set<string>();
  const workspace = workspacePackages(target);

  const queue: string[] = [];
  let asksForWorkspace = false;
  for (const workflow of workflowFiles(dir, manifest, target)) {
    const text = target.read(workflow);
    if (text === undefined) continue;
    if (/\.ya?ml$/.test(workflow)) {
      const yaml = readYamlWorkflow(workflow, text);
      findings.push(...yaml.findings);
      asksForWorkspace ||= yaml.asksForWorkspace;
      for (const transform of yaml.transforms) queue.push(join(dirname(workflow), transform));
    } else {
      queue.push(workflow);
    }
  }

  let usesLookups: Finding | undefined;
  while (queue.length > 0) {
    const path = queue.shift()!;
    if (sources.has(path)) continue;
    const text = target.read(path);
    if (text === undefined) continue;
    sources.add(path);
    const source = readSource(path, text);
    findings.push(...source.findings);
    asksForWorkspace ||= source.asksForWorkspace;
    usesLookups ??= source.lookups;
    for (const specifier of source.imports) {
      const resolved = resolveImport(path, specifier, target, workspace);
      if (resolved) queue.push(resolved);
    }
  }

  if (usesLookups && !asksForWorkspace) {
    findings.push({
      ...usesLookups,
      check: "file-scoped-lookups",
      certain: false,
      detail: `${usesLookups.detail} without workspace analysis: 2.1 answered from the node's file, 2.2 from the whole target`,
    });
  }

  return {
    package: dir,
    declared,
    needsEngine21: decide(findings, lean),
    findings,
    sources: [...sources],
  };
}

/** The workflow files codemod.yaml names, or the default ones next to it. */
function workflowFiles(dir: string, manifest: string, target: Target): string[] {
  const named = [
    topLevelValue(manifest, "workflow"),
    ...[...manifest.matchAll(/^\s+(?:-\s+)?path:\s*["']?([^"'\s#]+)/gm)].map((match) => match[1]),
  ].filter((path): path is string => !!path);
  const candidates =
    named.length > 0
      ? named
      : ["workflow.yaml", "workflow.yml", "workflow.ts", "src/workflow.ts", "workflow.js"];
  return candidates
    .map((path) => join(dir, path))
    .filter((path) => target.read(path) !== undefined);
}

interface YamlWorkflow {
  transforms: string[];
  asksForWorkspace: boolean;
  findings: Finding[];
}

function readYamlWorkflow(file: string, text: string): YamlWorkflow {
  const transforms: string[] = [];
  const findings: Finding[] = [];
  let asksForWorkspace = false;
  const lines = text.split("\n");
  lines.forEach((line, index) => {
    const jsFile = /^\s*js_file:\s*["']?([^"'\s#]+)/.exec(line);
    if (jsFile) transforms.push(jsFile[1]!);
    const semantic = /^\s*semantic_analysis:\s*(.*)$/.exec(line);
    if (semantic) {
      const value = semanticAnalysisValue(semantic[1]!, lines.slice(index + 1));
      asksForWorkspace ||= value === "workspace";
      findings.push({
        check: "semantic-analysis",
        certain: false,
        file,
        line: index + 1,
        detail: `semantic_analysis: ${value} (2.2 ignores it; it matters only to lookups)`,
      });
    }
  });
  return { transforms, asksForWorkspace, findings };
}

/** `file`, `workspace`, or the mode of a `{ mode, root }` mapping. */
function semanticAnalysisValue(inline: string, following: string[]): string {
  const value = inline
    .replace(/#.*/, "")
    .trim()
    .replace(/^["']|["']$/g, "");
  if (value && !value.startsWith("{")) return value;
  const mode = /mode:\s*["']?(\w+)/.exec(value || following.slice(0, 3).join("\n"));
  return mode?.[1] ?? "custom";
}

interface Source {
  imports: string[];
  findings: Finding[];
  asksForWorkspace: boolean;
  lookups?: Finding;
}

/** Names that make lookups, in the modules 2.1 and 2.2 had them in. */
const LOOKUPS = new Set([
  "symbols",
  "dataflow",
  "callGraph",
  "types",
  "entryPoints",
  "lookup",
  "join",
  "crawl",
]);
const ANALYSIS_MODULES = /^codemod[/:](semantic|ast-grep|main)$/;
/** @jssg/utils helpers that answer through the semantic provider. */
const SEMANTIC_HELPERS = /^@jssg\/utils\/javascript\/(bindings|modules)$/;

function readSource(file: string, text: string): Source {
  const root = parse(languageOf(file), text);
  const at = (node: SgNode, check: Check, certain: boolean, detail: string): Finding => ({
    check,
    certain,
    file,
    line: node.range().start.line + 1,
    detail,
  });
  const findings: Finding[] = [];
  const imports: string[] = [];
  let lookups: Finding | undefined;
  let asksForWorkspace = false;

  for (const statement of root.root().findAll({ rule: { kind: "import_statement" } })) {
    const module = stringValue(statement.field("source"));
    if (module === undefined) continue;
    imports.push(module);
    if (/^codemod[/:]metrics$/.test(module)) {
      findings.push(at(statement, "metrics", true, `imports ${module}, which 2.2 removed`));
    }
    if (statement.text().startsWith("import type")) continue;
    const names = statement
      .findAll({ rule: { kind: "import_specifier" } })
      .map((specifier) => specifier.field("name")?.text() ?? "");
    const lookup = names.find((name) => LOOKUPS.has(name));
    if (ANALYSIS_MODULES.test(module) && lookup) {
      lookups ??= at(statement, "file-scoped-lookups", false, `${lookup}() from ${module}`);
    }
    if (SEMANTIC_HELPERS.test(module)) {
      lookups ??= at(statement, "file-scoped-lookups", false, `helpers from ${module}`);
    }
  }
  for (const call of root.root().findAll({ rule: { kind: "call_expression" } })) {
    const callee = call.field("function");
    if (callee?.text() === "require" || callee?.text() === "import") {
      const module = stringValue(call.field("arguments")?.child(1) ?? null);
      if (module) imports.push(module);
    }
  }
  // Transform files a workflow.ts names: jssgTransform("./scripts/x.ts").
  for (const literal of root.root().findAll({ rule: { kind: "string" } })) {
    const value = stringValue(literal);
    if (value && /^\.{1,2}\/.*\.(m|c)?[jt]sx?$/.test(value)) imports.push(value);
  }

  for (const call of methodCalls(root, "^(definition|references)$")) {
    const method = call.field("function")!.field("property")!.text();
    const finding = at(
      call,
      "node-definition-references",
      true,
      `node.${method}(), which 2.2 nodes don't have`,
    );
    findings.push(finding);
    lookups ??= { ...finding, detail: `node.${method}()` };
  }

  for (const pair of root.root().findAll({
    rule: { kind: "pair", has: { field: "key", regex: "^[\"']?semanticAnalysis[\"']?$" } },
  })) {
    const value = stringValue(pair.field("value")) ?? pair.field("value")?.text() ?? "";
    asksForWorkspace ||= value === "workspace";
    findings.push(
      at(
        pair,
        "semantic-analysis",
        false,
        `semanticAnalysis: ${value} (2.2 ignores it; it matters only to lookups)`,
      ),
    );
  }

  findings.push(...overlappingEdits(root, at), ...uncheckedWrites(root, at));
  return { imports, findings, asksForWorkspace, lookups };
}

type At = (node: SgNode, check: Check, certain: boolean, detail: string) => Finding;

/**
 * commitEdits without `{ overlaps: "first-wins" }`, fed by two or more places
 * that make edits in the same function: two passes can edit the same node, or
 * one node and another inside it. One place in a loop is left alone, though
 * nested matches of one rule can overlap too: flagging it would flag nearly
 * every transform.
 */
function overlappingEdits(root: SgRoot, at: At): Finding[] {
  const findings: Finding[] = [];
  for (const call of methodCalls(root, "^commitEdits$")) {
    const args =
      call
        .field("arguments")
        ?.children()
        .filter((child) => child.isNamed()) ?? [];
    if (args[1] && /overlaps\s*:\s*["']first-wins["']/.test(args[1].text())) continue;
    const scope = enclosingFunction(call) ?? root.root();
    const sites = editSitesWithHelpers(scope, root);
    if (sites.length >= 2) {
      const lines = sites.map((site) => site.range().start.line + 1).join(", ");
      findings.push(
        at(
          call,
          "overlapping-edits",
          false,
          `commitEdits fed by ${sites.length} edit sites (lines ${lines}); overlapping edits throw in 2.2`,
        ),
      );
    }
  }
  return findings;
}

/**
 * The edit sites of `scope` and of the functions declared in the same file
 * that it names, transitively: transforms often gather edits from helpers
 * (`edits.push(...helper(root))`, `[a, b].flatMap((f) => f(root))`).
 */
function editSitesWithHelpers(scope: SgNode, root: SgRoot): SgNode[] {
  const functions = new Map<string, SgNode>();
  for (const declaration of root.root().findAll({
    rule: {
      any: [
        { kind: "function_declaration" },
        {
          kind: "variable_declarator",
          has: {
            field: "value",
            any: [{ kind: "arrow_function" }, { kind: "function_expression" }],
          },
        },
      ],
    },
  })) {
    const name = declaration.field("name")?.text();
    if (name) functions.set(name, declaration);
  }
  const sites: SgNode[] = [];
  const visited = new Set<number>();
  const visit = (node: SgNode) => {
    const start = node.range().start.index;
    if (visited.has(start)) return;
    visited.add(start);
    sites.push(...editSites(node));
    for (const identifier of node.findAll({ rule: { kind: "identifier" } })) {
      const helper = functions.get(identifier.text());
      if (helper) visit(helper);
    }
  };
  visit(scope);
  const unique = new Map<number, SgNode>();
  for (const site of sites) unique.set(site.range().start.index, site);
  return [...unique.values()].sort((a, b) => a.range().start.index - b.range().start.index);
}

/** node.replace(text) calls and { startPos, endPos } edit objects. */
function editSites(scope: SgNode): SgNode[] {
  const replaces = scope
    .findAll({
      rule: {
        kind: "call_expression",
        has: {
          field: "function",
          kind: "member_expression",
          has: { field: "property", regex: "^replace$" },
        },
      },
    })
    .filter((call) => namedArguments(call).length === 1);
  const objects = scope.findAll({
    rule: {
      kind: "object",
      all: [
        { has: { kind: "pair", has: { field: "key", regex: "^startPos$" } } },
        { has: { kind: "pair", has: { field: "key", regex: "^endPos$" } } },
      ],
    },
  });
  return [...replaces, ...objects];
}

/**
 * Text written without the syntax check's opt-out that can have syntax errors
 * the file didn't: an edit that deletes a node (a list item leaves its comma),
 * an edit whose text has unbalanced brackets, or a file written from text the
 * transform built itself.
 */
function uncheckedWrites(root: SgRoot, at: At): Finding[] {
  const findings: Finding[] = [];
  const replaces = root.root().findAll({
    rule: {
      kind: "call_expression",
      has: {
        field: "function",
        kind: "member_expression",
        has: { field: "property", regex: "^replace$" },
      },
    },
  });
  for (const call of replaces) {
    const args = namedArguments(call);
    if (args.length !== 1) continue;
    const text = stringValue(args[0]!);
    if (text === "") {
      findings.push(
        at(
          call,
          "unchecked-writes",
          false,
          'deletes a node with replace(""); a list item leaves its separator',
        ),
      );
    } else if (text !== undefined && !balanced(text)) {
      findings.push(
        at(
          call,
          "unchecked-writes",
          false,
          `replaces a node with unbalanced text ${JSON.stringify(text)}`,
        ),
      );
    }
  }
  for (const call of methodCalls(root, "^write$")) {
    const args = namedArguments(call);
    if (args[1] && /check\s*:\s*false/.test(args[1].text())) continue;
    if (args[0] && !/commitEdits|edited/.test(args[0].text()) && !isCommitResult(args[0])) {
      findings.push(
        at(
          call,
          "unchecked-writes",
          false,
          "writes text built outside commitEdits; 2.2 checks it for new syntax errors",
        ),
      );
    }
  }
  return findings;
}

/** An identifier last assigned from commitEdits(...) in its function. */
function isCommitResult(arg: SgNode): boolean {
  if (!arg.is("identifier")) return false;
  const scope = enclosingFunction(arg);
  if (!scope) return false;
  return scope
    .findAll({
      rule: { kind: "variable_declarator", has: { field: "name", regex: `^${arg.text()}$` } },
    })
    .some((declarator) => /commitEdits|edited/.test(declarator.field("value")?.text() ?? ""));
}

function balanced(text: string): boolean {
  const pairs: Record<string, string> = { ")": "(", "]": "[", "}": "{" };
  const open: string[] = [];
  for (const char of text) {
    if ("([{".includes(char)) open.push(char);
    else if (char in pairs && open.pop() !== pairs[char]) return false;
  }
  return open.length === 0;
}

function methodCalls(root: SgRoot, name: string): SgNode[] {
  return root.root().findAll({
    rule: {
      kind: "call_expression",
      has: {
        field: "function",
        kind: "member_expression",
        has: { field: "property", regex: name },
      },
    },
  });
}

function namedArguments(call: SgNode): SgNode[] {
  return (
    call
      .field("arguments")
      ?.children()
      .filter((child) => child.isNamed() && !child.is("comment")) ?? []
  );
}

function enclosingFunction(node: SgNode): SgNode | null {
  return (
    node
      .ancestors()
      .find((ancestor) =>
        [
          "function_declaration",
          "function_expression",
          "arrow_function",
          "method_definition",
        ].includes(ancestor.kind()),
      ) ?? null
  );
}

/** The value of a string literal without substitutions. */
function stringValue(node: SgNode | null): string | undefined {
  if (!node || !(node.is("string") || node.is("template_string"))) return undefined;
  if (node.find({ rule: { kind: "template_substitution" } })) return undefined;
  return node.text().slice(1, -1);
}

function languageOf(path: string): string {
  if (path.endsWith(".tsx")) return "tsx";
  if (/\.(m|c)?ts$/.test(path)) return "typescript";
  return "tsx";
}

/** Workspace packages of the target, by name, for bare imports between them. */
function workspacePackages(target: Target): Map<string, string> {
  const packages = new Map<string, string>();
  for (const manifest of target.list("**/package.json")) {
    if (manifest.includes("node_modules/")) continue;
    const name = /"name"\s*:\s*"([^"]+)"/.exec(target.read(manifest) ?? "")?.[1];
    if (name && !packages.has(name)) packages.set(name, dirname(manifest));
  }
  return packages;
}

const EXTENSIONS = [".ts", ".tsx", ".mts", ".js", ".mjs", "/index.ts", "/index.js"];

/** `./a.js` in TypeScript names a.ts; `./a` names a.ts, a.js or a/index.ts. */
function candidates(base: string): string[] {
  const stem = base.replace(/\.(m|c)?js$/, "");
  return [base, ...EXTENSIONS.map((extension) => stem + extension)];
}

function resolveImport(
  from: string,
  specifier: string,
  target: Target,
  workspace: Map<string, string>,
): string | undefined {
  let bases: string[];
  if (specifier.startsWith(".")) {
    bases = [join(dirname(from), specifier)];
  } else {
    const scoped = specifier.startsWith("@");
    const parts = specifier.split("/");
    const name = parts.slice(0, scoped ? 2 : 1).join("/");
    const dir = workspace.get(name);
    if (dir === undefined) return undefined;
    const rest = parts.slice(scoped ? 2 : 1).join("/");
    bases = [join(dir, rest), join(dir, `src/${rest}`)];
  }
  return bases.flatMap(candidates).find((path) => target.read(path) !== undefined);
}

/** A top-level scalar of a YAML file: `engine: "2.1"` gives 2.1. */
export function topLevelValue(yaml: string, key: string): string | undefined {
  const match = new RegExp(`^${key}:\\s*["']?([^"'#\\n]*?)["']?\\s*(#.*)?$`, "m").exec(yaml);
  return match?.[1] || undefined;
}

export function dirname(path: string): string {
  const index = path.lastIndexOf("/");
  return index < 0 ? "." : path.slice(0, index);
}

export function join(dir: string, path: string): string {
  const parts = dir === "." ? [] : dir.split("/");
  for (const part of path.split("/")) {
    if (part === "." || part === "") continue;
    if (part === "..") parts.pop();
    else parts.push(part);
  }
  return parts.join("/") || ".";
}

/** codemod.yaml with `engine: "2.1"` after schema_version, or first. */
export function withEngine21(manifest: string, verdict: Verdict): string {
  const reasons = [
    ...new Set(
      verdict.findings.map((finding) => `${finding.check} (${finding.file}:${finding.line})`),
    ),
  ];
  const shown =
    reasons.slice(0, 3).join(", ") + (reasons.length > 3 ? `, ${reasons.length - 3} more` : "");
  const lines = `# Codemod 2.3 runs this package on the 2.1 engine: ${shown}.\nengine: "2.1"\n`;
  const schema = /^schema_version:.*\n/m.exec(manifest);
  if (!schema) return lines + manifest;
  const at = schema.index + schema[0].length;
  return manifest.slice(0, at) + lines + manifest.slice(at);
}
