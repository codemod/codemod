// Fetches what OpenCode's tools read under ~/cgcode from Codemod Grep, and refuses edits there.
// Copy this file to ~/.config/opencode/plugins/ (or .opencode/plugins/ in a project).
import { spawn } from "node:child_process"

function ask(call) {
  return new Promise((resolve) => {
    let stdout = ""
    const child = spawn("codemod", ["proxy", "--hook", "opencode"], {
      stdio: ["pipe", "pipe", "ignore"],
      timeout: 120_000,
    })
    child.stdout.on("data", (chunk) => (stdout += chunk))
    // A missing or older codemod must not stop OpenCode's own tools.
    child.on("error", () => resolve({}))
    child.stdin.on("error", () => resolve({}))
    child.on("close", (code) => {
      try {
        resolve(code === 0 && stdout.trim() ? JSON.parse(stdout) : {})
      } catch {
        resolve({})
      }
    })
    child.stdin.end(JSON.stringify(call))
  })
}

export const Cgcode = async ({ directory }) => ({
  "tool.execute.before": async (input, output) => {
    const answer = await ask({ tool_name: input.tool, tool_input: output.args, cwd: directory })
    if (answer.deny) throw new Error(answer.deny)
  },
})
