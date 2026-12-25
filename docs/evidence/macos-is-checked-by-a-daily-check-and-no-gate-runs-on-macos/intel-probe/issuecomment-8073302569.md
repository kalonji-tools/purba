## Resolution

**Any other miss.** `macos-26-intel` misses the pass line on time, and on one red job. The table in the question then sends the spec to the fallback: macOS leaves each push, and only the arm64 run on `main` each day at 05:00 UTC stays.

The probe ran 18 attempts on 2026-12-24, from 12:00 to 20:30 UTC. Its timer stopped at 20:51 UTC and did not start again, so it ran 18 of about 36 attempts. More attempts cannot change the verdict. 13 pushes already took more than 15 minutes, so at most 23 of 36 can take less, and the p90 of 36 stays above 15 minutes.

| line | the pass line | the probe | |
|---|---|---|---|
| lost attempts | at most 5 in 100 | 0 of 18 attempts, 0 of 90 jobs; queue p50 11 s, p90 165 s | ✓ |
| push to the end of `CI`, p90 | 15 minutes (900 s) or less | 1,633 s; p50 1,258 s; the fastest push took 1,074 s; 13 pushes counted | ✗ |
| each Intel job green when its arm64 twin is green | each job | 1 red job of 90: `rust`, at 18:30 UTC | ✗ |
| the control | at least 20 in 100 arm64 attempts lose a job | 3 of 4 attempts, 5 of 7 jobs | ✓, from 4 attempts only |

5 pushes count nowhere. The next push of the probe cancelled each of them, because the pull request runs one `CI` at a time.

### Why the time misses

The queue is short. The jobs run long. The medians of the jobs that passed on 2026-12-24:

| job | `macos-26-intel` | `macos-latest` (arm64) |
|---|---|---|
| `wheel` py3.13+3.14 | 973 s | 462 s |
| `wheel` py3.12+3.14t | 1,071 s | 526 s |
| `rust` | 427 s | 119 s |
| `Quality-macOS` | 435 s | 166 s |
| `Scripts-macOS` | 655 s | 310 s |

### The red job

[Run 51644212425, job `rust`](https://github.com/kalonji-tools/purba/actions/runs/51644212425/job/159634184050) tested the probe's commit merged into `main` at `edf99b9c`. The probe's commit changed only a comment line in `ci.yml`. One test failed:

```
zygote::tests::a_replay_whose_module_process_ends_before_its_ask_gives_the_refusal_of_its_end
the run returns without a frame that does not come: Timeout
```

The test's helper waits 10 s for the outcome of the run ([`zygote.rs` L769-L770 at `edf99b9c`](https://github.com/kalonji-tools/purba/blob/edf99b9c/crates/execution/src/zygote.rs?plain=1#L769-L770)). `rust` passed on the other 17 Intel attempts. Not checked: whether a slow runner explains the timeout, or a fault in the zygote does.

### The rest of the probe

The branch `proto/1745-macos-intel` and the draft pull request [chore(proto): probe macos-26-intel on the 5 macOS jobs (#1745), never merged](https://github.com/kalonji-tools/purba/pull/1746) stay until the map closes. The map's closer deletes the branch and closes the pull request.

<details><summary>The output of the reading</summary>

```
LOSS, from 12:00 to 21:00 UTC on weekdays
probe, macos-26-intel    attempts 18  lost 0 (0%)  lost jobs 0 of 90  queue p50 11 s  p90 165 s
control, macos-latest    attempts 4  lost 3 (75%)  lost jobs 5 of 7  queue p50 585 s  p90 585 s

TIME of each push of the probe, from the push to the end of the job CI
2026-12-24 12:00  CI failure  2115 s  superseded, counts nowhere
2026-12-24 12:30  CI success  1633 s
2026-12-24 13:00  CI success  1676 s
2026-12-24 13:30  CI failure  2116 s  superseded, counts nowhere
2026-12-24 14:00  CI success  1519 s
2026-12-24 14:30  CI success  1294 s
2026-12-24 15:00  CI success  1142 s
2026-12-24 15:30  CI failure  1835 s  superseded, counts nowhere
2026-12-24 16:00  CI success  1118 s
2026-12-24 16:30  CI success  1146 s
2026-12-24 17:00  CI failure  2114 s  superseded, counts nowhere
2026-12-24 17:30  CI success  1613 s
2026-12-24 18:00  CI success  1258 s
2026-12-24 18:30  CI failure  1104 s
2026-12-24 19:00  CI success  1074 s
2026-12-24 19:30  CI failure  2104 s  superseded, counts nowhere
2026-12-24 20:00  CI success  1378 s
2026-12-24 20:30  CI success  1215 s
pushes counted 13  p50 1258 s  p90 1633 s

RED Intel jobs of the probe
2026-12-24 18:30  run 51644212425  rust macos-26-intel
```

</details>
