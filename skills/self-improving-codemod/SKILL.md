---
name: self-improving-codemod
description: Migrate one app and improve its migration codemod. Use when a migration refuses, flags work, fails checks or changes behaviour, or when turning hand edits into tested changes to a model, the public codemod or an app-local codemod.
---

# Self-improving codemod

Work locally on one pinned app and the synthetics from its gaps. Measure the unchanged codemod. Prove each reusable gap with a failing invented test before fixing it. Don't change the input to bypass a refusal or delete a feature to make the result build. Keep the synthetic controls.

The **engine** is the CLI and its analysis and file APIs. A **library model** answers questions about a library and major version. A **shared model** answers questions independent of the library. The **codemod** (workflow) uses those facts to write the migration. A **refusal** writes nothing and explains why. A **flag** marks work left. Both should name the file, line and reason. **Raw** output has no hand edits.

Keep app code, facts, inputs and records out of the public codemod repo. No real app identifiers in its paths, fixtures, docs or commit messages, even for public apps. Copy only allowed paths. Use no real credentials.

## Who does what

The lead owns the record, gaps, layer decisions, merges, reruns and report. Give each helper a fresh context, exact inputs and limits, disjoint files, a deadline and a deliverable. One integrator regenerates shared outputs. Merge one behaviour at a time.

| Job | Give the helper | Keep out |
|---|---|---|
| Baseline or final tests | Pinned copy and assigned pieces of the suite list | Other jobs and working trees |
| Original recorder, if useful | Input and the common measuring rules | Candidate results |
| Synthetic builder | Only a written generic description and fixture conventions | App, notes, raw output, proposed fix |
| Optional fixer | Failing synthetic, chosen layer, codemod source | App |
| Counterexample author | One-sentence rule, supported example and pinned environment | App, implementation, diff, fixer's reasoning |
| Report reviewer | Draft, revisions, ledgers, patch and evidence | Lead's reasoning |

Batch separate cases, not compound fixtures. The builder must never have seen the app. A different helper writes a counterexample for **each** fix before seeing it. Start both jobs early. If fresh contexts aren't available, use generic notes for isolated drafts and request independent work. Mark the missing separation; don't claim clean-room or independent verification.

## The loop

### 1. Record what the original does

