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
import { readFileSync } from "node:fs";
import { join } from "node:path";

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
const NO_AUTO_IMPORT = new Set([
  "number",
  "list",
  "choice",
  "yesNo",
  "code",
  "registry",
  "semver",
  "lookup",
  "join",
  "types",
  "remove",
  "replace",
  "branch",
  "commit",
  "fail",
  "sleep",
]);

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
    for (const m of text.matchAll(
      /^\s{2}export\s+(?:declare\s+)?(?:function|const|class|let)\s+([A-Za-z_$][\w$]*)/gm,
    ))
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
  const re =
    /^[ \t]*import\s+(?:(type)\s+)?([\s\S]*?)\s*from\s*(["'])([^"']+)\3[ \t]*;?|^[ \t]*import\s*(["'])([^"']+)\5[ \t]*;?/gm;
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

/** Names the code declares itself (rough: declarations and parameters by keyword). */
function declaredNames(body) {
  const names = new Set();
  for (const m of body.matchAll(/\b(?:const|let|var|function|class)\s+([A-Za-z_$][\w$]*)/g))
    names.add(m[1]);
  for (const m of body.matchAll(/\b(?:const|let|var)\s*\{([^}]*)\}/g))
    for (const part of m[1].split(",")) {
      const local = part.split(":").pop().split("=")[0].trim();
      if (/^[A-Za-z_$][\w$]*$/.test(local)) names.add(local);
    }
  return names;
}

/**
 * @param {string} code
 * @param {{ exports: object }} options
 * @returns {{ source: string, bodyLine: number, notes: string[] }}
 */
export function compose(code, { exports: modExports }) {
  const notes = [];
  const { imports: agentImports, body: agentBody } = extractImports(code);

  // module -> { named: Map(local -> imported), namespaces: Set, defaults: Set, sideEffect }
  const mods = new Map();
  const mod = (spec) => {
    if (!mods.has(spec))
      mods.set(spec, {
        named: new Map(),
        namespaces: new Set(),
        defaults: new Set(),
        sideEffect: false,
      });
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
    if (c.default) {
      m.defaults.add(c.default);
      bound.add(c.default);
    }
    if (c.namespace) {
      m.namespaces.add(c.namespace);
      bound.add(c.namespace);
    }
    for (const n of c.named) {
      m.named.set(n.local, n.imported);
      bound.add(n.local);
    }
  }
  // A plain import binds a name only for that local name; remember which import binds each.
  const importOf = (local) => {
    for (const [spec, m] of mods)
      if (m.named.has(local)) return { spec, imported: m.named.get(local) };
    return null;
  };

  const full = /^\s*export\s+default\b/m.test(agentBody);
  let body = agentBody;

  // Namespaces -> named imports: the workflow build refuses `import * as`
  // of a codemod module. `x.member` becomes `member`, imported by name.
  // Returns whether every `x.member` was rewritten.
  const inline = (ns, spec) => {
    const re = new RegExp(`(?<![\\w$.])${ns.replace(/\$/g, "\\$")}\\.([A-Za-z_$][\\w$]*)`, "g");
    if (!re.test(body)) return true;
    const exported = modExports[spec] ?? new Set();
    let complete = true;
    body = body.replace(re, (all, member) => {
      if (!exported.has(member)) {
        // e.g. `files.read(...)`: a member of the `files` object, not a module export.
        if (spec === "codemod/files" && exported.has("files")) {
          const m = mod(spec);
          const local =
            bound.has("files") && importOf("files")?.spec !== spec ? "__files" : "files";
          if (!m.named.has(local)) m.named.set(local, "files");
          return `${local}.${member}`;
        }
        notes.push(`${ns}.${member}: ${spec} has no export '${member}'`);
        complete = false;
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
    return complete;
  };
  // `import * as wf from "codemod/workflow"` (or `codemod:workflow`).
  for (const [spec, m] of [...mods]) {
    const match = /^codemod[/:](.+)$/.exec(spec);
    if (!match) continue;
    for (const ns of [...m.namespaces]) {
      if (inline(ns, `codemod/${match[1]}`)) {
        m.namespaces.delete(ns);
        bound.delete(ns);
      }
    }
  }
  // `workflow.step(...)` with nothing imported.
  for (const [ns, spec] of Object.entries(NAMESPACES)) {
    if (bound.has(ns)) continue;
    inline(ns, spec);
  }

  // Bare names of codemod exports, used without an import: import them.
  const declared = declaredNames(body);
  const owner = new Map();
  for (const [spec, names] of Object.entries(modExports))
    for (const name of names) owner.set(name, owner.has(name) ? null : spec); // null: ambiguous
  const stripped = body.replace(/(["'`])(?:\\.|(?!\1)[^\\])*\1/g, '""'); // ignore strings (roughly)
  for (const [name, spec] of owner) {
    if (
      !spec ||
      NO_AUTO_IMPORT.has(name) ||
      bound.has(name) ||
      declared.has(name) ||
      importOf(name)
    )
      continue;
    if (Object.hasOwn(NAMESPACES, name)) continue;
    if (!new RegExp(`(?<![\\w$.])${escapeRe(name)}(?![\\w$])`).test(stripped)) continue;
    if (
      full &&
      new RegExp(
        `^\\s*(?:export\\s+)?(?:const|let|var|function|class)\\s+${escapeRe(name)}\\b`,
        "m",
      ).test(body)
    )
      continue;
    mod(spec).named.set(name, name);
  }

  const importLines = [];
  for (const [spec, m] of mods) {
    if (m.named.size) {
      const parts = [...m.named].map(([local, imported]) =>
        local === imported ? local : `${imported} as ${local}`,
      );
      importLines.push(`import { ${parts.join(", ")} } from ${JSON.stringify(spec)};`);
    }
    for (const ns of m.namespaces)
      importLines.push(`import * as ${ns} from ${JSON.stringify(spec)};`);
    for (const d of m.defaults) importLines.push(`import ${d} from ${JSON.stringify(spec)};`);
    if (m.sideEffect && !m.named.size && !m.namespaces.size && !m.defaults.size)
      importLines.push(`import ${JSON.stringify(spec)};`);
  }

  const head = [
    "// Generated by the codemod MCP prototype from an `execute` call.",
    ...importLines,
    "",
  ];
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
