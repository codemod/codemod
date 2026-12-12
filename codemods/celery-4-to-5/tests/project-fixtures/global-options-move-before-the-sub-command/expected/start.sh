#!/bin/sh
set -e
exec celery -A proj worker \
    -Q default,slow \
    --loglevel=INFO
