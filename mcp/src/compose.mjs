// Turns the agent's code into a workflow.ts the 2.1 CLI can run.
//
// - Code without `export default` becomes the body of `export default async function main(ctx)`.
//   Code with one is used as the whole workflow.
// - Normal imports (`import { symbols } from "codemod/semantic"`) are hoisted and kept.
// - Namespaces (`semantic.symbols`, `workflow.step`, `files.createFile`, ...) are rewritten to
//   named imports. The 2.1 build finds step/forEachFile callbacks by imported name and rejects
//   `import * as` for codemod/workflow, so a namespace object would not work: rewriting keeps the
//   emitted file a normal workflow.ts that runs unchanged.
// - `repo.*` helpers (src/repo.ts) are inlined when used: helpers that call step() with a callback
//   must live in the workflow file itself.
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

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

/** Parse `import ... from "m"` statements at the start of lines. */
function extractImports(code) {
  const imports = [];
  const re = /^[ \t]*import\s+(?:(type)\s+)?([\s\S]*?)\s*from\s*(["'])([^"']+)\3[ \t]*;?|^[ \t]*import\s*(["'])([^"']+)\5[ \t]*;?/gm;
  const body = code.replace(re, (match, typeOnly, clause, _q, spec, _q2, sideSpec) => {
    if (sideSpec) imports.push({ spec: sideSpec, sideEffect: true });
    else if (!typeOnly) imports.push({ spec, clause: clause.trim() });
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
  const fns = [...body.matchAll(/^export (?:async )?function ([A-Za-z_$][\w$]*)/gm)].map((m) => m[1]);
  let text = body.replace(/^export (interface|type) /gm, "$1 ").replace(/^export (async )?function ([A-Za-z_$][\w$]*)/gm, "$1function __repo_$2");
  // Interfaces/types could clash with the agent's: prefix them too.
  const types = [...text.matchAll(/^(?:interface|type) ([A-Za-z_$][\w$]*)/gm)].map((m) => m[1]);
  for (const t of types) text = text.replace(new RegExp(`\\b${t}\\b`, "g"), `__Repo${t}`);
  return { imports, text: text.trim(), fns };
}

/**
 * @returns {{ source: string, bodyLine: number, notes: string[] }}
 */
export function compose(code, { exports: modExports }) {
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

  const full = /^\s*export\s+default\b/m.test(agentBody);
  let body = agentBody;

  // repo.* helpers
  let helpers = "";
  if (!bound.has("repo") && /\brepo\.[A-Za-z_$]/.test(body)) {
    const h = helperSource();
    body = body.replace(/\brepo\.([A-Za-z_$][\w$]*)/g, (all, name) => (h.fns.includes(name) ? `__repo_${name}` : all));
    // Plain names: the build finds step/forEachFile callbacks by name, so no aliasing.
    for (const imp of h.imports) {
      if (imp.sideEffect) continue;
      const c = parseClause(imp.clause);
      const m = mod(imp.spec);
      for (const n of c.named) {
        if (bound.has(n.local) && m.named.get(n.local) !== n.imported)
          notes.push(`repo helpers need '${n.local}' from ${imp.spec}, which your code binds to something else`);
        m.named.set(n.local, n.imported);
      }
    }
    helpers = h.text;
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
        if (spec === "codemod/files" && modExports[spec]?.has("files")) {
          const m = mod(spec);
          const local = bound.has("files") ? "__files" : "files";
          if (!m.named.has(local)) m.named.set(local, "files");
          return `${local}.${member}`;
        }
        notes.push(`${ns}.${member}: ${spec} has no export '${member}'`);
        return all;
      }
      const m = mod(spec);
      // Workflow callbacks are found by plain name: use the plain name unless the agent bound it.
      let local = member;
      if (bound.has(member) && m.named.get(member) !== member) local = `__${ns}_${member}`;
      m.named.set(local, member);
      return local;
    });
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
