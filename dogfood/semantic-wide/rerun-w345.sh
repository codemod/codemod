#!/bin/bash
# usage: rerun-w345.sh <binary> <logdir>   reruns waves 3-5 (repos + fixtures) from /tmp/rerun-w345b.txt, one at a time
B=$1; L=$2; mkdir -p $L
while read spec tgt name; do
  CODEMOD_BIN=$B LOGDIR=$L /home/user/wide/run.sh "$spec" "$tgt" > /dev/null 2>&1
  [ "$spec" != "$name" ] && mv $L/$spec.log $L/$name.log
  case $tgt in fx/rs-*) rm -rf /home/user/wide/targets/$tgt/target /home/user/wide/targets/$tgt/Cargo.lock;; esac
  echo "$name $(tail -1 $L/$name.log)" >> $L/_progress.txt
done < /tmp/rerun-w345b.txt
echo ALLDONE >> $L/_progress.txt
