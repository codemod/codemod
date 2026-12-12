# glob (057cef2) on 24b7326: 9/10
Same offline with an empty CARGO_HOME.
q1 callers fill_todo ✓ 4 (one recursive). q2 callers Pattern::matches_with ✓ 31 = rg, including the ones inside `assert!` in `#[cfg(test)]`. q3 callers chars_eq ✓ 2. q4 def `Pattern::new` ✓ :612. q5 callees matches_from ✓ (self-recursion ×2, in_char_specifiers ×2, chars_eq). q6 refs PathWrapper ✓ 18 (with `Self`). q7 callers of the `#[cfg(not(windows))]` nested `check_windows_verbatim` ✓ :230. q8 sources of the shadowing `let scope = PathWrapper::from_path(scope)` ✓ the call. q10 callers in_char_specifiers ✓ 2.
q9 callers glob ✗ R13: 8 (lib tests + tests/glob-std.rs:57), misses lib.rs:1198 `assert!(glob(...)...)` inside a `#[cfg(windows)] fn win()` in a test.
ENTRY 43 (13 exports, 11 trait impls, 19 tests, glob-std main) ✓.
