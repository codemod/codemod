#!/usr/bin/env bash
# Checks which packages affected-packages.py selects for representative diffs.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
SCRIPT="$ROOT/.github/scripts/affected-packages.py"
failures=0

expect() {
  local want=$1
  shift
  local got
  got="$(python3 "$SCRIPT" --root "$ROOT" --files "$@" | paste -sd, -)"
  if [[ "$got" == "$want" ]]; then
    echo "ok   $* -> $want"
  else
    echo "FAIL $* -> expected $want, got $got"
    failures=$((failures + 1))
  fi
}

expect "codemod" crates/cli/src/main.rs
expect "codemod,codemod-mcp,codemod-node,codemod-workflow" crates/workflow/src/lib.rs
expect "codemod,codemod-grep-proxy" crates/grep-proxy/src/tools.rs
expect "codemod-node" crates/node/src/lib.rs
expect "ALL" Cargo.lock
expect "codemod" crates/cli/Cargo.toml
expect "" README.md
expect "ALL" crates/AGENTS.md

# Shared Rust CI configuration affects every package, even beside a crate change.
expect "ALL" crates/cli/src/main.rs .github/workflows/ci.yml
expect "ALL" crates/cli/src/main.rs .github/rust-test-profile.toml
expect "ALL" crates/cli/src/main.rs .github/actions/setup-rust/action.yml
expect "ALL" crates/cli/src/main.rs .github/scripts/cargo-affected.sh
expect "ALL" crates/cli/src/main.rs .github/scripts/skip-unaffected.sh
expect "codemod" crates/cli/src/main.rs .github/scripts/smoke-release.sh
expect "codemod" crates/cli/src/main.rs .github/scripts/affected-packages.test.sh
expect "" .github/scripts/cli-changelog.mjs

# Packages that read files outside their own directory.
expect "codemod,codemod-mcp,codemod-node,codemod-workflow" crates/cli/src/templates/shell/workflow.yaml
expect "codemod,codemod-agents,codemod-mcp,codemod-node,codemod-workflow" crates/cli/npm/types/modules/ai.d.ts
expect "codemod,codemod-mcp" docs/community/cli/reference.mdx
expect "codemod,codemod-agents,codemod-mcp,codemod-node,codemod-workflow" docs/community/workflows/reference.mdx
expect "codemod" skills/codemod/SKILL.md

tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT

# --base reads the changed files from git, in a workspace of independent crates.
repo="$tmpdir/repo"
mkdir -p "$repo"
git -C "$repo" init -q
git -C "$repo" config user.name test
git -C "$repo" config user.email test@example.com
printf '[workspace]\nmembers = ["a", "b", "c"]\nresolver = "2"\n' > "$repo/Cargo.toml"
for name in a b c; do
  mkdir -p "$repo/$name/src"
  printf '[package]\nname = "%s"\nversion = "0.0.0"\nedition = "2021"\n' "$name" > "$repo/$name/Cargo.toml"
  touch "$repo/$name/src/lib.rs"
done
echo "a fixture that moves between crates" > "$repo/a/fixture.txt"
git -C "$repo" add -A
git -C "$repo" -c commit.gpgsign=false commit -qm base
base_sha="$(git -C "$repo" rev-parse HEAD)"

expect_base() {
  local label=$1 want=$2 got
  git -C "$repo" add -A
  git -C "$repo" -c commit.gpgsign=false commit -qm "$label"
  got="$(python3 "$SCRIPT" --root "$repo" --base "$base_sha" | paste -sd, -)"
  if [[ "$got" == "$want" ]]; then
    echo "ok   $label -> $want"
  else
    echo "FAIL $label -> expected $want, got $got"
    failures=$((failures + 1))
  fi
  git -C "$repo" reset -q --hard "$base_sha"
}

mv "$repo/a/fixture.txt" "$repo/b/fixture.txt"
expect_base "file moved from a to b" "a,b"

echo changed > "$repo/a/src/naïve.txt"
echo "// changed" > "$repo/b/src/lib.rs"
expect_base "non-ASCII file name in a beside a change in b" "a,b"

# cargo-affected should pass clippy flags through and exclude packages a CLI
# change cannot reach.
cat > "$tmpdir/cargo" <<'EOF'
#!/usr/bin/env bash
if [[ "${1:-}" == "metadata" ]]; then
  exec "$REAL_CARGO" "$@"
