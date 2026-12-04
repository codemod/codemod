// Runs composed code with the 2.1 CLI and shapes the result for an agent.
//
// The run is a child process: `codemod workflow run -w <tmp>/workflow.ts --target <target>
// --format jsonl --control stdio --no-interactive [--dry-run]`. With `--control stdio` every
// side effect the run wants to take (shell, http, agent, approval, ...) arrives as a `question`
// event, and this module answers it from the call's `allow` / `approve` arguments. Nothing is
// approved by default.
import { spawn } from "node:child_process";
import { randomUUID } from "node:crypto";
import { mkdirSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { compose } from "./compose.mjs";

/** Capabilities an `execute` call can grant. */
export const CAPABILITIES = ["shell", "network", "ai"];

const LIMITS = { output: 20_000, diff: 30_000, logs: 6_000 };

function truncate(text, max) {
  if (text.length <= max) return text;
  return `${text.slice(0, max)}\n… [truncated ${text.length - max} chars]`;
}

function jsonTruncate(value) {
  const text = JSON.stringify(value);
  if (text === undefined || text.length <= LIMITS.output) return value;
  return { truncated: true, chars: text.length, preview: truncate(JSON.stringify(value, null, 1), LIMITS.output) };
}

/**
 * @param {object} args
 * @param {string} args.code
 * @param {string} args.target
 * @param {boolean} [args.apply]
 * @param {string[]} [args.allow]
 * @param {true|string[]} [args.approve]
 * @param {string} [args.resume]
 * @param {boolean} [args.emitWorkflow]
 * @param {number} [args.timeoutSeconds]
 * @param {object} config  { cli, stateDir, exports }
 */
export async function execute(args, config) {
  const started = Date.now();
  // Only apply runs are saved, so only they can be resumed.
  const apply = args.apply === true || Boolean(args.resume);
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

  let composed = null;
  let cliArgs;
  let workflowPath = null;
  if (args.resume) {
    cliArgs = ["workflow", "resume", "--id", args.resume];
  } else {
    if (typeof args.code !== "string" || !args.code.trim()) return { status: "error", error: "code is empty" };
    composed = compose(args.code, { exports: config.exports });
    const dir = join(config.stateDir, "runs", randomUUID());
    mkdirSync(dir, { recursive: true });
    workflowPath = join(dir, "workflow.ts");
    writeFileSync(workflowPath, composed.source);
    cliArgs = ["workflow", "run", "-w", workflowPath, "--target", target];
    if (!apply) cliArgs.push("--dry-run");
  }
  cliArgs.push("--format", "jsonl", "--control", "stdio", "--no-interactive", "--disable-analytics");
  if (allow.has("ai")) cliArgs.push("--allow-ai");

  const env = {
    ...process.env,
    DO_NOT_TRACK: "1",
    CODEMOD_DISABLE_ANALYTICS: "1",
    // Apply runs are saved so a run paused at an approval can be resumed. Dry runs never are.
    CODEMOD_RUN_STORE_DIR: join(config.stateDir, "run-store"),
  };

  const result = {
    status: "running",
    dry_run: !apply,
    applied: false,
    run_id: null,
    output: null,
    error: null,
    diff: { files: [], text: "" },
    logs: [],
    notices: [...(composed?.notes ?? [])],
    pending: null,
    refused: null,
    timing_ms: { total: 0, first_event: null },
  };

  const child = spawn(config.cli, cliArgs, { cwd: config.stateDir, env, stdio: ["pipe", "pipe", "pipe"] });
  let stderr = "";
  let buf = "";
  let finished = null;
  let logChars = 0;
  const log = (line) => {
    if (logChars > LIMITS.logs) return;
    logChars += line.length;
    result.logs.push(logChars > LIMITS.logs ? "… [more logs truncated]" : line);
  };
  const send = (command) => {
    if (!child.stdin.destroyed) child.stdin.write(`${JSON.stringify(command)}\n`);
  };
  const labels = new Map();

  const answer = (q) => {
    const id = q.id;
    const kind = id.split(":")[0];
    const approved = approve === true || approve.has(id);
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
        fix: `re-run with allow: [${JSON.stringify(capFor)}]${apply || capFor !== "shell" ? "" : " and apply: true (dry runs skip commands)"}`,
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
      // `apply: true` is the agent's explicit request to write into its working tree.
      if (apply) return send({ command: "approve", question_id: id });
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
        break;
      case "run_log":
        log(e.line);
        break;
      case "step_log": {
        const label = labels.get(e.step) ?? e.step;
        if (/^skipped: shell commands do not run in a dry run/.test(e.line)) {
          result.notices.push(`step '${label}' was skipped: shell commands do not run in a dry run (pass apply: true and allow: ["shell"])`);
        } else log(`[${label}] ${e.line}`);
        break;
      }
      case "step_finished":
        if (e.status === "failed" && e.error) log(`[${e.label}] failed: ${e.error}`);
        break;
      case "deprecated":
        result.notices.push(`deprecated: ${e.api}${e.instead ? ` (use ${e.instead})` : ""}`);
        break;
      case "experimental":
        break;
      case "question":
        answer(e);
        break;
      case "control_error":
        result.notices.push(`control error: ${e.message}`);
        break;
      case "run_diff":
      // Dry runs end with one run_diff per file. Apply runs print step_diff per step instead,
      // so a file two steps change appears twice (no whole-run diff for apply runs in 2.1).
      case "step_diff": {
        const label = e.event === "step_diff" ? (labels.get(e.step) ?? e.step) : undefined;
        result.diff.files.push({ path: e.path, additions: e.additions, deletions: e.deletions, ...(label ? { step: label } : {}) });
        result.diff.text += e.diff.endsWith("\n") ? e.diff : `${e.diff}\n`;
        break;
      }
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
        log(line);
      }
    }
  });
  child.stderr.on("data", (chunk) => {
    stderr += chunk;
  });

  const timeoutMs = (args.timeoutSeconds ?? 300) * 1000;
  let timedOut = false;
  const timer = setTimeout(() => {
    timedOut = true;
    send({ command: "stop", mode: "cancel" });
    setTimeout(() => child.kill("SIGTERM"), 2000).unref();
  }, timeoutMs);
  const exitCode = await new Promise((done) => child.on("close", (code) => done(code)));
  clearTimeout(timer);

  result.timing_ms.total = Date.now() - started;
  if (composed && (args.emitWorkflow || (!finished && stderr))) result.workflow_ts = composed.source;

  if (finished) {
    result.output = jsonTruncate(finished.output);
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
    if (apply && result.diff.files.length === 0 && finished.status === "succeeded") result.applied = false;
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
  result.diff.text = truncate(result.diff.text, LIMITS.diff);
  if (!result.notices.length) delete result.notices;
  if (!result.logs.length) delete result.logs;
  if (!result.pending) delete result.pending;
  if (!result.refused) delete result.refused;
  if (!result.diff.files.length) result.diff = null;
  return result;
}
