# Checks that make the result trustworthy

Use the measuring bar in steps 1, 2, 8 and 9. Use the other sections when reviewing a change and freezing a head. Examples here are invented.

## One measuring bar

**Bar v2.** One pinned input gets one frozen manifest and one local harness. Use the same versions, data, commands, order, timeouts and comparison rules for every column and reviewer. Don't average across apps or compare fractions from different lists. If two lists exist, run all columns again on the common one.

### Build the list once

The coordinator prepares it from the original when comparing runs. Otherwise the first recorder does this and saves the result. Keep a row for each selection, with its reason. Mark absent features not applicable with evidence. A present feature lacking data or credentials is blocked, not absent.

1. Inventory pages, layouts, route handlers and methods, guards, redirects, rewrites, locales, public and generated assets from source config and the original build. Sort relative paths and concrete URLs by UTF-8 byte order. Use the first valid value in the fixed seed or source-generated path list for each dynamic part. If absent, record the blocked template. Use the first missing `v2-missing-N` segment starting at 1. Save concrete requests, not instructions to pick later.
2. Include GET `/`, each page template, each distinct handler and supported method with safe local input, one missing URL at root and per layout, an unlisted dynamic value and a page that reports a miss itself. Include one static and one generated asset per extension, each redirect and rewrite rule, a form submit and read-back per mutation family. Include each configured locale on the first data page. Take the first matching URL for any “one” choice. Add each declared representation with its own Accept header.
3. For every distinct middleware, proxy or layout guard include the first matching page and handler, one excluded path, and a missing child. Test signed out, normally signed in, wrong role, permitted role and expired local session where relevant. Include slash and no-slash forms of the first ordinary, redirected and protected paths, with the same fixed query. Check first response and each local redirect hop separately; stop at ten hops, a loop or an outside target. Never contact that target. Freeze the source hop list; report extra hops as differences.
4. Browser list: home, first ordinary and data page, root miss, authored miss, first page and missing child per layout, all selected guard states, sign-in and sign-out, each selected form with read-back, and one internal link navigation and return per layout. Include reload after sign-in. Freeze selectors, actions, ready markers and expected local state from source. Include the app's own end-to-end flows as commands, not extra scored rows.
5. Record method, path with exact query, request headers, body, role/seed, step and repetition. Default to GET, empty body, `Accept: text/html` for documents, `*/*` otherwise, `Accept-Language: en`, no conditional cache headers. Pin any overrides. Deduplicate identical inputs only before freezing, keeping distinct steps and repetitions. Assign IDs and save the ordered list, version and digest. Join by ID **and** inputs, never position. New discoveries go in a supplemental list replayed across columns, not into the original denominator.

### Local harness

Use one saved recipe from clean copy through install, migrate where applicable, capture, compare and cleanup. Record exact tool and browser versions, root layout, lock digest, commands and switches, build mode, public environment, locale, time zone, seed, ports, network rules and service substitutes. Match CI and deployment where possible. Pin time and random data with supported test settings if possible on both sides. No changes to app logic.

Use separate resettable databases, service records, rate-limit state and cookie jars. Restore the same snapshot before each independent case or multi-step flow; preserve state *within* a flow. Verify ordinary local login by an identity and role marker, not status alone. Capture effects at the local sink or database. Test protocols with their real clients. If the environment blocks a command, try the original under the same restriction. Keep the stock command and adapted diagnostic result distinct.

Use production for the main HTTP and browser tables. Keep dev and isolated deployment results separate. Wait for a responding process and known ready page, not a log line. Default limits: 120 seconds for server readiness, 30 seconds per request or browser step. Use one pinned Chromium build, 1280×800, locale en-US, UTC, fresh context and listeners per repetition. Run each browser flow **three times**, with a reset between repetitions. Wait for DOM content, the saved rendered marker and interactive state, then observe for two more seconds. Don't submit before the UI works. A missing marker or timeout is a failed observation, not permission to choose a new marker. Record partial results and errors.

### Compare these fields

Save unfiltered local evidence securely. Redact sensitive values in shared records **after** comparison. Exact means exact on the fields below, not the entire network exchange.

