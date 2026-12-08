// Fetches what OpenCode's tools read under ~/cgcode from Codemod Grep, and refuses edits there.
// Copy this file to ~/.config/opencode/plugins/ (or .opencode/plugins/ in a project).
import { spawn } from "node:child_process";
import { homedir } from "node:os";
import { join } from "node:path";

const mirror = process.env.CODEMOD_REPOS_DIR || join(homedir(), "cgcode");

const MISSING =
  "The cgcode plugin could not find the codemod CLI on PATH, so nothing under ~/cgcode was fetched from Codemod Grep and searches there would come back empty. Tell the user to install the codemod CLI and put it on the PATH their agent starts with, then restart the agent.";
const FAILED =
  "codemod proxy --hook failed, so nothing under ~/cgcode was fetched from Codemod Grep and searches there would come back empty. The codemod CLI on PATH may be too old to have codemod proxy; tell the user to update it, then restart the agent.";

function ask(call) {
  const text = JSON.stringify(call);
  // Other tool calls never start codemod, and run as usual whatever happens to it.
  if (!text.includes(mirror) && !text.includes("~/cgcode")) return Promise.resolve({});
  return new Promise((resolve) => {
    let stdout = "";
    const child = spawn("codemod", ["proxy", "--hook", "opencode"], {
      stdio: ["pipe", "pipe", "ignore"],
      timeout: 120_000,
    });
    child.stdout.on("data", (chunk) => (stdout += chunk));
    child.on("error", (error) => resolve({ deny: error.code === "ENOENT" ? MISSING : FAILED }));
    child.stdin.on("error", () => resolve({ deny: FAILED }));
    child.on("close", (code) => {
      if (code !== 0) return resolve({ deny: FAILED });
      try {
        resolve(stdout.trim() ? JSON.parse(stdout) : {});
      } catch {
        resolve({ deny: FAILED });
      }
    });
    child.stdin.end(text);
  });
}

export const Cgcode = async ({ directory }) => ({
  "tool.execute.before": async (input, output) => {
    const answer = await ask({ tool_name: input.tool, tool_input: output.args, cwd: directory });
    if (answer.deny) throw new Error(answer.deny);
  },
});
