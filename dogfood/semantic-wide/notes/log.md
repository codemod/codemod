# log (rust-lang/log 38d4dd4), fixes-4 tip 24b7326: 6/10, same as cloned and after `cargo fetch`

log has `default = []`. The whole `kv` module and most macro tests sit behind `kv`/`kv_*` features, so this is
mostly a closer look at R13.

| q | api | query | result |
|---|---|---|---|
| q1 | callers | Level::from_usize (lib.rs:542) | ✓ 5 of 5, kept apart from LevelFilter's |
| q2 | callers | LevelFilter::from_usize (lib.rs:692) | ✓ 5 of 5 |
| q3 | callers | MaybeStaticStr::get (lib.rs:795) | ✓ 13 of 13, including the 6 in kv/key.rs |
| q4 | callers | Key::from_str (kv/key.rs:45) | ✗ **R13**. 5 of 16: every call inside `assert_eq!`/`assert!` in the kv tests is missed (key.rs:174, 179, 192 ×2; source.rs:425 … 513). Plain calls in the same files are found. |
| q5 | callees | `__private_api::log` (86) | ✓ log_impl and `kvs.into_kvs()` (both impls of the generic) |
| q6 | def | into_kvs in `kvs.into_kvs()` (101) | ✓ the trait method (17), right for a generic `K: KVs` |
| q7 | callers | set_logger (lib.rs:1511) | ✗ **R20 new**. 0; the only caller is test_max_level_features/main.rs:8, a separate package in the repo that depends on `log` by `path = ".."` |
| q8 | refs | MaybeStaticStr (lib.rs:788) | ✗ **R13**. 19, all in lib.rs; misses the 6 uses in kv/key.rs (`use crate::MaybeStaticStr`, the field type, `MaybeStaticStr::Borrowed(…)`, match arms) |
| q9 | def | `Record::builder()` (lib.rs:1928) | ✓ lib.rs:905 |
| q10 | callers | max_level (lib.rs:1429) | ✗ **R13**. 84 macro call sites in tests (reported at `all_log_macros!` and `log!` uses, as for toml), but the 25 in `#[cfg(feature = "kv")]` test fns are missed |

ENTRY 101 (export 52, trait-impl 16, test 33).

**R13, narrowed.** In code behind a feature that is off, the tool still finds plain calls and method calls, but
misses (a) calls inside macro arguments and (b) references to a type. Fixtures, all one `src/m.rs` behind
`#[cfg(feature = "x")] pub mod m;` with `x` off:

- `rs-call-in-assert-feature`: callers of `K::mk` finds `K::mk(1).0` but not `assert_eq!(1, K::mk(2).0)`.
  Controls `rs-call-in-assert` and `rs-call-in-assert-fromstr` (no feature gate) find every call, macros included.
- `rs-type-refs-feature-off`: refs of `enum S` misses `use crate::S;`, `s: S` and `S::A(n)` in m.rs
  (2 refs, all in lib.rs), while callers of `S::get` still finds `k.s.get()` in m.rs.
  Control `rs-type-refs-feature-on` (no gate) finds all 5.

**R20 new, low.** A package in a subfolder that is not a workspace member and has no `[workspace]` of its own
(Cargo treats it as its own root) is not loaded, so its calls into the main crate are missing. Fixture
`rs-nested-package`: `tool/Cargo.toml` with `[dependencies.rootlib] path = ".."`, `tool/main.rs` calls
`rootlib::parse("hello")`. callers of `parse` lists only the in-crate call, and `def` from tool/main.rs is empty.
Same on 171cd09.
