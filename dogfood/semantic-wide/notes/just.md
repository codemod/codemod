# just c03e634 (62s; entry 2166 incl 2060 test)
q1 callers run ✓ main.rs:23 + 2 tests | q2 callees main ✓ | q3 refs env_var ✓ only function.rs:88 (rest are .just strings) | q4 def run ✓ run.rs:5
q5 entry main ✓ main | q6 entry just::run ✓ export | q7 reach JUST_COMPLETE ✓ | q8 sources config ✓ Config::from_arguments | q10 callers env ✓ 2
q9 callers env_var = 0. Only use is fn-as-value `"env_var" => ValueUnary(env_var)` (src/function.rs:88). GAP low: Rust fn passed as value into tuple-variant ctor not reported as callback edge (TS reports via:callback).
