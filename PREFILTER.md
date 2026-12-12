# pqc-audit prefilter: prototype and measurements

Prototype, not for merge. Branch `dev/2.2.2-pqc-prefilter` (from `dev/2.2.2-pqc-memory`), lucifer (WSL2, 20 CPUs, 11 GiB).
Question: can `@codemod/pqc-audit` 2.0.1 load only the files that matter, so big repos stop hitting the 10-minute or memory limits?

## Short answer

- Crypto candidate files are a small fraction of the code: **2–10 %** by import/API, **7–12 %** once the
  workflow's own scan-crypto text candidates are added (mise: 42 %).
- Restricting the step includes in the package (lever 1) is lossless, but it doesn't rescue any big repo.
  The memory goes to the semantic provider's own **whole-workspace walk**, which every cross-file `references`
  or `callers` query triggers no matter what the step includes. It also goes to minified bundles.
- Lever 1 plus an engine bound on that walk (lever 2, about 20 lines) plus skipping minified bundles turns
  **hyperframes** (OOM → 82 s / 1.3 GiB) and **airflow** (OOM → 355 s / 4.1 GiB) into completed audits.
- **mise** already finishes on this branch (205 s / 3.5 GiB, vs a 600 s timeout in the 2.2.1 sweep). Its cost is rust-analyzer
  loading the cargo workspace, which a file prefilter can't touch.
  **openclaw** (58 k TS files) still fails: the text scan alone takes 250 s, and 7.2 k candidate files at about 1 file/s don't fit.
- Findings lost: **none** with the recommended config on the 6 repos where the baseline completes. Two variants did
  lose findings, and both losses are explained below.

## 1. The opportunity

`scripts/pqc-prefilter/measure.mjs`, pinned SHAs from `pqc-1k/repos.csv`. Code = tracked `.ts/.tsx/.mts/.cts/.js/.cjs/.mjs/.jsx/.rs/.py`
outside the workflow's ignored dirs. Candidate = imports a modeled module (every model's `modules`, minus
express/hono/next/fs; `node:crypto`/`tls`/`https` only next to a key word), or uses a public-key API token
(`crypto.subtle`, `createSign`, `generateKeyPair`, `kty:`, ...). The closure comes from a regex import graph
(relative imports, workspace package names, `@/` aliases; Python dotted modules; Rust `mod`/`use`/path heads),
with no checker involved. Hop 1 adds direct importers and imports; hop 2 adds importers of importers.

| repo | tracked files | code files | candidates (import/API) | + scan-crypto text candidates (in-workflow) | closure 1 hop | closure 2 hops (in-workflow) |
|---|---|---|---|---|---|---|
| heygen-com/hyperframes | 11,757 | 6,895 | 157 (2.3 %) | 480 (7.0 %) | 1,345 (20 %) | 3,011 (44 %) |
| openclaw/openclaw | 69,219 | 58,597 | 2,455 (4.2 %) | 7,232 (12.3 %) | 19,068 (33 %) | 46,823 (80 %) |
| jdx/mise | 6,248 | 1,339 | 127 (9.5 %) | 569 (42 %) | 930 (69 %) | 1,179 (88 %) |
| apache/airflow | 16,002 | 10,513 | 441 (4.2 %) | 813 (7.7 %) | 2,513 (24 %) | 6,046 (58 %) |

Candidates are small. The caller closure isn't: barrels, hubs and Rust module trees put 2 hops at 44–88 %.
Over-connecting in the cheap graph only widens the closure, so it errs safe.

## 2. Where the cost actually is

From the step timings of the runs below:

| repo | what blows up | file prefilter helps? |
|---|---|---|
| hyperframes | 3-pre: 47 minified bundles (1.4 MB, 600 k-char lines, 59 MB total) match the framework hints. JS provider walks and indexes all 120 MB of JS/TS with flow facts on the first `references` of an exported symbol | only with the walk bound and the minified skip |
| openclaw | step 2 text scan 250 s; 3-pre's walk indexes 58 k files (OOM); with the walk bound, step 3 runs at about 1 file/s at the memory cap | no (needs per-file cost work) |
| airflow | 3e: the Python flow host's `workspace_files()` walks all 8.9 k `.py` for callers/importers | only with the walk bound |
| mise | 3d + 4: rust-analyzer loads the cargo workspace with deps (98 s + 75 s) | no (RA loads whole crates) |

