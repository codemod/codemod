# CLI performance benchmark

Run on an idle machine. Pass the native executables from the installed npm packages, not npm
launchers or debug builds. For example, on Apple Silicon:

```sh
export CI=1 DO_NOT_TRACK=1
root="${TMPDIR%/}/codemod-perf"
npm install --prefix "$root/v1" --no-audit --no-fund codemod@1.18.7
npm install --prefix "$root/v2" --no-audit --no-fund codemod@2.2.1
v1="$root/v1/node_modules/@codemod.com/cli-darwin-arm64/codemod"
v2="$root/v2/node_modules/@codemod.com/cli-darwin-arm64/codemod"

python3 scripts/perf/benchmark.py --reference "$v1" --candidate "$v2" \
  --workspace "$root" --files 2000 --output "$root/sanity.json"
python3 scripts/perf/benchmark.py --reference "$v1" --candidate "$v2" \
  --workspace "$root" --files all --max-ratio 1.2 --output "$root/full.json"
```

The script fetches a pinned shallow clone of Test262 into the scratch workspace. The corpus is all
54,095 `.js` files under `test/`; smaller runs use a deterministic path-hash sample. Test files
are parsed, not executed. JSSG rewrites `assert.sameValue` member expressions. The workflow runs
that same transform and then renames its output with a second AST pass. The two versions share
both transform implementations. Each trial starts from the same clean tracked files; the script
requires identical nonempty output for both versions.

Trials run serially with alternating order. Both standalone JSSG runs and the YAML workflow cap
their worker threads at four; the TS workflow uses the native worker pool with batches of four.
The script captures
wall time and peak RSS with `/usr/bin/time` (BSD `-l` on macOS or GNU on Linux) and reports the
median of five trials per binary and workload. Checkout, input restoration and output validation
are not timed. Logical bytes, allocated bytes and file count are measured in a fresh local v2 run
store after each trial.

CI checks a 5,000-file sample. Its stored reference is the last stable release, pinned as
`BASELINE_VERSION` in `.github/workflows/performance.yml`. CI measures both v2 binaries on the same runner using TS to
avoid comparing timings across machines; either median (wall or RSS) exceeding 1.25× fails the job.
Push to `main` on the same path filters only warms a shared release-build cache for PRs.
Update the reference explicitly when promoting a new baseline.