| Row | Required comparison |
|---|---|
| HTTP, no automatic redirect following | Status; headers below; full response body bytes after transport decoding, including redirect and error bodies. Compare a digest of the full bytes if large. Record requested mutation effects and read-back separately by step. |
| Headers | Location, Refresh, Allow, Content-Type including parameters, Content-Language, Content-Disposition, Cache-Control, Vary, ETag, Last-Modified, Expires, all Set-Cookie lines including every attribute, WWW-Authenticate, CSP and CSP-Report-Only (full Content-Security-Policy names), Strict-Transport-Security, X-Frame-Options, X-Content-Type-Options, Referrer-Policy, Permissions-Policy, Cross-Origin-Opener/Embedder/Resource-Policy, all Access-Control-* and all app-configured headers. Compare names case-insensitively, values as ordered lists; absent differs from empty. Exclude automatic transport headers, Date and server branding unless app-configured. |
| Browser, each step and repetition | Document status, final URL including query and fragment, title, full visible body innerText in order, recorded control values and action outcomes, ordered console errors and uncaught page errors including hydration messages, failed requests (URL and reason), and attempted outside hosts with multiplicity, including blocked calls. For client-only steps retain the current document status. Compare both directions. |

Whenever a change concerns styling, metadata, session timing, accessibility or a similar detail, add direct assertions in the supplemental record. Compare initial server output, first client render and settled UI when timing matters. A matching title doesn't prove head tags, a matching body doesn't prove animation, and a successful response doesn't prove delivery.

### Score without hiding losses

Keep the exact score. For a second score apply **only** the following, in order, to both sides. Name each rule and count rows touched and newly matching at that stage, including zeros. Keep row IDs and per-field diffs. These are normalized observations, not proof of equivalence.

1. **Local origin:** replace only the host and port of the manifest's own absolute loopback origin in URL fields with one token. Keep scheme differences, path, query, fragment and relative versus absolute form. Never substitute in a policy, arbitrary text or an outside URL.
2. **JSON form:** for JSON MIME with valid, unique object keys, ignore insignificant whitespace and object key order only. Preserve array order, types and values. Leave malformed or ambiguous bodies as bytes.
3. **HTML document projection:** for HTML bodies compare parsed title, ordered meta and link elements with all attributes, ordered body text excluding script, style, template and noscript contents, and ordered anchor hrefs, image sources and form actions. Preserve duplicates. Report this as a projection, not HTML or visual identity. Keep byte mismatches visible.
4. **Text spacing:** fold runs of ASCII whitespace and trim ends in projected ordinary body text and browser innerText only; preserve preformatted and editable text. If those spans can't be identified, leave the text exact. Never reorder words.

No other masking. In particular don't erase clock values, identifiers, cookie policy, cache directives, Vary, a missing tag, host, error, redirect body or changed status. Diagnose unstable fields with repeat source captures; mark them unstable, not matching. Keep decoded JSON and HTML differences available for inspection.

Report one table per mode with columns **original | unchanged raw | public alone | public plus app's part**. Identify the app, codemod and output SHAs, and pin the app's follow-up, codebase model and saved inputs. Score public output before the follow-up and the combined output after it. Neither score includes hand edits. If no follow-up is needed, report both and say why they match. Show:

- Refusal reasons or completion, changed paths, routes, raw flag occurrences, grouped issues, dropped options, skipped lifecycle steps, type and lint errors and warnings, build and boot.
- HTTP: status only, status + headers, status + body, all fields exact, all fields normalized. Show the component counts exact and normalized. Browser: status + URL + title + text, all fields exact, all fields normalized, error-bearing and outside-contact loads. Show both distinct flows and repeated observations. One scored browser row is one step in one repetition. A matching flow needs every step to match on all repeats. A match can still reproduce a source error; report error-free flows separately.
- For each score, matches / frozen rows, differences, blocked, missing and timed out. Missing is never a match. If a whole column cannot run, show “not measured” with cause and row count, not zero differences or a patched number. Report original faults even if matched. No cross-mode totals.
- App commands as defined: types after required generation, lint before and after build, tests (including suites that failed to load), coverage thresholds **and covered files**, format, dev render, end-to-end, production and isolated deployment. Check working tree after generation and build. Compare genuinely changed files, not the sum of repeated formatter passes. Keep filtered lint as a diagnostic only. A successful local boot is not a successful image build or startup.

