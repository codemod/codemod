// One diff per file for apply (and sandbox) runs.
//
// 2.1 prints a whole-run `run_diff` per file only for dry runs; apply runs print `step_diff`
// per step, so a file two steps change shows up twice. The files are written by then, so the
// original of each file is rebuilt from its final contents by undoing the step diffs, last
// first, and the whole-run diff is taken between the two with `git diff --no-index`.
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

function toLines(text) {
  if (text === "") return { lines: [], eol: true };
  const eol = text.endsWith("\n");
  const lines = (eol ? text.slice(0, -1) : text).split("\n");
  return { lines, eol };
}
const fromLines = ({ lines, eol }) => (lines.length ? lines.join("\n") + (eol ? "\n" : "") : "");

function hunks(diff) {
  const out = [];
  let cur = null;
  let prev = null;
  const marks = { oldNoEol: false, newNoEol: false };
  for (const line of diff.split("\n")) {
    const m = line.match(/^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@/);
    if (m) {
      cur = {
        oldStart: +m[1],
        oldLen: m[2] === undefined ? 1 : +m[2],
        newStart: +m[3],
        newLen: m[4] === undefined ? 1 : +m[4],
        lines: [],
      };
      out.push(cur);
      continue;
    }
    if (!cur) continue;
    if (line.startsWith("\\")) {
      if (prev === "-" || prev === " ") marks.oldNoEol = true;
      if (prev === "+" || prev === " ") marks.newNoEol = true;
      continue;
    }
    if (/^[ +-]/.test(line)) {
      cur.lines.push(line);
      prev = line[0];
    }
  }
  return { hunks: out, marks };
}

/** Undo one unified diff on `text` (the diff's "after"), giving its "before". */
function unapply(text, diff) {
  const { hunks: hs, marks } = hunks(diff);
  const doc = toLines(text);
  for (const h of [...hs].reverse()) {
    const after = h.lines.filter((l) => l[0] !== "-").map((l) => l.slice(1));
    const before = h.lines.filter((l) => l[0] !== "+").map((l) => l.slice(1));
    const at = h.newLen === 0 ? h.newStart : h.newStart - 1;
    const here = doc.lines.slice(at, at + after.length);
    if (here.length !== after.length || here.some((l, i) => l !== after[i]))
      throw new Error("diff does not apply");
    doc.lines.splice(at, after.length, ...before);
  }
  if (marks.oldNoEol) doc.eol = false;
  else if (marks.newNoEol) doc.eol = true;
  const created = hs.length > 0 && hs.every((h) => h.oldStart === 0 && h.oldLen === 0);
  return { text: fromLines(doc), created };
}

function unifiedDiff(path, before, after) {
  const dir = mkdtempSync(join(tmpdir(), "codemod-mcp-diff-"));
  try {
    const a = before === null ? "/dev/null" : join(dir, "a");
    const b = after === null ? "/dev/null" : join(dir, "b");
    if (before !== null) writeFileSync(a, before);
    if (after !== null) writeFileSync(b, after);
    const r = spawnSync("git", ["diff", "--no-index", "--no-color", "--no-ext-diff", "-U3", a, b], {
      encoding: "utf8",
    });
    const body = (r.stdout ?? "").split("\n");
    const start = body.findIndex((l) => l.startsWith("@@"));
    if (start < 0) return null;
    const lines = body.slice(start);
    const text = `--- [before] ${path}\n+++ [after]  ${path}\n${lines.join("\n")}`.replace(
      /\n*$/,
      "\n",
    );
    return {
      text,
      additions: lines.filter((l) => l.startsWith("+")).length,
      deletions: lines.filter((l) => l.startsWith("-")).length,
    };
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}

/**
 * @param {string} root  directory the run wrote to
 * @param {{path: string, diff: string, additions: number, deletions: number, step?: string}[]} stepDiffs  in event order
 * @returns {{ files: object[], text: string }}
 */
export function wholeRunDiff(root, stepDiffs) {
  const byPath = new Map();
  for (const d of stepDiffs) {
    if (!byPath.has(d.path)) byPath.set(d.path, []);
    byPath.get(d.path).push(d);
  }
  const files = [];
  let text = "";
  for (const [path, diffs] of byPath) {
    const steps = [...new Set(diffs.map((d) => d.step).filter(Boolean))];
    if (diffs.length === 1) {
      const d = diffs[0];
      const t = d.diff.endsWith("\n") ? d.diff : `${d.diff}\n`;
      files.push({
        path,
        additions: d.additions,
        deletions: d.deletions,
        ...(steps.length ? { steps } : {}),
        diff: t,
      });
      text += t;
      continue;
    }
    let final = null;
    try {
      final = readFileSync(join(root, path), "utf8");
    } catch {}
    try {
      let content = final ?? "";
      let created = false;
      for (const d of [...diffs].reverse()) ({ text: content, created } = unapply(content, d.diff));
      const merged = unifiedDiff(path, created ? null : content, final);
      if (!merged) continue; // the steps undid each other
      files.push({
        path,
        additions: merged.additions,
        deletions: merged.deletions,
        steps,
        diff: merged.text,
      });
      text += merged.text;
    } catch {
      // Could not rebuild the original: fall back to the per-step diffs, labelled.
      let t = "";
      for (const d of diffs)
        t += `# step: ${d.step ?? "?"}\n${d.diff.endsWith("\n") ? d.diff : `${d.diff}\n`}`;
      files.push({
        path,
        additions: diffs.reduce((n, d) => n + d.additions, 0),
        deletions: diffs.reduce((n, d) => n + d.deletions, 0),
        steps,
        per_step: true,
        diff: t,
      });
      text += t;
    }
  }
  return { files, text };
}
