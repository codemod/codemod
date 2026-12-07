// Turns the agent's code into a workflow.ts the 2.1 CLI can run.
//
// - Code without `export default` becomes the body of `export default async function main(ctx)`.
//   Code with one is used as the whole workflow.
// - The agent's own imports (`import { symbols } from "codemod/semantic"`) are hoisted and merged
//   with what the server adds; `codemod:x` and `codemod/x` count as one module.
// - Namespaces (`semantic.symbols`, `workflow.step`, `files.createFile`, ...) are rewritten to
//   named imports. The 2.1 build finds step/forEachFile callbacks by imported name and rejects
//   `import * as` for codemod/workflow, so a namespace object would not work: rewriting keeps the
//   emitted file a normal workflow.ts that runs unchanged.
// - Bare names of the codemod modules (`step(...)`, `forEachFile(...)`, `parse(...)`) are imported
//   when the code uses them without importing or declaring them.
// - `repo.*` helpers (src/repo.ts) are inlined when used: helpers that call step() with a callback
//   must live in the workflow file itself. The lookups (grep, def, refs, callers, outline) are
//   `repo` of codemod/workflow; the inlined wrappers add the git-ignored globs and the notices.
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { findCalls, isFunctionText, maskCode } from "./scan.mjs";

const here = dirname(fileURLToPath(import.meta.url));

export const NAMESPACES = {
  workflow: "codemod/workflow",
  semantic: "codemod/semantic",
  astGrep: "codemod/ast-grep",
  astEdit: "codemod/ast-edit",
  files: "codemod/files",
  deps: "codemod/deps",
  ai: "codemod/ai",
  git: "codemod/git",
};

// Bare names never auto-imported: TypeScript keywords and words too common to guess.
const NO_AUTO_IMPORT = new Set(["number", "list", "choice", "yesNo", "code", "registry", "semver", "lookup", "join", "types", "remove", "replace", "branch", "commit", "fail", "sleep"]);

/** Exports of each module, read from the 2.1 type declarations. */
export function moduleExports(typesDir) {
  const out = {};
  for (const [, mod] of Object.entries(NAMESPACES)) {
    const file = join(typesDir, `${mod.replace("codemod/", "")}.d.ts`);
    let text = "";
    try {
      text = readFileSync(file, "utf8");
    } catch {}
    const names = new Set();
    for (const m of text.matchAll(/^\s{2}export\s+(?:declare\s+)?(?:function|const|class|let)\s+([A-Za-z_$][\w$]*)/gm))
      names.add(m[1]);
    out[mod] = names;
  }
  return out;
}

const normSpec = (spec) => spec.replace(/^codemod:/, "codemod/");
const escapeRe = (s) => s.replace(/[$]/g, "\\$");

