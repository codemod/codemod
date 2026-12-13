#!/usr/bin/env bash
cd /home/user/bench
until [ -e after.done ]; do sleep 30; done
for r in 5 6; do
  BINS="base revpost callers bundle fileids jssgexec simplify" REPOS="zod trpc excalidraw" ./loop.sh $r > loop${r}js.log 2>&1
  BINS="base pydef pyself simplify" REPOS="paramiko" ./loop.sh $r > loop${r}py.log 2>&1
  BINS="base rvc simplify" REPOS="regex" ./loop.sh $r > loop${r}rs.log 2>&1
  BINS="base rvc" REPOS="memchr" ./loop.sh $r > loop${r}mc.log 2>&1
done
echo done > after2.done
