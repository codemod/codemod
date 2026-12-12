#!/bin/bash
cd "$(dirname "$0")"
W="CODEMOD_SEMANTIC_WALK=step"
CAP=900 ./run.sh pf3 heygen-com__hyperframes pkg-pf3 --param prefilter=on
EXTRA_ENV=$W CAP=900 ./run.sh pfw3 heygen-com__hyperframes pkg-pf3 --param prefilter=on --param prefilterHops=2
EXTRA_ENV=$W CAP=900 ./run.sh pfw0 apache__airflow pkg-pf3 --param prefilter=on
EXTRA_ENV=$W CAP=900 ./run.sh pfw0 openclaw__openclaw pkg-pf3 --param prefilter=on
for r in sigoden__dufs dani-garcia__vaultwarden paramiko__paramiko jdx__mise; do
  EXTRA_ENV=$W CAP=900 ./run.sh pfw3 $r pkg-pf3 --param prefilter=on --param prefilterHops=2
done
for r in awslabs__aws-jwt-verify sigoden__dufs dani-garcia__vaultwarden decentralized-identity__dwn-sdk-js paramiko__paramiko; do
  EXTRA_ENV=$W CAP=900 ./run.sh pfw0 $r pkg-pf3 --param prefilter=on
done
EXTRA_ENV=$W CAP=900 ./run.sh pfw3 openclaw__openclaw pkg-pf3 --param prefilter=on --param prefilterHops=2
echo QUEUE5 DONE
