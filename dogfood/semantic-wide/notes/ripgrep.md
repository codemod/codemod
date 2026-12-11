# ripgrep @3e85c6c (Rust) on fixes-3 5023488 — 10/10. WALL 53s, ENTRY 1129 (main 4, export 462, test 526, bench 37, trait-impl 100)
q1 callers free fn search_path (core/search.rs:414) ✓ 381, 383 (the other `search_path(` hits are the SearchWorker and Searcher methods)
q2 callees run ✓ 14: special, search, search_parallel, files, files_parallel, types, generate, args.mode/matches_possible/threads ×2/quiet, messages::errored ×2
q3 entry main ✓ `rg main`
q4 callers SearcherBuilder::build ✓ 126; every `SearcherBuilder::new()` chain that ends in `.build()`, plus `builder.build()` in hiargs.rs:769 and testutil.rs:695/712. The two `new()` without a build (Default impl, testutil:520 field) are rightly left out
q5 callers BinaryDetection::quit ✓ 8 (all)
q6 def `grep::searcher::SearcherBuilder::new` (full path) ✓ searcher/mod.rs:313
q7 refs print_stats ✓ 152, 237
q8 uses matched@171 ✓ 182 (`&matched`, captured by the closure) and 240 (after the walk)
q9 callers eprint_nothing_searched ✓ 148, 232
q10 callers Sink::matched (trait decl) ✓ 3: core.rs:523 and the `&mut S` / `Box<S>` forwarding impls (glue.rs:308 is Core::matched; the printer hits are ColorSpecs::matched)
