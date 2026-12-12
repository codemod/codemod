# event-listener (Rust) @ 77004ac: 9/10 after `cargo fetch`, same on 171cd09 (8/10 before fetch and offline: q3 R14)

| q | api | target | answer | verdict |
|---|---|---|---|---|
| q1 | sources | n at intrusive.rs:386 | 348 only | WRONG, R8: misses `n -= self.notified` (355) and `n -= 1` (360) |
| q2 | callers | update_notified intrusive.rs:390 | 133, 153 | right (both cfg variants of with_inner) |
| q3 | callers | wait_with_parker lib.rs:1125 | 1112, 1118 | right after fetch; 0 before fetch / offline (R14) |
| q4 | callees | list Inner::notify intrusive.rs:347 | Internal::new x3, count/is_additional/next_tag over 6 impls each, wake | right (generic trait dispatch convention; Cell/NonNull std methods empty) |
| q5 | callers | try_total_listeners intrusive.rs:79 | lib.rs:194 + tests 522/526/530 | right |
| q6 | def | notify.next_tag at intrusive.rs:372 | notify.rs:31 (trait decl) | right |
| q7 | refs | is_additional intrusive.rs:349 | 351, 374 | right |
| q8 | callers | crate::Inner::notify intrusive.rs:225 | lib.rs:455, intrusive.rs:544 | right (Event::notify calls at 622/671/725 correctly not counted) |
| q9 | def | parker_and_task in `thread_local!` at lib.rs:1105 | 1097 | right |
| q10 | sources | notified at intrusive.rs:398 | 392 | right |

q3 before fetch: `InnerListener` is declared inside `pin_project_lite::pin_project! {}`. Without the
dependency's source on disk, every method of its impl loses callers and def, with no warning. A bisect
showed it is not the cfg attrs, Pin receivers, closures, generics or PinnedDrop (controls
fx/rs-pin-self, fx/rs-call-in-closure-arg, fx/rs-struct-in-macro, fx/rs-pin-project-struct all right).
Entry points also change 48 -> 50 after fetch. This is R14 (known).
Wall 46s after fetch (26s before).
