// node compare.mjs <base label> <other label> <repo>: findings diff + metrics.
import fs from "node:fs";
import path from "node:path";
const here = path.dirname(new URL(import.meta.url).pathname);
const [, , A, B, repo] = process.argv;
const load = (label) => {
  const dir = path.join(here, "runs", label, repo);
  const m = fs.existsSync(path.join(dir, "metrics.json"))
    ? JSON.parse(fs.readFileSync(path.join(dir, "metrics.json"), "utf8"))
    : null;
  let findings = null;
  try {
    findings = JSON.parse(
      fs.readFileSync(path.join(dir, "pqc-report/findings.json"), "utf8"),
    ).findings;
  } catch {}
  const steps = [];
  let last = null,
    prefilter = null,
    finished = null;
  try {
    for (const line of fs.readFileSync(path.join(dir, "events.jsonl"), "utf8").split("\n")) {
      if (!line.startsWith("{")) continue;
      let ev;
      try {
        ev = JSON.parse(line);
      } catch {
        continue;
      }
      if (ev.event === "step_started") last = ev.label;
      if (ev.event === "step_finished") {
        steps.push({ label: ev.label.split(" · ")[0], ms: ev.duration_ms, status: ev.status });
        if (/^2b/.test(ev.label) && ev.output)
          prefilter = {
            ...ev.output,
            files: ev.output.files?.length,
            framework: ev.output.framework?.length,
          };
      }
      if (ev.event === "run_finished") finished = ev.status;
    }
  } catch {}
  return { m, findings, steps, last, prefilter, finished };
};
const a = load(A),
  b = load(B);
const key = (f) => `${f.fingerprint}|${f.api}|${f.column}`;
const out = {
  repo,
  [A]: { ...a.m, findings: a.findings?.length ?? null, finished: a.finished, last: a.last },
  [B]: {
    ...b.m,
    findings: b.findings?.length ?? null,
    finished: b.finished,
    last: b.last,
    prefilter: b.prefilter,
  },
};
out.steps = {
  [A]: a.steps.map((s) => `${s.label}:${(s.ms / 1000).toFixed(1)}s`).join(" "),
  [B]: b.steps.map((s) => `${s.label}:${(s.ms / 1000).toFixed(1)}s`).join(" "),
};
if (a.findings && b.findings) {
  const ma = new Map(a.findings.map((f) => [key(f), f]));
  const mb = new Map(b.findings.map((f) => [key(f), f]));
  out.lost = [...ma.keys()].filter((k) => !mb.has(k));
  out.gained = [...mb.keys()].filter((k) => !ma.has(k));
  const changed = { verdict: [], reach: [], other: [] };
  for (const [k, fa] of ma) {
    const fb = mb.get(k);
    if (!fb) continue;
    if (fa.verdict !== fb.verdict) changed.verdict.push(`${k}: ${fa.verdict} -> ${fb.verdict}`);
    if (fa.reach?.status !== fb.reach?.status)
      changed.reach.push(`${k}: ${fa.reach?.status} -> ${fb.reach?.status}`);
    const strip = (f) => JSON.stringify({ ...f, reach: undefined, how: undefined });
    if (strip(fa) !== strip(fb)) changed.other.push(k);
  }
  out.changed = {
    verdict: changed.verdict.length,
    reach: changed.reach.length,
    other: changed.other.length,
    reachList: changed.reach.slice(0, 20),
    verdictList: changed.verdict.slice(0, 20),
    otherList: changed.other.slice(0, 10),
  };
  out.lostCount = out.lost.length;
  out.gainedCount = out.gained.length;
  out.lost = out.lost.slice(0, 40);
  out.gained = out.gained.slice(0, 20);
}
console.log(JSON.stringify(out, null, 1));
