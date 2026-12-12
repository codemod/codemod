// node bigfiles.mjs <repo>: framework-hint and candidate files by size.
import fs from "node:fs";
import path from "node:path";
import { execFileSync } from "node:child_process";
const repo = path.resolve(process.argv[2]);
const IGNORED_DIR =
  /(^|\/)(node_modules|\.git|target|dist|build|out|\.next|\.turbo|vendor|coverage|\.venv|venv|__pycache__|\.terraform|\.tox|\.mypy_cache|\.pytest_cache)\//;
const FRAMEWORK_SPEC =
  /["'`](?:express|hono|next|koa|@koa\/router|koa-router|@hono\/[^"'`]+|next\/[^"'`]+|express-[^"'`]+)["'`]/;
const FRAMEWORK_HINT =
  /\.(?:get|post|put|patch|delete|del|all|use|route|options|head)\s*\(\s*["'`/]|\bnew\s+(?:Koa|Hono|Router)\b|["']use server["']|\bexport\s+(?:async\s+)?(?:function|const)\s+(?:GET|POST|PUT|PATCH|DELETE|HEAD|OPTIONS|middleware|generateMetadata|getServerSideProps)\b|\bexport\s+default\b/;
const all = execFileSync("git", ["-C", repo, "ls-files"], { maxBuffer: 1 << 30 })
  .toString()
  .split("\n")
  .filter((p) => /\.[cm]?[jt]sx?$/.test(p) && !/\.jsx$/.test(p) && !IGNORED_DIR.test(p));
const rows = [];
for (const p of all) {
  const st = fs.statSync(path.join(repo, p));
  if (st.size < 200000) continue;
  const t = fs.readFileSync(path.join(repo, p), "utf8");
  const maxLine = Math.max(...t.split("\n").map((l) => l.length));
  rows.push({ p, size: st.size, maxLine, fw: FRAMEWORK_SPEC.test(t) || FRAMEWORK_HINT.test(t) });
}
rows.sort((a, b) => b.size - a.size);
console.log(
  `files>=200KB: ${rows.length}, framework-hint among them: ${rows.filter((r) => r.fw).length}, minified(maxLine>5000): ${rows.filter((r) => r.maxLine > 5000).length}, total bytes ${rows.reduce((n, r) => n + r.size, 0)}`,
);
for (const r of rows.slice(0, 8)) console.log(r.size, r.maxLine, r.fw, r.p);