The TS7 checker child never ran: no target has `typescript@7` installed and `CODEMOD_TS_API` was unset. Python `ty`
runs in-process. The cgroup peak below covers codemod and any child.

## 3. Where the prefilter belongs

- **Package (lever 1).** New step `2b` (opt-in `--param prefilter=on`) builds the candidate set: the import/API
  predicate ∪ files with scan-crypto candidates from step 2. With `prefilterHops=N` it adds an N-hop importer
  closure plus 1 import hop. That set becomes the `include` of 3 / 3d-pre / 3d / 3e. 3-pre gets the framework-hint files
  (express/hono/next/koa imports, route registration calls, Next.js file conventions, `"use server"`). Minified bundles
  (`*.min.js`, or a line over 5,000 chars in a file over 100 KB) are dropped from the semantic steps. JS/TS tests go to
  3-pre and 3 and are skipped in the callback (same as the old exclude), so a bounded workspace still indexes
  the wrapper call sites and test callers that live there.
  Code: `scripts/pqc-prefilter/patch-workflow.mjs` applied to the published 2.0.1 bundle, with logic in `prefilter-core.js`.
- **Engine (lever 2).** `CODEMOD_SEMANTIC_WALK=step` (opt-in env var): `AccurateAnalyzer::index_workspace_files`
  (`crates/language-javascript/src/accurate.rs`) and the Python `FlowHost::workspace_files`
  (`crates/language-python/src/flow_host.rs`) don't walk the target. The workspace becomes the files the step handed over
  up front, plus whatever lookups resolve to. Rust is untouched. Every whole-workspace path (`references` of exports,
  `callGraph` callers, importers, members, field/property flow) goes through those two functions.

Lever 1 alone is the smaller change, but it moves nothing on the big repos. Lever 2 alone can't know the set.
So the smallest change that works is both, with the package choosing the set and the engine respecting it.

## 4. Runs

Each run is one audit in `systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0`, one at a time, with a 900 s cap.
`codemod` was built from this branch (release). Peak is the scope's `memory.peak`. The diff key is
fingerprint + api + column; "reach Δ" counts the same finding with a different `reach.status`.

Configs:
- `base`: pqc-audit 2.0.1 as published.
- `pf`: lever 1 with candidates only (no hops), full walk.
- `pf3`: `pf` + minified skip.
- `pf2s`: `pf3` without the scan-crypto text candidates (strict import/API predicate only).
- `pfw`: lever 1 with 2 hops + lever 2, first version (tests excluded, so not indexed).
- `pfw3`: lever 1 with 2 hops + lever 2 + minified skip + tests indexed.
- `pfw0`: lever 1 with candidates only + lever 2 + minified skip.

