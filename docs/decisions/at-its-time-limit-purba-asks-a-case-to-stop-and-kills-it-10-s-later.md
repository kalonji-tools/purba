# At its time limit, purba asks a case to stop, and kills it 10 s later

## Context and Problem Statement

[purba stops a test that runs past a time limit](purba-stops-a-test-that-runs-past-a-time-limit.md#decision-outcome).
[A case may run for 60 s by default](a-case-may-run-for-60-s-by-default.md#decision-outcome).
No title on `main` says how purba stops the test, or what it prints and undoes.
That is a judgement.

On Linux, each scenario ran on the prototype with a limit of 1 s and a kill 1 s or 1.5 s later.
Each score is a mean of three raters on what the line tells, and 5 is best.

| fact | source |
|---|---|
| a test, an `await` and the build of an input that hang end at the ask, and the undo of an open stock runs | [`linux-1.txt` L1-L21 at `b623e9de`](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/linux-1.txt#L1-L21) |
| a test that catches the ask and ends is timed out; one that goes on, blocks SIGUSR1, handles it or runs C code is killed | [`linux-1.txt` L45-L59](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/linux-1.txt#L45-L59) and [`test_refuses.py` L10-L45](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/test_refuses.py#L10-L45) at `b623e9de` |
| when the ask only cancels the task, an async test that holds the loop is killed, and its stock stays changed; when the ask also raises there, the undo runs | [`linux-1.txt` L77-L92, L111-L128](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/linux-1.txt#L77-L128) and [`test_async.py` L30-L45](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/test_async.py#L30-L45) at `b623e9de` |
| where a loop in the test's own body only computes, purba had to kill 79 of 80 cases; where a function that the test calls holds that loop, the ask ended 40 of 40 | [`spins.txt`](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/endless-loop-probe/spins.txt) and [`test_spins.py` L10-L51](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/endless-loop-probe/test_spins.py#L10-L51), on the wheel of `674631a7` |
| where a loop in the test's own body waits, as in `time.sleep` or an `await`, the ask ended 60 of 60 | [`polls.txt`](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/endless-loop-probe/polls.txt) and [`test_polls.py` L7-L25](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/endless-loop-probe/test_polls.py#L7-L25), on the wheel of `674631a7` |
| when the limit passes as an undo runs, an ask that waits leaves the stock clean; one that cuts the undo leaves the stock changed, and blocks the next case of it | [`linux-1.txt` L333-L342, L355-L367 at `b623e9de`](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/linux-1.txt#L333-L367) |
| a killed case leaves its stock changed, and purba blocks the later case of it | [`linux-1.txt` L149-L160 at `b623e9de`](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/linux-1.txt#L149-L160) |
| a load that hangs is a project error of its module, and the next module runs | [`linux-1.txt` L217-L242 at `b623e9de`](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/linux-1.txt#L217-L242) |
| with a hung `atexit` function as a line on stderr alone, the run exits 0 | [`linux-1.txt` L303-L308](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/linux-1.txt#L303-L308) at `b623e9de`, [`issuecomment-8141482846.md` L53](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/issuecomment-8141482846.md) |
| a replay, or a fork that reads one expectation alone, that hangs makes its case timed out; the row that names the expectation prints for the replay only | [`linux-1.txt` L253-L260, L271-L277](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/linux-1.txt#L253-L277) and [`test_reader.py` L14-L21](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/test_reader.py#L14-L21) at `b623e9de` |
| a known failure that hangs is timed out | [`linux-1.txt` L287-L293 at `b623e9de`](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/linux-1.txt#L287-L293) |
| a case that spends 3 s at the prompt passes, and so does a case that waits 3 s for the prompt | [`linux-1.txt` L563-L582](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/linux-1.txt#L563-L582) at `b623e9de`, [`issuecomment-8141482846.md` L23](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/issuecomment-8141482846.md) |
| with a Ctrl-Z of 3 s in it, a test that needs 0.6 s passes | [`linux-1.txt` L317-L323](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/linux-1.txt#L317-L323) at `b623e9de`, [`issuecomment-8141482846.md` L24](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/issuecomment-8141482846.md) |
| after one Ctrl-C before the limit, a test in C code is `interrupted`, and the limit ends it | [`linux-1.txt` L531-L536 at `b623e9de`](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/linux-1.txt#L531-L536) |
| a child that `Popen` started lives on after the ask and after the kill, and one that `os.fork` started lives on after the ask | [`linux-1.txt` L175-L194 at `b623e9de`](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/linux-1.txt#L175-L194) |
| each scenario gave the same outcomes on Linux and macOS, and with one case at a time and four | [`issuecomment-8141482846.md` L29, L75](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/issuecomment-8141482846.md), [`macos-arm.txt`](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/macos-arm.txt) and [`macos-intel.txt`](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/macos-intel.txt) at `b623e9de` |
| in seven runs of 40 tests that end close to the limit, purba stopped no case before its process ran for the limit | [`near-linux.txt` L1-L4](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/near-linux.txt#L1-L4) and [`near-and-cost-macos-arm.txt` L1-L3](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/near-and-cost-macos-arm.txt#L1-L3) at `b623e9de` |
| the prototype reads its clock each 100 ms at most, and asks up to two readings late | [`limit.rs` L73-L75, L257-L259 at `b623e9de`](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/limit.rs#L73-L75) |
| on Linux, 960 tests that do nothing take 3% to 4% longer with a limit | [`cost-linux.txt` L2-L5 at `b623e9de`](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/cost-linux.txt#L2-L5) |
| in a first rating, a line that says that purba killed the test scored 4.00, and one without those words 3.00 | [`means.txt` L6, L9, L14, L17 at `dcedf5b1`](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/first-limit-rating/means.txt#L6-L17) |
| in a second rating, the reason of a kill scored 4.00, a row for each call 4.33 and 4.67, and neither of them 3.00 | [`means.txt` L10-L11, L17, L22-L23, L29 at `c158be8e`](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/second-limit-rating/means.txt#L10-L29) |
| `Python's exit ran past` scored 4.00, and `its end ran past` 3.00 | [`means.txt` L2, L4](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/second-limit-rating/means.txt#L2-L4) and [`README.md` L15](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/second-limit-rating/README.md) at `c158be8e` |
| `(timeout)` after the limit scored as the line without it on each file, and each rater read it in two ways | [`means.txt` L2, L7, L10, L15, L22, L27, L30, L35, L38, L43](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/second-limit-rating/means.txt) and [`README.md` L16](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/second-limit-rating/README.md) at `c158be8e`, [`issuecomment-8142143965.md` L32](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/second-limit-rating/issuecomment-8142143965.md) |
| on the test that waits, pytest scored 5.00 and a row for each call 4.00; on each other file pytest scored 1.00 | [`means.txt` L6, L14, L26, L34, L39, L42 at `c158be8e`](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/second-limit-rating/means.txt) |
| in the first rating too, pytest never ended on the four files beside the test that waits | [`issuecomment-8141876464.md` L46](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/first-limit-rating/issuecomment-8141876464.md) |
| in one rater's loop, which catches everything, purba had to kill in 3 of 5 runs | [`issuecomment-8141876464.md` L59](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/first-limit-rating/issuecomment-8141876464.md) |

## Considered Options

- **`raised`, which [the record of a test's process, L41 at `1652588e`](https://github.com/kalonji-tools/purba/blob/1652588e/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L41) gives when a signal ends the process.** The test raised nothing.
- **A kill with no ask.** The stock stays changed.
- **An ask that cuts an undo as it runs.** It leaves the stock half undone.
- **A cancel alone in an async test.** purba then kills a test that holds the loop, with no undo.
- **A hung end as a notice.** The run exits 0.
- **A clock that runs on at the debugger.** The tester loses the prompt.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution, reporting

**At its time limit, purba asks a case to stop, and kills it 10 s later.**
The ask lets the undo of the case run, and the kill ends a case that goes on.

- **purba asks first, so the undo of the case runs.** In a sync test, the ask raises an exception that `except Exception` does not catch. In an async test, it cancels the test's task. When a task or a callback holds the loop, as `time.sleep` does, the ask raises in it. When that is the test's own task, purba does not cancel it too, as [the record of an async case](purba-runs-an-async-case-on-a-loop-of-its-own-in-one-task-from-its-first-input-to-its-last-undo.md#decision-outcome) says.
- **The ask never cuts an undo that already runs.** The undo has the 10 s to end.
- **A process still alive 10 s after the ask gets SIGKILL.** No dial sets the 10 s. [The guard](when-purba-dies-by-sigkill-a-guard-process-ends-the-run.md#decision-outcome) gives the same 10 s when purba dies. purba then blocks each later case of a stock that the killed case had open. A `Shared` stock is an exception, as [the cases of a run can share one stock](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) says.
- **The case has the [outcome](../../CONTEXT.md#outcome) `timed out`, whatever it does after the ask.** So a test that catches the ask and passes is `timed out`, and so is a [known failure](../../CONTEXT.md#known-failure). The run goes on. It exits 4 unless a case failed. It names the case in its rerun.
- **A [replay](../../CONTEXT.md#replay), or a fork that reads one expectation alone, that runs past its limit makes its case `timed out`.** The first row names the expectation.
- **A load or an end past the limit is a [project error](../../CONTEXT.md#project-error) of the module.** Such a load blocks each test of the module.
- **The line of a kill says why purba killed the case.** Each call of the project's own code is a row, innermost first:

  ```text
  test_report.py::test_sends_the_report timed out: 60 s; it went on when asked to stop, so purba killed it
      in send() at shop/report.py:7
      in send_until_it_works() at shop/report.py:15
      in test_sends_the_report() at test_report.py:11
  test_report.py::test_starts_with_five_pears blocked: test_report.py::test_sends_the_report left Stock unchecked
  test_stock.py::test_waits_for_plums timed out: 60 s
      in wait_for() at shop/stock.py:22
      in test_waits_for_plums() at test_stock.py:16
  test_server.py project error: its load ran past 60 s
      in wait_until_up() at shop/server.py:12
      in <module>() at test_server.py:3
  test_audit.py project error: Python's exit ran past 60 s
      in flush() at shop/audit.py:19
  ```

- **A case that calls the debugger has no limit from then on,** also while it waits for its turn.
- **Ctrl-Z pauses the clock.**
- **A case that an interrupt reached before its limit stays `interrupted`,** as [an interrupted run prints its count, and dies by the signal](an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome) says. The limit still ends it, so one Ctrl-C also ends a test that is stuck in C code, at the limit plus 10 s.

On the test that waits, the rows scored below pytest, which prints the source and the values.
[A blind rating shows each form's strong and weak points](a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md#decision-outcome) asks why a form below the top mean wins.
On the other four files, pytest never ended.

**Downside:**

- **No line says how to raise the limit.** `(timeout)` after the limit gained nothing.
- **purba often kills a case whose code catches everything, and the stock of that case then stays unchecked.** In one rater's loop, the ask got through in 2 of 5 runs.
- **purba kills a test that blocks SIGUSR1 or handles it itself, and the line of that test has no row.**
- **A child that the test started can live on.** After the ask, [purba ends each child that the process of a case leaves alive](purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md#decision-outcome) ends it. After the kill, nothing ends it, because purba looks for such a child in the process of the case.
- **After its debugger, a case that hangs ends only at an interrupt.**
- **After a load that calls a debugger, no test of the module has a limit.** A breakpoint that the tester set at that prompt can still stop each test.
- **The rows start at the innermost call and do not say so.** The two rows of [a load that raised](a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised.md#decision-outcome) start at the module's top.
- **A stop comes up to 0.1 s late.** Of 120 cases that sleep about 1 s under a limit of 1 s, none stopped early, as [`late.txt` L1-L6](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-build-probe/late.txt) shows.
- **A line names the 100 innermost calls at most.** [`faulthandler` writes no more](https://github.com/python/cpython/blob/v3.14.4/Python/traceback.c#L58). With 100 or more calls inside the test, no row names the test itself.
- **Under a debugger that raises no audit event, the limit still ends the case,** as [`keeps.txt` L1-L6](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-build-probe/keeps.txt) shows. `breakpoint()` and `pdb.Pdb` each raise one, and purba then takes the limit away. A debugger that follows each fork of purba takes the limit away too, as [`keeps.txt` L8-L10](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-build-probe/keeps.txt) shows.
- **A `before` hook of `os.register_at_fork` that hangs has no limit,** as [`keeps.txt` L12-L13](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-build-probe/keeps.txt) shows. It runs in the module's process, before the fork.
- **No run let a laptop sleep.**
- **No rater saw the block above on one screen.** It joins three fixes that the second rating scored one by one.

## Confirmation

`mise run test:wheel` runs `tests/timeout.bats`.
There, a test, an async test, a load, an end, a replay and a reading alone each run past a limit of 2 s.
The test `a test that goes on after the ask is killed 10 seconds later, and its stock is unchecked` waits for the kill.

It also runs these tests in `tests/interrupt.bats`:

- `a test that a Ctrl-C reached is interrupted, though its undo runs past the time limit`
- `after one Ctrl-C, a test in C code ends at its time limit, and is interrupted`
- `a Ctrl-C after the ask of the time limit cuts the undo, and the test is timed out`

`mise run test:rust` runs the tests of the clock in `crates/execution/src/process/clock.rs`, which pass the 10 s with no wait.

`tests/timeout.bats` checks a killed case that had a `Shared` stock open.

No command checks a case that waits for the debugger, because no build lands it yet.
[Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) builds it.
[purba waits in one loop, and the guard holds the clock](purba-waits-in-one-loop-and-the-guard-holds-the-clock.md#decision-outcome) says when the clock of a case stands still.

[How long may a test run, who sets the limit, and what does purba print and undo when it stops a test?](https://github.com/kalonji-tools/purba/issues/1822) decided this record.

## Evidence

- **[time-limit-prototype](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-prototype/).** The agent's findings on [Do the candidates for the time limit of a test hold?](https://github.com/kalonji-tools/purba/issues/1897), as they read on 2026-12-28, and files of the branch `proto/1897-time-limit` at `b623e9de`. `README.md` says how the prototype works, and names `raw/` for the `.txt` files beside it. `linux-1.txt` holds each scenario on CPython 3.14.4 and the wheel of `674631a7`. `limit.rs` holds the clock.

  The two macOS files hold the same scenarios on CPython 3.13, with each time three times as long. In `macos-arm.txt`, the slow undo takes 1 s before that factor, and not 0.8 s.
- **[endless-loop-probe](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/endless-loop-probe/).** Twenty runs of six tests that compute for ever, and of three that wait in a loop. They ran on Linux on 2026-12-28, on CPython 3.14.4 and the wheel of `674631a7`. The limit is 1 s, and the kill comes 1 s later. `run.sh` took the `.py` files from a folder `src/`.
- **[first-limit-rating](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/first-limit-rating/).** The agent's findings on [How do raters who know nothing of the design score the screen of a test that ran past its time limit, with and without the words that purba killed it, and the name of the setting that holds the limit?](https://github.com/kalonji-tools/purba/issues/1900), as they read on 2026-12-28. `README.md` and `means.txt` of that blind rating come from the branch `proto/1900-limit-rating` at `dcedf5b1`. Three raters of one model scored it.
- **[second-limit-rating](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/second-limit-rating/).** The agent's findings on [How do raters who know nothing of the design score a fix for each gap in the screens of a test past its time limit, and a `timeout` that says its unit?](https://github.com/kalonji-tools/purba/issues/1901), as they read on 2026-12-28. `README.md` and `means.txt` of that blind rating come from the branch `proto/1901-limit-fixes` at `c158be8e`. Three new raters of one model scored it, and two of them had notes of the purba project in their context.
- **[time-limit-decision](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-decision/).** The agent's spec on [How long may a test run, who sets the limit, and what does purba print and undo when it stops a test?](https://github.com/kalonji-tools/purba/issues/1822), as it read on 2026-12-28. It reads `main` at `1652588e`. The person agreed to it.
- **[time-limit-build-probe](../evidence/at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later/time-limit-build-probe/).** Two scripts and what each printed, on Linux, on 2026-12-31. Both ran on a wheel of `f4385d68`, with CPython 3.14.4. `late.sh` runs 40 tests three times. `keeps.sh` runs a debugger built on `bdb.Bdb`, a debugger that follows each fork, and a fork hook that hangs.
