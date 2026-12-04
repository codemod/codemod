// `search`: how the agent learns the APIs. Indexes the 2.1 type declarations
// (crates/cli/npm/types/modules/*.d.ts), the `repo.*` helpers (src/repo.ts) and the
// community docs (docs/community/**/*.mdx). Plain term scoring with a few synonyms.
import { readdirSync, readFileSync, statSync } from "node:fs";
import { basename, join, relative } from "node:path";
import { NAMESPACES } from "./compose.mjs";

const NS_BY_MODULE = Object.fromEntries(Object.entries(NAMESPACES).map(([ns, mod]) => [mod, ns]));

const STOP = new Set(
  "a an the of to in on for and or with by from all every is are be how do i can what which that this it as at use using get find into my me".split(" "),
);

// query word -> extra terms
const SYNONYMS = {
  caller: ["callers", "callgraph", "calls"],
  callers: ["callgraph", "calls"],
  callee: ["callees", "callgraph"],
  calls: ["callgraph", "callers"],
  usages: ["references", "symbols"],
  uses: ["references"],
  reference: ["references", "symbols"],
  references: ["symbols"],
  rename: ["references", "symbols", "replace"],
  goto: ["definition"],
  read: ["read", "files"],
  file: ["files", "read"],
  edit: ["edit", "replace", "write"],
  replace: ["edit", "replace"],
  grep: ["grep", "search", "findall"],
  search: ["grep", "astsearch", "findall"],
  ast: ["astgrep", "astsearch", "parse"],
  test: ["shell", "sh"],
  tests: ["shell", "sh"],
  run: ["shell", "sh", "step"],
  command: ["shell", "sh"],
  bash: ["shell", "sh"],
  create: ["createfile", "write"],
  delete: ["deletefile", "remove"],
  move: ["movefile", "move"],
  list: ["list", "glob"],
  glob: ["list"],
  git: ["git", "status", "diff"],
  status: ["git", "status"],
  diff: ["git", "diff"],
  sandbox: ["sandbox", "sh"],
  before: ["sandbox"],
  try: ["sandbox"],
  declared: ["defs", "definition", "symbols"],
  defined: ["defs", "definition", "symbols"],
  declaration: ["defs", "definition"],
  definition: ["defs", "definition", "symbols"],
  pattern: ["astsearch", "astgrep", "rule", "gotchas"],
  match: ["astsearch", "pattern", "gotchas"],
  matches: ["astsearch", "pattern", "gotchas"],
  nothing: ["gotchas"],
  long: ["timeout", "tail"],
  dependency: ["dependencies", "deps"],
  dependencies: ["deps", "dependencygraph"],
  dataflow: ["dataflow", "crawl"],
  flow: ["dataflow"],
  import: ["imports", "importers", "ensureimport"],
  imports: ["importers", "symbols"],
  approval: ["approval"],
  llm: ["generate", "ask"],
  ai: ["ask", "agent", "generate"],
};

function tokenize(text) {
  return text
    .replace(/([a-z])([A-Z])/g, "$1 $2")
    .toLowerCase()
    .split(/[^a-z0-9]+/)
    .filter((t) => t && !STOP.has(t));
}

function walk(dir, ext, out = []) {
  let entries = [];
  try {
    entries = readdirSync(dir);
  } catch {
    return out;
  }
  for (const name of entries) {
    const p = join(dir, name);
    const st = statSync(p);
    if (st.isDirectory()) walk(p, ext, out);
    else if (p.endsWith(ext)) out.push(p);
  }
  return out;
}

function firstCodeBlock(text) {
  const m = text.match(/```(?:ts|typescript|js)[^\n]*\n([\s\S]*?)```/);
  return m ? m[1].replace(/^\s*\*\s?/gm, (s) => s).trim() : null;
}

