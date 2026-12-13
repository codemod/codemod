#!/usr/bin/env bash
# fold.sh: rebuild PERF-RESEARCH.md = head (defs) + section A + each stream file (headings demoted two levels), copy profiles
set -eu
P=/mnt/project-files/perf-research; R=/home/user/perf-research
demote() { sed -E "s/^(#{1,4}) /##\\1 /" "$1"; }
{
  sed '/<!-- SECTION-A -->/,$d' /home/user/write/head.md
  cat /home/user/write/section-a.md
  letters=(B C D E F G H I J K L M); i=0
  for pair in "JOB-B.md:Warm second run (stream file JOB-B.md)" "SPLIT.md:One large file across workers (stream file SPLIT.md)" "split-notes.md:One large file across workers: notes (split-notes.md)" "TS-TYPES.md:TypeScript type-info cost (stream file TS-TYPES.md)" "PYTHON.md:Python semantic cost (stream file PYTHON.md)" "STACK.md:Stacked measurements (stream file STACK.md)" "SMALL-WINS.md:Small wins (stream file SMALL-WINS.md)" "SMALL-WINS-shared.md:Small wins, shared list (SMALL-WINS-shared.md)" "FRAMEWORK-ENGINE.md:Framework pass, engine side (stream file FRAMEWORK-ENGINE.md)" "FRAMEWORK-PACKAGE.md:Framework pass, package side (stream file FRAMEWORK-PACKAGE.md)" "PY-CALLERS.md:Python caller index (stream file PY-CALLERS.md)"; do
    f=${pair%%:*}; t=${pair#*:}
    [ -f "$P/$f" ] || continue
    [ "$f" = split-notes.md ] && [ -f "$P/SPLIT.md" ] && continue
    printf '\n---\n\n## %s. %s\n\nFolded in as written by its stream thread (%s, %s UTC).\n\n' "${letters[$i]}" "$t" "$f" "$(date -u -r $P/$f +%Y-%m-%d\ %H:%M)"
    demote "$P/$f"; i=$((i+1))
  done
} > $R/PERF-RESEARCH.md
mkdir -p $R/perf-research
for f in $P/PROFILE-*.md $P/FRAMEWORK-PROFILE-*.md; do [ -f "$f" ] && cp "$f" $R/perf-research/; done
