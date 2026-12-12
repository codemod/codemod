# camino 86ed283 (rust, 4.2k lines) — 10/10 on 24b7326

| q | api | query | answer | verdict |
|---|---|---|---|---|
| q1 | callers | `Utf8Path::as_str` (796) | 616, 1796, 1802, 3314, 3321, serde_impls 70, 114, examples serde.rs:57 | right (follows `Deref` from `Utf8PathBuf` and `Cow<Utf8Path>`) |
| q2 | callers | `Utf8Component::as_str` (2124) | 2037, 2044 (closure params from the components iterator), 2161, 2168, 2182 | right |
| q3 | callers | `Utf8PrefixComponent::as_str` (2350) | 2372 | right |
| q4 | callers | `Utf8Component::new` (2101) | 1903, 1916 | right (kept apart from `Utf8Path::new` and `Utf8DirEntry::new`) |
| q5 | callers | `Utf8Path::assume_utf8_mut` | 308, 604 | right |
| q6 | def | `new` in `Utf8Component::new(component)` at 1903 | 2101 | right |
| q7 | callers | free `str_assume_utf8` (3724) | all 14 | right |
| q8 | sources | `server` at 2334 | 2332 `let server = unsafe { str_assume_utf8(server) }` | right (not the match binding at 2331) |
| q9 | uses | `server` match binding (2331) | 2332 RHS | right |
| q10 | callees | `Utf8Path::new` | `assume_utf8` + 22 `as_ref` impls for `s.as_ref()` | right by convention (generic `impl AsRef<str>` over-approximation) |

ENTRY: 195 (87 exports, 97 trait impls, 3 example mains, 8 tests).


171cd09 gives 7 callers for q1: it misses examples serde.rs:57. 24b7326 finds it, so this is a fixes-4 gain. Everything else is the same on both.
