// node measure.mjs <repo> [workflow.ts]: candidate / closure / total file counts.
import fs from "node:fs";
import path from "node:path";
import { execFileSync } from "node:child_process";
import vm from "node:vm";

const here = path.dirname(new URL(import.meta.url).pathname);
const ctx = {};
vm.runInNewContext(
  fs.readFileSync(path.join(here, "prefilter-core.js"), "utf8") +
    "\nthis.pqcPrefilter = pqcPrefilter;",
  ctx,
);

const repo = path.resolve(process.argv[2]);
const wf = fs.readFileSync(
  (process.argv[3] && !process.argv[3].startsWith("--") ? process.argv[3] : null) ??
    path.join(here, "pkg/workflow.ts"),
  "utf8",
);
const GENERIC = new Set(["express", "hono", "next", "fs", "fs/promises"]);
const modules = [
  ...new Set(
    [...wf.matchAll(/modules: \[([^\]]*)\]/g)].flatMap((m) =>
      [...m[1].matchAll(/"([^"]+)"/g)].map((x) => x[1]),
    ),
  ),
].filter((m) => !GENERIC.has(m));
const IGNORED_DIR =
  /(^|\/)(node_modules|\.git|target|dist|build|out|\.next|\.turbo|vendor|coverage|\.venv|venv|__pycache__|\.terraform|\.tox|\.mypy_cache|\.pytest_cache)\//;

const t0 = Date.now();
const all = execFileSync("git", ["-C", repo, "ls-files", "-z"], { maxBuffer: 1 << 30 })
  .toString()
  .split("\0")
  .filter(Boolean);
const code = all.filter((p) => /\.(?:[cm]?[jt]sx?|rs|py)$/.test(p) && !IGNORED_DIR.test(p));
const files = [];
for (const p of code) {
  try {
    const st = fs.statSync(path.join(repo, p));
    if (!st.isFile() || st.size > 2e6) continue;
    files.push({ path: p, text: fs.readFileSync(path.join(repo, p), "utf8") });
  } catch {}
}
const packages = [];
const cargoDirs = [];
const crateNames = [];
for (const p of all) {
  if (IGNORED_DIR.test(p)) continue;
  if (/(^|\/)package\.json$/.test(p)) {
    try {
      const name = JSON.parse(fs.readFileSync(path.join(repo, p), "utf8")).name;
      if (typeof name === "string")
        packages.push({ dir: path.dirname(p) === "." ? "" : path.dirname(p), name });
    } catch {}
  }
  if (/(^|\/)Cargo\.toml$/.test(p)) {
    const dir = path.dirname(p) === "." ? "" : path.dirname(p);
    cargoDirs.push(dir);
    const m = /\[package\][^[]*?\bname\s*=\s*"([^"]+)"/s.exec(
      fs.readFileSync(path.join(repo, p), "utf8"),
    );
    if (m) crateNames.push({ dir, name: m[1] });
  }
}
const t1 = Date.now();
const res = ctx.pqcPrefilter(files, {
  modules: {
    js: modules,
    rust: modules.map((m) => m.replace(/-/g, "_")).filter((m) => /^[a-z][a-z0-9_]*$/.test(m)),
    py: modules,
  },
  packages,
  cargoDirs,
  crateNames,
  callerHops: 2,
  importHops: 1,
});
const t2 = Date.now();
const byLang = (list) => {
  const o = { js: 0, rust: 0, py: 0 };
  for (const p of list) o[/\.rs$/.test(p) ? "rust" : /\.py$/.test(p) ? "py" : "js"]++;
  return o;
};
const out = {
  repo: path.basename(repo),
  tracked: all.length,
  code: files.length,
  codeByLang: byLang(files.map((f) => f.path)),
  candidates: res.candidates.length,
  candidatesByLang: byLang(res.candidates),
  hops: res.hops,
  closure: res.closure.length,
  closureByLang: byLang(res.closure),
  edges: res.edges,
  readMs: t1 - t0,
  prefilterMs: t2 - t1,
};
if (process.argv.includes("--list"))
  fs.writeFileSync(path.join(here, `closure-${out.repo}.txt`), res.closure.join("\n") + "\n");
console.log(JSON.stringify(out));
