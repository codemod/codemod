#!/bin/sh
set -e
exec celery worker \
    -A proj \
    -Q default,slow \
    --loglevel=INFO
