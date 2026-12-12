#!/bin/bash
# usage: rerun2.sh <binary> <logdir> <normal|offline> <listfile>
# offline: Rust specs only, with an empty CARGO_HOME so cargo metadata cannot see downloaded crates (the "as cloned" state)
B=$1; L=$2; M=$3; mkdir -p $L
while read spec tgt name; do
  lang=$(python3 -c "import json,sys;print(json.load(open(sys.argv[1]))['lang'])" /home/user/wide/specs/$spec.json)
  if [ "$M" = offline ]; then
    [ "$lang" = rust ] || continue
    CARGO_HOME=/tmp/emptycargo CARGO_NET_OFFLINE=true CODEMOD_BIN=$B LOGDIR=$L /home/user/wide/run.sh "$spec" "$tgt" > /dev/null 2>&1
  else
    CODEMOD_BIN=$B LOGDIR=$L /home/user/wide/run.sh "$spec" "$tgt" > /dev/null 2>&1
  fi
  [ "$spec" != "$name" ] && mv $L/$spec.log $L/$name.log
  case $tgt in fx/rs-*) rm -rf "/home/user/wide/targets/${tgt:?}/target" "/home/user/wide/targets/${tgt:?}/Cargo.lock";; esac
  echo "$name $(tail -1 $L/$name.log)" >> $L/_progress.txt
done < $4
echo ALLDONE >> $L/_progress.txt