**Known difference = row ID + mode/state + field + exact source value → exact target value + reason + evidence + approval state.** Compare all remaining fields normally. A different mismatch fails; unexpected agreement prompts removal of the stale entry. Neither known nor accepted means matching. Invented example: a single cache value change on one GET cannot cover a later 500, even on that same URL. Keep source parity separate from any deliberate safer target assertion.

## Safeguard checks

Use evidence at the boundary the change affects. These are invented checks, not claims about a particular framework.

| If the gain is… | Try to disprove it |
|---|---|
| A new fallback renders | In a synthetic with a role-gated layout, verify the same guard runs before every document, loader and new handler renders, including a missing child. Test both allowed and denied outcomes. A proxy check isn't a layout check. |
| Lint or coverage improves | Compare rules, paths, ignore semantics, directives and thresholds. Seed an authored violation that must still fail. Inspect generated files with inline disables ignored as a diagnostic. No file-wide suppressions. Keep formatter edits opt-in, scoped and counted; rerun types, lint and tests afterwards. |
| Types pass | Compile both valid and deliberately invalid uses against stock and emitted declarations with the same compiler. A string fallback that admits invalid routes is lost checking, even with a warning. |
| A deployment file changes | Follow artifacts through copy, working directory, hooks, entrypoint and startup. Boot with only shipped files. Include a script needing the old folder. Keep a startup warning if only the copy was proved. |
| A wrapper or dependency looks familiar | Resolve from each importer. Verify actual owner, export, implementation and supported mode. Try a renamed entry, local shadow, changed implementation with the same version, and two parents resolving different copies. Don't trust a name or manifest alone. |
| Source parity increases | Compare access, session, cookie browser behaviour, origin and CSRF checks, cache isolation, rate limits, headers, server/client boundaries and outside contacts with **both** source and base. Preserve the stronger policy. Block if unproved. |

### Warning ledger

Read final CLI diagnostics, not progress events or grouped report totals. Keep raw records. Use relative file, exact line (missing is its own value), and full unchanged reason. Assign occurrence numbers within identical tuples. Match the minimum multiplicity on each side. Record unchanged, removed and added IDs; base = unchanged + removed; head = unchanged + added. A move or rewording is a removal and addition with a cross-link, not a fix. If base refused, flags are unavailable, not an empty successful scan. Record new output in full and test changed warning logic on comparable synthetics.

For every removed occurrence link the output site, old risk, commit, replacement warning or proof, and executable neighbour. For additions explain trigger and remaining action. Check surviving warnings still cover the same paths. Reconcile separately with categorized findings, unknowns, drops, skips and lifecycle results. Test two concerns in one file, only one repaired. No skip based on “file was written”. A partial proof narrows the warning; unknown cases keep it or refuse. Missing proof blocks clearance.

## Final check record

Export or check out the frozen SHA cleanly. Verify pin, clean state, tool versions, package links and lockfile installation. No inherited node_modules, generated output, local dependency patches or stale type declarations. Use one reproducible dependency setup across all pieces. Keep base and candidate isolated.

Reconcile the suite list against manifests, CI, standalone commands and conditional switches at head. Run every piece including strict generated types, ordinary generated tests, embed freshness, layers, export inventory, standalone **and collected** generated lint/format, built, dev, browser and package checks. Preserve collection across split pieces. A standalone sample doesn't cover output collected from all fixtures. Never run a prohibited external action; name any omitted check.

For each command save SHA, setup, file/test IDs, environment switches, exit, elapsed time, log and pass/fail/skip counts. Reconcile distinct test IDs against expected membership. Don't sum overlaps or count cancelled pieces. Retry only known transient tool failures up to twice, last serially; keep every log. Name missing prerequisites, skipped opt-ins, timeouts, failures and retries. Compare failures to the same base check. A pre-existing failure is not a new regression and not a green suite. Report incomplete coverage as unverified. A completed failing check stays failed.
