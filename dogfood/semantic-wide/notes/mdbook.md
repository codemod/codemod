# mdBook @c14af2e (Rust) on fixes-3 5023488 — 8/10. WALL 27s, ENTRY 409 (main 7, export 81, test 294, trait-impl 27)
q1 callers parse_summary ✓ 6 (load.rs:15 and 5 tests)
q2 callees execute_build_process ✗ the `renderer.name()` / `renderer.render()` calls on `&dyn Renderer` fan out to 3 impls (HtmlHandlebars, CmdRenderer, MarkdownRenderer) and miss 2: TestRenderer, declared inside `MDBook::test_chapter` (R11: an impl inside a function body is left out of the fan-out; fixture rs-dyn-trait-callers q3), and Spy in tests/testsuite/renderer.rs (not reproduced: a tests/ impl is found in the fixture). The rest is right: preprocess_book, build_dir_for, RenderContext::new, the with_context closure
q3 callers Renderer::render ✓ 1 (mdbook.rs:207; the other `.render(` calls are handlebars)
q4 callers MDBook::build ✓ 11 (BookTest::build and BookBuilder::build calls are rightly left out)
q5 callers MDBook::load ✓ 14 (all)
q6 entry parse_summary ✓ mdbook_summary::parse_summary
q7 refs determine_renderers ✓ 6
q8 uses build_dir@194 ✓ 200
q9 callers human_readable_bytes ✓ clean.rs:109 (inside a Display impl)
q10 callers Preprocessor::run ✗ 2 found (remove-emphasis and guide-helper), 2 missed: mdbook.rs:183 `preprocessor.run(...)` in `for preprocessor in self.preprocessors.values()` (IndexMap<String, Box<dyn Preprocessor>>), and examples/nop-preprocessor.rs:52 `pre.run(...)` with `pre: &dyn Preprocessor`. In that example even `def` of the imported `Preprocessor` (line 7/36) is empty. R10, repro only in mdBook: fixtures with the same shapes (IndexMap 2 values of Box<dyn>, an example using a dev-dependency through `workspace = true`, `[[example]] test = true`) all work
