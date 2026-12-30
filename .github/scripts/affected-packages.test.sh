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
expect "" docs/community/workflows/trust.mdx
expect "ALL" crates/AGENTS.md

# cargo-affected should pass clippy flags through and exclude packages a CLI
# change cannot reach.
tmpdir="$(mktemp -d)"
trap 'rm -rf "$tmpdir"' EXIT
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

exit "$failures"
