# Property tests for commitEdits and commitChanges with tear

Branch `dev/2.3-tear-engine-tests`, off `dev/2.2.1` (01a954b3).

**In short:** `commitEdits` held up under every rule. `commitChanges` in a
parallel `forEachFile` has two engine bugs:

1. With `concurrency`, the order callbacks finish in can change the text that
   gets written.
2. A change is checked for clashes against only one other change, so of two
   callbacks that make the same change, one can fail while the other succeeds.

**Verdict on tear:** keep `tear-pbt`. It found both bugs in under a minute,
shrank each one to two or three callbacks, and every failure replays from a
token. Leave out `tear-host` for now (reasons under [tear](#tear-is-it-worth-keeping)).

---

## What is on the branch

| File | What it is |
| --- | --- |
| `crates/codemod-sandbox/tests/tear_commit_edits.rs` | 4 rules for `commitEdits` (target 1) |
| `crates/workflow/tests/tear_for_each_file.rs` | 5 rules for parallel `forEachFile` + `commitChanges` (target 2) |
| `crates/codemod-sandbox/Cargo.toml`, `crates/workflow/Cargo.toml` | `tear-pbt` as a dev-dependency, pinned to one commit |
| `Cargo.lock` | the pin, plus a serde bump that tear needs (see [concerns](#integration-concerns)) |
| `.gitignore` | `.tear-failures/`, where tear saves failing cases locally |

### How to run them

```bash
# The default run, as in CI: a few seconds for target 1, about 12 s for target 2.
cargo test -p codemod-sandbox --test tear_commit_edits
cargo test -p codemod-workflow --test tear_for_each_file

# Nightly: more cases and no time limit.
PBT_PROFILE=nightly PBT_MAX_RUNS=5000 cargo test -p codemod-sandbox --test tear_commit_edits
PBT_PROFILE=nightly PBT_MAX_RUNS=5000 cargo test -p codemod-workflow --test tear_for_each_file

# The two rules that fail because of the bugs below are marked #[ignore]
# so the normal run stays green. Run them with:
cargo test -p codemod-workflow --test tear_for_each_file -- --ignored

# Replay one exact failure (the token comes from the failure message):
PBT_REPLAY=tpbt1_... cargo test -p codemod-workflow --test tear_for_each_file <test name> -- --ignored

# See how the generated cases are spread (counts per label):
PBT_STATS=1 cargo test -p codemod-sandbox --test tear_commit_edits -- --nocapture
```

When a rule fails, tear prints the smallest case it found, the reason, and a
line like `Replay natively: PBT_REPLAY=tpbt1_… cargo test <name>`.

### How to read a test

A property test is a rule plus a generator of random cases. tear makes a few
hundred cases, checks the rule on each, and when one breaks it shrinks the
case to the smallest that still breaks. This is one rule from target 1:

```rust
#[test]
fn strict_mode_throws_exactly_when_two_edits_overlap() {
    property(case(false), |cx, case| {              // for each random case…
        label(cx, &case);                            // (count it, for PBT_STATS)
        let result = case.commit(&case.edits, "error");   // commitEdits, strict
        prop_assert_eq!(                              // …the rule:
            result.is_err(),                          //   it threw
            any_overlap(&case.edits),                 //   exactly when two edits overlap
            "commitEdits gave {:?}", result
        );
    })
    .runs(RUNS)
    .check();
}
```

`case(false)` builds a random case: a short text, a node in it, and up to 6
edits. `any_overlap` is the test's own small model of what "overlap" means.
In JavaScript terms the case is roughly:

```js
const doc = "ab é\n";                         // random text
const node = root;                            // or a node inside it
const edits = [node.replace("x"), …];         // random replace / insert / remove
expect(() => node.commitEdits(edits)).toThrow() === anyOverlap(edits);
```

---

## What is covered

### Target 1: `commitEdits` (`tear_commit_edits.rs`)

Random text (letters, spaces, newlines, `é`, emoji), a node (the whole root
half the time), and up to 6 edits: replace, insert before, insert after,
remove, the same edit made again, and an edit outside the node.

| Rule | Result |
| --- | --- |
| Strict mode throws exactly when two edits really overlap | holds |
| Edits that don't overlap give the same text in any order (both modes) | holds |
| `overlaps: "first-wins"` gives what 2.1.2 gave | holds |
| When strict mode succeeds, first-wins gives the same text | holds |

"Really overlap" in the model: two replacements share a byte, an insertion
is strictly inside a replacement, or an insertion made after a replacement
starts where it starts. The same edit made twice counts once, and two
insertions never overlap.

The 2.1.2 reference model is a copy of `splice_edits` from tag
`codemod-cli@2.1.2`, `crates/codemod-sandbox/src/ast_grep/sg_node.rs`,
lines 1376-1406 (stable sort by start, then drop an edit that starts before
the last kept one ends).

Each rule ran 300 cases by default and 20,000 once by hand, with no
failures. About a quarter of the cases have overlapping edits and a third
use a node inside the root. To check the tests can fail, I broke the engine
on purpose (made "the same replace twice" an error in strict mode). Two rules
failed at once, and tear shrank it to text `"a"` with the edit
`(0, 1, "")` made twice. I put the engine back.

### Target 2: parallel `forEachFile` with `commitChanges` (`tear_for_each_file.rs`)

Each case is a plan for 2 to 4 callbacks (one per file `src/c0.js` …). Each
callback makes one or two `commitChanges()` calls with edits to two shared
files (`lib/l0.js`, `lib/l1.js`), `createFile`, `moveFile` and `deleteFile`,
and sometimes throws after a commit. Before each commit a callback awaits a
generated number of times, which sets the order commits happen in. The model
is a map from path to text: the test reads every file of the target after
the run.

| Rule | Result |
| --- | --- |
| Without `concurrency`, the final tree and the failures are the same for every finish order | holds |
| With `concurrency`, the same | **fails: bug 1** |
| All or nothing: running only the callbacks that succeeded gives the same tree, and none of them fails | holds |
| A real clash fails both callbacks | **fails: bug 2** |
| A callback in no clash doesn't fail | holds |

"Real clash" in the model, between two callbacks: replacements in one file
share a byte; an insertion is strictly inside a replacement; one deletes a
file the other edits or moves; one file is moved to two places; two files
are moved to one path; a file is created with two different texts; a file
is created where another is moved.

The three rules that hold ran 100 cases by default and 1,000 with the
nightly profile, with no failures. About half the cases have a clash and a
quarter have a callback that throws.

How finish order is controlled: without `concurrency`, every file runs on
its own worker thread, so the threads decide the order and tear can't. The
engine merges by file order there, and the rule held. With `concurrency`, a
batch of callbacks runs in one sandbox, so the generated awaits decide the
order exactly, and tear can shrink and replay it.

### Target 3: workflow run state (resume, retries, approvals)

Not done. tear's clock lives in `tear-host`, which needs the separate `tear`
command-line tool (see below), and the two bugs above seemed worth your time
first. The target-2 setup (a plan in `params`, read the tree after) would
carry over to resume and retries if you want it next.

---

## Engine bugs

Both reproduce without tear, in a plain workflow. I checked each one with a
throwaway test (not committed) using the normal test harness.

### Bug 1: with `concurrency`, the order callbacks finish in changes the text written

**Where:** `crates/workflow/src/tasks/for_each_file.rs`, `attach_commits`
(line 368), and `crates/workflow/src/tasks/merge.rs`, the sort at line 240.

A batch's `commitChanges()` calls are stored together, in the order they
happened, as if one callback made them all. The merge then orders edits at
the same place by callback (file order), but inside that one shared group it
keeps the order the commits happened in. So two callbacks in a batch that
insert at the same place land in whichever order they finished. Without
`concurrency` the same two callbacks always land in file order.

**Minimal repro** (`concurrency: 2`, both callbacks insert an import before
`main();` in `lib/shared.js`; `src/a.js` sometimes waits a little):

```js
import { step, forEachFile, commitChanges } from "codemod/workflow";
import { parse } from "codemod/ast-grep";
import { files } from "codemod/files";
import { code, insertBefore } from "codemod/ast-edit";

export default async function main({ params }) {
  const delay = params.delay;
  await step(forEachFile({ include: "src/*.js", concurrency: 2 }, async (file) => {
    const shared = parse({ path: "lib/shared.js", text: files.read("lib/shared.js") }).root();
    const name = file.path.endsWith("a.js") ? "a" : "b";
    if (name === "a") for (let i = 0; i < delay; i++) await null;
    commitChanges([insertBefore(shared.find("main()"), code(`import "${name}";\n`))]);
  }));
}
```

Files: `src/a.js`, `src/b.js`, and `lib/shared.js` = `main();\n`.

| Run | `lib/shared.js` afterwards |
| --- | --- |
| no `concurrency`, any delay | `import "a";` then `import "b";` |
| `concurrency: 2`, delay 0 | `import "a";` then `import "b";` |
| `concurrency: 2`, delay 3 | `import "b";` then `import "a";` |

**Expected:** the same text whatever order the callbacks finish in (file
order, as without `concurrency`). **Actual:** the order of the imports
depends on timing. Any callback that awaits (network, a slow lookup) can
flip it, so two runs on the same repo can write different files.

**tear's case** (shrunk; one more effect shows here: "the same edit from two
callbacks lands once" also depends on order, because the merge only drops a
repeat when it sits right after its twin):

```
lib/l0.js = "x"
callback 0: insert "q" at 1
callback 1: insert "qq" at 1, then insert "q" at 1   (one commit)
callback 0 commits first  -> "xqqqq"
callback 1 commits first  -> "xqqq"
```

Replay (on this branch):

```
PBT_REPLAY=tpbt1_VFBCVAEA0114qiw8g7ZPAAEAAAUAAAIAAAEAAAUAAAIAAAEAAQIAAAUAAAEAAAIAAQgAAQgAAQMAAAIAAAIAAAIAAAEAAAEAAQIAAAUAAAEAAAIAAQgAAQgAAgMAAAIAAQIAAQUAAAEAAAIAAQgAAAgAAAMAAAIAAAIAAAIAAAEAAAIAAAEAAAEAAAQAAAEAAAQAAAEAAAEAAAQAAAEAAAQAAAEAAAEAAAQAAAEAAAQAAAEAAAEAAAQAAAEAAAQAAAEAAAEAAQQAAAEAAAQAAAEAAAEAAAQAAAEAAAQAAAEAAAEAAAQAAAEAAAQAAAEAAAEAAAQAAAEAAAQARQAATwQATwQAJwEAAwIAAgMBAQEDAwIDAgMEAQEGIQIGDAQHCwEHCQIHCAQIBwQIBgMIAgMJAQMQAgMRAQISFAQTEwETEQITCAQUBwQUBgMUAgMVAQIbCAQcBwQcBgMcAgMdAQMkAgMlAQEnFAInBQEoBAIoAgIqAgIsBQEtBAItAgIvAgIxBQEyBAIyAgI0AgI2BQE3BAI3AgI5AgE7FAI7BQE8BAI8AgI-AgJABQFBBAJBAgJDAgJFBQFGBAJGAgJIAgJKBQFLBAJLAgJNArJZLzc cargo test -p codemod-workflow --test tear_for_each_file with_concurrency_the_final_tree_is_the_same_for_every_finish_order -- --ignored
```

**A possible fix:** keep each callback's commits tagged with its file even
inside a batch (the batch can still pass or fail as one), and sort by that
file's position, so the merge sees the same order with or without
`concurrency`.

### Bug 2: a change is checked for clashes against only one other change

**Where:** `crates/workflow/src/tasks/merge.rs`: edits are compared with the
last edit kept (lines 258-261); deletes with the first callback that deletes
the file (line 207); moves and creates with the first callback that moves or
creates it (lines 192 and 217).

So when callback A clashes with callback B, A and B fail. A third callback C
that clashes with B, but not with A, is never compared with B, and goes
through. Worse, C can make exactly the same change as A, and A fails while C
succeeds: the result then depends on which file comes first, not on what the
callbacks did.

**Minimal repro, edits** (three callbacks, `lib/shared.js` = `x;\ny;\n`):

```js
// in a forEachFile callback over src/c0.js, src/c1.js, src/c2.js
const shared = parse({ path: "lib/shared.js", text: files.read("lib/shared.js") }).root();
const node = shared.find("x;");
if (file.path.endsWith("c1.js")) commitChanges([node.replace("q;")]);
else commitChanges([node.replace("")]);   // c0 and c2 do the same thing
```

**Expected:** c1 clashes with c0 and with c2, so all three fail and the file
is unchanged. **Actual:** c0 and c1 fail; c2 succeeds and `lib/shared.js`
becomes `\ny;\n`. c0 and c2 made the same edit and got different outcomes.

**Minimal repro, delete** (same files):

```js
if (file.path.endsWith("c2.js")) commitChanges([shared.find("x;").replace("q;")]);
else commitChanges([deleteFile("lib/shared.js")]);   // c0 and c1 both delete it
```

**Expected:** c2 clashes with c0 and with c1, so all three fail and the file
stays. **Actual:** c0 and c2 fail; c1 succeeds and the file is deleted.

tear's shrunk case is the delete one (`lib/l0.js` = `"x"`; callbacks 0 and 1
delete it, callback 2 inserts `"q"` at 0). Replay:

```
PBT_REPLAY=tpbt1_VFBCVAEAT_w9TfrhGhE_AAEAAAUAAAIAAAEAAAUAAAIAAAEAAQIABAUAAAEAAAIAAAgAAAgAAAMAAAIAAAIAAAIAAAEAAAEAAQIABAUAAAEAAAIAAAgAAAgAAAMAAAIAAAIAAAIAAAEAAQIAAQIAAAUAAAEAAAIAAAgAAAgAAQMAAAIAAAIAAAIAAAEAAAIAAAEAAAEAAAQAAAEAAAQAAAEAAAEAAAQAAAEAAAQAAAEAAAEAAAQAAAEAAAQAAAEAAAEAAAQAAAEAAAQAOQAAPwQAPwQAKwEAAwIAAgMBAQEDAwIDAgMEAQEGJQIGDAQHCwEHCQIHCAQIBwQIBgMIAgMJAQMQAgMRAQISDAQTCwETCQITCAQUBwQUBgMUAgMVAQMcAgMdAQIeDAQfCwEfCQIfCAQgBwQgBgMgAgMhAQMoAgMpAQErFAIrBQEsBAIsAgIuAgIwBQExBAIxAgIzAgI1BQE2BAI2AgI4AgI6BQE7BAI7AgI9Aov43fY cargo test -p codemod-workflow --test tear_for_each_file a_real_clash_fails_both_callbacks -- --ignored
```

With deletes, moves and creates turned off in the generator, tear also found
the edits version above, and a chain: c0 removes byte 0, c1 inserts at byte
1, c2 removes bytes 0-2. c0 and c2 fail, and c1 is kept although its
insertion is inside c2's removal.

**How bad:** the written files are never broken; every change that lands
fits with the others. The harm is that a callback's success depends on file
order rather than on what it did, and the failure messages name only one of
the callbacks it clashed with. If you decide the current behavior is fine,
the test needs only its rule changed. **A possible fix:** find clashes
between every pair of callbacks first (each against every other edit or file
change in the file, not only the last kept one), fail all of them, then
merge what's left.

### Smaller: a misleading message

When an edit covers the whole file (from byte 0 to the end), a clash with it
says `the whole file is written (file.write) and also edited`, even when no
callback called `file.write`. The second repro above shows it:
`lib/shared.js: the whole file is written (file.write) and also edited`.
Line 263 of `merge.rs`.

### Not bugs (things that looked odd but are by design)

- Without `concurrency`, an insertion at the start of another callback's
  replacement is not a clash (the insertion lands in front). Inside one
  `commitEdits`, an insertion made after a replacement at the same start is
  an overlap. The tests follow both.
- With `concurrency`, one failed callback fails its whole batch. That is the
  documented `BATCH_COMMIT` behavior, so the "fails both" and "fails
  neither" rules run without `concurrency`.

---

## tear: is it worth keeping?

**Yes, `tear-pbt`.** What it gave here:

- Both bugs came out within the default 100 cases, in about a minute.
- Shrinking turned 4-callback plans with mixed creates, moves and edits into
  2 or 3 callbacks and one file, which is what made the bugs easy to see.
- Every failure prints a replay token, and the tokens replay exactly.
- `PBT_STATS=1` shows how cases are spread, which caught a weak generator
  early.
- It runs under plain `cargo test`, with no extra tool.

**Not `tear-host`, for now.** It needs the separate `tear` command-line tool
to drive the test over a wire (`tear test --host`); its docs say there is no
in-process path. Its scheduler also needs points in our code where it can
pause, and the engine has none. For target 2, putting the finish order into
the generated plan (the awaits) gave tear control without it. It would be
the tool for target 3 (its clock) once someone is ready to add the CLI to CI.

### Integration concerns

- **Pinned to a git commit.** tear has no release on crates.io yet, so it is
  `git = "https://github.com/anomalyco/tear", rev = "0ec1fd44…"`. Fine for a
  dev-dependency: `cargo publish` drops dev-dependencies that have no
  version, so publishing these crates still works. MIT license.
- **Cargo.lock changes for everyone.** tear needs newer serde, so the lock
  moves `serde` 1.0.228 → 1.0.230 and `serde_json` 1.0.145 → 1.0.157 for the
  whole workspace, release builds included, and adds `zmij`. Patch versions
  only. The sandbox's unit tests (154) and `tests/commit.rs` pass after the
  bump; I didn't run the whole workflow suite (each test binary is 1.6 GB
  and the machine ran out of disk).
- **serde_json features.** tear turns on `preserve_order`,
  `float_roundtrip` and `unbounded_depth`. All three are already on in a
  normal workspace build (from other crates), so test builds and release
  builds still see the same serde_json.
- **CI.** `ci.yml` runs on `main` and pull requests, not on this branch.
  `--locked` builds are fine (the lock is up to date). The Windows workflow
  runs `cargo test --locked -p codemod-workflow`, which will now fetch and
  build tear on Windows; I haven't tried tear on Windows. There is no
  `deny.toml`, so `cargo deny` has nothing to say yet; if you add one, allow
  the `anomalyco/tear` git source.
- **Rust version.** The workspace says `rust-version = "1.76"`; the toolchain
  is 1.97.1. tear uses edition 2021 and built fine on 1.97.1. Only test
  builds need it.
- **Speed.** Target 1: about 0.05 s per rule. Target 2: about 12 s for the
  file by default (each case runs real workflows), about 100 s at 1,000
  cases. The default tear profile stops a rule after 30 s, so the nightly
  command uses `PBT_PROFILE=nightly`.
