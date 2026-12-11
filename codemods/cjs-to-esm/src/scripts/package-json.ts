import { files } from "codemod/files";
import type { WorkflowFile } from "codemod/workflow";
import { type Change, type Project, dirname, join } from "./shared.ts";

type Json = string | number | boolean | null | Json[] | { [key: string]: Json };

/** Sets `"type": "module"` for packages whose files were converted, and follows files renamed to `.cjs`. */
export function updatePackage(file: WorkflowFile, project: Project): Change[] | undefined {
  const modules = Object.values(project).filter((info) => info.pkg === file.path);
  const converted = modules.filter(
    (info) => info.kind === "default" || info.kind === "named" || info.kind === "none",
  );
  if (!converted.length) return undefined;
  const dir = dirname(file.path);
  const renamed = new Set(modules.filter((info) => info.keep).map((info) => info.path));
  const changes: Change[] = [];
  let pkg: { [key: string]: Json };
  try {
    pkg = JSON.parse(file.text);
  } catch {
    return [{ rule: "package.json", line: 1, skipped: "invalid-json" }];
  }
  let changed = false;

  if (pkg.type !== "module") {
    // Keep the key where it was, or put it after `main` (or at the end).
    const entries = Object.entries(pkg);
    if ("type" in pkg) pkg.type = "module";
    else {
      const at = entries.findIndex(([key]) => key === "main");
      entries.splice(at < 0 ? entries.length : at + 1, 0, ["type", "module"]);
      pkg = Object.fromEntries(entries);
    }
    changed = true;
    changes.push({ rule: 'package.json "type": "module"', line: 1 });
  }

  const follow = (value: Json, field: string): Json => {
    if (typeof value === "string") {
      const path = join(dir, value);
      if (renamed.has(path)) {
        changed = true;
        changes.push({ rule: `package.json ${field} → .cjs`, line: 1 });
        return value.replace(/\.js$/, ".cjs");
      }
      return value;
    }
    if (Array.isArray(value)) return value.map((item) => follow(item, field));
    if (value && typeof value === "object") {
      return Object.fromEntries(
        Object.entries(value).map(([key, item]) => [key, follow(item, field)]),
      );
    }
    return value;
  };
  for (const field of ["main", "bin", "exports"]) {
    if (field in pkg) pkg[field] = follow(pkg[field]!, field);
  }

  // CommonJS consumers now get the module namespace from `require()` (Node 20.19+/22.12+).
  const exportsText = JSON.stringify(pkg.exports ?? null);
  if (/"require"\s*:/.test(exportsText)) {
    changes.push({
      rule: "package.json exports",
      line: 1,
      skipped: "require-condition-now-loads-esm",
    });
  } else if (typeof pkg.main === "string" || pkg.exports) {
    changes.push({
      rule: "package.json main",
      line: 1,
      skipped: "commonjs-consumers-get-namespace",
    });
  }
  const bins =
    typeof pkg.bin === "string"
      ? [pkg.bin]
      : pkg.bin && typeof pkg.bin === "object"
        ? Object.values(pkg.bin)
        : [];
  for (const bin of bins) {
    if (typeof bin === "string" && !/\.[cm]?js$/.test(bin) && files.exists(join(dir, bin))) {
      changes.push({ rule: "package.json bin", line: 1, skipped: `extensionless-bin:${bin}` });
    }
  }

  // `.js` files the run didn't convert now load as ES modules.
  const unconverted = new Set<string>();
  const prefix = dir ? `${dir}/` : "";
  for (const path of files.list(`${prefix}**/*.js`)) {
    if (path.includes("node_modules/") || project[path] || renamed.has(path)) continue;
    if (nearestOwner(path, file.path)) unconverted.add(dirname(path) || ".");
  }
  for (const folder of unconverted) {
    changes.push({ rule: "unconverted .js files", line: 1, skipped: `now-load-as-esm:${folder}` });
  }

  if (changed) {
    const indent = /^\{\n([ \t]+)/.exec(file.text)?.[1] ?? "  ";
    file.write(`${JSON.stringify(pkg, null, indent)}${file.text.endsWith("\n") ? "\n" : ""}`);
  }
  return changes;
}

/** Whether `pkgPath` is the package.json nearest to `path`. */
function nearestOwner(path: string, pkgPath: string) {
  let current = dirname(path);
  for (;;) {
    const json = current ? `${current}/package.json` : "package.json";
    if (files.exists(json)) return json === pkgPath;
    if (!current) return false;
    current = dirname(current);
  }
}
