#!/usr/bin/env bash
# identity.sh: for every run, compare its report (and the Output: line) to base's round-1 run of the same repo
cd /home/user/bench/out
strip() { sed -E 's/[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9:.]+Z?//g; s/[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}//g' "$1"; }
for d in */*/r*/; do
  IFS=/ read label repo round _ <<<"$d"
  ref=base/$repo/r1
  [ -d "$ref/report" ] || ref=$(ls -d base/$repo/r* 2>/dev/null | head -1)
  [ "$d" = "$ref/" ] && continue
  [ -d "$d/report" ] || { echo "$label,$repo,$round,NO_REPORT"; continue; }
  raw=same; stripped=same
  diff -rq "$ref/report" "$d/report" >/dev/null || raw=diff
  if [ $raw = diff ]; then
    for f in $(cd "$ref/report" && find . -type f); do cmp -s <(strip "$ref/report/$f") <(strip "$d/report/$f") || { stripped="diff:$f"; break; }; done
    [ "$(cd $ref/report && find . -type f | sort)" = "$(cd $d/report && find . -type f | sort)" ] || stripped="${stripped};filelist"
  fi
  o1=$(grep '^Output:' $ref/time.txt.stdout); o2=$(grep '^Output:' $d/time.txt.stdout)
  [ "$o1" = "$o2" ] && out=same || out=diff
  echo "$label,$repo,$round,raw=$raw,stripped=$stripped,output_line=$out"
done
