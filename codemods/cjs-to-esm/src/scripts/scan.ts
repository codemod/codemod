import { parse } from "codemod/ast-grep";
import type JS from "codemod/ast-grep/langs/javascript";
import type { WorkflowFile } from "codemod/workflow";
import { keepReason, planExports, stemOf } from "./exports.ts";
import type { ModuleInfo, Node } from "./shared.ts";
import { nearestPackage } from "./shared.ts";

// Tools that load these with `require()` (or look for the `.cjs` name) when the package is ESM.
const TOOL_CONFIG = /(^|\/)(\.[\w-]+rc\.js|[\w.-]+\.conf\.js|Gruntfile\.js)$/;

function isEsm(root: Node) {
  return (
    root.find({ rule: { any: [{ kind: "import_statement" }, { kind: "export_statement" }] } }) !==
      null || root.find({ rule: { kind: "meta_property", regex: "^import\\.meta$" } }) !== null
  );
}

/** What the conversion will make of one file, for the files that require it. */
export default function scan(file: WorkflowFile): ModuleInfo | undefined {
  return describeModule(file.path, () => parse<JS>(file).root());
}

export function describeModule(path: string, root: () => Node): ModuleInfo | undefined {
  const pkg = nearestPackage(path);
  const info = (kind: ModuleInfo["kind"], extra: Partial<ModuleInfo> = {}): ModuleInfo => ({
    path,
    kind,
    names: [],
    pkg: pkg?.path,
    ...extra,
  });
  if (path.endsWith(".cjs")) return info("commonjs");
  // Without a package.json there is no `type` to set, so the file is left alone.
  if (!pkg) return undefined;
  if (pkg.type === "module") return info("esm");
  const tree = root();
  if (isEsm(tree)) return info("esm");
  if (TOOL_CONFIG.test(path)) return info("commonjs", { keep: "tool-config" });
  const keep = keepReason(tree);
  if (keep) return info("commonjs", { keep });
  const plan = planExports(tree, stemOf(path));
  if (plan.keep) return info("commonjs", { keep: plan.keep });
  return info(plan.kind, { names: plan.names });
}
