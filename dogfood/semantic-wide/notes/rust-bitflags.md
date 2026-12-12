# bitflags (Rust) 8384f6f — 8/10 on 24b7326 (same offline, same on 171cd09), 22 s
- q1 callers parser::to_writer: examples fmt 20, 26, macro_free 52, parser 89 (cfg serde), 146, tests 15, 157 ✓
  (internal.rs:74 is inside a macro_rules! body, R2, not counted)
- q2 callers parser::from_str: 19 = examples 2, serde.rs:56, parser 159, 15 test calls inside assert! ✓
- q3 callers invalid_named_flag: 130, 214 (both inside closures) ✓
- q4 callees from_str ✗ R21 (new): `<B::Bits>::parse_hex(flag)` at :122 is missing. ParseHex is implemented only
  inside a macro, so no concrete impl is visible, and callees drops the call. callers of ParseHex::parse_hex does list it.
- q5 sources parsed_flag@133 → :120 ✓
- q6 refs trait Flags: 113 ✗ R13: misses the 6 refs in src/external/serde.rs and arbitrary.rs (features off).
  The rest of the rg gap is `struct Flags` in examples and doc tests, strings, macro_rules bodies and trybuild files.
- q7 def to_writer at examples/fmt.rs:20 → parser.rs:42 ✓
- q8 callers to_writer_strict: tests 52, 329 ✓ (first pick, defined_flags, was inside a doc comment; my mistake)
- q9 uses iter@56: 57, 67 ✓
- q10 callers empty_flag: 115, 205 ✓