Get only what you need: the pinned app, codemod source, tests, CI tool versions, local resources and a time cap. For [the public models repo](https://github.com/devagrawal09/codemod-models), use a partial clone without blobs and sparse checkout. Start with the workflow folder under `packages/`. Add only the model folders its manifest names under `packages/<library>/<major>/`. Read README, EXTENDING and GAPS where present. Put fixes in the repo that owns the codemod, or in your own repo for your own codemod. Get missing prerequisites or report the block.

List the full suite now: workflow, models and consumers, package types, default tests and opt-ins, standalone checks, built apps, browser, generated types, lint, format, inventory and packaging. Add consumers as ownership changes. Record commands, prerequisites, owner, time, revision and log. Split by file then test name without losing wrapper setup, collection or final checks. Supply required inputs.

Start the unchanged suite in a separate clean checkout while recording. Establish the affected baseline first. Record old failures by name and cause. Treat later failures as new until reproduced on base under the same conditions. If unclear, leave the change unverified.

Save reports after each result. Aim for step 1 by 15%, steps 2–3 by 25% and freeze by 60%. Freeze earlier to reserve the measured cost of a clean install, full suite and final app replays, plus the last 10% for audit and handover. Cut extra gaps and optional experiments, never frozen checks or safeguards. If no fix fits, leave a reproducer and report partial progress.

If the app has a codebase model, check that it's still right and use it to record the original. It can tell you anything you can't see from outside or would otherwise get wrong.

Use [the common measuring bar](references/lessons.md#one-measuring-bar) for every copy. Freeze one versioned request, browser and command list from the pinned source before seeing migration results. Reuse the run's supplied list. If absent, build it by the same rules and save it for all replays. Never trim it. Keep later probes separate.

Use the real framework, locked versions, real database engine with resettable local data, local service substitutes and normal sign-in. Verify a signed-in marker before trusting the recorder. Capture production, dev, app tests including end-to-end and coverage, and the actual deployment recipe with no source checkout mounted. Run as deep as possible. Record missing prerequisites, substitutions and faults of the original. Don't repair the judge.

### 2. Run unchanged and list gaps

Use a fresh copy at the app pin. **Install the app's dependencies before running or counting flags.** Use the released CLI, local workflow, default behaviour and identical setup on every replay. Save the complete result. Commit raw output immediately, before installs for the target, code generation, formatting, builds or edits. Keep that commit. Record generated follow-up files separately.

Distinguish setup failure, refusal (reasons, nothing written), interrupted or partial writes, and completed migration with or without flags. Check exit, final event and files. A written marker alone isn't success. On refusal or build failure you may use a disposable, labelled diagnostic copy to see further. Record its exact changes. Never credit it, use it as the original, or carry it into a replay.

Run the frozen list. Give every refusal, flag, skipped or dropped feature, unclear instruction, error and observed difference an ID. Include every later hand edit. Link repeated symptoms to one cause only when the fact, remedy and outcome agree. Keep every site. Record source vs target, file, line, message and evidence. Prioritize lost protections, silent wrong results and blockers, then user impact, reach and hand work saved. A flag is a gap, not a reason to skip one.

### 3. Choose the layer

For each gap, first ask: **Can the codemod see the cause in the app's files?** Rule out setup and source faults. Check tests, decisions and GAPS. Report conflicting evidence instead of silently reversing policy.

Route each fact and each change to output separately. One gap can need more than one owner. See [invented examples](references/triage-examples.md).

1. **Engine can't see a fact it should?** Reduce to a synthetic. Check what the CLI API resolves, not just what the codemod sees. A model failing to ask isn't an engine defect.
2. **Engine gives a wrong fact?** Compare the API with the real runtime or installed tree. For either engine gap, write a request with a minimal library-free reproducer, CLI pin and expected vs observed result. Don't hide it behind a local workaround.
3. **True without the library?** Put the language, resolution or file-format fact in a shared model. Check for an existing one.
4. **True of a library or framework?** Put facts about the source library in its major-version model. Check target and plugin facts separately. Fix or wire in an existing model, or create a minimal one. Refresh workspace links and test the installed package. Unknowns stay unknown.
5. **How this migration writes code?** Put what to write instead, and when to emit, flag or refuse, in the codemod. Don't put library defaults in the emitter. Keep and document behaviour stricter than the original. Report misplaced facts as layer debt: fact, file and line, owner, reason and next test.
6. **True only for this app?** Put a small follow-up codemod in the app's own repo. Run it after the public codemod. It may call the public codemod and its models; never the reverse. The public codemod must not depend on the app's codemod, model or private facts. Put needed facts in the app's codebase model. If there is none, create one with only the facts this gap needs. Add to the app's codemod or model only for gaps you actually hit. If a choice can't be read from the files, ask the person once. Save the answer as an app input, not a model fact.

### 4. Reproduce first

Give the builder only a written description: versions and relevant settings, construct in words, closest support, observed failure and smallest check. Separate guesses from observations. Never give them the app, app code, names, text, URLs, scripts or distinctive structure. Renaming a copy is still copying.

Use the smallest invented case that proves the behaviour. Preserve only essential build conditions. For each fix require a failing case **and a one-detail near miss that must not trigger it**. State whether each case must migrate, stay untouched, flag a specific site with instructions, or refuse for a specific reason with no writes. Exercise the unproved branch of every new boundary. Give each refusal its own input.

Run the original framework or installed library on the synthetic. Save its answers, versions, command and log before fixing. **Test every caller.** When adding or replacing a source library function, use its docs and code to list every kind of caller it allows. An invented list: page, layout, route handler, server action, middleware and after-response callback. Run the original in each. Require the same behaviour from the migration or write down the exact difference. If you can't establish the full list, report the limit as unverified. Use the real compiler for types and the browser for browser behaviour. Tables, mocks and target snapshots aren't source answers. You can set the diagnostic contract, not the source behaviour. Test model facts directly and engine facts against the engine. Use a real installed CLI tree for resolution or packaging.

Run the unchanged codemod. Require the same failure for the same reason; a setup error doesn't count. For an interaction introduced during the loop, use the offending revision and its parent too. If it won't reproduce, refine one fact at a time or revisit step 3. Keep the failed log.

### 5. Fix against the synthetic

Fix from the tests in the place chosen in step 3. Keep app-only tests and fixes in the app's repo. **Prefer the target's own API.** Before emitting a helper into the app, look for a target framework API. Use it unless a test shows it can't do the job. If you write your own, cite the test that forced it. Invented example: use the framework's current-request function rather than rebuilding per-request storage by hand. Never emit unsafe output or turn a working case into a refusal.

Search fixtures, tests and docs for the old behaviour. Re-derive changed expectations from the source. Keep the old check's purpose and inverse cases. Commit one behaviour with its controls and relevant README and GAPS updates. Regenerate derived files from their sources. Never delete, loosen or skip a control to pass.

### 6. Review safeguards and counterexamples

**What check, warning, type or guard got weaker?** Answer in writing for every change, including hand edits and changes to tests. Compare original, base and candidate. Show what still rejects a bad input. Use the [safeguard checks and warning ledger](references/lessons.md#safeguard-checks). No blanket lint disables, wider types, name-only trust or unchecked new paths. If the original is weaker, keep the safer behaviour, document the exact difference and keep both the source parity test and the safer control. Never silently copy or repair a fault.

Compare raw flags as **multisets of (file, line, full reason)**. Match duplicates one for one. Explain every removal and addition. Narrow a warning to the remaining risk; never drop the rule unless every site and shape it covered is proved. Scan edited files too. Keep an executable unproved neighbour.

Before app replay, run the independent helper's counterexample on source, base and candidate. Ask also for a supported variant, an interaction and a formerly warned or refused input. After the blind case is saved, the reviewer may inspect the diff. Keep measured cases as controls. Separate untested concerns. Fix or revert new regressions first. For inherited misses, fix, flag, refuse or keep an open failing comparison in GAPS and the report. Recheck changed rules, including late repairs, with a fresh counterexample. Never redefine a wrong answer as success.

### 7. Check the integrated change

**When combining attempts, lose nothing silently.** Before merging, list what each attempt does better than the base and than the others, on the app and on the synthetics. Mark each item kept or left out, with a reason for each omission. Check the list item by item on the merged version; total scores aren't enough. After each merge, repeat the failing-then-passing check, near miss and counterexample. Run affected model, workflow, consumer and generated-output checks. Explain unrelated changes. Still run the full final suite.

### 8. Replay on the app

Run on a fresh installed copy at the same pin. Commit public raw output before the app's follow-up. Check the exact site, warning ledger, types, lint, build, dev and affected behaviour. If the synthetic passes but the app fails, add the missing fact in step 4. Don't tune public fixes to the app. Record synthetic success separately from app closure.

Repeat while making progress and the reserve allows. Stop on a gap if progress stalls, a protection would weaken or you can't pin down the cause. Flag or refuse and write a request. Don't replace a safe flag with a broader refusal. Test new diagnostics; if none is proved, report what actually happens. Put model and workflow requests in GAPS with the missing fact or output, fixture, versions and next check. Keep app-only requests in the app's repo.

### 9. Freeze the head and finish the app

Freeze the exact codemod commit, including docs, generated files and message corrections. Pin the app's follow-up, codebase model and saved inputs too. Start the final suite alongside a fresh replay at the app pin.

Finish in one run: public codemod first, then the app's follow-up if needed, with no hand edits. Commit the public raw output before the follow-up. Run the full frozen list separately on a copy of that snapshot and on the combined output. Always report both scores against the original: **public alone** and **public plus the app's part**. Never credit the follow-up to the public codemod. If a refusal leaves no migrated output, report that score as not measured; don't manufacture one.

Hand edits are diagnostic only. Record each and route it to a fix or saved input in step 3. If any still need doing when time runs out, list them and call the run **partial**. Don't score a hand-edited tree.

### 10. Hand over at the single publication gate

**Clean install of the exact final commit, full suite, all pieces accounted for.** Use the [final check record](references/lessons.md#final-check-record). Any commit change invalidates the claim. List failures and every skipped, timed-out, cancelled or unrun part by name and reason. If time runs out, stop. Mark the head **unverified**, give the last tested revision and remaining commands. Never claim readiness from earlier, focused, patched-install or partial results.

Have a fresh reviewer check the claims against commits, controls, logs and patch. Inspect all additions, changed paths, generated text and commit bodies for app or trial material. Compare fixture structure too. Correct touched legacy references and report the rest without relying on them. Keep private values out of reports.

Recommend publishing only with complete passing final checks, verified final replay, no lost protections or unexplained regressions, and evidence for each claimed fix. List exact outstanding differences for a person to decide together with publication. Don't approve them yourself. No publishing in this procedure.

## Report

Keep one summary and link the records instead of copying tables. Use these headings:

- **Result:** pins, setup, list version and budget used. Side by side: original | unchanged raw | public alone | public plus app's part. Show both final scores separately, including any not measured. Give outcomes, counts, commands and gap totals by status. Mark the run partial if hand work remains.
- **Gaps and changes:** ID, evidence, priority, fact and owner, output, before/after outcome, commit, safeguards, helpers, controls and remaining work. Link the warning ledger. Count requests and changes by layer, including the app's part and layer debt.
- **Controls:** rule, kind, versions, source recording, last observed date, protection marker, red/green evidence, independent case and open misses. Count distinct fixtures and overlapping kinds separately. Link suite list, changed expectations and unexplained changes.
- **Hand work:** diagnostic edits by gap and where each landed, or exact work still needed. Separate generated and formatting churn. Never score a diagnostic copy.
- **Decision:** exact differences, original faults, model and engine requests, blocked checks, untested limits, final verification status and next action.

## Working defaults

- **Open:** Keep engine requests under the workflow's `docs/engine-bugs/`.
- **Open:** Prefer refusal or a flag over a wrong result.
- **Open:** Should an outside improver open a PR to the models repo or keep a copy? Keep it local unless authorized.
