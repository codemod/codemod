#!/bin/bash
# usage: mem/run-regex.sh <binary> <specname> <tag>   -> mem/<tag>.json and mem/<tag>.log
B=$1; S=$2; T=$3
cd /home/user/wide/probe
SPEC=$(python3 -c "import json,sys;print(json.dumps(json.load(open(sys.argv[1]))))" /home/user/wide/specs/$S.json)
python3 /home/user/wide/mem/measure.py /home/user/wide/mem/$T.json /home/user/wide/mem/$T.log -- \
  $B workflow run -w src/workflow.ts -t /home/user/wide/targets/regex --param "spec=$SPEC" --no-interactive --allow-dirty --disable-analytics