| repo | config | wall | peak (cgroup) | result | findings | vs base |
|---|---|---|---|---|---|---|
| apache/airflow | base | 189s | 6.00 GiB | OOM in 3e | – |  |
| apache/airflow | pf | 185s | 6.00 GiB | OOM in 3e | – |  |
| apache/airflow | pfw | 170s | 6.00 GiB | OOM in 3e | – |  |
| apache/airflow | pfw0 | 355s | 4.13 GiB | ok | 136 |  |
| heygen-com/hyperframes | base | 262s | 6.00 GiB | OOM in 3-pre | – |  |
| heygen-com/hyperframes | pf | 205s | 6.00 GiB | OOM in 3-pre | – |  |
| heygen-com/hyperframes | pf3 | 257s | 6.00 GiB | OOM in 3 | – |  |
| heygen-com/hyperframes | pfw | 241s | 6.00 GiB | OOM in 3-pre | – |  |
| heygen-com/hyperframes | pfw3 | 300s | 5.76 GiB | ok | 20 |  |
| heygen-com/hyperframes | pfw0 | 82s | 1.30 GiB | ok | 18 | vs pfw3: 2 lost, both `rejected` lookalikes |
| jdx/mise | base | 205s | 3.53 GiB | ok | 85 |  |
| jdx/mise | pf | 208s | 3.42 GiB | ok | 85 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| jdx/mise | pf2s | 167s | 3.28 GiB | ok | 68 | 17 lost |
| jdx/mise | pfw | 211s | 3.54 GiB | ok | 85 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| jdx/mise | pfw3 | 205s | 3.50 GiB | ok | 85 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| jdx/mise | pfw0 | 195s | 3.49 GiB | ok | 85 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| openclaw/openclaw | base | 353s | 6.00 GiB | OOM in 3-pre | – |  |
| openclaw/openclaw | pf | 457s | 6.00 GiB | OOM in 3-pre | – |  |
| openclaw/openclaw | pfw | 901s | 6.00 GiB | cap 900s in 3 | – |  |
| openclaw/openclaw | pfw0 | 900s | 6.00 GiB | cap 900s in 3 (355 of 7,120 files) | – |  |
| awslabs/aws-jwt-verify | base | 4s | 0.22 GiB | ok | 24 |  |
| awslabs/aws-jwt-verify | pf | 4s | 0.20 GiB | ok | 24 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| awslabs/aws-jwt-verify | pf2s | 4s | 0.20 GiB | ok | 24 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| awslabs/aws-jwt-verify | pfw | 4s | 0.19 GiB | ok | 24 | 0 lost, 0 gained, 2 reach Δ, 0 verdict Δ |
| awslabs/aws-jwt-verify | pfw3 | 5s | 0.21 GiB | ok | 24 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| awslabs/aws-jwt-verify | pfw0 | 4s | 0.21 GiB | ok | 24 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| sigoden/dufs | base | 5s | 0.20 GiB | ok | 20 |  |
| sigoden/dufs | pf | 6s | 0.19 GiB | ok | 20 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| sigoden/dufs | pf2s | 5s | 0.18 GiB | ok | 19 | 1 lost |
| sigoden/dufs | pfw | 6s | 0.19 GiB | ok | 20 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| sigoden/dufs | pfw3 | 6s | 0.20 GiB | ok | 20 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| sigoden/dufs | pfw0 | 5s | 0.20 GiB | ok | 20 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| dani-garcia/vaultwarden | base | 31s | 0.45 GiB | ok | 147 |  |
| dani-garcia/vaultwarden | pf | 30s | 0.44 GiB | ok | 147 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| dani-garcia/vaultwarden | pf2s | 31s | 0.42 GiB | ok | 131 | 16 lost |
| dani-garcia/vaultwarden | pfw | 31s | 0.45 GiB | ok | 147 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| dani-garcia/vaultwarden | pfw3 | 30s | 0.46 GiB | ok | 147 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| dani-garcia/vaultwarden | pfw0 | 30s | 0.44 GiB | ok | 147 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| decentralized-identity/dwn-sdk-js | base | 16s | 0.34 GiB | ok | 33 |  |
| decentralized-identity/dwn-sdk-js | pf | 6s | 0.29 GiB | ok | 33 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| decentralized-identity/dwn-sdk-js | pf2s | 6s | 0.24 GiB | ok | 33 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| decentralized-identity/dwn-sdk-js | pfw | 5s | 0.21 GiB | ok | 10 | 23 lost, 8 reach Δ |
| decentralized-identity/dwn-sdk-js | pfw3 | 6s | 0.35 GiB | ok | 33 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| decentralized-identity/dwn-sdk-js | pfw0 | 6s | 0.28 GiB | ok | 33 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| paramiko/paramiko | base | 8s | 0.41 GiB | ok | 240 |  |
| paramiko/paramiko | pf | 8s | 0.41 GiB | ok | 240 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| paramiko/paramiko | pf2s | 7s | 0.41 GiB | ok | 240 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| paramiko/paramiko | pfw | 8s | 0.41 GiB | ok | 240 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| paramiko/paramiko | pfw3 | 8s | 0.41 GiB | ok | 240 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |
| paramiko/paramiko | pfw0 | 7s | 0.41 GiB | ok | 240 | 0 lost, 0 gained, 0 reach Δ, 0 verdict Δ |

The two small repos asked for are aws-jwt-verify (TS) and dufs (Rust). vaultwarden, dwn-sdk-js and paramiko were added
because the big four never finish at baseline, so they can't be diffed. These three are mid-size repos with many findings
that do finish.

