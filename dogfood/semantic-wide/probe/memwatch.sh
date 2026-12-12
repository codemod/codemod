#!/bin/bash
# usage: memwatch.sh <binary> <spec> <out>  -> peak RSS (MB) of the codemod process, sampled every 0.5s
B=$1; S=$2; O=$3; mkdir -p /tmp/memrun/$S
CODEMOD_BIN=$B LOGDIR=/tmp/memrun/$S /home/user/wide/run.sh $S > /dev/null 2>&1 &
peak=0
while kill -0 $! 2>/dev/null; do
  for p in $(pgrep -f "$(basename $B) workflow run"); do r=$(awk '/VmRSS/{print int($2/1024)}' /proc/$p/status 2>/dev/null); [ -n "$r" ] && [ "$r" -gt "$peak" ] && peak=$r; done
  sleep 0.5
done
echo "$S $(basename $B) peakMB=$peak" >> $O
