#!/usr/bin/env bash
while kill -0 10363 2>/dev/null; do sleep 30; done
cd /home/user/bench
BINS=simplify ./loop.sh 2 > loop2s.log 2>&1
REPOS=hexstrike-ai ./loop.sh 5 > loop5.log 2>&1
REPOS=hexstrike-ai ./loop.sh 6 > loop6.log 2>&1
echo done > after.done