fi
printf '%s\n' "$*"
EOF
chmod +x "$tmpdir/cargo"
REAL_CARGO="$(command -v cargo)"
export REAL_CARGO
got="$(
  PATH="$tmpdir:$PATH" \
  GITHUB_EVENT_NAME=pull_request \
  BASE_SHA=dummy \
  AFFECTED_FILES=$'crates/cli/src/main.rs' \
  bash "$ROOT/.github/scripts/cargo-affected.sh" clippy --tests --no-deps -- -D warnings
)"
case "$got" in
  *"clippy --tests --no-deps --workspace"*"--exclude language-rust"*"-D warnings"*)
    echo "ok   cargo-affected cli clippy excludes language-rust"
    ;;
  *)
    echo "FAIL cargo-affected cli clippy argv: $got"
    failures=$((failures + 1))
    ;;
esac

expect_test_run() {
  local label=$1 want=$2 files=$3 got
  shift 3
  got="$(
    env "$@" PATH="$tmpdir:$PATH" GITHUB_EVENT_NAME=pull_request BASE_SHA=dummy \
      AFFECTED_FILES="$files" bash "$ROOT/.github/scripts/cargo-affected.sh" test 2>/dev/null | tail -n 1
  )"
  if [[ "$got" == "$want" ]]; then
    echo "ok   $label"
  else
    echo "FAIL $label: expected '$want', got '$got'"
    failures=$((failures + 1))
  fi
}

expect_test_run "a change that reaches no package runs no tests" \
  "No Rust package is affected: skipping cargo test" README.md
# The selector fails here because cargo metadata does.
expect_test_run "a failed selection runs every test" "test" crates/cli/src/main.rs REAL_CARGO=false


# Affected tests run from a build of the whole workspace: excluding packages
# would change dependency features and rebuild cached crates.
affected_repo="$tmpdir/affected"
mkdir -p "$affected_repo/.github"
cp -R "$repo/." "$affected_repo"
cp -R "$ROOT/.github/scripts" "$affected_repo/.github/scripts"
for name in a b c; do
  printf '#[test]\nfn %s_runs() {}\n' "$name" > "$affected_repo/$name/src/lib.rs"
done
printf '/// ```\n/// assert!(true);\n/// ```\npub fn documented() {}\n' >> "$affected_repo/a/src/lib.rs"
printf '#[doc = "~~~\\nassert!(true);\\n~~~"]\npub fn attribute() {}\n' >> "$affected_repo/a/src/lib.rs"
# Fails when its executable is skipped but rustdoc is not.
printf '/// ```should_panic\n/// panic!();\n/// ```\npub fn panics() {}\n' >> "$affected_repo/c/src/lib.rs"
cargo generate-lockfile --offline --manifest-path "$affected_repo/Cargo.toml" 2>/dev/null

run_affected() {
  local files=$1
  shift
  (cd "$affected_repo" && env -u CARGO_TARGET_DIR GITHUB_EVENT_NAME=pull_request BASE_SHA=dummy \
    AFFECTED_FILES="$files" bash .github/scripts/cargo-affected.sh test "$@" 2>&1)
}
expect_output() {
  local label=$1 output=$2 want=$3 unwanted=$4
  if [[ "$output" == *"$want"* && "$output" != *"$unwanted"* ]]; then
    echo "ok   $label"
  else
    echo "FAIL $label: $output"
    failures=$((failures + 1))
  fi
}
got="$(run_affected b/src/lib.rs)"
expect_output "a change in b runs b's tests and not a's" "$got" "b_runs ... ok" "a_runs"
expect_output "a change in b runs no doctests of a" "$got" "b_runs ... ok" "documented"
got="$(run_affected a/src/lib.rs)"
expect_output "a change in a runs its doctests" "$got" "documented (line 3) ... ok" "b_runs"
expect_output "doctests in attributes run too" "$got" "attribute (line 7) ... ok" "panics"
expect_output "an unaffected should_panic doctest cannot fail the run" "$got" "test result: ok" "FAILED"
got="$(run_affected a/src/lib.rs --lib)"
expect_output "cargo test options are passed through" "$got" "a_runs ... ok" "documented"
if run_affected a/src/lib.rs --no-run >/dev/null; then
  echo "ok   --no-run is passed through"
else
  echo "FAIL --no-run is passed through"
  failures=$((failures + 1))
fi
echo '#[test] fn broken() { panic!() }' >> "$affected_repo/b/src/lib.rs"
if run_affected b/src/lib.rs >/dev/null; then
  echo "FAIL a failing affected test fails the run"
  failures=$((failures + 1))
else
  echo "ok   a failing affected test fails the run"
fi

exit "$failures"
