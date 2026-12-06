// Runs composed code with the 2.1 CLI and shapes the result for an agent.
//
// The run is a child process: `codemod workflow run -w <tmp>/workflow.ts --target <target>
// --format jsonl --control stdio --no-interactive [--dry-run]`. With `--control stdio` every
// side effect the run wants to take (shell, http, agent, approval, ...) arrives as a `question`
// event, and this module answers it from the call's `allow` / `approve` arguments. Nothing is
// approved by default, except the read-only git commands `repo.git.*` runs.
import { execFileSync, spawn } from "node:child_process";
import { randomUUID } from "node:crypto";
import { mkdirSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { compose, needsExclude, needsGit } from "./compose.mjs";
import { shapeResult } from "./results.mjs";
import { wholeRunDiff } from "./rundiff.mjs";
import { createSandbox } from "./sandbox.mjs";

/** Capabilities an `execute` call can grant. */
export const CAPABILITIES = ["shell", "network", "ai"];


// Commands `repo.git.status()` / `repo.git.diff()` run: read-only, so no shell grant needed.
const READ_ONLY_GIT = [
  /^git status --porcelain=v1 --branch$/,
  /^git --no-pager diff --no-color --no-ext-diff( --cached)?( --stat)?( -- [\w./@+-]+( [\w./@+-]+)*)?$/,
];

function truncate(text, max) {
  if (text.length <= max) return text;
  return `${text.slice(0, max)}\n… [truncated ${text.length - max} chars]`;
}

function gitOut(cwd, args, max = 0) {
  try {
    const out = execFileSync("git", args, { cwd, encoding: "utf8", maxBuffer: 64 * 1024 * 1024, stdio: ["ignore", "pipe", "ignore"] });
    return max && out.length > max ? { out: out.slice(0, max), truncated: true } : { out, truncated: false };
  } catch {
    return null;
  }
}

// Globs of the target's git-ignored paths, for the repo.* helpers. 2.1's explicit globs and
// files.list() walk ignored directories (codemod-app: 270k files under node_modules).
const excludeCache = new Map();
const GLOB_META = /[*?[\]{}()!]/;
function excludeGlobs(target) {
  const hit = excludeCache.get(target);
  if (hit && Date.now() - hit.at < 15_000) return hit.globs;
  const globs = ["**/node_modules/**", ".git/**"];
  const r = gitOut(target, ["ls-files", "-z", "-o", "-i", "--exclude-standard", "--directory"]);
  if (r) {
    for (const entry of r.out.split("\0")) {
      if (!entry || GLOB_META.test(entry) || entry.includes("node_modules")) continue;
      globs.push(entry.endsWith("/") ? `${entry}**` : entry);
      if (globs.length > 3000) break;
    }
  }
  excludeCache.set(target, { at: Date.now(), globs });
  return globs;
}

/**
 * @param {object} args  see server.mjs
 * @param {object} config  { cli, stateDir, exports }
 */
export async function execute(args, config) {
  const started = Date.now();
  const sandbox = args.sandbox === true;
  // Only apply runs are saved, so only they can be resumed. A sandbox run applies to its copy.
  const apply = args.apply === true || Boolean(args.resume);
  if (sandbox && apply) return { status: "error", error: "sandbox and apply are exclusive: sandbox writes to a throwaway copy, apply to the target" };
  const writes = apply || sandbox;
  const allow = new Set(args.allow ?? []);
  const approve = args.approve === true ? true : new Set(args.approve ?? []);
  const unknown = [...allow].filter((a) => !CAPABILITIES.includes(a));
  if (unknown.length) return { status: "error", error: `unknown capability: ${unknown.join(", ")} (known: ${CAPABILITIES.join(", ")})` };

  const target = resolve(args.target ?? "");
  try {
    if (!statSync(target).isDirectory()) throw new Error();
  } catch {
    return { status: "error", error: `target is not a directory: ${target}` };
  }

  const result = {
    status: "running",
    dry_run: !writes,
    sandbox: sandbox || undefined,
    applied: false,
    run_id: null,
    output: null,
    error: null,
    diff: { files: [], text: "" },
    logs: [],
    notices: [],
    pending: null,
    refused: null,
    timing_ms: { total: 0, first_event: null },
  };

  let box = null;
  let runTarget = target;
  if (sandbox) {
    try {
      box = createSandbox(target, config.stateDir);
    } catch (e) {
      return { status: "error", error: `could not create the sandbox: ${e.message}` };
    }
    runTarget = box.tree;
    result.timing_ms.sandbox = box.info.ms;
    if (box.info.linked.length)
      result.notices.push(`sandbox: ${box.info.linked.length} node_modules dirs are links to the target's (writes into them reach the real target)`);
  }

  let composed = null;
  let cliArgs;
  let workflowPath = null;
  if (args.resume) {
    cliArgs = ["workflow", "resume", "--id", args.resume];
  } else {
    if (typeof args.code !== "string" || !args.code.trim()) return finish(result, box, { status: "error", error: "code is empty" });
    let git = null;
    if (!writes && needsGit(args.code)) {
      const status = gitOut(target, ["status", "--porcelain=v1", "--branch"]);
      const diff = gitOut(target, ["--no-pager", "diff", "--no-color", "--no-ext-diff"], 200_000);
      git = status ? { status: status.out, diff: diff?.out ?? "", truncated: diff?.truncated ?? false } : null;
      if (!status) result.notices.push("repo.git: the target is not a git repository");
    }
    composed = compose(args.code, {
      exports: config.exports,
      exclude: needsExclude(args.code) ? excludeGlobs(target) : [],
      dryRun: !writes,
      git,
    });
    result.notices.push(...composed.notes);
    const dir = join(config.stateDir, "runs", randomUUID());
    mkdirSync(dir, { recursive: true });
    workflowPath = join(dir, "workflow.ts");
    writeFileSync(workflowPath, composed.source);
    cliArgs = ["workflow", "run", "-w", workflowPath, "--target", runTarget];
    if (!writes) cliArgs.push("--dry-run");
  }
  cliArgs.push("--format", "jsonl", "--control", "stdio", "--no-interactive", "--disable-analytics");
  if (allow.has("ai")) cliArgs.push("--allow-ai");

  // The run, and the commands it runs, get the server's environment (PATH, HOME, ...).
  const env = {
    ...process.env,
    DO_NOT_TRACK: "1",
    CODEMOD_DISABLE_ANALYTICS: "1",
    // Apply runs are saved so a run paused at an approval can be resumed. Dry runs never are.
    CODEMOD_RUN_STORE_DIR: join(config.stateDir, "run-store"),
  };
  if (sandbox) {
    // The sandbox's node_modules are links to the target's. pnpm (verifyDepsBeforeRun) would
    // otherwise try to reinstall before `pnpm exec`/`pnpm run`, which is slow and could write
    // through the links into the target.
    // pnpm 11+ reads pnpm_config_*. (npm_config_verify_deps_before_run would make npm warn about
    // an unknown setting in every npm script.)
    env.pnpm_config_verify_deps_before_run = "false";
    env.pnpm_config_offline = "true";
    env.npm_config_offline = "true";
  }

  const child = spawn(config.cli, cliArgs, { cwd: config.stateDir, env, stdio: ["pipe", "pipe", "pipe"] });
  let stderr = "";
  let buf = "";
  let finished = null;
  const logLines = [];
  const stepDiffs = [];
  const send = (command) => {
    if (!child.stdin.destroyed) child.stdin.write(`${JSON.stringify(command)}\n`);
  };
  const labels = new Map();
  // forEachFile steps: files each one visited (from step_progress), for the empty-result notice.
  const fefTotals = new Map();
  let lastFef = null;

  const answer = (q) => {
    const id = q.id;
    const kind = id.split(":")[0];
    const approved = approve === true || approve.has(id);
    if (kind === "shell") {
      const command = q.approval?.command ?? q.message?.match(/^Run shell command: ([\s\S]*)\?$/)?.[1] ?? "";
      if (READ_ONLY_GIT.some((re) => re.test(command))) return send({ command: "approve", question_id: id });
    }
    const capFor = { shell: "shell", http: "network", "agent-run": "ai", agent: "ai" }[kind];
    if (capFor) {
      if (allow.has(capFor)) {
        if (kind === "agent") send({ command: "answer", question_id: id, value: null });
        else send({ command: "approve", question_id: id });
        return;
      }
      result.refused = {
        question: id,
        capability: capFor,
        what: q.message ?? q.approval ?? null,
        fix: `re-run with allow: [${JSON.stringify(capFor)}]`,
      };
      send({ command: "reject", question_id: id });
      return;
    }
    if (kind === "approval") {
      if (approved) return send({ command: "approve", question_id: id });
      result.pending = {
        question: id,
        message: q.message ?? null,
        step: labels.get(q.step) ?? q.step ?? null,
      };
      if (apply) {
        // Saved run: leave it waiting so it can be resumed without redoing earlier steps.
        send({ command: "answer", question_id: id, value: "later" });
      } else {
        send({ command: "stop", mode: "cancel" });
      }
      return;
    }
    if (kind === "uncommitted-changes") {
      // `apply: true` is the agent's explicit request to write into its working tree; a sandbox
      // is a copy of it.
      if (writes) return send({ command: "approve", question_id: id });
      return send({ command: "reject", question_id: id });
    }
    // capabilities:*, pull-request:*, anything new: not without an explicit grant.
    result.refused = { question: id, what: q.message ?? null, fix: "not grantable through execute in this prototype" };
    send({ command: "reject", question_id: id });
  };

  const onEvent = (e) => {
    if (result.timing_ms.first_event === null) result.timing_ms.first_event = Date.now() - started;
    switch (e.event) {
      case "hello":
      case "run_started":
        result.run_id = e.run_id ?? result.run_id;
        break;
      case "step_started":
        labels.set(e.step, e.label);
        if (e.kind === "forEachFile") fefTotals.set(e.step, 0);
        break;
      case "step_progress":
        if (fefTotals.has(e.step)) fefTotals.set(e.step, Math.max(fefTotals.get(e.step), e.total ?? 0));
        break;
      case "run_log": {
        const mcp = typeof e.line === "string" && e.line.match(/^\[codemod-mcp\] (\S+) ([\s\S]*)$/);
        if (mcp) {
          if (mcp[1] === "fef-empty") {
            let selector = "";
            try {
              selector = JSON.parse(mcp[2]).selector;
            } catch {}
            result.notices.push(emptyForEachFile(lastFef, selector));
          } else result.notices.push(mcp[2]);
          break;
        }
        logLines.push(e.line);
        break;
      }
      case "step_log": {
        const label = labels.get(e.step) ?? e.step;
        const skipped = e.line.match(/^left out (\d+) files? that (?:is|are) not UTF-8 text/);
        if (skipped) break; // binary files a walk skipped: not news for an agent
        if (/^skipped: shell commands do not run in a dry run/.test(e.line)) {
          result.notices.push(`step '${label}' was skipped: commands do not run in a dry run (use sandbox: true, or apply: true, with allow: ["shell"])`);
        } else logLines.push(`[${label}] ${e.line}`);
        break;
      }
      case "step_finished":
        if (e.status === "failed" && e.error) logLines.push(`[${e.label}] failed: ${e.error}`);
        if (fefTotals.has(e.step)) lastFef = { label: e.label, files: fefTotals.get(e.step) };
        break;
      case "deprecated":
        result.notices.push(`deprecated: ${e.api}${e.instead ? ` (use ${e.instead})` : ""}`);
        break;
      case "question":
        answer(e);
        break;
      case "control_error":
        result.notices.push(`control error: ${e.message}`);
        break;
      case "run_diff":
        {
          const t = e.diff.endsWith("\n") ? e.diff : `${e.diff}\n`;
          result.diff.files.push({ path: e.path, additions: e.additions, deletions: e.deletions, diff: t });
          result.diff.text += t;
        }
        break;
      case "step_diff":
        stepDiffs.push({ path: e.path, diff: e.diff, additions: e.additions, deletions: e.deletions, step: labels.get(e.step) ?? e.step });
        break;
      case "run_finished":
        finished = e;
        child.stdin.end();
        break;
      default:
        break;
    }
  };

  child.stdout.on("data", (chunk) => {
    buf += chunk;
    let nl;
    while ((nl = buf.indexOf("\n")) >= 0) {
      const line = buf.slice(0, nl);
      buf = buf.slice(nl + 1);
      if (!line.trim()) continue;
      try {
        onEvent(JSON.parse(line));
      } catch {
        logLines.push(line);
      }
    }
  });
  child.stderr.on("data", (chunk) => {
    stderr += chunk;
  });

  const timeoutMs = (args.timeoutSeconds ?? 900) * 1000;
  let timedOut = false;
  const timer = setTimeout(() => {
    timedOut = true;
    send({ command: "stop", mode: "cancel" });
    setTimeout(() => child.kill("SIGTERM"), 2000).unref();
  }, timeoutMs);
  const exitCode = await new Promise((done) => child.on("close", (code) => done(code)));
  clearTimeout(timer);

  // Apply and sandbox runs report per-step diffs: merge them into one per file.
  if (stepDiffs.length && !result.diff.files.length) result.diff = wholeRunDiff(runTarget, stepDiffs);

  if (composed && (args.emitWorkflow || (!finished && stderr))) result.workflow_ts = composed.source;

  if (finished) {
    result.output = finished.output;
    result.error = finished.error;
    result.applied = apply && result.diff.files.length > 0;
    if (result.pending) {
      result.status = "pending";
      const again = apply
        ? `call execute again with { resume: ${JSON.stringify(result.run_id)}, approve: [${JSON.stringify(result.pending.question)}], target }`
        : `nothing was written; re-run the same code with approve: [${JSON.stringify(result.pending.question)}] (or approve: true)`;
      result.pending.how_to_continue = again;
      result.error = null;
    } else if (result.refused) {
      result.status = "refused";
    } else {
      result.status = finished.status === "succeeded" ? "succeeded" : finished.status;
    }
  } else {
    result.status = timedOut ? "timeout" : "error";
    let message = stderr.trim() || `codemod exited with ${exitCode} and no result`;
    if (workflowPath && composed) {
      // Point build errors at the agent's code, not the generated file.
      message = message
        .split(workflowPath)
        .join("<execute>")
        .replace(/<execute>:(\d+):(\d+)/g, (all, l, c) => {
          const line = Number(l) - composed.bodyLine + 1;
          return line >= 1 ? `code:${line}:${c}` : all;
        });
    }
    result.error = truncate(message.replace(/\u001b\[[0-9;]*m/g, ""), 4000);
  }
  const fix = fixFor(result.error);
  if (fix) result.fix = fix;
  // Kept whole here: shapeResult() summarizes what is over the response budget and keeps the
  // full result for paging.
  result.logs = logLines;
  return finish(result, box, null, args.keepSandbox, started, config.stateDir);
}

function finish(result, box, override, keep, started, stateDir) {
  if (override) Object.assign(result, override);
  if (box) {
    if (keep) result.sandbox = { path: box.tree, note: "kept; delete it when done" };
    else {
      box.cleanup();
      result.sandbox = { path: null, note: "the copy was deleted; the target was not touched" };
    }
  }
  if (started) result.timing_ms.total = Date.now() - started;
  if (!result.notices?.length) delete result.notices;
  if (!result.logs?.length) delete result.logs;
  if (!result.pending) delete result.pending;
  if (!result.refused) delete result.refused;
  if (!result.diff?.files?.length) result.diff = null;
  return stateDir ? shapeResult(result, stateDir) : stripFileDiffs(result);
}

function stripFileDiffs(result) {
  if (result.diff) result.diff.files = result.diff.files.map(({ diff: _, ...f }) => f);
  return result;
}

/** Why a forEachFile step returned nothing, in one notice. */
function emptyForEachFile(step, selector) {
  const label = step?.label ? `'${step.label}'` : "";
  const sel = selector ? ` (selector ${selector})` : "";
  if (!step || !step.files) {
    const hints = [];
    if (/language/.test(selector)) hints.push(`language takes "python", "typescript", "tsx", "javascript", ...; or use include: "**/*.py"`);
    hints.push("globs are relative to the target, and git-ignored files are skipped");
    return `forEachFile ${label} matched no files${sel}: ${hints.join("; ")}.`;
  }
  const containing = /containing/.test(selector ?? "") ? `; with containing, only files that include that exact text reach the callback` : "";
  return `forEachFile ${label} visited ${step.files} file(s)${sel} but returned nothing: return a value for each file you want in .outputs (undefined skips the file; pushing into an outer array does not work)${containing}.`;
}

/** One-line fixes for the errors agents hit most. */
const FIXES = [
  [/uses 'step' inside a function step/, "Call repo.* helpers, step() and forEachFile() at the top level of your code, not inside a step(() => ...) callback: `const hits = await repo.grep(\"x\")`."],
  [/outside a step|use it inside step/i, "Reads and lookups run inside a step: `await step(\"read\", () => files.read(p))`, or use the helpers that do it for you: `await repo.read(p)`, `repo.grep`, `repo.refs`, `repo.def`."],
  [/captures '[^']+', a function or class/, "Define that function inside the callback (or inline it): callbacks are copied out of your code."],
  [/is not JSON/, "Return plain data (strings, numbers, arrays, objects) from steps and callbacks: e.g. node.text() and node.range().start.line, not nodes or undefined fields."],
  [/returns a Promise: write `await/, "Add `await` before the repo.* call."],
  [/expected an SgNode/, "Pass a name node: root.find(\"function f($$$) { $$$ }\").field(\"name\") (patterns without `export`), or use repo.refs(\"f\") / repo.def(\"f\")."],
];
function fixFor(error) {
  if (!error) return null;
  const flat = error.replace(/\s*│\s*/g, " ");
  for (const [re, fix] of FIXES) if (re.test(flat)) return fix;
  return null;
}
