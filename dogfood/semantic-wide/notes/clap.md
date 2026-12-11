# clap (275db34) — 7/10

Cargo workspace, 7 crates, derive-heavy. WALL 68 s (queries 25.6 s, of which first rust-analyzer load ~22 s; entry 42 s).

| q | api | target | result | verdict |
|---|---|---|---|---|
| q1 | callers | command.rs:4346 _do_parse | try_get_matches_from_mut 886, 912 | ✓ |
| q2 | callees | _do_parse | 9 (_build_self, ArgMatcher::new, Parser::new, get_matches_with, is_set, use_stderr, get_used_global_args, propagate_globals, into_inner) | ✓ |
| q3 | refs | arg_matches.rs:118 get_one | 24; rg has ~510 non-comment uses. tests/builder/* (30 files, ~400 uses) never loaded | ✗ R3 |
| q4 | def | examples/git.rs:8 Command::new | command.rs:133 | ✓ |
| q5 | entry | Command::get_matches | export clap_builder::Command::get_matches | ✓ (no `clap::` label for the glob `pub use clap_builder::*`, noted) |
| q6 | entry | examples/git.rs main | main "git main" | ✓ |
| q7 | uses | matcher@4357 | 4361, 4370, 4372, 4374 | ✓ |
| q8 | sources | global_arg_vec@4372 | 4369 `Default::default()` | ✓ (no edge for the `&mut global_arg_vec` fill at 4370; gap) |
| q9 | callers | arg.rs:122 Arg::new | 270; misses 168 in clap_complete/clap_mangen tests/testsuite (automod) + 2 in arg! macro_rules body (R2) | ✗ R3, R2 |
| q10 | callers | derive.rs:31 Parser::parse | 1 (Box impl); 54 `Cli::parse()` on #[derive(Parser)] structs missing | ✗ R3 |

R3: proc macros are not expanded (documented in overview.mdx). Two consequences that the doc line doesn't spell out:
- whole modules declared by a proc macro (`automod::dir!("tests/builder")`) are never loaded, so every symbol in them is invisible;
- trait methods reached through a derive impl (`Cli::parse()`) have no callers.
On clap this is the dominant error source: 3 of 3 wrong answers.
