# toml (toml-rs/toml bb7cf00, workspace crates/*) on 24b7326

Score: 9/10 after cargo fetch; 5/10 offline (R14: without deps, deref/serde paths drop).
Wall: 77.9s fetched, 30.2s offline.

| q | api | target | result |
|---|---|---|---|
| q1 | callers | toml_edit Table::insert (table.rs:429) | ✓ 12, incl. DocumentMut deref calls; toml::Table/indexmap inserts correctly excluded. Offline 2 |
| q2 | callers | Item::as_table (item.rs:89) | ✓ 10, incl. `filter_map(Item::as_table)`; DocumentMut::as_table calls correctly excluded. Offline 7 |
| q3 | callers | toml::from_str (de/mod.rs:72) | ✓ 138; calls inside `equivalent!` macro body reported at each macro call site; serde_json/toml_edit/toml_old from_str and FromStr impls excluded. Offline 133 |
| q4 | def | | ✓ item.rs:431 |
| q5 | def (line 187) | | ✓ table.rs:259 via closure param under FnMut bound |
| q6 | | | ✓ |
| q7 | sources | last_position (encode.rs:190) | ✗ R8: `last_position = pos` inside `if let` in a closure (line 188) missed |
| q8 | | | ✓ |
| q9 | callers | InlineTable::get (inline_table.rs:337) | ✓ 2 (index.rs:120, edit.rs:1334). Offline 1 |
| q10 | def | | ✓ ser/mod.rs:65 |
