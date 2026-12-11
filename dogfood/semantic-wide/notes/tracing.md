# tracing (5015184) — 8/10 on 81d2c95

16-crate workspace, macro_rules-heavy (span!/info!), #[instrument] attribute macro. WALL 165 s (first rust-analyzer load ~60 s; entry 94 s, 1,675 entries).

| q | api | target | result | verdict |
|---|---|---|---|---|
| q1 | callers | dispatcher.rs:472 Dispatch::new | 50 = rg 50 | ✓ |
| q2 | callees | fmt/mod.rs:1200 try_init | 13, both cfg arms, closure via callback | ✓ |
| q3 | refs | span.rs:550 Span::current | 13; misses tracing-attributes/tests/follows_from.rs:12 `#[instrument(follows_from = [&Span::current()])]` | ✗ R3 (attribute macro args not expanded) |
| q4 | def | examples fmt-stderr.rs:8 with_default | tracing/src/subscriber.rs:20 | ✓ |
| q5 | entry | try_init | export tracing_subscriber::fmt::try_init | ✓ |
| q6 | entry | fmt-stderr main | main | ✓ |
| q7 | uses | builder@1201 | 1204 | ✓ under the workspace's unified features (env-filter on; the not(env-filter) arm is inactive). A fixture with the feature off gave the other arm, so cfg is honoured. |
| q8 | sources | subscriber@1236 | 1214 | ✓ same reason |
| q9 | callers | span.rs:1114 Span::in_scope | 81 real; rg's other hits are tracing-mock's ExpectedSpan::in_scope, test-log-support (not a workspace member) and same-line duplicates. Misses tracing/tests/span.rs:513 and :542 (`span.in_scope(|| {})` after `span.record("baz", &true)`; same shape at :574 with `true` is found) | ✗ cause not isolated, probably rust-analyzer typing `span` |
| q10 | callers | #[instrument] async fn transfer | main:116 | ✓ |
