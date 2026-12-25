## Resolution

**Answer.** One lever goes to a probe: the Intel label `macos-26-intel` for the 5 macOS jobs of each push, with an arm64 run on `main` each day at 05:00 UTC.
If Intel misses the pass line, the fallback takes macOS off each push and keeps only the run each day.
The fallback meets the bar by construction, so the third rung meets the bar either way, and the fourth rung is out of scope.
The probe is [Does macos-26-intel meet the pass line on a probe draft pull request?](https://github.com/kalonji-tools/purba/issues/1745)

### What the person decided, on 2026-12-23

1. **A macOS-only break must show before the merge.** Inside the bar, only the Intel label can do that. The fallback is a run each day at 05:00 UTC, on `main`.
2. **The bar counts a person's act on a lost macOS job wherever macOS runs**, against the pushes of pull requests. The p90 stays on the pushes of pull requests. Without this, a lever that moves macOS off the push meets the bar by design, as the fourth rung does.
3. **Intel stays, as a probe**, though Intel makes about 1 in 5 of the Mac installs of Homebrew. Intel runs the same macOS kernel code, and it does not check arm64.
4. **The probe is a draft pull request** that moves the 5 macOS jobs to Intel. A script pushes to it every 30 minutes from 12:00 to 21:00 UTC, for about 36 attempts. The two options that lost: one Intel job beside each real push, through a pull request to `main` first; and the gate moved to Intel on `main` at once, which skips the spec.
5. **The label is `macos-26-intel`.** It runs macOS 26, as `macos-latest` does, and no retirement date was found. `macos-15-intel` retires on 2027-11-29.
6. **The pass line**, from 12:00 to 21:00 UTC on weekdays: at most 5 in 100 attempts lose a macOS job; the p90 from a push to the end of the job `CI` is 15 minutes or less; each Intel job is green when its arm64 twin is green; and the control is valid only when at least 20 in 100 arm64 attempts of the same hours lose a macOS job. Any miss leads to the fallback.
7. **The probe starts on 2026-12-24**, with arm64 as the control in the same hours. If the control loses fewer than 20 in 100, the probe goes on into January 2027. The option that lost: wait for 2027-01-04.
8. **A workflow that reruns a lost job waits.** It joins the spec only if Intel loses 5 to 10 in 100 attempts. It cannot run on the probe: `workflow_run` runs a workflow only from the default branch.
9. **arm64 runs on `main` each day at 05:00 UTC, beside Intel.** A red run opens an issue. A lost job waits for the next night, so no person must act. The run refuses no merge, so it is no [gate](https://github.com/kalonji-tools/purba/blob/4afb5dc6/CONTEXT.md#gate).
10. **The fourth rung is out of scope**, because the fallback meets the bar by construction: no macOS job waits on a push, and nobody reruns a lost run each day.

### The facts behind it

**What macOS caught that Linux did not.** Over all 1,942 runs of `ci.yml`, from 2026-11-11 to 2026-12-23, a macOS job failed after it ran a step 582 times.
The Linux twin of the same attempt failed too in 556 of them, and was cancelled in 2.
In 24, only macOS failed. 13 of these jobs came from 4 real defects, each fixed on its branch before the merge:

| defect, shown only on macOS | fixed by |
|---|---|
| macOS records no sender for a signal, so Ctrl-C was miscounted | 2a3261bd "fix: count purba's forwards on a page that each child shares" |
| a test overflowed its stack | 7751f7fe "test(query): type 128 calls where 255 overflow on macOS" |
| a descriptor needed `fstat` | 3a066fb8 "fix(execution): read each descriptor by fstat, as macOS needs" |
| a deprecated libc item that only macOS compiles | 899a612c "fix(execution): read the task's port without a deprecated item" |

The other 11 were noise: 5 network errors, 5 timing tests that passed again with no fix, and 1 new advisory that Linux refused on the next push.
Each defect is in macOS code, not in arm64 code. That is a judgement from the four fixes, and the Ctrl-C fix says so: "macOS records none for a signal".

**The shape of the loss, on the weekdays from 2026-12-16 to 2026-12-22.** 259 of the 1,251 macOS jobs asked were lost: 20.7 in 100.

| macOS jobs an attempt asked | attempts | lost at least one |
|---|---|---|
| 1 | 32 | 9 (28%) |
| 2 | 48 | 17 (35%) |
| 3 | 26 | 7 (27%) |
| 4 | 230 | 92 (40%) |
| 5 | 25 | 12 (48%) |

So fewer macOS jobs alone cannot bring a push under 5 in 100.

| pushes that ended green | n | p90 from push to green |
|---|---|---|
| asked no macOS job | 52 | 112 s |
| asked macOS, and lost none | 37 | 1,225 s |

So the arm64 queue alone breaks 15 minutes, even when no job is lost. On all 179 pushes, the Linux jobs ended within 530 s.
From 05:00 to 07:59 UTC, 0 of 31 macOS jobs were lost. At 00:00 UTC, 10 of 18 were lost.

**Intel among Mac developers.** Homebrew counts its installs by chip ([`homebrew-os-arch-ci`](https://formulae.brew.sh/api/analytics/homebrew-os-arch-ci/30d.json)). Leaving CI out, Intel had 18.9% of the Mac installs over 30 days, 20.8% over 90 days and 25.8% over 365 days, to 2026-12-23. Those are installs, not people, and a Homebrew for Intel under Rosetta on an arm64 Mac counts as Intel.

**Python on Intel.** `actions/setup-python` ships macOS x64 builds of 3.14, free-threaded too ([`versions-manifest.json`](https://github.com/actions/python-versions/blob/main/versions-manifest.json)).

<details><summary>How the facts were measured, on 2026-12-23</summary>

- The loss and the push to green come from the script of [the comment on the bar for each push](https://github.com/kalonji-tools/purba/issues/1740#issuecomment-8009049593), over the same rows as the map's baseline. It printed the same bar: 179 pushes, 77 that need a person, p90 2,651 s.
- A macOS job "failed after it ran a step" when its conclusion was `failure` and it had at least one step. Its twin is the Linux job of the same family in the same attempt: `Quality` for `Quality-macOS`, `Scripts` for `Scripts-macOS`, `rust ubuntu-latest` for `rust macos-latest`, and the `wheel ubuntu-latest` row of the Python of the failed step for a `wheel` row.
- The 878 runs whose first attempt passed were skipped, because the job `CI` passes only when each job it asked for succeeded. On the baseline, their jobs held 0 failed macOS jobs.
- The cause of each of the 24 came from `gh api repos/kalonji-tools/purba/actions/jobs/<id>/logs`, not from `gh run view --log-failed`, which returned another attempt's log once.
- Homebrew: `curl -sL https://formulae.brew.sh/api/analytics/homebrew-os-arch-ci/{30d,90d,365d}.json`. Python: the `darwin` files of each 3.14 version in the manifest.

</details>
