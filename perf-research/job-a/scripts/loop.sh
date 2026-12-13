#!/usr/bin/env bash
# loop.sh ROUND [repos...]: one pass over every repo, every binary, order rotated per repo and round
set -u
round=$1
repos=${REPOS:-"action-tmate hexstrike-ai paramiko memchr zod trpc excalidraw regex"}
bins=(${BINS:-base pydef revpost memadm pyself bundle rvc fileids callers jssgexec simplify})
n=${#bins[@]}; i=0
for repo in $repos; do
  for k in $(seq 0 $((n-1))); do
    b=${bins[$(( (k + i + round) % n ))]}
    echo "$(date -u +%T) r$round $repo $b"
    /home/user/bench/run1.sh $b $repo $round
    tail -1 /home/user/bench/results.csv
  done
  i=$((i+1))
done