function cleanDoc(jsdoc) {
  return jsdoc
    .replace(/^\s*\/\*\*|\*\/\s*$/g, "")
    .split("\n")
    .map((l) => l.replace(/^\s*\* ?/, ""))
    .join("\n")
    .trim();
}

/** Exported declarations, with their JSDoc, from one .d.ts or helper .ts file. */
function indexDeclarations(file, text, fixedModule) {
  const entries = [];
  const lines = text.split("\n");
  let module = fixedModule;
  let doc = [];
  let inDoc = false;
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i];
    const mod = line.match(/^declare module ["']([^"']+)["']/);
    if (mod) {
      module = mod[1].replace(/^codemod:/, "codemod/");
      doc = [];
      continue;
    }
    if (/^\s*\/\*\*/.test(line)) {
      inDoc = true;
      doc = [];
    }
    if (inDoc) {
      doc.push(line);
      if (/\*\//.test(line)) inDoc = false;
      continue;
    }
    const decl = line.match(/^\s*export\s+(?:declare\s+)?(?:async\s+)?(function|const|interface|type|class)\s+([A-Za-z_$][\w$]*)/);
    if (decl && module) {
      const [, kind, name] = decl;
      // signature: up to the end of the declaration head; interfaces keep their members
      const sig = [line.trim()];
      let depth = (line.match(/[{(]/g) ?? []).length - (line.match(/[})]/g) ?? []).length;
      const maxLines = kind === "interface" ? 40 : 12;
      for (let j = i + 1; j < lines.length && sig.length < maxLines; j++) {
        if (depth <= 0 && /[;{]\s*$/.test(sig[sig.length - 1])) break;
        if (depth <= 0 && kind !== "interface" && kind !== "type") break;
        const l = lines[j];
        if (kind !== "interface" && /^\s*\/\*\*/.test(l)) break;
        sig.push(l.replace(/\s+$/, ""));
        depth += (l.match(/[{(]/g) ?? []).length - (l.match(/[})]/g) ?? []).length;
        if (depth <= 0 && /[;}]\s*$/.test(l)) break;
      }
      const docText = doc.length ? cleanDoc(doc.join("\n")) : "";
      const ns = NS_BY_MODULE[module] ?? (module === "repo" ? "repo" : null);
      entries.push({
        type: "api",
        module,
        name,
        kind,
        ref: ns ? `${ns}.${name}` : `${module}#${name}`,
        signature: kind === "function" && fixedModule === "repo" ? sig.join("\n").replace(/\{\s*$/, "").trim() : sig.join("\n"),
        doc: docText,
        example: firstCodeBlock(docText),
        source: file,
      });
      doc = [];
      continue;
    }
    if (line.trim() && !/^\s*\/\//.test(line)) doc = [];
  }
  return entries;
}

function indexDocs(docsDir, repoRoot) {
  const entries = [];
  for (const file of walk(docsDir, ".mdx")) {
    const text = readFileSync(file, "utf8");
    const title = text.match(/^title:\s*"?([^"\n]+)"?/m)?.[1] ?? basename(file);
    const parts = text.split(/^(?=#{2,3} )/m);
    for (const part of parts) {
      const heading = part.match(/^#{2,3} (.+)/)?.[1] ?? "Overview";
      const body = part.replace(/^---[\s\S]*?---/, "").trim();
      if (body.length < 40) continue;
      entries.push({
        type: "doc",
        name: `${title} › ${heading}`,
        ref: `${relative(repoRoot, file)}#${heading.toLowerCase().replace(/[^a-z0-9]+/g, "-")}`,
        doc: body,
        example: firstCodeBlock(body),
        source: file,
      });
    }
  }
  return entries;
}

export function buildIndex({ typesDir, docsDir, guideDir, helperFile, repoRoot }) {
  const entries = [];
  for (const file of walk(typesDir, ".d.ts")) {
    if (file.includes(`${join("modules", "ast-edit")}/`)) continue; // per-language builders
    if (basename(file) === "langs.d.ts" || basename(file) === "protocol.d.ts") continue;
    entries.push(...indexDeclarations(file, readFileSync(file, "utf8"), null));
  }
  entries.push(...indexDeclarations(helperFile, readFileSync(helperFile, "utf8"), "repo"));
  entries.push(...indexDocs(docsDir, repoRoot));
  // The MCP's own guide: recipes and gotchas, ranked above general docs.
  if (guideDir) for (const e of indexDocs(guideDir, repoRoot)) entries.push({ ...e, guide: true });
  for (const e of entries) {
    e.nameTokens = new Set([...tokenize(`${e.name} ${e.ref}`), e.name.toLowerCase()]);
    e.sigTokens = tokenize(e.signature ?? "");
    e.docTokens = tokenize(e.doc ?? "");
  }
  return entries;
}

function score(entry, terms) {
  let s = 0;
  for (const { term, weight } of terms) {
    if (entry.nameTokens.has(term)) s += 8 * weight;
    let sig = 0;
    for (const t of entry.sigTokens) if (t === term) sig++;
    s += Math.min(sig, 3) * 2 * weight;
    let doc = 0;
    for (const t of entry.docTokens) if (t === term) doc++;
    s += Math.min(doc, 4) * weight;
  }
  if (entry.type === "api") s *= entry.kind === "function" || entry.kind === "const" ? 1.6 : 0.8;
  // deprecated and internal noise down
  if (/@deprecated/.test(entry.doc ?? "")) s *= 0.3;
  if (entry.type === "doc") s /= 1 + Math.log10(1 + entry.docTokens.length / 400);
  if (entry.guide) s *= 1.8;
  return s;
}

const short = (text, max) => (text && text.length > max ? `${text.slice(0, max)}…` : text);

export function search(index, query, { limit = 8 } = {}) {
  const words = tokenize(query);
  const terms = new Map();
  for (const w of words) {
    terms.set(w, Math.max(terms.get(w) ?? 0, 1));
    for (const syn of SYNONYMS[w] ?? []) terms.set(syn, Math.max(terms.get(syn) ?? 0, 0.6));
  }
  // IDF: words most entries mention ("file", "step") count less.
  const idf = (term) => {
    index.df ??= new Map();
    if (!index.df.has(term)) {
      let df = 0;
      for (const e of index) if (e.nameTokens.has(term) || e.docTokens.includes(term)) df++;
      index.df.set(term, Math.log((index.length + 1) / (df + 1)));
    }
    return index.df.get(term);
  };
  const weighted = [...terms].map(([term, weight]) => ({ term, weight: weight * idf(term) }));
  if (!weighted.length) return { query, results: [] };
  const ranked = index
    .map((e) => ({ e, s: score(e, weighted) }))
    .filter((r) => r.s > 0)
    .sort((a, b) => b.s - a.s);
  const seen = new Set();
  const apis = ranked
    .filter((r) => r.e.type === "api" && !seen.has(r.e.ref) && seen.add(r.e.ref))
    .slice(0, limit);
  const docs = ranked.filter((r) => r.e.type === "doc").slice(0, 3);
  const example =
    apis.find((r) => r.e.example)?.e.example ?? docs.find((r) => r.e.example)?.e.example ?? null;
  return {
    query,
    results: apis.map(({ e, s }) => ({
      ref: e.ref,
      import: e.module === "repo" ? "built into execute (MCP helper)" : `import { ${e.name} } from "${e.module}"`,
      kind: e.kind,
      signature: short(e.signature, 1200),
      doc: short(e.doc?.replace(/```[\s\S]*?```/g, "").trim(), 700),
      score: Math.round(s),
    })),
    docs: docs.map(({ e }) => ({ ref: e.ref, title: e.name, excerpt: short(e.doc.replace(/```[\s\S]*?```/g, "[code]"), 500) })),
    example: short(example, 1500),
  };
}
