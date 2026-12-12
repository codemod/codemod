# pqc-audit prefilter with `semanticScope: "selection"`: end-to-end results

Branch `dev/2.2.2-semantic-walk-scope`. The engine option is `forEachFile({ semanticScope: "selection" })`.
The pqc-audit 2.0.1 patch that uses it, `--param prefilter=on`, is in `scripts/pqc-prefilter/`; see its README.
The prototype that led here (measurements on lucifer, closure sizes, why both levers are needed) is
`PREFILTER.md` on `dev/2.2.2-pqc-prefilter`.

## Setup

- Mac (Apple silicon, 48 GiB, 14 CPUs). Release `codemod` built from `3ef619cc1` with `cargo-locked`
  in a private target dir.
- `@codemod/pqc-audit` 2.0.1 from the registry (sha256 `4b55b254…`): `base` runs it unpatched, and
  `pf` runs `scripts/pqc-prefilter/patch-workflow.mjs` applied to it with `--param prefilter=on`.
- Repositories cloned at the sweep's pinned SHAs.
- `scripts/pqc-prefilter/run-mac.mjs` runs one audit at a time in its own process group. It samples
  the RSS of every process in the group every 0.5 s and records the largest sum as the peak. It kills
  the group above 6 GiB or after 900 s.
- Findings are diffed by fingerprint + api + column (`compare.mjs`).

## Results (`3ef619cc1`)

| repo | run | wall | peak RSS | result | findings | prefilter mode (files read by the semantic steps) | vs base |
|---|---|---|---|---|---|---|---|
| decentralized-identity/dwn-sdk-js | base | 43 s | 0.31 GiB | ok | 33 | – | |
| decentralized-identity/dwn-sdk-js | pf | 12 s | 0.34 GiB | ok | 33 | closure, 2 caller hops (168 of 180) | 0 lost, 0 gained, 0 verdict or reach changes |
| dani-garcia/vaultwarden | base | 28 s | 0.54 GiB | ok | 147 | – | |
| dani-garcia/vaultwarden | pf | 27 s | 0.48 GiB | ok | 147 | closure, 2 caller hops (73 of 106) | 0 lost, 0 gained, 0 verdict or reach changes |
| heygen-com/hyperframes | base | 703 s | 6.07 GiB | killed at 6 GiB in 3-pre | – | – | |
| heygen-com/hyperframes | pf | 270 s | 1.39 GiB | ok | 18 | candidates (480 of 6,847; the 2-hop closure, 3,011, is over the 3,000 budget; 48 minified bundles skipped) | no baseline; see below |
| apache/airflow | base | 900 s | 5.23 GiB | killed at the 900 s cap in 3e | – | – | |
| apache/airflow | pf | 722 s | 4.10 GiB | ok | 136 | candidates (813 of 10,511; the 2-hop closure, 6,041, is over the budget) | no baseline; see below |

The mode and its reason are written to the report: `coverage.prefilter` in `findings.json`, and a line
under "What this audit does not do" in `REPORT.md`.

**Findings lost: 0** where a baseline exists (dwn-sdk-js, vaultwarden). Hyperframes and airflow never
finish unpatched, so there I diffed against the lucifer prototype runs from `dev/2.2.2-pqc-prefilter`:
- **hyperframes:** identical to the prototype's candidates-only run (18/18; no verdict or reach changes).
  Against its 2-hop closure run, the only difference is the 2 `rejected` `local:verify` lookalikes
  explained there (local functions named `verify`, not public-key findings).
- **airflow:** identical to the prototype's candidates-only run (136/136, no verdict changes). One reach
  status differs: `airflow-core/src/airflow/api_fastapi/auth/tokens.py:498` `pyjwt.encode` is `called`
  on lucifer and `entry-point` here.

Airflow's 722 s on this Mac is over the sweep's 10-minute budget. The same configuration took 355 s on
lucifer, and 3e (Python, ty in process) accounts for 622 s of it. Hyperframes and the two baseline repos
are well inside the budget.

## Node host

`pnpm --filter codemod test` with `CODEMOD_BINARY` and `CODEMOD_NODE_ADDON` set to the release build of
`3ef619cc1`: 145 tests, 145 passed, 0 skipped (both hosts).

## Review fixes after `3ef619cc1`

See the commit on top of `3ef619cc1`. Selection mode now searches exactly the step's final selection
(`include`, `exclude` and `containing` applied), with each file's text as the step starts. The same
`step_provider` builds it for both hosts. A dry run's other pending edits are still given to the provider
so that resolving into them matches a real run, but they are never searched. Neither are files a lookup
indexed on the way, so answers no longer depend on the order of lookups. Selected `.md`/`.mdx` files are
searched for their imports.

New tests:
- `containing` on both hosts (npm suite).
- An earlier edit outside the selection, in a dry run and a real run, on both hosts (Rust engine suite
  and npm Node host).
- A file the provider was told about, or indexed by an earlier lookup, but outside the selection is not searched.

Checks with the fixes: fmt, clippy `-D warnings`, and 1,179 passed / 0 failed on the six touched
crates. `pnpm --filter codemod test` on the rebuilt release binary and addon: 148 tests, 148 passed,
0 skipped.

### Rerun with the fixes (`pf2`)

The same patch and setup, on a release build that includes the fixes:

| repo | wall | peak RSS | findings | vs `pf` (`3ef619cc1`) | vs base |
|---|---|---|---|---|---|
| decentralized-identity/dwn-sdk-js | 10 s | 0.35 GiB | 33 | identical | 0 lost, 0 gained |
| dani-garcia/vaultwarden | 54 s | 0.50 GiB | 147 | identical | 0 lost, 0 gained |
| heygen-com/hyperframes | 188 s | 1.29 GiB | 18 | identical | no baseline (killed at 6 GiB) |
| apache/airflow | 562 s | 3.97 GiB | 136 | identical | no baseline (900 s cap) |

"Identical" means the same findings with no verdict or reach changes. Every run stayed under 6 GiB.
Wall times on the Mac vary between runs (vaultwarden was 27 s in `pf` and 54 s here, with the same
work); peaks are stable.
