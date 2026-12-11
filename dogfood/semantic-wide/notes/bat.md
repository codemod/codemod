# bat (51f0085) — crashes as cloned; 8/10 with one file moved aside (81d2c95)

Single crate (lib + bin), build script generates syntax mappings into OUT_DIR.

As cloned, every query fails: rust-analyzer panics "Unable to fetch file text for vfs::FileId(735)" in RaWorkspace::load_conditional_views, and all four files report `[uninitialized]`. Cause: tests/snapshots/sample.modified.rs is not valid UTF-8 (test data, not part of any crate). Same on fixes-2 (03a137a). Fixture rs-non-utf8-file. **R7, high.**

With that file moved out of the tree (WALL 62 s):

| q | api | target | result | verdict |
|---|---|---|---|---|
| q1 | callers | main.rs:315 run_controller | run:474, run:494 | ✓ |
| q2 | callees | run_controller | 6, all real | ✓ |
| q3 | callers | builtin.rs:156 build_matcher_fixed | 0; every call is in code the build script writes to OUT_DIR and `include!`s | ✗ documented (build scripts not run) |
| q4 | def | main.rs:323 Controller::new | controller.rs:30 | ✓ |
| q5 | entry | Controller::run | export bat::controller::Controller::run | ✓ |
| q6 | entry | bin main | main "bat main" | ✓ |
| q7 | uses | assets@321 | 322, 323 | ✓ |
| q8 | sources | output_type_opt@91 | 55 only; misses `output_type_opt = Some(...)` at 79 (inside `if`) | ✗ R8 = P2 in Rust (fixture rs-sources-if-assign) |
| q9 | refs | PrettyPrinter::print | 5 examples = rg | ✓ |
| q10 | callers | run_with_error_handler | run:44 | ✓ |
