# purba stops a test that runs past a time limit

## Context and Problem Statement

[Execution runs the modules of a run](execution-runs-the-modules-of-a-run.md#decision-outcome) gives execution the timeout of a test.
No title on `main` answers whether purba stops a test at a time limit.

| fact | source |
|---|---|
| no title of the 176 records on `main` names a timeout, a time limit or a test that hangs | [`titles.txt` L1-L4](../evidence/purba-stops-a-test-that-runs-past-a-time-limit/time-limit-probe/titles.txt) |
| `main` has no timeout of a test | [purba divides by responsibility and not by language, L61 at `d1cb1ac6`](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/docs/decisions/purba-divides-by-responsibility-and-not-by-language.md?plain=1#L61) |
| a test that hangs stops at an interrupt: its line reads `interrupted`, and the count of the run names the later test `unreached` | [`probes.out` L1-L14](../evidence/purba-stops-a-test-that-runs-past-a-time-limit/time-limit-probe/probes.out), [`probes.sh` L44-L47](../evidence/purba-stops-a-test-that-runs-past-a-time-limit/time-limit-probe/probes.sh) |
| after a second interrupt, no process of the run is left | [`probes.out` L15-L18](../evidence/purba-stops-a-test-that-runs-past-a-time-limit/time-limit-probe/probes.out), [`probes.sh` L48-L49](../evidence/purba-stops-a-test-that-runs-past-a-time-limit/time-limit-probe/probes.sh) |
| after SIGKILL to purba alone, its zygote and the test's process stay alive | [`probes.out` L19-L22](../evidence/purba-stops-a-test-that-runs-past-a-time-limit/time-limit-probe/probes.out), [`probes.sh` L35-L43, L50-L51](../evidence/purba-stops-a-test-that-runs-past-a-time-limit/time-limit-probe/probes.sh) |
| GitHub Actions sends the step's entry process SIGINT, SIGTERM 7.5 s later, and SIGKILL 2.5 s after that | [an interrupt stops the run and a second one exits at once, L18 at `d1cb1ac6`](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md?plain=1#L18) |
| two jobs of purba's own CI end at limits of 5 and 40 minutes | [`ci.yml` L64 at `d1cb1ac6`](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/.github/workflows/ci.yml?plain=1#L64), [L317](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/.github/workflows/ci.yml?plain=1#L317) |
| cargo-nextest, `go test`, Jest and Vitest stop a test that hangs; the core of pytest does not | [`test-runner-failures.md` L102, L126-L129](../evidence/purba-stops-a-test-that-runs-past-a-time-limit/runner-failure-survey/test-runner-failures.md) |
| CPython's own test runner stops a test after `--timeout` seconds, and its two CI modes set 600 s and 1,200 s | [`cmdline.py` L234-L237, L474, L481 at `v3.13.13`](https://github.com/python/cpython/blob/v3.13.13/Lib/test/libregrtest/cmdline.py#L234-L237) |
| of 15 kinds of failure that a survey ranks by how often users meet them, a test that hangs ranks eighth | [`test-runner-failures.md` L339, L354](../evidence/purba-stops-a-test-that-runs-past-a-time-limit/runner-failure-survey/test-runner-failures.md) |
| `kill`, `waitpid` and `poll` of `libc`, and `time::Instant` of `std`, meet the need to end a test that hangs only in part, and a shortlist holds four crates for it | [`.config/needs.toml` L1-L2 at `d1cb1ac6`](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/.config/needs.toml?plain=1#L1-L2), [L13](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/.config/needs.toml?plain=1#L13), [`.config/shortlists.toml` L260, L274, L288, L302 at `d1cb1ac6`](https://github.com/kalonji-tools/purba/blob/d1cb1ac6/.config/shortlists.toml?plain=1#L260-L302) |

## Considered Options

- **Stop no test, as `main` does.** A Ctrl-C or the cancel of a CI ends a test that hangs. With no interrupt and no limit on the job, the run never ends.

## Decision Outcome

**Reach:** `crates/**`

**Area:** execution

**purba stops a test that runs past a time limit.**
Without one, a test that hangs while nobody sends an interrupt keeps the run and its processes alive.
No build lands on today's execution, and the talk of the shape of execution decides when the build lands.

**Downside:**

- **A test that passes slowly can fail at the limit.** A judgement: [How long may a test run, who sets the limit, and what does purba print and undo when it stops a test?](https://github.com/kalonji-tools/purba/issues/1822) picks the default.
- **A time limit that purba's process holds cannot end a process that outlives purba after SIGKILL.** A judgement: a dead purba runs no timer. The zygote and the test's process outlive purba, as [`probes.out` L19-L22](../evidence/purba-stops-a-test-that-runs-past-a-time-limit/time-limit-probe/probes.out) shows.

## Confirmation

No command checks it yet.
[How long may a test run, who sets the limit, and what does purba print and undo when it stops a test?](https://github.com/kalonji-tools/purba/issues/1822) decides how, after [Are the cases of a module side by side worth building, once execution follows their rules?](https://github.com/kalonji-tools/purba/issues/1812).
[Which part holds each job of execution, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides which part holds it.
[Do the zygote and the test's process end when purba dies by SIGKILL?](https://github.com/kalonji-tools/purba/issues/1821) decides what ends a process that outlives purba.

[Does purba stop a test that runs past a time limit?](https://github.com/kalonji-tools/purba/issues/1782) decided this record.

## Evidence

- **[time-limit-probe](../evidence/purba-stops-a-test-that-runs-past-a-time-limit/time-limit-probe/).** `probes.sh` and the output that it printed, `probes.out`. It ran on 2026-12-25, on the release wheel of `main` at `c1792f58`, as `machine.txt` names it. `titles.txt` holds two commands on the titles of the records at `d1cb1ac6`, each with its output.
- **[runner-failure-survey](../evidence/purba-stops-a-test-that-runs-past-a-time-limit/runner-failure-survey/).** A survey of which failures the users of seven test runners meet, and which of them purba can meet. It counted issues in each runner's tracker, read its source, ran small suites that fail, and read oxitest's fix history.
- **[time-limit-answers](../evidence/purba-stops-a-test-that-runs-past-a-time-limit/time-limit-answers/).** The agent's table of the answers on [Does purba stop a test that runs past a time limit?](https://github.com/kalonji-tools/purba/issues/1782), as it read on 2026-12-25. It quotes the criterion of the person.
- **[time-limit-decision](../evidence/purba-stops-a-test-that-runs-past-a-time-limit/time-limit-decision/).** The agent's spec on [Does purba stop a test that runs past a time limit?](https://github.com/kalonji-tools/purba/issues/1782), as it read on 2026-12-25. It reads `main` at `d1cb1ac6`. Two marks at its end name the breaches that the claim walk on the draft of this record and post pass 1 found in it.
