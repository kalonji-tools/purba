## Probe: the sums of the probes of round 1, 1

[The probes of round 1, 1](https://github.com/kalonji-tools/purba/issues/1617#issuecomment-7894761301) wrote one JSON file for each module that `run.sh` imported, and showed no command that sums them. This comment shows that command, its output, and the output of its matcher on the two modules of the self-check.

The suites are loguru `28349be3`, click `e38188e9` and toolz `451af60d`, on CPython 3.12.14, Linux. "One more thread" means more tasks of the process after the import than before it.

```bash
#!/usr/bin/env bash
# Sums out/<suite>/<n>.json of run.sh: per suite, the modules, those imported, and those that left
# a new descriptor, a new shared mapping or one more thread (tasks after > tasks before).
set -euo pipefail
cd /tmp/claude-1617-68dc11/probe/out
for suite in loguru click toolz; do
  jq -s --arg suite "$suite" -r '
    "\($suite): \(length) modules, \(map(select(.imported)) | length) imported, "
    + "\(map(select(.new_fds | length > 0)) | length) with a new descriptor, "
    + "\(map(select(.new_shared_maps | length > 0)) | length) with a new shared mapping, "
    + "\(map(select(.tasks_before_after[1] > .tasks_before_after[0])) | length) with one more thread"
  ' "$suite"/*.json
done
jq -s -r '"all three: \(length) modules, "
  + "\(map(select((.new_fds | length > 0) or (.new_shared_maps | length > 0) or (.tasks_before_after[1] > .tasks_before_after[0]))) | length) that left any of the three"' \
  loguru/*.json click/*.json toolz/*.json
```

```text
$ bash sum.sh
loguru: 50 modules, 50 imported, 0 with a new descriptor, 0 with a new shared mapping, 0 with one more thread
click: 43 modules, 43 imported, 0 with a new descriptor, 0 with a new shared mapping, 0 with one more thread
toolz: 15 modules, 15 imported, 0 with a new descriptor, 0 with a new shared mapping, 0 with one more thread
all three: 108 modules, 0 that left any of the three
exit 0
```

The matcher counts what the module of the self-check leaves. That module starts no thread, so no case here shows that the count of threads finds one.

```text
$ jq -r '"\(.module): imported \(.imported), \(.new_fds|length) new descriptors, \(.new_shared_maps|length) new shared mappings, tasks \(.tasks_before_after)"' selfcheck/out-leaky.json selfcheck/out-clean.json
test_leaky: imported true, 6 new descriptors, 2 new shared mappings, tasks [1,1]
test_clean: imported true, 0 new descriptors, 0 new shared mappings, tasks [1,1]
```

Assisted-by: Claude:claude-opus-5-5
