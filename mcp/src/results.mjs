// Keeps every tool response under a size budget without cutting JSON mid-structure.
//
// OpenCode shows at most 2,000 lines or 50 KiB of a Code Mode result and moves the rest to a file
// the agent has to go and read. Other clients have similar limits. So a response over BUDGET is
// summarized here instead:
//   - output: arrays keep their first whole items, objects keep their small fields whole and
//     share the rest of the budget among the big ones, strings are cut at a character count.
//     What was cut is listed in `truncated.output` with its path.
//   - diff: the stat (path, +, -) for every file that fits, and the full diffs of the first
//     files that fit whole; totals for all of them.
//   - logs: the first and the last lines.
// The full result is written to <state dir>/results/<resultId>.json, and
// execute({ resultId, part, path?, offset?, limit? }) pages through it.
import { randomUUID } from "node:crypto";
import { mkdirSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";

/** Characters of a whole response (JSON, 1-space indent). Well under OpenCode's 50 KiB. */
export const BUDGET = 20_000;
/** Lines of a whole response. Well under OpenCode's 2,000. */
const MAX_LINES = 600;
const KEEP_RESULTS = 100;

const json = (v) => JSON.stringify(v, null, 1) ?? "null";
const size = (v) => json(v).length;
const lines = (v) => json(v).split("\n").length;
const fits = (v, budget) => size(v) <= budget && lines(v) <= MAX_LINES;

/** Fit a JSON value into `budget` characters; record what was cut in `cuts`. */
function fit(value, budget, path, cuts) {
  if (fits(value, budget)) return value;
  if (typeof value === "string") {
    const shown = Math.max(0, Math.floor(budget - 40));
    cuts.push({ path, unit: "chars", total: value.length, shown });
    return value.slice(0, shown);
  }
  if (Array.isArray(value)) {
    const out = [];
    for (let i = 0; i < value.length; i++) {
      if (!fits([...out, value[i]], budget - 20)) {
        if (out.length === 0) out.push(fit(value[i], budget - 40, [...path, i], cuts));
        break;
      }
      out.push(value[i]);
    }
    cuts.push({ path, unit: "items", total: value.length, shown: out.length });
    return out;
  }
  if (value && typeof value === "object") {
    const keys = Object.keys(value);
    const share = budget / Math.max(1, keys.length);
    const out = {};
    const big = [];
    let used = 2;
    for (const k of keys) {
      const s = size(value[k]) + k.length + 6;
      if (s <= share) {
        out[k] = value[k];
        used += s;
      } else big.push(k);
    }
    const each = Math.max(60, (budget - used) / Math.max(1, big.length) - 20);
    for (const k of big) out[k] = fit(value[k], each, [...path, k], cuts);
    if (big.length) {
      // keep key order
      const ordered = {};
      for (const k of keys) ordered[k] = out[k];
      return ordered;
    }
    return out;
  }
  return value;
}

function fitDiff(diff, budget) {
  const files = diff.files;
  const totals = {
    files: files.length,
    additions: files.reduce((n, f) => n + (f.additions ?? 0), 0),
    deletions: files.reduce((n, f) => n + (f.deletions ?? 0), 0),
    chars: diff.text.length,
  };
  const statBudget = Math.min(budget * 0.4, 8_000);
  const stat = [];
  for (const { diff: _, ...f } of files) {
    if (!fits([...stat, f], statBudget)) break;
    stat.push(f);
  }
  let text = "";
  let whole = 0;
  for (const f of files) {
    if (json(text + f.diff).length + size(stat) + 200 > budget) break;
    text += f.diff;
    whole++;
  }
  return {
    diff: { totals, files: stat, text },
    cut: {
      files_total: files.length,
      stat_shown: stat.length,
      diffs_shown: whole,
      chars_total: totals.chars,
      chars_shown: text.length,
    },
  };
}

function fitLogs(logs, budget) {
  const head = [];
  const tail = [];
  let used = 0;
  let i = 0;
  let j = logs.length - 1;
  while (i <= j) {
    const nextHead = logs[i].length + 4;
    if (head.length <= tail.length / 2 && used + nextHead <= budget) {
      head.push(logs[i++]);
      used += nextHead;
      continue;
    }
    const nextTail = logs[j].length + 4;
    if (used + nextTail > budget) break;
    tail.unshift(logs[j--]);
    used += nextTail;
  }
  const omitted = logs.length - head.length - tail.length;
  return {
    logs: omitted > 0 ? [...head, `… [${omitted} lines omitted]`, ...tail] : logs,
    cut: { lines_total: logs.length, head: head.length, tail: tail.length },
  };
}

function save(stateDir, full) {
  const dir = join(stateDir, "results");
  mkdirSync(dir, { recursive: true });
  const id = randomUUID().slice(0, 8);
  const path = join(dir, `${id}.json`);
  writeFileSync(path, JSON.stringify(full));
  try {
    const all = readdirSync(dir)
      .map((name) => ({ name, at: statSync(join(dir, name)).mtimeMs }))
      .sort((a, b) => b.at - a.at);
    for (const old of all.slice(KEEP_RESULTS)) rmSync(join(dir, old.name), { force: true });
  } catch {}
  return { id, path };
}

const publicDiff = (diff) =>
  diff ? { files: diff.files.map(({ diff: _, ...f }) => f), text: diff.text } : diff;

/** The response for an execute result: whole when it fits, else summarized with a resultId. */
export function shapeResult(result, stateDir) {
  const whole = { ...result, diff: publicDiff(result.diff) };
  if (fits(whole, BUDGET)) return whole;

  const saved = save(stateDir, result);
  const fixed = { ...result, output: null, diff: null, logs: undefined };
  const parts = {
    output: result.output === undefined ? 0 : size(result.output),
    diff: result.diff ? size(publicDiff(result.diff)) : 0,
    logs: result.logs?.length ? size(result.logs) : 0,
  };
  let avail = BUDGET - size(fixed) - 1_500;
  for (let attempt = 0; attempt < 6; attempt++) {
    // Small parts keep all they need; the rest is shared among the big ones.
    const alloc = {};
    let left = avail;
    let open = Object.keys(parts).filter((k) => parts[k] > 0);
    for (let round = 0; round < 3 && open.length; round++) {
      const share = left / open.length;
      const still = [];
      for (const k of open) {
        if (parts[k] <= share) {
          alloc[k] = parts[k];
          left -= parts[k];
        } else still.push(k);
      }
      if (still.length === open.length) {
        for (const k of still) alloc[k] = share;
        break;
      }
      open = still;
    }
    const truncated = { budget_chars: BUDGET };
    const out = { ...result };
    if (parts.output > (alloc.output ?? 0)) {
      const cuts = [];
      out.output = fit(result.output, alloc.output, [], cuts);
      truncated.output = cuts;
    }
    if (result.diff && parts.diff > (alloc.diff ?? 0)) {
      const d = fitDiff(result.diff, alloc.diff);
      out.diff = d.diff;
      truncated.diff = d.cut;
    } else out.diff = publicDiff(result.diff);
    if (result.logs?.length && parts.logs > (alloc.logs ?? 0)) {
      const l = fitLogs(result.logs, alloc.logs);
      out.logs = l.logs;
      truncated.logs = l.cut;
    }
    out.resultId = saved.id;
    out.truncated = {
      ...truncated,
      full_result: saved.path,
      how_to_page:
        `execute({ resultId: "${saved.id}", part: "diff" | "output" | "logs", offset }) returns the next page and a \`next\` to pass back; ` +
        `for a nested part of output add path, e.g. path: ["files"]`,
    };
    if (fits(out, BUDGET)) return out;
    avail *= 0.75;
  }
  // Pathological: keep only the summary block.
  return {
    status: result.status,
    run_id: result.run_id,
    error: result.error,
    resultId: saved.id,
    truncated: {
      budget_chars: BUDGET,
      full_result: saved.path,
      note: "the result is too large to summarize; page through it",
    },
  };
}

/** execute({ resultId, part, path, offset, limit, charOffset }): one page of a saved result. */
export function pageResult(args, stateDir) {
  const id = String(args.resultId);
  if (!/^[\w-]+$/.test(id)) return { status: "error", error: "bad resultId" };
  let full;
  try {
    full = JSON.parse(readFileSync(join(stateDir, "results", `${id}.json`), "utf8"));
  } catch {
    return {
      status: "error",
      error: `no saved result ${id} (results are kept for the last ${KEEP_RESULTS} large responses)`,
    };
  }
  const part = args.part ?? "diff";
  const offset = Math.max(0, args.offset ?? 0);
  const limit = args.limit ?? Infinity;
  const budget = BUDGET - 1_000;
  const base = { resultId: id, part };

  if (part === "diff") {
    const files = full.diff?.files ?? [];
    const items = [];
    let i = offset;
    let charOffset = Math.max(0, args.charOffset ?? 0);
    let next = null;
    for (; i < files.length && items.length < limit; i++) {
      const f = files[i];
      const text = f.diff.slice(charOffset);
      const item = {
        index: i,
        path: f.path,
        additions: f.additions,
        deletions: f.deletions,
        diff: text,
      };
      if (fits([...items, item], budget)) {
        items.push(item);
        charOffset = 0;
        continue;
      }
      if (items.length === 0) {
        // One file's diff is over the budget on its own: send part of it.
        const room = budget - size({ ...item, diff: "" }) - 200;
        const shown = Math.max(1, Math.floor(room));
        items.push({
          ...item,
          diff: text.slice(0, shown),
          diff_chars: f.diff.length,
          diff_from: charOffset,
        });
        next = { ...base, offset: i, charOffset: charOffset + shown };
      }
      break;
    }
    if (!next && i < files.length) next = { ...base, offset: i };
    return { ...base, total_files: files.length, files: items, next };
  }

  if (part === "logs") {
    const all = full.logs ?? [];
    const out = [];
    let i = offset;
    for (; i < all.length && out.length < limit; i++) {
      if (!fits([...out, all[i]], budget)) {
        if (out.length === 0) out.push(all[i].slice(0, budget - 100));
        else break;
        i++;
        break;
      }
      out.push(all[i]);
    }
    return {
      ...base,
      total_lines: all.length,
      offset,
      lines: out,
      next: i < all.length ? { ...base, offset: i } : null,
    };
  }

  if (part === "output") {
    const path = args.path ?? [];
    let value = full.output;
    for (const key of path) {
      if (value === null || typeof value !== "object" || !(key in value))
        return { status: "error", error: `output has nothing at ${JSON.stringify(path)}` };
      value = value[key];
    }
    if (typeof value === "string") {
      const piece = value.slice(offset, offset + Math.min(limit, budget - 200));
      const end = offset + piece.length;
      return {
        ...base,
        path,
        kind: "string",
        total_chars: value.length,
        offset,
        value: piece,
        next: end < value.length ? { ...base, path, offset: end } : null,
      };
    }
    if (Array.isArray(value) || (value && typeof value === "object")) {
      const isArray = Array.isArray(value);
      const keys = isArray ? value.map((_, i) => i) : Object.keys(value);
      const items = [];
      let i = offset;
      for (; i < keys.length && items.length < limit; i++) {
        const entry = isArray
          ? { index: keys[i], value: value[keys[i]] }
          : { key: keys[i], value: value[keys[i]] };
        if (fits([...items, entry], budget)) {
          items.push(entry);
          continue;
        }
        if (items.length === 0) {
          const cuts = [];
          items.push({
            ...entry,
            value: fit(entry.value, budget - 300, [...path, keys[i]], cuts),
            cut: cuts,
          });
          i++;
        }
        break;
      }
      return {
        ...base,
        path,
        kind: isArray ? "array" : "object",
        total: keys.length,
        offset,
        items,
        next: i < keys.length ? { ...base, path, offset: i } : null,
      };
    }
    return { ...base, path, kind: typeof value, value, next: null };
  }
  return { status: "error", error: `part must be "diff", "output" or "logs"` };
}

/** Trim search results to the budget, dropping the lowest-ranked first. */
export function fitSearch(res) {
  const out = { ...res, results: [...res.results], docs: [...(res.docs ?? [])] };
  while (!fits(out, BUDGET) && (out.results.length > 1 || out.docs.length > 0)) {
    if (out.docs.length > 1 || (out.docs.length && out.results.length <= 1)) out.docs.pop();
    else out.results.pop();
    out.trimmed = true;
  }
  return out;
}
