#!/bin/bash
# usage: ./run.sh <target-dir> <spec.json> [log-name]
# Runs probe/src/workflow.ts on <target-dir> with the point queries in <spec.json>; writes logs/<log-name>.log.
set -u
here=$(cd "$(dirname "$0")" && pwd)
tgt=$(cd "$1" && pwd); specf=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
name=${3:-$(basename "$2" .json)}
C=${CODEMOD_BIN:-codemod}
L=$here/logs/$name.log
spec=$(python3 -c "import json,sys;print(json.dumps(json.load(open(sys.argv[1]))))" "$specf")
echo "# $(date -u +%FT%TZ) $($C --version) target=$tgt commit=$(git -C "$tgt" rev-parse HEAD 2>/dev/null)" > "$L"
cd "$here/probe"
start=$(date +%s.%N)
timeout 1800 "$C" workflow run -w src/workflow.ts -t "$tgt" --param "spec=$spec" --no-interactive --allow-dirty --disable-analytics >> "$L" 2>&1
rc=$?
echo "# WALL $(echo "$(date +%s.%N) - $start" | bc) s  EXIT $rc" >> "$L"
tail -1 "$L"
