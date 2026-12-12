#!/bin/bash
# usage: rerun-list.sh <binary> <logdir> <listfile> [offline]   runs "spec target name" lines one at a time
B=$1; L=$2; LIST=$3; OFF=$4; mkdir -p $L
while read spec tgt name; do
  if [ -n "$OFF" ]; then
    CARGO_HOME=/tmp/emptycargo CARGO_NET_OFFLINE=true CODEMOD_BIN=$B LOGDIR=$L /home/user/wide/run.sh "$spec" "$tgt" > /dev/null 2>&1
  else
    CODEMOD_BIN=$B LOGDIR=$L /home/user/wide/run.sh "$spec" "$tgt" > /dev/null 2>&1
  fi
  [ "$spec" != "$name" ] && mv $L/$spec.log $L/$name.log
  case $tgt in fx/rs-*) rm -rf /home/user/wide/targets/$tgt/target /home/user/wide/targets/$tgt/Cargo.lock;; esac
  echo "$name $(tail -1 $L/$name.log)" >> $L/_progress.txt
done < $LIST
echo ALLDONE >> $L/_progress.txt
