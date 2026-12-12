// node run-mac.mjs <label> <repo> <workflow dir> [--param k=v ...]
// macOS counterpart of run.sh: one audit in its own process group; the RSS of
// every process in the group is sampled every 0.5 s (peak = largest sum), and
// the group is killed past 6 GiB (CAP_GIB) or 900 s (CAP). Writes
// runs/<label>/<repo>/{events.jsonl,stderr.log,metrics.json,pqc-report/} in
// the scratch dir PF (default: this script's dir), like run.sh.
import { execFileSync, spawn } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

const [, , label, repo, wf, ...params] = process.argv;
const PF = process.env.PF ?? path.dirname(new URL(import.meta.url).pathname);
const BIN = process.env.BIN ?? path.join(PF, "../own/release/codemod");
const CAP = Number(process.env.CAP ?? 900);
const LIMIT = Number(process.env.CAP_GIB ?? 6) * 2 ** 30;
const out = path.join(PF, "runs", label, repo);
const target = path.join(PF, "clones", repo);
fs.rmSync(out, { recursive: true, force: true });
fs.mkdirSync(out, { recursive: true });
fs.rmSync(path.join(target, "pqc-report"), { recursive: true, force: true });

fs.mkdirSync(path.join(PF, "home"), { recursive: true });
const args = ["workflow", "run", "-w", path.join(PF, wf, "workflow.ts"), "--target", target];
args.push("--no-interactive", "--allow-dirty", "--format", "jsonl", ...params);
const child = spawn(BIN, args, {
  detached: true,
  env: { ...process.env, HOME: path.join(PF, "home") },
  stdio: [
    "ignore",
    fs.openSync(path.join(out, "events.jsonl"), "w"),
    fs.openSync(path.join(out, "stderr.log"), "w"),
  ],
});
const start = Date.now();
let peak = 0;
let killed = null;
const groupRss = () => {
  try {
    const rows = execFileSync("ps", ["-A", "-o", "pgid=,rss="], { encoding: "utf8" });
    let kib = 0;
    for (const row of rows.split("\n")) {
      const [pgid, rss] = row.trim().split(/\s+/).map(Number);
      if (pgid === child.pid) kib += rss;
    }
    return kib * 1024;
  } catch {
    return 0;
  }
};
const timer = setInterval(() => {
  const rss = groupRss();
  peak = Math.max(peak, rss);
  const over = rss > LIMIT ? "memory" : (Date.now() - start) / 1000 > CAP ? "time" : null;
  if (over && !killed) {
    killed = over;
    try {
      process.kill(-child.pid, "SIGKILL");
    } catch {}
  }
}, 500);
child.on("exit", (code, signal) => {
  clearInterval(timer);
  const wall = (Date.now() - start) / 1000;
  const rc = code ?? (signal ? 128 + 9 : 1);
  const metrics = {
    label,
    repo,
    rc,
    wall,
    peak_bytes: peak,
    oom_kill: killed === "memory" ? 1 : 0,
    killed,
  };
  fs.writeFileSync(path.join(out, "metrics.json"), JSON.stringify(metrics) + "\n");
  const report = path.join(target, "pqc-report");
  if (fs.existsSync(report)) fs.renameSync(report, path.join(out, "pqc-report"));
  console.log(JSON.stringify(metrics));
});
