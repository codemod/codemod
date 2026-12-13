#!/usr/bin/env bash
cd /home/user/bench
REPOS="memchr zod trpc excalidraw regex" ./loop.sh 2 >> loop2.log 2>&1
./loop.sh 3 > loop3.log 2>&1
BINS="base rvc fileids callers jssgexec" ./loop.sh 4 > loop4.log 2>&1
