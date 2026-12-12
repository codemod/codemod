// node table.mjs: markdown rows for every run under runs/.
import fs from "node:fs";
import path from "node:path";
import { execFileSync } from "node:child_process";
const here = path.dirname(new URL(import.meta.url).pathname);
const runs = path.join(here, "runs");
const order = ["base", "pf", "pf3", "pf2s", "pfw", "pfw3", "pfw0"];
const repos = new Set();
for (const label of fs.readdirSync(runs))
  for (const repo of fs.readdirSync(path.join(runs, label))) repos.add(repo);
const rows = [];
for (const repo of [...repos].sort()) {
  for (const label of order) {
    const dir = path.join(runs, label, repo);
    if (!fs.existsSync(path.join(dir, "metrics.json"))) continue;
    const o = JSON.parse(
      execFileSync(process.execPath, [
        path.join(here, "compare.mjs"),
        "base",
        label,
        repo,
      ]).toString(),
    );
    const m = o[label];
    const state =
      m.rc === 0 ? "ok" : m.oom_kill ? "OOM" : m.wall >= 899 ? "cap 900s" : `rc ${m.rc}`;
    const failedAt = m.rc === 0 ? "" : ` in ${String(m.last ?? "").split(" · ")[0]}`;
    const diff =
      label === "base" || o.lostCount === undefined
        ? ""
        : `${o.lostCount} lost, ${o.gainedCount} gained, ${o.changed.reach} reach Δ, ${o.changed.verdict} verdict Δ`;
    rows.push(
      `| ${repo.replace("__", "/")} | ${label} | ${m.wall.toFixed(0)}s | ${(m.peak_bytes / 2 ** 30).toFixed(2)} GiB | ${state}${failedAt} | ${m.findings ?? "–"} | ${diff} |`,
    );
  }
}
console.log(
  "| repo | config | wall | peak (cgroup) | result | findings | vs base |\n|---|---|---|---|---|---|---|\n" +
    rows.join("\n"),
);