### Findings lost, and why

- `pf2s` (no scan-crypto text candidates): **17 lost on mise, 16 on vaultwarden, 1 on dufs**. Examples: sigstore
  `verify_certificate_identity` in `crates/mise-sigstore/src/cosign.rs`, and call sites of the repo's own JWT wrappers
  (`decode_login`, `encode_jwt` in vaultwarden's `src/auth/*.rs`, `guard` in dufs). The Rust pass finds these
  by scanning the calling file, through `types()` or a wrapper, and that file never names the crate. Blocker for that
  variant: the text candidates stay in. Note for Rust: wrapper call sites are only seen when their file is in the include,
  so Rust candidates-only depends on the scan-crypto text matching them, which it did in every case here.
- `pfw` (walk bounded, tests not indexed): **23 lost on dwn-sdk-js**, all `wrapper:tests/...spec.ts` call sites of repo
  wrappers. The test excludes kept them out of the bounded workspace, so `references` couldn't see them. Fixed in `pfw3`/`pfw0`:
  tests are handed to the step and skipped in the callback.
- `pfw0` vs `pfw3` on hyperframes (no baseline exists): 2 rows lost, both `verdict: rejected` `local:verify` lookalikes
  (local functions named `verify`, which the report lists as rejected, not as public-key use). No reach or verdict changes.
- `pfw3` and `pfw0`: 0 lost, 0 gained, 0 reach or verdict changes on all 6 repos with a baseline.

Not proven by these runs: with `pfw0`, a wrapper call site or caller in a file that is neither a candidate nor handed to
the step is invisible. That would change reach and drop `via wrapper` rows. No case showed up here: wrapper call sites
in these repos sit in files the scan-crypto patterns already match. The 2-hop closure (`pfw3`) covers the documented
wrapper depth (2) by construction.

## Recommendation

1. **Ship both levers together, opt-in first, as one contract.** In pqc-audit: candidates = import/API predicate ∪
   scan-crypto files, minus minified bundles, with JS tests indexed but not scanned. In the engine: a per-step option
   instead of the env var, e.g. `forEachFile({ include, workspace: "selected" })`, which bounds the JS and Python
   walks to the step's files. Without the engine half the package half saves nothing on big repos. Without the package half
   the engine half has no safe set.
2. **Closure size: 2 hops when it fits, candidates-only as the fallback, and say which one ran.** 2 hops is lossless by
   construction but is 44–88 % of the code (airflow OOMs at 6 k files). Candidates-only fits every repo here except
   openclaw and lost nothing real. Make the package pick 2 hops under a budget (e.g. ≤ 3 k files or ≤ 25 %), else
   candidates-only. Record that choice in the coverage ledger so a reader knows reach may be incomplete.
3. **Skip minified bundles from the semantic steps regardless of the prefilter.** A single 1.4 MB bundle costs more than thousands of
   source files, and they are third-party code. Step 3f already skips texts over 1 MB.
4. **Fold the 2b flags into step 2.** 2b re-reads every code file (108 s on openclaw). Step 2 already holds each
   text, so the per-file candidate/framework flags belong in its callback and 2b only joins them.
5. **Out of reach for a file prefilter:** Rust (rust-analyzer loads crates whole; mise is fine on 2.2.2 anyway) and
   openclaw-size TS (58 k files: the step-2 text scan and about 1 s per candidate file in step 3 need their own work).

## Reproduce

`scripts/pqc-prefilter/`: copy into a scratch dir `PF` containing `node/` (Node 22), `pkg/` (the 2.0.1 package),
and `clones/<owner>__<repo>` (pinned SHAs). Then:
`node patch-workflow.mjs pkg/workflow.ts pkg-pf3/workflow.ts`, then
`EXTRA_ENV=CODEMOD_SEMANTIC_WALK=step ./run.sh pfw3 <repo> pkg-pf3 --param prefilter=on --param prefilterHops=2`,
then `node compare.mjs base pfw3 <repo>`. `queue5.sh` holds the run list. The binary is
`cargo build --release -p codemod` (needs `crates/cli/report-ui/dist/index.html`; any placeholder works for these runs).
