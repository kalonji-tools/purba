# macOS is checked by a daily check, and no gate runs on macOS

## Context and Problem Statement

Where does purba check macOS while GitHub runs short of Macs, so that the pushes of pull requests meet the bar?

| fact | source |
|---|---|
| on `d1cb1ac6`, `ci.yml` asks for up to 5 macOS jobs on each push of a pull request, and its job `CI` requires each to do what `changed` asked | [`ci.yml` on `d1cb1ac6`](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/.github/workflows/ci.yml) |
| a lost macOS job fails `CI`, so `Sign-off` refuses, and a person reruns the job | [the map of the shortage](https://github.com/kalonji-tools/purba/issues/1740), its notes |
| the bar, over 5 weekdays of pushes to pull requests: at most 5 in 100 need a person to act on a lost macOS job, and the p90 from a push to green is 15 minutes or less | [the map of the shortage](https://github.com/kalonji-tools/purba/issues/1740), "The bar" |
| on the weekdays from 2026-12-16 to 2026-12-22, GitHub lost 259 of the 1,251 macOS jobs asked for | [issuecomment-8010911383.md L37](../evidence/macos-is-checked-by-a-daily-check-and-no-gate-runs-on-macos/own-levers/issuecomment-8010911383.md) |
| on those days, the p90 from a push to green was 1,225 s when it asked for macOS and lost no job, and 112 s when it asked for none | [issuecomment-8010911383.md L49-L52](../evidence/macos-is-checked-by-a-daily-check-and-no-gate-runs-on-macos/own-levers/issuecomment-8010911383.md) |
| from 05:00 to 07:59 UTC, GitHub lost 0 of 31 macOS jobs | [issuecomment-8010911383.md L55](../evidence/macos-is-checked-by-a-daily-check-and-no-gate-runs-on-macos/own-levers/issuecomment-8010911383.md) |
| from 2026-11-11 to 2026-12-23, 4 real defects failed only on macOS, and each was fixed on its branch before the merge | [issuecomment-8010911383.md L23-L32](../evidence/macos-is-checked-by-a-daily-check-and-no-gate-runs-on-macos/own-levers/issuecomment-8010911383.md) |
| on `macos-26-intel`, 0 of 18 attempts lost a job, and the p90 from a push to the end of `CI` was 1,633 s | [issuecomment-8073302569.md L9-L10](../evidence/macos-is-checked-by-a-daily-check-and-no-gate-runs-on-macos/intel-probe/issuecomment-8073302569.md) |
| GitHub delays a `schedule` at the start of each hour, and can drop one | [the `schedule` event](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#schedule) |
| when a run joins a concurrency group, GitHub cancels the run that waits there, and `queue: max` lets up to 100 wait | [the concurrency of a workflow](https://docs.github.com/en/actions/how-tos/write-workflows/choose-when-workflows-run/control-workflow-concurrency) |

## Considered Options

- **The 5 macOS jobs on each push, as part of the gate.** A lost job needs a person, and the queue alone breaks 15 minutes.
- **The 5 macOS jobs on `macos-26-intel`, on each push.** GitHub lost no job, but the p90 of a push broke 15 minutes.
- **No macOS, as purba dropped Windows.** The daily check keeps macOS, and meets the same bar.
- **One issue for each red day.** A break that lasts a week opens 7 issues.

## Decision Outcome

**Reach:** `.github/workflows/daily.yml` `.github/workflows/ci.yml` `.github/workflows/cargo-scripts.yml` `.github/scripts/judge-daily-check.sh` `scripts/test/judge-daily-check.bats` `.github/scripts/report-run-failure.sh` `scripts/test/report-run-failure.bats` `scripts/check-macos-jobs.sh` `scripts/test/check-macos-jobs.bats` `.config/tasks.toml` `.config/gates` `/CONTEXT.md` `/CONTRIBUTING.md`

**Area:** tooling

**A [daily check](../../CONTEXT.md#daily-check), `daily.yml`, runs the 5 macOS jobs on `main` each day at 05:17 UTC, and no [gate](../../CONTEXT.md#gate) runs on macOS.**
A pull request then waits for no Mac, and a break that only macOS shows appears on `main` the next morning.

- **The 5 jobs are `Quality-macOS`, `Scripts-macOS`, `rust macos-latest`, `wheel macos-latest py3.12+3.14t` and `wheel macos-latest py3.13+3.14`.** Each runs every day, also when `main` did not move, so a change of the `macos-latest` image shows. Each job of `wheel` runs 2 Pythons, each in a step of its own, so a red step names its Python. The second step runs also when the first fails.
- **The check starts at 05:17 UTC, not at the start of an hour,** because GitHub delays a schedule there. 05:17 is inside 05:00 to 07:59 UTC, where GitHub lost no macOS job.
- **The check has a workflow of its own.** In `ci.yml`, a run of the daily check would share the concurrency group `ci-<sha>` with the push to `main` of its commit. Each would cancel the other. `sign.yml` starts on each completed run of `CI`, too.
- **A red day reports through `report-run-failure.sh`, as bump, release and publish do.** It opens one issue, "The daily check failed", and each later red day comments on it. Its body links the run and the commits since the last green run. It names nobody, and a person closes it. A day that is red and lost is red.
- **A [lost job](../../CONTEXT.md#lost-job) waits for the next day.** Three scheduled runs in a row whose first attempt lost a job open a second issue through the same script. Its title is "The daily check lost its jobs 3 nights in a row". A person closes it.
- **The bar counts a person's act on the daily check.** The act is a rerun, or a run started by hand, after an attempt that lost a job. A rerun after a red attempt counts nothing. An act counts on a weekday, against the weekday pushes of pull requests. So `daily.yml` takes `workflow_dispatch`.
- **An author can run the 5 jobs on a branch before it merges,** with `gh workflow run daily.yml --ref <branch>`. That run opens no issue and comments on none, because the issue of a red day says that `main` broke. No pull request waits for it, so the bar counts no act on it.
- **A newer run never cancels a run that waits.** By default, GitHub cancels the run that waits, and two runs by hand could then cancel the scheduled one. `queue: max` lets each run wait for its turn.
- **`cargo-scripts.yml` fills no macOS cache.** Its macOS job would be the only one on a push to `main`, and a lost one invites a rerun that the bar counts. `Quality-macOS` and `Scripts-macOS` save their own cache when its key misses.
- **macOS comes back to each push when a probe shows that GitHub has enough Macs again.** A probe that meets its pass line files a build issue at once, which brings macOS back and deletes `daily.yml`. A miss moves the probe to the first Monday of the next month.

  | the probe | what it is |
  |---|---|
  | its form | a draft pull request that asks for the 5 macOS jobs on each push, pushed every 30 minutes |
  | its label | `macos-latest` |
  | its start | Monday 2027-03-01 |
  | its hours | 12:00 to 21:00 UTC, on 5 weekdays |
  | its pass line | at most 5 in 100 attempts lose a macOS job, and the p90 from a push to the end of `CI` is 15 minutes or less |

- **If the shortage returns after the comeback, macOS leaves each push again by this record.** That needs no new grilling, only 5 weekdays that miss the bar.

**Downside:**

- **A break that only macOS shows can merge.**
- **The daily check cannot show the end of the shortage.** At its hour, GitHub lost no macOS job even during the shortage, so only the probe reads the end.
- **`daily.yml` repeats the steps of its jobs from `ci.yml`.** A change to a step in one file must reach the other by hand.
- **A scheduled run waits behind a run on a branch.**

## Confirmation

`mise run lint:macos-jobs` refuses a macOS job in `ci.yml`, as [a gate refuses each invariant a tool can see](a-gate-refuses-each-invariant-a-tool-can-see.md) asks.
It also refuses more than 5 macOS jobs in `daily.yml`, because the Free plan runs 5 at once.
`scripts/test/check-macos-jobs.bats` tests both caps.
`scripts/test/judge-daily-check.bats` tests how `.github/scripts/judge-daily-check.sh` tells a red attempt from a lost job, and finds the third night in a row that lost one.
`scripts/test/report-run-failure.bats` tests the two issues of the daily check.
No command checks that a run on a branch reports nothing, or that a newer run cancels no run that waits.

[From 2027-03-01: does macos-latest meet the pass line again on a probe draft pull request?](https://github.com/kalonji-tools/purba/issues/1825) is the probe that this record waits on.

Five issues decided this record:

- [Which of purba's own levers bring CI under the bar, inside the Free plan, GitHub-hosted runners and GitHub Actions?](https://github.com/kalonji-tools/purba/issues/1743)
- [Does macos-26-intel meet the pass line on a probe draft pull request?](https://github.com/kalonji-tools/purba/issues/1745)
- [What does the run of macOS on main each day do when it ends red, when it loses its jobs night after night, and when a person reruns it?](https://github.com/kalonji-tools/purba/issues/1820)
- [Does macOS come back to each push of a pull request when GitHub has enough Macs again, and which reading shows that it may?](https://github.com/kalonji-tools/purba/issues/1819)
- [A person can run the macOS jobs on a branch before it merges](https://github.com/kalonji-tools/purba/issues/2039)
## Evidence

- **[own-levers](../evidence/macos-is-checked-by-a-daily-check-and-no-gate-runs-on-macos/own-levers/).** The agent's resolution of [Which of purba's own levers bring CI under the bar, inside the Free plan, GitHub-hosted runners and GitHub Actions?](https://github.com/kalonji-tools/purba/issues/1743), as it read on 2026-12-25. It measured the jobs of `ci.yml` from 2026-11-11 to 2026-12-23.
- **[intel-probe](../evidence/macos-is-checked-by-a-daily-check-and-no-gate-runs-on-macos/intel-probe/).** The agent's resolution of [Does macos-26-intel meet the pass line on a probe draft pull request?](https://github.com/kalonji-tools/purba/issues/1745), as it read on 2026-12-25. A timer pushed a draft pull request on `macos-26-intel` every 30 minutes on 2026-12-24.
