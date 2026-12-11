# tokio (8c208b1) on 81d2c95 — 5/10

| q | api | answer | verdict |
|---|---|---|---|
| q1 | callers tokio::spawn (task/spawn.rs:174) | "no enclosing function" | ✗ R9: `spawn` is defined inside `cfg_rt! { ... }` (a macro_rules invocation), so no fn node exists |
| q2 | entry tokio::spawn | "no enclosing function" | ✗ R9 (same) |
| q3 | refs JoinHandle::abort | 17 | ✓ rg extras are AbortHandle/AbortOnDropHandle::abort or cfg-off files |
| q4 | def `bind` in examples/echo-tcp.rs:45 | net/tcp/listener.rs:102 | ✓ |
| q5 | entry `#[tokio::main] async fn main` (echo-tcp) | kind main "echo_tcp main" | ✓ |
| q6 | callees Runtime::block_on | block_on_inner ×2 | ✗ R9: misses SpawnMeta::new_unnamed (defined inside cfg_rt! in util/trace.rs:35) |
| q7 | uses fut_size@343 | 345, 347 | ✓ |
| q8 | sources future@378 | param 352 | ✓ (cfg tokio_unstable off, so the boxed branch is inactive) |
| q9 | callers Builder::new_multi_thread | 114 vs rg 127 | ✗ R2: misses tests/rt_handle_block_on.rs:19,33,65,79 and rt_common.rs:31, all inside `macro_rules! rt_test`/`multi_threaded_rt_test` bodies; other rg hits are cfg(loom) or a quote! string (fine) |
| q10 | callers tokio::time::sleep | 191 vs rg 258 | ✗ R2: misses rt_common.rs (19) and rt_handle_block_on.rs:401,466,475,490 inside the same macro_rules bodies; most other rg hits are std::thread::sleep (correctly excluded) |

Timing: callers 92–100 s each (q9, q10), entry 93 s, callees 30 s. Each step reloads rust-analyzer; tokio full-workspace callers are the slowest single queries seen (PF4).
OOM note: run concurrently with another rust-analyzer run on a 15 GiB box, tokio was killed (EXIT 137); run alone.

R9 repro: targets/fx/rs-fn-in-macro-call — `wrap! { pub fn inside() -> u32 { helper() } }` → callers(inside) "no enclosing function", callees(outside) 0 (should be inside), callers(helper) 0 (should be inside), entry omits inside. refs(inside) works (src/lib.rs:16).
