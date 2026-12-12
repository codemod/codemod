## Reruns of waves 3 to 9 on the fixes-4 tip (24b7326)

Same specs and targets, run on **24b7326** (head of `dev/2.2.2-semantic-fixes-4`, 7 commits past 171cd09) and, for
Rust, on 171cd09 again with today's cargo cache, so both builds see the same downloaded crates. Rust was run twice per
build: with the cargo cache (how waves 6 to 9 were scored) and "as cloned" with an empty `CARGO_HOME` (how waves 3 to
5 were scored, and the "before `cargo fetch`" numbers in later waves). Every answer that changed was graded by hand.
Logs in `logs-r24b7326/`, `logs-r24b7326-offline/`, `logs-r171cd09-now/` (+ `-now-regex`), `logs-r171cd09-offline/`.

**No answer got worse. 19 more right across waves 3 to 9 (413 → 432 of 510).**

| Wave | Answers | 171cd09 | 24b7326 | What changed |
|---|---|---|---|---|
| 3 | 80 | 73 | 73 | |
| 4 | 70 | 57 | 58 | werkzeug q6 `adapter.match()` def (P15) |
| 5 | 80 | 56 | 70 | vscode-languageserver-node 4 → 10 (T16); pluggy q4, q10 and itsdangerous q4 (P16); itertools as cloned 6 → 10 (R14); rustls as cloned 4 → 5 (R15) |
| 6 | 80 | 75 | 77 | attrs q10 (P16), black q10 (P15). As cloned: crossbeam 4 → 7 (wave 6 said 5; q4 also missed the tests/subcrates.rs call, now counted), nom 7 → 10, regex 9 → 10 |
| 7 | 60 | 53 | 53 | |
| 8 | 60 | 55 | 55 | |
| 9 | 60 | 44 | 46 | arrow q10, loguru q10 (P16). As cloned: chrono 8 → 9, once_cell 6 → 9 |
| 10 | 60 | 49 | 50 | tqdm q10 (P16); Rust part not rerun on 171cd09 |

With the cargo cache, every Rust answer is the same on both builds. The Rust gains are all in the "as cloned" runs.

### The four repos asked about

| Repo | 171cd09 | 24b7326 | Still wrong |
|---|---|---|---|
| vscode-languageserver-node | 4 | **10** | nothing |
| itertools (as cloned) | 6 | **10** | nothing; same as after `cargo fetch` |
| rustls | 4 as cloned, 7 with fuzz deps fetched | 5 as cloned, 7 fetched | q1, q2, q4, q9: calls inside `fuzz_target!(...)` (R16). As cloned also q7, q10 (below) |
| hyper | 5 | 5 | q1, q2, q4, q5, q6 (R13). No commit in 171cd09..24b7326 touches non-default features |

### Fixed findings (fixtures now right on 24b7326, wrong on 171cd09)

- **P15, P16** `py-self-attr-def` and `py-self-method-def`: def of `self.helper()`, `h.helper()` with `h: E | None`,
  `self.url_map.bind()`, `adapter.match()`. `py-self-alias-def` q1 (`a = self; a.helper()`) too; q3 (`self.__class__()`,
  P23) still fails.
- **T15** `ts-main-reexport`, `-local`, `-star`: entry points through a package `types` barrel.
- **T16** `ts-project-refs-refs`: def and callers across tsconfig project references.
- **R14** `rs-cfg-default-offline`: default features kept as cloned.

### New finding

- **R18 medium. As cloned, an optional path dependency turned on through a feature (`"sub/std"`) is dropped.**
  crossbeam as cloned still misses `crossbeam::epoch::pin()` in tests/subcrates.rs (q3 def empty, q4 and q9 one call
  short). The root crate has `std = ["crossbeam-epoch/std", ...]` and `crossbeam-epoch = { path = ..., optional = true }`.
  Fixture `rs-offline-optional-dep`:

  ```toml
  [features]
  default = ["std"]
  std = ["sub/std"]          # this also turns on the optional `sub`
  [dependencies]
  sub = { path = "sub", default-features = false, optional = true }
  itoa = "=1.0.15"           # any crate that isn't downloaded forces the offline fallback
  ```

  ```rust
  // src/lib.rs
  #[cfg(feature = "std")]
  pub use sub as s;
  // tests/t.rs
  root::s::pin();   // as cloned: def empty, not a caller. With itoa downloaded: right. Same on 171cd09.
  ```

- rustls as cloned q7 and q10 (`ClientConfig::builder(...)` and `config.connect(...)` in fuzz/fuzzers/client.rs) stay
  empty, though the fuzz crate depends on `rustls = { path = "../rustls", default-features = false, features = ["std"] }`
  and `builder` is `#[cfg(feature = "std")]`. Two fixtures with that shape (`rs-offline-path-features`,
  `rs-offline-path-features-depfeat`) are right on 24b7326 (wrong on 171cd09), so this isn't reduced yet.

- **M1 medium. regex needs about 11 GB of memory.** Peak RSS of the `codemod workflow run` process on regex (7-crate
  workspace, deps fetched), sampled every 0.5s: 11,271 MB on 24b7326, 11,334 MB on 171cd09. On a 4 vCPU / 15 GB machine,
  running regex next to one other Rust repo got the codemod process killed for lack of memory (exit 137). Not
  reduced; repro: `codemod workflow run` with the regex spec on `rust-lang/regex` fde4946.
