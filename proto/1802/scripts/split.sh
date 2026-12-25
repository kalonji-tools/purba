#!/usr/bin/env bash
# Modules side by side, by the shell: one purba process for each module of the
# folder it runs in, at most $1 at a time. purba takes one query, so a process
# cannot take a group of modules. xargs exits 123 when a purba process fails.
set -euo pipefail
printf '%s\n' test_*.py | xargs -P "${1:?workers}" -n 1 "${PURBA:?purba}" > /dev/null
