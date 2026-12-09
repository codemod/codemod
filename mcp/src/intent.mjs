import { readFileSync, realpathSync, watch } from "node:fs";
import { isAbsolute, relative, resolve } from "node:path";
import { z } from "zod";
import { execute } from "./execute.mjs";
import { BUDGET } from "./results.mjs";

const recipeSource = readFileSync(new URL("../recipes/semantic.ts", import.meta.url), "utf8");
const target = z.string().describe("Absolute path of the directory to analyze.");
const bareName = z
  .string()
  .regex(/^[\p{ID_Start}$_][\p{ID_Continue}$]*$/u)
  .max(150);
const location = z
  .union([
    z.string().min(1).max(4096),
    z.object({ file: z.string(), snippet: z.string().trim().min(1).max(500) }),
    z.object({ name: bareName }),
  ])
  .describe(
    "file:line[:col] (1-based), a returned node id, {file, snippet} (unique single-line text), or {name} for numbered candidates only.",
  );

function localFile(file, root) {
  const path = realpathSync(resolve(root, file));
  const local = relative(root, path);
  if (
    !local ||
    local === ".." ||
    local.startsWith("../") ||
    local.startsWith("..\\") ||
    isAbsolute(local)
  )
    throw new Error("Source file must be inside target.");
  return local;
}

function toLocation(value, root) {
  if (typeof value === "object") {
    return "name" in value ? value : { ...value, file: localFile(value.file, root) };
  }
  if (value.startsWith("node:")) {
    const [file, tail] = JSON.parse(Buffer.from(value.slice(5), "base64url").toString("utf8"));
    if (typeof file !== "string" || typeof tail !== "string" || !/^:\d+-\d+:[^:]+$/.test(tail))
      throw new Error("Invalid node id.");
    const local = localFile(file, root);
    return { file: local, key: resolve(root, local) + tail };
  }
  const match = value.match(/^(.+?):([1-9]\d*)(?::([1-9]\d*))?$/);
  if (match) {
    return {
      file: localFile(match[1], root),
      line: Number(match[2]),
      column: match[3] ? Number(match[3]) : undefined,
    };
  }
  if (bareName.safeParse(value).success) return { name: value };
  throw new Error("Use file:line[:col], a node id, or {file, snippet}.");
}

function toText(result) {
  const { rows, more, message, candidates } = result;
  const lines = message ? [message] : [];
  let remaining = BUDGET - (message?.length ?? 0) - 32; // leave room for the omitted count
  let omitted = more;
  for (const [i, row] of rows.entries()) {
    const tail = row.key.match(/:\d+-\d+:[^:]+$/)?.[0];
    const id = tail
      ? `  [node:${Buffer.from(JSON.stringify([row.file, tail])).toString("base64url")}]`
      : "";
    const line = `${candidates ? `${i + 1}. ` : ""}${row.file}:${row.line}:${row.column}  ${row.snippet}${id}`;
    if (line.length + 1 > remaining) {
      omitted += rows.length - i;
      break;
    }
    lines.push(line);
    remaining -= line.length + 1;
  }
  if (omitted) lines.push(`${omitted} more`);
  return lines.join("\n") || "No results.";
}

// One bounded answer cache per server process. The CLI does not expose a
// persistent provider/session: misses still run a workflow in a fresh process.
export function createIntentCache() {
  const workspaces = new Map();
  const drop = (root) => {
    workspaces.get(root)?.watcher.close();
    workspaces.delete(root);
  };
  return {
    invalidate(target) {
      try {
        drop(realpathSync(target));
      } catch {
        // A removed target can't produce a new query.
      }
    },
    get(root, key, run) {
      let ws = workspaces.get(root);
      if (!ws) {
        try {
          const watcher = watch(root, { recursive: true, persistent: false }, () =>
            ws.answers.clear(),
          );
          watcher.on("error", () => drop(root));
          ws = { watcher, answers: new Map() };
          workspaces.set(root, ws);
        } catch {
          return run();
        }
        if (workspaces.size > 4) drop(workspaces.keys().next().value);
      }
      const hit = ws.answers.get(key);
      if (hit && hit.until > Date.now()) return hit.result;
      const result = run();
      const entry = { result, until: Infinity };
      ws.answers.set(key, entry);
      if (ws.answers.size > 128) ws.answers.delete(ws.answers.keys().next().value);
      result.then(
        () => {
          entry.until = Date.now() + 30_000;
        },
        () => {
          if (ws.answers.get(key) === entry) ws.answers.delete(key);
        },
      );
      return result;
    },
  };
}

export function registerIntent(server, config, cache) {
  const annotations = { readOnlyHint: true, openWorldHint: false };
  function register(name, description, shape, toRequest) {
    server.registerTool(
      name,
      { description, inputSchema: { target, ...shape }, annotations },
      async (args) => {
        try {
          if (!isAbsolute(args.target))
            throw new Error("target must be an absolute directory path.");
          const root = realpathSync(args.target);
          const request = toRequest(args, (value) => toLocation(value, root));
          const json = JSON.stringify(request);
          const text = await cache.get(root, json, async () => {
            const code = `import { inspect } from "./semantic.ts";\nimport { step } from "codemod/workflow";\nreturn await step("Semantic query", () => inspect(${json}));`;
            const res = await execute(
              { target: root, code, timeoutSeconds: 90 },
              config,
              recipeSource,
            );
            if (res.status !== "succeeded") throw new Error(res.error ?? res.status);
            return toText(res.output);
          });
          return { content: [{ type: "text", text }] };
        } catch (error) {
          return {
            isError: true,
            content: [{ type: "text", text: String(error.message ?? error).slice(0, 4000) }],
          };
        }
      },
    );
  }

  register(
    "definition",
    "Find where a symbol is declared, across files and through imports and re-exports.",
    { at: location },
    ({ at }, locate) => ({ intent: "definition", at: locate(at) }),
  );
  register(
    "references",
    "Find uses of a symbol across files, including through aliases.",
    { at: location },
    ({ at }, locate) => ({ intent: "references", at: locate(at) }),
  );
  register(
    "calls",
    "Find who calls a function or what it calls across files, up to the selected depth.",
    {
      at: location,
      direction: z.enum(["callers", "callees"]),
      depth: z.number().int().min(1).max(50).default(1),
    },
    ({ at, direction, depth }, locate) => ({ intent: "calls", at: locate(at), direction, depth }),
  );
  register(
    "call_path",
    "Find a shortest resolved call chain from one function to another, in order.",
    { from: location, to: location },
    ({ from, to }, locate) => ({ intent: "call_path", from: locate(from), to: locate(to) }),
  );
}