/** Parse `import ... from "m"` statements at the start of lines. */
function extractImports(code) {
  const imports = [];
  const re = /^[ \t]*import\s+(?:(type)\s+)?([\s\S]*?)\s*from\s*(["'])([^"']+)\3[ \t]*;?|^[ \t]*import\s*(["'])([^"']+)\5[ \t]*;?/gm;
  const body = code.replace(re, (match, typeOnly, clause, _q, spec, _q2, sideSpec) => {
    if (sideSpec) imports.push({ spec: normSpec(sideSpec), sideEffect: true });
    else if (!typeOnly) imports.push({ spec: normSpec(spec), clause: clause.trim() });
    // keep line numbers stable
    return match.replace(/[^\n]/g, "");
  });
  return { imports, body };
}

/** Local names bound by an import clause, and the named specifiers. */
function parseClause(clause) {
  const out = { default: null, namespace: null, named: [] };
  let rest = clause;
  const brace = rest.match(/\{([\s\S]*)\}/);
  if (brace) {
    for (const part of brace[1].split(",")) {
      const p = part.trim();
      if (!p || p.startsWith("type ")) continue;
      const [imported, local] = p.split(/\s+as\s+/).map((s) => s.trim());
      out.named.push({ imported, local: local ?? imported });
    }
    rest = rest.replace(brace[0], "");
  }
  const ns = rest.match(/\*\s*as\s+([A-Za-z_$][\w$]*)/);
  if (ns) {
    out.namespace = ns[1];
    rest = rest.replace(ns[0], "");
  }
  const def = rest.replace(/,/g, " ").trim();
  if (def) out.default = def;
  return out;
}

function helperSource() {
  const src = readFileSync(join(here, "repo.ts"), "utf8");
  const { imports, body } = extractImports(src);
  const fns = [...body.matchAll(/^export (?:async )?(?:function|const) ([A-Za-z_$][\w$]*)/gm)].map((m) => m[1]);
  const callable = [...body.matchAll(/^export (?:async )?function ([A-Za-z_$][\w$]*)/gm)].map((m) => m[1]);
  let text = body
    .replace(/^declare const .*$/gm, "")
    .replace(/^export (interface|type) /gm, "$1 ")
    .replace(/^export (async )?function ([A-Za-z_$][\w$]*)/gm, "$1function __repo_impl_$2")
    .replace(/^export const ([A-Za-z_$][\w$]*)/gm, "const __repo_$1");
  // Interfaces, types and private helpers could clash with the agent's names: prefix them too.
  // (Exported helpers do not call each other.)
  const types = [...text.matchAll(/^(?:interface|type) ([A-Za-z_$][\w$]*)/gm)].map((m) => m[1]);
  for (const t of types) text = text.replace(new RegExp(`\\b${t}\\b`, "g"), `__Repo${t}`);
  const privates = [...body.matchAll(/^(?:async )?function ([A-Za-z_$][\w$]*)|^const ([A-Z_][A-Z0-9_]*) =/gm)].map((m) => m[1] ?? m[2]);
  // Not after a member dot (`x.f`), but after a spread (`...f(...)`).
  for (const f of privates) text = text.replace(new RegExp(`(?<![\\w$])(?<!(?:^|[^.])\\.)${f}(?![\\w$])`, "gm"), `__repo_${f}`);
  // Each helper returns a Promise; an un-awaited one says so instead of "not a function".
  text += `\n${callable.map((f) => `const __repo_${f} = (...args) => __repo_awaitable(${JSON.stringify(f)}, __repo_impl_${f}(...args));`).join("\n")}`;
  return { imports, text: text.trim(), fns };
}

/** Names the code declares itself (rough: declarations and parameters by keyword). */
function declaredNames(body) {
  const names = new Set();
  for (const m of body.matchAll(/\b(?:const|let|var|function|class)\s+([A-Za-z_$][\w$]*)/g)) names.add(m[1]);
  for (const m of body.matchAll(/\b(?:const|let|var)\s*\{([^}]*)\}/g))
    for (const part of m[1].split(",")) {
      const local = part.split(":").pop().split("=")[0].trim();
      if (/^[A-Za-z_$][\w$]*$/.test(local)) names.add(local);
    }
  return names;
}

/** Whether the code uses repo helpers that walk the tree (and so need __REPO_EXCLUDE). */
export function needsExclude(code) {
  return /\brepo\.(grep|list|astSearch|defs?|refs|callers)\b/.test(code);
}
export function needsGit(code) {
  return /\brepo\.git\b/.test(code);
}

/**
 * @param {string} code
 * @param {{ exports: object, exclude?: string[], dryRun?: boolean, git?: object|null }} options
 * @returns {{ source: string, bodyLine: number, notes: string[] }}
 */
export function compose(code, { exports: modExports, exclude = [], dryRun = true, git = null }) {
  const notes = [];
  const { imports: agentImports, body: agentBody } = extractImports(code);

  // module -> { named: Map(local -> imported), namespaces: Set, defaults: Set, sideEffect }
  const mods = new Map();
  const mod = (spec) => {
    if (!mods.has(spec)) mods.set(spec, { named: new Map(), namespaces: new Set(), defaults: new Set(), sideEffect: false });
    return mods.get(spec);
  };
  const bound = new Set();
  for (const imp of agentImports) {
    const m = mod(imp.spec);
    if (imp.sideEffect) {
      m.sideEffect = true;
      continue;
    }
    const c = parseClause(imp.clause);
    if (c.default) (m.defaults.add(c.default), bound.add(c.default));
    if (c.namespace) (m.namespaces.add(c.namespace), bound.add(c.namespace));
    for (const n of c.named) (m.named.set(n.local, n.imported), bound.add(n.local));
  }
  // A plain import binds a name only for that local name; remember which import binds each.
  const importOf = (local) => {
    for (const [spec, m] of mods) if (m.named.has(local)) return { spec, imported: m.named.get(local) };
    return null;
  };

  const full = /^\s*export\s+default\b/m.test(agentBody);
  let body = agentBody;

  // repo.* helpers
  let helpers = "";
  if (!bound.has("repo") && /\brepo\.[A-Za-z_$]/.test(body)) {
    const h = helperSource();
    body = body.replace(/(?<![\w$.])repo\.([A-Za-z_$][\w$]*)/g, (all, name) => (h.fns.includes(name) ? `__repo_${name}` : all));
    // Plain names: the build finds step/forEachFile callbacks by name, so no aliasing.
    for (const imp of h.imports) {
      if (imp.sideEffect) continue;
      const c = parseClause(imp.clause);
      const m = mod(imp.spec);
      for (const n of c.named) {
        const prev = importOf(n.local);
        if (prev && (prev.spec !== imp.spec || prev.imported !== n.imported)) {
          notes.push(`repo helpers need '${n.local}' from ${imp.spec}, which your code imports from ${prev.spec}`);
          continue;
        }
        m.named.set(n.local, n.imported);
      }
    }
    helpers = [
      AWAITABLE,
      `const __REPO_EXCLUDE = ${JSON.stringify(exclude)};`,
      `const __REPO_DRY = ${JSON.stringify(Boolean(dryRun))};`,
      `const __REPO_GIT = ${JSON.stringify(git)};`,
      h.text,
    ].join("\n");
  }

  // Namespaces -> named imports.
  for (const [ns, spec] of Object.entries(NAMESPACES)) {
    if (bound.has(ns)) continue;
    const re = new RegExp(`(?<![\\w$.])${ns}\\.([A-Za-z_$][\\w$]*)`, "g");
    if (!re.test(body)) continue;
    const exported = modExports[spec] ?? new Set();
    body = body.replace(re, (all, member) => {
      if (!exported.has(member)) {
        // e.g. `files.read(...)`: a member of the `files` object, not a module export.
        if (spec === "codemod/files" && exported.has("files")) {
          const m = mod(spec);
          const local = bound.has("files") && importOf("files")?.spec !== spec ? "__files" : "files";
          if (!m.named.has(local)) m.named.set(local, "files");
          return `${local}.${member}`;
        }
        notes.push(`${ns}.${member}: ${spec} has no export '${member}'`);
        return all;
      }
      const m = mod(spec);
      // Workflow callbacks are found by plain name: use the plain name unless it is taken.
      let local = member;
      const prev = importOf(member);
      if (prev && (prev.spec !== spec || prev.imported !== member)) local = `__${ns}_${member}`;
      m.named.set(local, member);
      return local;
    });
  }

  // step()/forEachFile() shapes agents get wrong: nested steps, bare forEachFile, empty results.
  const shaped = reshapeSteps(body);
  body = shaped.body;
  notes.push(...shaped.notes);
  const fefHelper = shaped.usesFef ? FEF : null;

  // Bare names of codemod exports, used without an import: import them.
  const declared = declaredNames(body);
  const owner = new Map();
  for (const [spec, names] of Object.entries(modExports))
    for (const name of names) owner.set(name, owner.has(name) ? null : spec); // null: ambiguous
  const stripped = body.replace(/(["'`])(?:\\.|(?!\1)[^\\])*\1/g, '""'); // ignore strings (roughly)
  for (const [name, spec] of owner) {
    if (!spec || NO_AUTO_IMPORT.has(name) || bound.has(name) || declared.has(name) || importOf(name)) continue;
    if (Object.hasOwn(NAMESPACES, name)) continue;
    if (!new RegExp(`(?<![\\w$.])${escapeRe(name)}(?![\\w$])`).test(stripped)) continue;
    if (full && new RegExp(`^\\s*(?:export\\s+)?(?:const|let|var|function|class)\\s+${escapeRe(name)}\\b`, "m").test(body)) continue;
    mod(spec).named.set(name, name);
  }

  const importLines = [];
  for (const [spec, m] of mods) {
    if (m.named.size) {
      const parts = [...m.named].map(([local, imported]) => (local === imported ? local : `${imported} as ${local}`));
      importLines.push(`import { ${parts.join(", ")} } from ${JSON.stringify(spec)};`);
    }
    for (const ns of m.namespaces) importLines.push(`import * as ${ns} from ${JSON.stringify(spec)};`);
    for (const d of m.defaults) importLines.push(`import ${d} from ${JSON.stringify(spec)};`);
    if (m.sideEffect && !m.named.size && !m.namespaces.size && !m.defaults.size)
      importLines.push(`import ${JSON.stringify(spec)};`);
  }

  const head = [
    "// Generated by the codemod MCP prototype from an `execute` call.",
    ...importLines,
    "",
    fefHelper,
    helpers,
    helpers ? "" : null,
  ].filter((l) => l !== null);
  let source;
  let bodyLine;
  if (full) {
    bodyLine = head.length + 1;
    source = `${head.join("\n")}\n${body}\n`;
  } else {
    head.push("export default async function main(ctx) {");
    bodyLine = head.length + 1;
    source = `${head.join("\n")}\n${body}\n}\n`;
  }
  return { source, bodyLine, notes };
}

// A helper's Promise, wrapped so that using it without `await` names the fix.
const AWAITABLE = `function __repo_awaitable(name, p) {
  return new Proxy(p, {
    get(t, k) {
      if (k === "then" || k === "catch" || k === "finally") return t[k].bind(t);
      if (typeof k === "symbol") return t[k];
      throw new TypeError("repo." + name + "(...) returns a Promise: write \`await repo." + name + "(...)\` before using ." + String(k));
    },
  });
}`;

// Reports a forEachFile step that produced nothing, so the server can say why.
const FEF = `async function __mcp_fef(p, selector) {
  const r = await p;
  try {
    const c = r && r.changes;
    if (r && Array.isArray(r.outputs) && !r.outputs.length && !(r.failures && r.failures.length) && !(c && (c.written.length || c.renamed.length || c.deleted.length)))
      console.log("[codemod-mcp] fef-empty " + JSON.stringify({ selector }));
  } catch {}
  return r;
}`;

const oneLine = (text, max = 160) => text.replace(/\s+/g, " ").trim().slice(0, max);

/**
 * - `step(label, () => { ... repo.x() / step() / forEachFile() ... })`: steps can't nest, so the
 *   callback runs directly (it already awaits its own steps).
 * - `await forEachFile(...)` outside a step returns a step description, not results: run it as
 *   `step("forEachFile", forEachFile(...))`.
 * - `step(label, forEachFile(...))` is wrapped to report an empty result (no files matched, or
 *   the callback returned nothing).
 * Line numbers are kept.
 */
export function reshapeSteps(body) {
  const notes = [];
  for (let guard = 0; guard < 50; guard++) {
    const masked = maskCode(body);
    let changed = false;
    for (const call of findCalls(body, "step", masked)) {
      // step(label, fn) or step(fn)
      const fn = call.args.length === 1 ? call.args[0] : call.args[1];
      if (!fn) continue;
      const fnText = body.slice(fn.start, fn.end);
      if (!isFunctionText(fnText)) continue;
      if (!/(?<![\w$.])(__repo_\w+|step|forEachFile)\s*\(/.test(masked.slice(fn.start, fn.end))) continue;
      const label = call.args.length === 1 ? "" : oneLine(body.slice(call.args[0].start, call.args[0].end), 60);
      const removed = body.slice(call.start, fn.start) + body.slice(fn.end, call.close + 1);
      const keepLines = "\n".repeat((removed.match(/\n/g) ?? []).length);
      body = `${body.slice(0, call.start)}(${fnText})()${keepLines}${body.slice(call.close + 1)}`;
      notes.push(`step(${label}, ...) calls repo.*/step/forEachFile inside its callback, and steps can't nest: its callback ran directly instead. Call those at the top level (const hits = await repo.grep("x")).`);
      changed = true;
      break;
    }
    if (!changed) break;
  }
  for (let guard = 0; guard < 50; guard++) {
    const masked = maskCode(body);
    // step(label, forEachFile(...)) and step(forEachFile(...)) are fine
    const direct = new Set(findCalls(body, "step", masked).flatMap((s) => s.args.slice(0, 2).map((a) => a.start)));
    const bare = findCalls(body, "forEachFile", masked).find((f) => {
      if (direct.has(f.start)) return false;
      const before = masked.slice(0, f.start).trimEnd();
      const after = masked.slice(f.close + 1).trimStart();
      return /(?<![\w$])(await|return)$/.test(before) || /^[.)]/.test(after);
    });
    if (!bare) break;
    body = `${body.slice(0, bare.start)}step("forEachFile", ${body.slice(bare.start, bare.close + 1)})${body.slice(bare.close + 1)}`;
    if (!notes.some((n) => n.startsWith("forEachFile(")))
      notes.push(`forEachFile(...) only runs as a step: ran it as await step("forEachFile", forEachFile(...)). Its result is { outputs, changes, failures }; outputs holds each file's return value.`);
  }
  const masked = maskCode(body);
  const all = findCalls(body, "forEachFile", masked);
  const taskArg = (s) => s.args.slice(0, 2).find((a) => all.some((f) => f.start === a.start));
  const steps = findCalls(body, "step", masked).filter((s) => taskArg(s));
  steps.sort((a, b) => b.start - a.start);
  for (const s of steps) {
    const fef = all.find((f) => f.start === taskArg(s).start);
    const sel = fef?.args[0] ? oneLine(body.slice(fef.args[0].start, fef.args[0].end), 200) : "";
    body = `${body.slice(0, s.start)}__mcp_fef(${body.slice(s.start, s.close + 1)}, ${JSON.stringify(sel)})${body.slice(s.close + 1)}`;
  }
  return { body, notes, usesFef: steps.length > 0 };
}
