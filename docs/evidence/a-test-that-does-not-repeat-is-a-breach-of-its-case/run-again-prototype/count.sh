#!/usr/bin/env bash
# counts the cause that each candidate names, for each scenario; PURBA is the command
here=$(cd "$(dirname "$0")" && pwd); export PURBA=${PURBA:?}
jobs() {
  for s in uuid_act uuid_reading clock race both_faults; do for c in "again 1" "again 2" "again 3" "acts 0"; do for _ in $(seq 200); do echo "$s $c"; done; done; done
  for c in "again 1" "again 3" "acts 0"; do for _ in $(seq 600); do echo "flake $c"; done; done
  for s in once changes changes_replay changes_clock; do for c in "again 1" "again 3" "acts 0"; do for _ in $(seq 40); do echo "$s $c"; done; done; done
}
jobs | xargs -P "${P:-10}" -L 1 bash "$here/one.sh" | sort | uniq -c
