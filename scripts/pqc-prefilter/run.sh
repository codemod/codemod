#!/bin/bash
# run.sh <label> <clone dir name> <workflow dir> [--param k=v ...]
# One audit in its own systemd scope (6G, no swap), wall cap $CAP seconds.
# Writes runs/<label>/<repo>/{events.jsonl,stderr.log,metrics.json,pqc-report/}
set -u
PF="$(cd "$(dirname "$0")" && pwd)"
label=$1; repo=$2; wf=$3; shift 3
CAP=${CAP:-900}
BIN=${BIN:-$PF/../target/own/release/codemod}
out="$PF/runs/$label/$repo"
rm -rf "$out"; mkdir -p "$out"
target="$PF/clones/$repo"
rm -rf "$target/pqc-report"
inner="$out/inner.sh"
EXTRA_ENV=${EXTRA_ENV:-}
cat > "$inner" <<EOF
#!/bin/bash
cg=\$(sed -n 's/^0:://p' /proc/self/cgroup)
start=\$(date +%s.%N)
HOME="$PF/home" ${EXTRA_ENV:-} timeout -s KILL $CAP "$BIN" workflow run -w "$PF/$wf/workflow.ts" --target "$target" --no-interactive --allow-dirty --format jsonl $* > "$out/events.jsonl" 2> "$out/stderr.log"
rc=\$?
end=\$(date +%s.%N)
peak=\$(cat /sys/fs/cgroup\$cg/memory.peak 2>/dev/null || echo -1)
oom=\$(grep -E '^oom_kill ' /sys/fs/cgroup\$cg/memory.events 2>/dev/null | awk '{print \$2}')
printf '{"label":"%s","repo":"%s","rc":%s,"wall":%s,"peak_bytes":%s,"oom_kill":%s}\n' "$label" "$repo" \$rc \$(echo "\$end - \$start" | bc | awk '{printf "%.3f", \$1}') \$peak \${oom:-0} > "$out/metrics.json"
EOF
chmod +x "$inner"
mkdir -p "$PF/home"
systemd-run --user --scope --quiet -p MemoryMax=6G -p MemorySwapMax=0 "$inner"
[ -d "$target/pqc-report" ] && mv "$target/pqc-report" "$out/pqc-report"
cat "$out/metrics.json"
