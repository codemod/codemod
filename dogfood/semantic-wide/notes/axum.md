# axum 7b4c83c (90s; queries 28.8s, entry 42.3s, join 16.4s)
q1 callers Router::into_inner (routing/mod.rs:166) = 2 (mod.rs:221,349). WRONG: misses 11 calls inside macro_rules bodies map_inner!/tap_inner! (mod.rs:125,137) used by route/reset_fallback/with_state etc. Same family as anyhow macro_rules expansion.
q2 callees route ✓ | q3 refs Router::into_make_service ✓ 4 workspace calls (examples/ is outside workspace members) | q5 entry tower_serve::serve export ✓ | q6 into_inner null ✓ | q7 uses ✓ | q8 callers PathRouter::route ✓ 3 | q10 def local root ✓
q4 def `serve` at lib.rs:600 (`pub use self::serve::serve`, re-exports tower_serve::serve) -> tower-serve/src/serve.rs:108 location ✓ but kind=external for a workspace path crate (DX low).
q9 def `get` (tests/mod.rs:64) -> method_routing.rs:442 `top_level_handler_fn!(get, GET)` location ✓, kind=external for same-crate macro-generated fn (DX low).
JOIN WRONG high: spec from get($H) on $H -> function_item name $H, default `by` (docs: resolve when both resolve). 6586 edges from 160; sample 55 of 60 cross-file, e.g. extract/connect_info.rs:318 get(handler) -> ws.rs:1199, axum-extra/.../json_deserializer.rs:233 handler etc. Only connect_info.rs:309 is right. Default join in Rust falls back to text even though $H resolves.
PERF: first callers 26s, first def 7.5-9s (RA load inside query).
