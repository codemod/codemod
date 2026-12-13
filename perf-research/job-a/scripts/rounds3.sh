#!/usr/bin/env bash
cd /home/user/bench
for r in 2 3 4; do ./loop.sh $r > loop$r.log 2>&1; done
