# Design: `codemod workflow upgrade` as a workflow

Status: draft / prototype not started · Base: codemod/codemod `engine/code-first` @ `7e58d50a` (PR #2485) · Target: 2.1 (prototype first, decide later)

## 1. Summary
Keep the YAML→TS translator in Rust. Replace the Rust orchestration in `codemod workflow upgrade` with a small `workflow.ts` embedded in the CLI. The workflow calls the translator through one new experimental function, `planUpgrade()`, and makes every file change through the engine (dry-run diff, approval, all-or-nothing commit, JSON events, exit codes).

Why: dogfood the engine on a real multi-file job (raised in the Nov 30 team meeting), remove fragile hand-rolled orchestration, get engine safety for free. Why not port the translator: `workflow run`/`validate`/`inspect`/`init` use the same translator for every 1.x YAML package; a TS port means two translators that drift or moving the 1.x run path onto new code during the 2.0 soak, ~5,700 lines + 1,300 lines of tests, for a feature with a planned end of life.

## 2. How it works today
**Translator** — `crates/workflow/src/compat/` (~5.7k lines):
- `mod.rs`: `translate_file` (used in memory by `engine.rs:195 load_workflow` for every .yaml/.yml/.json run, plus `validate.rs:170`, `inspect.rs:37`, `init.rs`) and `upgrade_file` (`mod.rs:124`, used only by upgrade). Parses + validates YAML, refuses `runtime: docker|podman` and `install-skill`, generates TS (nodes→functions, steps→`await step()`, matrix, local `state`, `${{ }}`→TS or `evaluate()`, `trigger: manual`→`approval`, git fields→`codemod/git`).
- `transform_module.rs`: oxc analysis; call a jssg transform from a plain `forEachFile` callback unless it uses `root.rename()`/`jssgTransform` (then `codemod/compat` `jssgFile`).
- `legacy.rs`: rewrites `codemod:metrics` imports to a generated `__codemod_v1/metrics.ts` wrapper, rewrites/report `fs`/`child_process` imports, errors on `getState`/`setState`. Returns files to write + per-transform analyses the generator uses.
- `print.rs`: Prettier-style printer. `expr.rs`: expression translation. `tests.rs` + `crates/workflow/tests/compat.rs`.

**Command** — `crates/cli/src/commands/workflow/upgrade.rs` (~1,070 lines incl. tests): `plan` (package / file / monorepo via `find_packages`) → `prepare` (translate all in memory) → `check_outputs` (refuse duplicate or occupied outputs; added in `63429cc5`) → `upgrade_package` (write workflow.ts, rewritten transforms, support files; `point_manifest_at` line-edits codemod.yaml; delete YAML unless `--keep-yaml`) → `types_hint` (suggest adding `codemod` to package.json). `--dry-run` prints generated TS.

Known weaknesses (Astra review `astra-review-2485.md`): manifest rewrite is line-prefix based (flow-style YAML leaves dangling paths); writes use `fs::write` directly (no engine rollback).

## 3. Goals / non-goals
Goals: same translation output as today; engine-managed edits (dry-run diff, rollback, case-collision refusal, approval); parsed codemod.yaml edit; report all blocked packages at once; same CLI command and flags.
Non-goals: porting the translator; changing `workflow run`; registry-distributed upgrade (translator is in the binary, so the workflow must ship pinned with it); moving `legacy.rs` (phase 2, optional).

## 4. Design
### 4.1 New API (experimental) — `codemod/compat`
```ts
/** @experimental Plan a 1.x package upgrade. Reads only; writes nothing. */
export function planUpgrade(packageDir: string): UpgradePlan;

export interface UpgradePlan {
  package: string;                              // relative to target
  create: { path: string; text: string }[];     // workflow.ts, __codemod_v1/* support files
  rewrite: { path: string; text: string }[];    // transforms rewritten in place; codemod.yaml (parsed edit)
  remove: string[];                             // YAML workflow files
  warnings: string[];
  notes: string[];
  problems: string[];                           // non-empty → package cannot be upgraded
}
```
Callable inside a `forEachFile` callback / function step (pure). Implementation = `upgrade_file` + manifest planning moved from `upgrade.rs`, with a **file-reader abstraction**: the translator reads via the engine's target view (overlay-aware, target-confined, symlink-safe — reuse the containment from `60c1e6ee`) instead of `std::fs`. The target is the package/monorepo being upgraded, so target-only reads suffice. Bindings needed on the CLI (QuickJS) host and the Node host addon (`codemod/testing`), or tests run CLI-only.

codemod.yaml: replace `point_manifest_at` with a parsed edit of the `workflows` entries (block and flow style) and verify every new path resolves.

### 4.2 Embedded workflow (sketch)
```ts
import { step, forEachFile, approval, fail } from "codemod/workflow";
import { files } from "codemod/files";
import { planUpgrade } from "codemod/compat";

export default async function upgrade({ params, dryRun }) {
  const found = await step("Plan", forEachFile(["**/codemod.yaml", "**/workflow.yaml"],
    (file) => planUpgrade(dirname(file.path))));
  const plans = dedupeByPackage(found.outputs);          // package matched by both files counts once
  const blocked = plans.filter((p) => p.problems.length);
  const collisions = findCollisions(plans);              // dup outputs, case-only clashes, occupied paths
  if (blocked.length || collisions.length) fail("Nothing was upgraded", { output: { blocked, collisions } });
  if (!dryRun) await step(approval(`Upgrade ${plans.length} package(s)?`));
  const remove = params.keepYaml ? [] : plans.flatMap((p) => p.remove);
  const rewrite = new Map(plans.flatMap((p) => p.rewrite.map((r) => [r.path, r.text])));
  await step("Write", forEachFile([...rewrite.keys(), ...remove], (file) =>
    remove.includes(file.path) ? file.delete() : file.write(rewrite.get(file.path))));
  await step("Create", () => { for (const c of plans.flatMap((p) => p.create)) files.create(c.path, c.text); });
  return { upgraded: plans.map((p) => p.package), warnings: plans.flatMap((p) => p.warnings),
           notes: plans.flatMap((p) => p.notes) };
}
```
Check: `forEachFile` selection must skip `node_modules`, build output, hidden dirs (match `find_packages`); confirm `files.create` is allowed in a function step (else create from a callback). Write + Create could be one step if the engine allows, for a single atomic commit.

### 4.3 CLI wiring
`codemod workflow upgrade [PATH] [--keep-yaml] [--dry-run] [--format json]` → run the embedded workflow with `--target PATH` (default cwd), `params.keepYaml`, engine dry-run. Optional `--print` prints generated sources from the return value (old `--dry-run` output). After success print the existing "check with `codemod workflow validate`" hint; optionally replace `types_hint` with an experimental `dependencies().add("codemod")` step behind a flag.

## 5. Behavior changes to decide
1. `--dry-run` shows a diff instead of printed TS (keep `--print`?).
2. Real runs refuse a dirty git tree unless `--allow-dirty`; today upgrade doesn't check. Default `allowDirty` for this workflow, or keep the guard?
3. Each upgrade leaves a run record in the run store.
4. Approval prompt before writing (skip with `--approve` / non-interactive rules as for any local workflow; local workflows are trusted).
5. All blocked packages reported at once; exit code 2 via `fail()`.

## 6. Phases
- **P0 prototype (side branch off candidate, not merged):** reader abstraction + `planUpgrade` binding (CLI host) + embedded workflow + CLI wiring behind a hidden flag (e.g. `--engine`), old path still default. Compare outputs on fixtures.
- **P1:** parsed codemod.yaml edit; Node-host binding; port `upgrade.rs` tests to workflow tests; make it the default; delete Rust orchestration.
- **P2 (optional):** move `legacy.rs` import rewrites into the workflow as `forEachFile` AST edits that run before `planUpgrade` (planner sees them via the overlay). Requires the generator to infer wrapper/metrics decisions from rewritten files instead of `legacy.rs`'s in-memory analyses.

## 7. Testing
- Differential: old vs new command on every `workflow.yaml` fixture in the repo and a registry sample → identical file sets and contents (except the manifest edit, which should be equal or fixed).
- Regression cases already covered in Rust: same-stem `build.yaml`+`build.yml` refused; existing `__codemod_v1/metrics.ts` (identical text OK, different refused); case-only collisions; install-skill and container refusals; monorepo with one blocked package → nothing written; `--keep-yaml`.
- New: flow-style `workflows: [{...}]` manifest; dry run writes nothing and shows full diff; rollback when a write fails mid-step; approval pause/resume (exit 3 then 0); `--format json` output.
- Mac rules for any Cargo work: one job, `lockf -k /tmp/codemod-cargo.lock nice -n 19 env CARGO_BUILD_JOBS=4 cargo …`, worktree-local target, isolated HOME/XDG/run store, `DO_NOT_TRACK=1`, `--disable-analytics`.

## 8. Risks / open questions
- Engine translator reads through the overlay: every `std::fs` call in `compat/` (including oxc file loads and import closure in `legacy.rs::closure`) must go through the reader — audit needed.
- Node host parity for `planUpgrade` (the addon currently lacks some engine features, e.g. ask() consent).
- `forEachFile` can only write/delete the visited file; new files via `files.create` — confirm both commit in one atomic unit or accept two steps.
- Should `planUpgrade` be public experimental API or internal-only (e.g. `codemod-internal:upgrade`)? Internal avoids new surface; public lets users script upgrades.
- Long term: when 1.x YAML support is dropped, delete translator + this workflow together.

## 9. Pointers
- Translator: `crates/workflow/src/compat/{mod,legacy,transform_module,print,expr,v1,files}.rs`
- Command: `crates/cli/src/commands/workflow/upgrade.rs`
- Run path: `crates/workflow/src/engine.rs:195` (`load_workflow`)
- Target containment helper: commit `60c1e6ee`; upgrade collision checks: `63429cc5`; case-collision refusal: `fd8271a3`
- Review: T-115 artifact `astra-review-2485.md`
