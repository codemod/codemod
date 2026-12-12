# byteorder (Rust) @ 26fab70: 10/10 on 666ca9d44 (after `cargo fetch`), 28s

| q | api | target | answer | verdict |
|---|---|---|---|---|
| q1 | callers | extend_sign src/lib.rs:88 | 632 | right |
| q2 | callers | pack_size 112 | 1966, 2146 (inside `assert!`) | right |
| q3 | def | `Self::read_uint` at 632 (trait default method) | the trait method 300 | right |
| q4 | callers | extend_sign128 94 | 655 | right |
| q5 | def | `read_slice!` at 1994 | the macro 1875 | right |
| q6 | callees | ReadBytesExt::read_i16 io.rs:139 | `T::read_i16` (lib.rs:498); `read_exact` is std | right |
| q7 | callees | ByteOrder::read_int 631 | both `read_uint` impls (BigEndian 1927, LittleEndian 2109) and extend_sign | right |
| q8 | def | `T::read_i16` io.rs:142 | lib.rs:498 | right |
| q9 | callers | unextend_sign 100 | 856 | right |
| q10 | sources | buf at io.rs:142 | 140 | right |

Entry points 129 (trait methods, trait impls, 2 tests). Right.
