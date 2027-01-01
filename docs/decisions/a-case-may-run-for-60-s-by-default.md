# A case may run for 60 s by default

## Context and Problem Statement

[purba stops a test that runs past a time limit](purba-stops-a-test-that-runs-past-a-time-limit.md#decision-outcome) holds that a test stops at a limit.
No title on `main` says after how long, or who sets the limit.
That is a judgement.

Each scenario ran on the prototype, with a limit of 1 s.
Each score is a mean of three raters on what the key tells, and 5 is best.

| fact | source |
|---|---|
| the slowest test of six real suites took 8.3 s, in networkx on 16 workers | [`networkx-n16-durations.log` L157 at `3bcf7a25`](../evidence/a-case-may-run-for-60-s-by-default/suite-durations/networkx-n16-durations.log#L157) |
| the slowest test of each other suite took 2.0 s or less | [`attrs.log` L22](../evidence/a-case-may-run-for-60-s-by-default/time-limit-prototype/attrs.log#L22), [`click.log` L37](../evidence/a-case-may-run-for-60-s-by-default/time-limit-prototype/click.log#L37), [`jinja2.log` L15](../evidence/a-case-may-run-for-60-s-by-default/time-limit-prototype/jinja2.log#L15), [`pydantic.log` L170](../evidence/a-case-may-run-for-60-s-by-default/time-limit-prototype/pydantic.log#L170) and [`rich.log` L25](../evidence/a-case-may-run-for-60-s-by-default/time-limit-prototype/rich.log#L25) at `b623e9de` |
| of 245 limits that 240 public projects set, the median is 120 s, and 129 are above 60 s | [`limits.tsv` at `b623e9de`](../evidence/a-case-may-run-for-60-s-by-default/time-limit-prototype/limits.tsv) |
| a replay that hangs stops at the limit | [`linux-1.txt` L253-L260 at `b623e9de`](../evidence/a-case-may-run-for-60-s-by-default/time-limit-prototype/linux-1.txt#L253-L260) |
| a fork that reads one expectation alone has no clock of its own in the prototype, and ends when the clock of its case does | [`limit.rs` L112-L129, L268-L270 at `b623e9de`](../evidence/a-case-may-run-for-60-s-by-default/time-limit-prototype/limit.rs#L112-L129) |
| a load that hangs stops at the limit, in Python and in C code, and so does an `atexit` function | [`linux-1.txt` L217-L242, L303-L308 at `b623e9de`](../evidence/a-case-may-run-for-60-s-by-default/time-limit-prototype/linux-1.txt#L217-L242) |
| code beats the command line, and the user's file and the system's file set only a dial that changes no outcome | [the record of configuration, L65-L66 at `1652588e`](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/purba-reads-configuration-from-six-levels.md?plain=1#L65-L66) |
| in a first rating, `timeout` and `time-limit` each scored 3.00 | [`means.txt` L12-L13 at `dcedf5b1`](../evidence/a-case-may-run-for-60-s-by-default/first-limit-rating/means.txt#L12-L13) |
| `time-limit` has two spellings, `time-limit` and `time_limit`, and `timeout` matches `timed out` on the screen | [`issuecomment-8141876464.md` L53-L54](../evidence/a-case-may-run-for-60-s-by-default/first-limit-rating/issuecomment-8141876464.md) |
| in a second rating, a value with its unit scored 4.00, and a bare number 3.00 | [`means.txt` L18, L21 at `c158be8e`](../evidence/a-case-may-run-for-60-s-by-default/second-limit-rating/means.txt#L18-L21) |
| no runner read the name or the value, so the raters judged both on paper | [`README.md` L41 at `dcedf5b1`](../evidence/a-case-may-run-for-60-s-by-default/first-limit-rating/README.md) and [`README.md` L26 at `c158be8e`](../evidence/a-case-may-run-for-60-s-by-default/second-limit-rating/README.md) |

## Considered Options

- **No limit until a level sets one.** `main` has no limit, as [the record of the time limit, L11 at `1652588e`](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/purba-stops-a-test-that-runs-past-a-time-limit.md?plain=1#L11) says. A hang then holds the run by default.
- **One clock for a case and its replays.** More asserts then leave less time.
- **A load with no limit.** A load that hangs then never ends the run.
- **The name `time-limit`.** It has two spellings. It scored the same as `timeout`.
- **A bare number.** It does not say its unit. It scored lower than a value with its unit.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution, configuration

**A case may run for 60 s, unless a comment, a flag, a variable or the project sets `timeout`.**
A hang then ends with no interrupt.
No test of the six suites comes near the limit.

- **The default is 60 s.** The first two facts give the slowest tests of six real suites.
- **Each process has a clock of its own.** One clock covers the inputs of a [case](../../CONTEXT.md#case), its test and its undo. Each [replay](../../CONTEXT.md#replay), and each fork that reads one expectation alone, has another.
- **The load of a module has the same limit, and so has its end,** when Python runs the module's `atexit` functions. The import of each library in a [holder](../../CONTEXT.md#holder) has it too, as [a holder loads the libraries at the top of a module](a-holder-loads-the-libraries-at-the-top-of-a-module.md#decision-outcome) says. Each call of a `Shared` stock takes the limit of the run, as [the cases of a run can share one stock](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) says.
- **The name of the [dial](../../CONTEXT.md#dial) is `timeout`.** Its value is a whole number of seconds, 1 or more, with its unit. The space is optional: `60 s` and `60s` are one value. A bare number, `0` and another unit are errors. So no value turns the limit off.

  | order | where | example |
  |:-:|---|---|
  | 1 | a comment above one test | `# purba: timeout[300 s]` |
  | 2 | the command line | `purba --timeout 60s` |
  | 3 | the environment | `PURBA_TIMEOUT=60s` |
  | 4 | the project | `timeout = "60 s"` under `[tool.purba]` |

  The highest of them that sets it wins, as [purba reads configuration from six levels, and the higher level overwrites the lower](purba-reads-configuration-from-six-levels.md#decision-outcome) says.
- **The user's file and the system's file may not set it,** because it can change an outcome.
- **The comment stands where a [known failure](../../CONTEXT.md#known-failure) stands.** It covers each case of its test, with its replays. It can raise the limit or lower it. Two such comments on one test are a [project error](../../CONTEXT.md#project-error). A load, an end and an import in a holder take the limit of the run, because no comment stands above them. [A suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) holds each fault of the comment.

[At its time limit, purba asks a case to stop, and kills it 10 s later](at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later.md#decision-outcome) says how purba stops a case, and what it prints.

**Downside:**

- **A test that is only slow stops at the limit.**
- **A case with replays can take longer than its limit in all.**
- **A module that needs more than 60 s to load raises the limit of each test.**
- **A project with slow tests sets its own limit.** More than half of the limits that public projects set are above 60 s.
- **No rating scored the line of a wrong `timeout`.** The build writes it in the form of the lines of [`cases-at-once`](purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once.md#decision-outcome).

## Confirmation

`mise run test:wheel` runs these tests in `tests/timeout.bats`:

- `a comment beats the flag, which beats the variable, which beats the project's file` sets a limit at each of the four levels.
- `a wrong time limit on the command line or in the environment is an invocation error`, `a wrong time limit in the project's file is a project error, and no test runs` and `a wrong time limit above a test refuses that test, and the others run` give each level a wrong value.
- `one clock covers the input and the body of a test, and a replay and a reading have others` gives each process its clock.
- `a load in the process of a test has the time limit of the run, and the test then a new one` gives such a load and its test two limits.

It also runs `each wrong key and value of the two files is a project error, in one run` in `tests/passed_output.bats`, which sets a limit in the user's file.

`mise run test:rust` runs `a_run_whose_time_limit_nobody_sets_has_60_seconds` in `crates/command/src/lib.rs`.
It also runs `crates/config/tests/seconds.rs`, which reads the values, and `crates/selection/tests/timeout.rs`, which reads the comment.

`tests/shared_stock.bats` checks that each call of a `Shared` stock has the limit of the run.

No command checks the limit of an import in a holder, because no build lands it yet.
[Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) builds it.
No command checks the refusal in the system's file, because that file belongs to the machine.

[How long may a test run, who sets the limit, and what does purba print and undo when it stops a test?](https://github.com/kalonji-tools/purba/issues/1822) decided this record.

## Evidence

- **[suite-durations](../evidence/a-case-may-run-for-60-s-by-default/suite-durations/).** The output of the networkx suite under pytest-xdist on 16 workers, with its five slowest tests. It comes from the branch `proto/1778-worker-value` at `3bcf7a25`.
- **[time-limit-prototype](../evidence/a-case-may-run-for-60-s-by-default/time-limit-prototype/).** The agent's findings on [Do the candidates for the time limit of a test hold?](https://github.com/kalonji-tools/purba/issues/1897), as they read on 2026-12-28, and files of the branch `proto/1897-time-limit` at `b623e9de`. `README.md` says how the prototype works, and names `raw/` and `raw/durations/` for files that sit beside it here. `linux-1.txt` holds each scenario on the wheel of `674631a7`. Each `.log` holds the slowest tests of one suite. `limits.tsv` holds the limits that three code searches of GitHub found in public projects.
- **[first-limit-rating](../evidence/a-case-may-run-for-60-s-by-default/first-limit-rating/).** The agent's findings on [How do raters who know nothing of the design score the screen of a test that ran past its time limit, with and without the words that purba killed it, and the name of the setting that holds the limit?](https://github.com/kalonji-tools/purba/issues/1900), as they read on 2026-12-28. `README.md` and `means.txt` of that blind rating come from the branch `proto/1900-limit-rating` at `dcedf5b1`. Three raters of one model scored it.
- **[second-limit-rating](../evidence/a-case-may-run-for-60-s-by-default/second-limit-rating/).** The agent's findings on [How do raters who know nothing of the design score a fix for each gap in the screens of a test past its time limit, and a `timeout` that says its unit?](https://github.com/kalonji-tools/purba/issues/1901), as they read on 2026-12-28. `README.md` and `means.txt` of that blind rating come from the branch `proto/1901-limit-fixes` at `c158be8e`. Three new raters of one model scored it, and two of them had notes of the purba project in their context.
- **[time-limit-decision](../evidence/a-case-may-run-for-60-s-by-default/time-limit-decision/).** The agent's spec on [How long may a test run, who sets the limit, and what does purba print and undo when it stops a test?](https://github.com/kalonji-tools/purba/issues/1822), as it read on 2026-12-28. It reads `main` at `1652588e`. The person agreed to it.
