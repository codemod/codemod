#!/usr/bin/env bash
# run1.sh BIN_LABEL REPO ROUND -> one pqc-audit run, appends a CSV row
set -u
label=$1; repo=$2; round=$3
grep -q "^$label,$repo,$round," /home/user/bench/results.csv && { echo "skip $label $repo r$round"; exit 0; }
while [ -e /home/user/bench/PAUSE ]; do sleep 20; done
BIN=/home/user/bins/$label
WF=/home/user/src/codemod-models/packages/pqc-audit/workflow.ts
T=/home/user/targets/$repo
OUT=/home/user/bench/out/$label/$repo/r$round
mkdir -p "$OUT"
rm -rf "$T/pqc-report"
git -C "$T" checkout -q -- . 2>/dev/null; git -C "$T" clean -qfdx -e node_modules >/dev/null 2>&1
s0=$(awk '/^cpu /{print $9}' /proc/stat)
python3 -I /home/user/bench/rtime.py "$OUT/time.txt" 2400 "$BIN" workflow run -w "$WF" -t "$T" --allow-dirty ${EXTRA_FLAGS:-}
read u s e m x < <(tail -1 "$OUT/time.txt")
[ -d "$T/pqc-report" ] && cp -r "$T/pqc-report" "$OUT/report"
load=$(cut -d' ' -f1 /proc/loadavg)
steal=$(awk '/^cpu /{print $9}' /proc/stat)
echo "$label,$repo,$round,$u,$s,$e,$m,$x,$load,$steal,$((steal-s0))" >> /home/user/bench/results.csv
