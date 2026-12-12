# rustls 96b105b (5023488) 4/10, WALL 51s, ENTRY 1429 (463 export, 286 trait-impl, 666 test, 14 main). Nested workspace: the root workspace excludes fuzz/, which has its own [workspace] and depends on ../rustls and ../rustls-fuzzing-provider by path.
q5 def `deframer.deframe(...)` ✓ deframer/mod.rs:59; q6 callees fuzz_deframer ✓ deframe, processed (Deframer::default is derived; to_vec/is_err/len are std); q8 uses deframer ✓ 17, 23
q1 callers fuzz_deframer WRONG (R15): 2 calls in the unit test at :405/:407, misses fuzz/fuzzers/deframer.rs:8.
q2 callers fuzz_message WRONG (R15): 0, expected fuzz/fuzzers/message.rs:8.
q3 def `fuzz_deframer` in the `use` line of fuzz/fuzzers/deframer.rs:6 WRONG (R15): empty, expected deframer/mod.rs:14 through `internal::fuzzing`.
q4 callers server_verifier WRONG (R15): ci-bench and the smoke test are right, misses fuzz/fuzzers/client.rs:15.
q7 def `ClientConfig::builder` in fuzz/fuzzers/client.rs:13 WRONG (R15): empty.
q9 callers fuzz_fragmenter WRONG (R15): 0, expected fuzz/fuzzers/fragment.rs:8.
q10 def `.connect(hostname)` in fuzz/fuzzers/client.rs:21 WRONG (R15): empty.
The fuzz calls also sit inside libfuzzer's `fuzz_target!` macro, but the fixture rs-nested-workspace has no macro and fails the same way, and q3 is a plain `use`.
