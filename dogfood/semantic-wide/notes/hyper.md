# hyper fca57ce (5023488) 5/10, WALL 31.5s, ENTRY 247 (default = [] features)
q3 callees Error::with ✓ 0 (only `cause.into()`, a std trait call); q7 entry upgrade::on ✓ `hyper::upgrade::on`; q8 callers upgrade::on ✓ 20/20 (tests and examples load); q9 uses io@155 ✓ 156; q10 callees downcast ✓ into_inner, __hyper_downcast, Rewind::new_buffered
Wrong, all R13 (code behind features that are off; hyper turns nothing on by default and gates client, server and proto through its own `cfg_feature!`/`cfg_proto!` macros):
q1 callers Error::new_canceled: 1 of 10 (only upgrade.rs:239; misses client/dispatch.rs:219, client/conn/http1.rs x2, http2.rs x2, proto/h1/dispatch.rs:756, proto/h2/client.rs x2).
q2 callers Error::new_incomplete: 1 of 6 (only body/chan.rs:257; misses proto/h1 conn.rs x2, dispatch.rs:578, io.rs:226).
q4 def new_channel at proto/h1/dispatch.rs:336: empty (expected body/incoming.rs:89).
q5 callers Incoming::new_channel: 8 of 9, misses proto/h1/dispatch.rs:336.
q6 refs Error::new_user: 1 of 8 (447). The other 7 sit in `#[cfg(feature)]` fns in the same file. `callers` on the fixture finds such calls, `refs` does not.
