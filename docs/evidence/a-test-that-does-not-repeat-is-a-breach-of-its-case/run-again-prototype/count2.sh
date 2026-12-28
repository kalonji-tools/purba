#!/usr/bin/env bash
# counts two more scenarios: a race with no thread among the test's local values, and a thread there where an expectation is the cause
here=$(cd "$(dirname "$0")" && pwd); export PURBA=${PURBA:?}
{ for c in "again 3" "acts 0"; do for _ in $(seq 100); do echo "race_no_local $c"; done; for _ in $(seq 40); do echo "changes_thread_local $c"; done; done; } | xargs -P 12 -L 1 bash "$here/one.sh" | sort | uniq -c
