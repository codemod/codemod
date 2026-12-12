# rust-base64 (Rust) @ 0695a61: 9/10 on 666ca9d44, deps fetched; same on 24b7326

| q | api | target | answer | verdict |
|---|---|---|---|---|
| q1 | callers | encode_with_padding encode.rs:68 | engine/mod.rs:158, 249, encode.rs:420 | right |
| q2 | callers | add_padding encode.rs:136 | 8 | right (rg 8) |
| q3 | callees | encode_with_padding | add_padding + every impl of internal_encode, config, padding, encode_padding | right (generic `E: Engine`) |
| q4 | def | encode_with_padding at engine/mod.rs:158 | encode.rs:68 | right |
| q5 | def | encoded_len at engine/mod.rs:153 | encode.rs:101 | right |
| q6 | sources | padding_bytes at encode.rs:89 | 78 | right |
| q7 | sources | len at chunked_encoder.rs:42 | 34 | WRONG, R8: misses `len += add_padding(...)` at 40 inside `if` |
| q8 | callers | nested fn inner in Engine::encode (engine/mod.rs:149) | 163 only | right (the other six `inner`s not mixed in) |
| q9 | callers | ChunkedEncoder::new 24 | 4 | right (rg 4) |
| q10 | callees | ChunkedEncoder::encode 28 | add_padding, write_encoded_bytes impls, engine trait impls | right |

Wall 66s on 666ca9d44, 70s on 24b7326.
