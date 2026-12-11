# serde_json fb0e084 (39s; queries 17.5s, entry 21.8s)
q1 callers to_vec ✓ 2 incl ser.rs:2249 inside tri!() macro arg (W1 fix works) | q2 callees ✓ | q3 refs from_trait ✓ 3 | q4 def ✓ | q5 entry serde_json::ser::to_string export ✓ (also re-exported as serde_json::to_string; label picks module path, fine) | q6 null ✓ | q7 sources ✓ | q8 uses ✓ | q10 callers from_trait ✓ 3
q9 callers Deserializer::peek_error = 70 of 72 call sites. WRONG: misses de.rs:1495 (`$this.peek_error` in macro_rules check_recursion!) and de.rs:2311 (in macro_rules deserialize_numeric_key!). Same macro_rules-body family.
PERF: first callers 15.8s, entry 11s first.
