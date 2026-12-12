# rust-url (Rust workspace) ca8e7ca — 8/10 on 24b7326 (same offline, same on 171cd09), 27-29 s
- q1 callers Host::parse: parser 1028, quirks 64, 72, tests/unit 569, 1483 ✓ (url/fuzz is outside the workspace)
- q2 callers Host::parse_cow: host 82, lib 2047, 3021, parser 1022, 1047 ✓
- q3 callers percent_decode (percent_encoding crate): 11 = rg, across 3 crates ✓
- q4 callers utf8_percent_encode: 11 = rg minus doc comments ✓
- q5 callees parse_cow: parse_ipv6addr, percent_decode, idna::domain_to_ascii_from_cow, ends_in_a_number, parse_ipv4addr ✓
- q6 sources r@333 ✗ R8: gives `let mut r = 10` (:310) only; misses `r = 16` (:313) and `r = 8` (:316)
- q7 sources ipv4@368 ✗ R8: gives :357 only; misses `ipv4 += ...` in the loop (:366)
- q8 def set_host at tests/unit.rs:86 → lib.rs:2020 ✓ (not quirks::set_host)
- q9 callers parse_ipv4number: 300, 351 ✓
- q10 callers Url::set_host: 11 test calls ✓ (quirks::set_host kept apart)
R8 is wider than `if`: fixture rs-sources-kinds shows straight-line `x = 2`, `y += a` and a loop `z += n` are all dropped.
