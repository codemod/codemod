# serde (0233d41) — 8/10 on 81d2c95

Workspace of 5 crates; serde/src/core is a symlink to serde_core/src and serde re-exports serde_core through a `crate_root!` macro_rules; serde_derive_internals/src is a symlink to serde_derive/src/internals. WALL 49 s (rust-analyzer load ~14 s, entry 26 s).

| q | api | target | result | verdict |
|---|---|---|---|---|
| q1 | callers | ser.rs:13 expand_derive_serialize | lib.rs:116 derive_serialize | ✓ |
| q2 | callees | expand_derive_serialize | 14, all real (Ctxt::new, check x2, from_ast, precondition, Parameters::new, serialize_body, wrap_in_const, ...) | ✓ |
| q3 | refs | ctxt.rs:31 error_spanned_by | 72 = rg 72; no duplicates through the symlinked crate | ✓ |
| q4 | def | test_value.rs:4 IntoDeserializer (via `serde::de`) | serde_core/src/de/mod.rs:2316 trait | ✓ |
| q5 | entry | value.rs:465 StrDeserializer::new | export serde_core::de::value::StrDeserializer::new | ✓ (no `serde::` label: of 706 entries none is labelled serde::, the macro_rules re-export isn't followed; gap) |
| q6 | entry | lib.rs:114 derive_serialize | export `serde_derive::derive_serialize` | ✗ R5: public name is the derive macro `Serialize` |
| q7 | uses | ctxt@16 | 17, 18, 20, 21 | ✓ |
| q8 | uses | body@26 | 40, 53 (`#body` inside quote!) | ✓ |
| q9 | callers | ser/mod.rs:720 Serializer::serialize_str (required method, no body) | 0 | ✗ R4. Impl callers are fine: private/ser.rs:165 gets 5 `via: type` edges (misses impls.rs:730 in macro_rules, R2) |
| q10 | sources | cont@20 | 17 (let-else) | ✓ |
