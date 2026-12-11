# thiserror @aa7e816 (Rust, proc-macro crate + runtime crate) on fixes-3 5023488 — 8/10 + 1 gap. WALL 18s, ENTRY 80
q1 entry derive_error ✗ R5 again: labelled `thiserror_impl::derive_error` (export); it is the `#[proc_macro_derive(Error)]` users reach as `thiserror::Error`
q2 callers expand::derive ✓ lib.rs:42
q3 callees try_expand ✓ Input::from_syn, validate, impl_struct, impl_enum
q4 callers type_is_option ✓ 11 (all, most inside closures)
q5 callers take_int ✓ fmt.rs:57
q6 refs free fn from_field ✓ prop.rs:8, 55 (the other hits are the method and locals of that name)
q7 callers parse_token_expr ✓ 4, including its 3 recursive calls
q8 def `attr::get` ✓ attr.rs:69
q9 uses int_len@274 ✓ 277 (`+=`), 281
q10 callers AsDynError::as_dyn_error GAP: 0. Every call is in code that `#[derive(Error)]` generates (the `quote!` in expand.rs), and derives aren't expanded (R3 family); no source line calls it
