// The lookup/bench profiles' named tools: definition, references, callers, grep, outline.
// Each one runs the matching repo.* helper through `execute` (so answers match what an agent's
// own execute code gets), then prints a compact page: `path:line: text`, a header with what was
// searched, `more:` with the next page's arguments, and the same query written for execute.
import { execute } from "./execute.mjs";

const PAGE = 50;
const q = (v) => JSON.stringify(v);

const TOOLS = {
  definition: { helper: "def", arg: "symbol" },
  references: { helper: "refs", arg: "symbol" },
  callers: { helper: "callers", arg: "symbol" },
  grep: { helper: "grep", arg: "pattern" },
  outline: { helper: "outline", arg: "file" },
};
export const LOOKUP_TOOLS = Object.keys(TOOLS);

function grepOptions(args) {
  const opts = {};
  if (args.glob) opts.glob = args.glob;
  if (args.regex) opts.regex = true;
  if (args.ignoreCase) opts.ignoreCase = true;
  return opts;
}

function helperCall(tool, args) {
  const { helper, arg } = TOOLS[tool];
  if (tool === "grep") {
    const opts = grepOptions(args);
    return `repo.grep(${q(args.pattern)}${Object.keys(opts).length ? `, ${q(opts)}` : ""})`;
  }
  return `repo.${helper}(${q(args[arg])})`;
}

function rowLine(tool, r) {
  if (tool === "outline") return `${r.line}: ${"  ".repeat(r.depth ?? 0)}${r.text}`;
  const tags = [];
  if (r.kind && tool !== "grep") tags.push(r.kind);
  if (r.alias) tags.push(`as ${r.alias}`);
  if (r.caller) tags.push(`in ${r.caller}`);
  if (r.of) tags.push(`of ${r.of}`);
  return `${r.path}:${r.line}: ${r.text}${tags.length ? `  [${tags.join(", ")}]` : ""}`;
}

/**
 * @param {string} tool  one of LOOKUP_TOOLS
 * @param {object} args  the tool's arguments (+ target, offset, limit)
 * @param {object} config  server config (cli, stateDir, exports, defaultTarget)
 * @returns {Promise<{ text: string, isError: boolean, rows: number, total: number }>}
 */
export async function runLookup(tool, args, config) {
  const { arg } = TOOLS[tool];
  const value = args[arg];
  if (typeof value !== "string" || !value.trim()) return { text: `${tool}: ${arg} is required`, isError: true, rows: 0, total: 0 };
  const offset = args.offset ?? 0;
  const limit = Math.min(args.limit ?? PAGE, 200);
  const call = helperCall(tool, args);
  // grep: ask for enough lines to page to; the others return every row with .meta.
  let code;
  if (tool === "grep") {
    // ask for just enough lines to fill this page; .total still counts them all
    code = `const r = await repo.grep(${q(args.pattern)}, ${q({ ...grepOptions(args), max: offset + limit })});\nreturn { rows: r.slice(${offset}), total: r.total ?? r.length };`;
  } else if (tool === "outline") {
    code = `const r = await ${call};\nreturn { rows: r.slice(${offset}, ${offset + limit}), total: r.length };`;
  } else {
    code = `const r = await ${call};\nreturn { rows: r.slice(${offset}, ${offset + limit}), total: r.length, meta: r.meta };`;
  }
  const target = args.target ?? config.defaultTarget;
  const res = await execute({ target, code, timeoutSeconds: 300 }, config);
  const same = `same thing in execute: return await ${call}`;
  if (res.status !== "succeeded") {
    const err = res.error ?? res.refused?.what ?? res.status;
    return { text: `${tool} ${q(value)} failed: ${String(err).trim()}${res.fix ? `\nfix: ${res.fix}` : ""}\n${same}`, isError: true, rows: 0, total: 0 };
  }
  const { rows = [], total = 0, meta } = res.output ?? {};
  const lines = [];
  const scope = meta?.scope ? `, ${meta.scope}` : "";
  const decls = meta?.declarations?.length && tool !== "definition"
    ? ` of ${meta.declarations.slice(0, 3).map((d) => `${d.path}:${d.line}`).join(", ")}${meta.declarations.length > 3 ? ` (+${meta.declarations.length - 3})` : ""}`
    : "";
  const plural = { definition: "definitions", references: "references", callers: "call sites", grep: "matching lines", outline: "declarations" }[tool];
  const label = total === 1 ? { definition: "definition", references: "reference", callers: "call site", grep: "matching line", outline: "declaration" }[tool] : plural;
  const where = tool === "outline" ? ` in ${value}` : ` of ${q(value)}`;
  lines.push(`${total} ${label}${where}${decls}${scope}${total > rows.length ? ` (showing ${offset + 1}-${offset + rows.length})` : ""}`);
  for (const r of rows) lines.push(rowLine(tool, r));
  for (const n of meta?.notes ?? []) lines.push(`note: ${n}`);
  const own = (n) => (meta?.notes ?? []).some((m) => n.endsWith(m)) || /^repo\.grep\(.*matching lines returned/.test(n);
  for (const n of (res.notices ?? []).filter((n) => !own(n))) lines.push(`note: ${n}`);
  if (offset + rows.length < total) lines.push(`more: ${tool}({ ${arg}: ${q(value)}, offset: ${offset + rows.length} })`);
  lines.push(same);
  return { text: lines.join("\n"), isError: false, rows: rows.length, total };
}
