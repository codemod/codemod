// The workflow `codemod workflow upgrade` runs on the package (or
// directory of packages) being upgraded. The translator stays in Rust
// (`planUpgrade`, crates/workflow/src/compat/plan.rs); every change goes
// through the engine: dry-run diff, one commit.
import { fail, forEachFile, step } from "codemod/workflow";
import { files } from "codemod/files";
import { planUpgrade } from "codemod/compat";

interface Params {
  /** Keep the YAML workflow files next to the new workflow.ts files. */
  keepYaml?: boolean;
  /** One workflow file of the target's package, instead of the whole target. */
  file?: string;
}

type Plan = ReturnType<typeof planUpgrade>;

/** Where find_packages never looked: installed packages, build output, hidden dirs. */
const SKIPPED = ["**/node_modules/**", "**/target/**", "**/dist/**", "**/.*/**"];

/** What marks the target itself as a package: then only it is upgraded. */
const PACKAGE_FILES = [
  "codemod.yaml",
  "workflow.ts",
  "src/workflow.ts",
  "workflow.yaml",
  "workflow.yml",
  "workflow.json",
  "butterflow.yaml",
  "butterflow.json",
];

export default async function upgrade({ params }: { params: Params }) {
  // One named file is planned in a function step: forEachFile would pass
  // over a linked workflow without a word, and the planner says why not.
  const found: Plan[] = params.file
    ? [(await step("Plan", () => planned(params.file!, () => planUpgrade(params.file!)))) as Plan]
    : (
        await step(
          "Plan",
          forEachFile(
            { include: [...PACKAGE_FILES, "**/codemod.yaml"], exclude: SKIPPED },
            (file) => {
              const at = file.path.split("/").slice(0, -1).join("/") || ".";
              return planned(at, () => planUpgrade(at));
            },
          ),
        )
      ).outputs;
  const plans = choose(found);
  const blocked = plans.filter((plan) => plan.problems.length > 0);
  const collisions = findCollisions(plans);
  if (blocked.length > 0 || collisions.length > 0) {
    fail("Nothing was upgraded", {
      output: {
        blocked: blocked.map(({ package: name, problems }) => ({ package: name, problems })),
        collisions,
      },
    });
  }
  const upgrading = plans.filter((plan) => plan.converted.length > 0);
  if (upgrading.length === 0) return { upgraded: [] };

  // One step, so one commit: each file rewritten or removed in its own
  // callback, and each package's new files created from the callback of
  // its first YAML workflow.
  const rewrite = Object.fromEntries(
    upgrading.flatMap((p) => p.rewrite.map((r) => [r.path, r.text])),
  );
  const remove = params.keepYaml ? [] : upgrading.flatMap((p) => p.remove);
  const createAt = Object.fromEntries(upgrading.map((p) => [p.remove[0], p.create]));
  const paths = [...new Set([...Object.keys(rewrite), ...upgrading.flatMap((p) => p.remove)])];
  const selector = paths.map(exactly);
  // forEachFile passes over what it does not select (a .gitignore'd file,
  // a link): every planned file must be visited, or nothing is changed.
  const visited = await step(
    "Check",
    forEachFile(selector, (file) => file.path),
  );
  const unselected = notVisited(paths, visited.outputs);
  if (unselected.length > 0) fail("Nothing was upgraded", { output: { unselected } });
  const upgraded = await step(
    "Upgrade",
    forEachFile(selector, (file) => {
      for (const created of createAt[file.path] ?? []) files.create(created.path, created.text);
      if (remove.includes(file.path)) file.delete();
      else if (file.path in rewrite) file.write(rewrite[file.path]);
      return file.path;
    }),
  );
  const skipped = notVisited(paths, upgraded.outputs);
  if (skipped.length > 0) {
    fail("The upgrade did not change every planned file", { output: { unselected: skipped } });
  }
  return {
    upgraded: upgrading.map(({ package: name, converted, warnings, notes, rewrite: changed }) => ({
      package: name,
      converted,
      manifest: changed.some((r) => r.path.endsWith("codemod.yaml")),
      warnings,
      notes,
    })),
  };
}

/**
 * A glob that selects exactly `path`: anchored at the target, with glob
 * characters (`[`, `{`, `*`, ...) escaped, as `.gitignore` lines are.
 */
function exactly(path: string): string {
  return "/" + path.replace(/[\\*?[\]{}]/g, "\\$&").replace(/ $/, "\\ ");
}

/** The planned paths a step's callbacks were not called for. */
function notVisited(planned: readonly string[], outputs: readonly unknown[]): string[] {
  const seen = new Set(outputs);
  return planned.filter((path) => !seen.has(path));
}

/** The package's plan; a path the planner refuses is the package's problem. */
function planned(at: string, plan: () => Plan): Plan {
  try {
    return plan();
  } catch (error) {
    const problems = [(error as Error).message];
    return {
      package: at,
      create: [],
      rewrite: [],
      remove: [],
      converted: [],
      warnings: [],
      notes: [],
      problems,
    };
  }
}

/** One plan per package; the target's own, when it is a package. */
function choose(outputs: readonly Plan[]): Plan[] {
  const byPackage = new Map<string, Plan>();
  for (const plan of outputs) byPackage.set(plan.package, plan);
  const own = byPackage.get(".");
  return own ? [own] : [...byPackage.values()];
}

/** Paths written twice, by two packages or by one package (letter case aside). */
function findCollisions(plans: Plan[]): { path: string; packages: string[] }[] {
  const writers = new Map<string, { path: string; packages: string[] }>();
  for (const plan of plans) {
    for (const path of new Set([...plan.create, ...plan.rewrite].map((f) => f.path))) {
      const key = path.toLowerCase();
      const entry = writers.get(key);
      if (entry) entry.packages.push(`${plan.package} (${path})`);
      else writers.set(key, { path, packages: [`${plan.package} (${path})`] });
    }
  }
  return [...writers.values()].filter((entry) => entry.packages.length > 1);
}
