#!/bin/sh
# Serves by default, or runs any app command (queue:work, schedule:run, migrate --force...).
# The web container migrates first; set RUN_MIGRATIONS=false on extra containers so only one migrates.
set -e
cd /app
if [ "${1:-serve}" = "serve" ] && [ "${RUN_MIGRATIONS:-true}" = "true" ]; then
  ./app migrate --force
fi
exec ./app "$@"
