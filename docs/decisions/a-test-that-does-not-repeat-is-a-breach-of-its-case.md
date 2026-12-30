# A test that does not repeat is a breach of its case

## Context and Problem Statement

purba reads each later [expectation](../../CONTEXT.md#expectation) in order and alone, as [each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) says.
When the two [readings](../../CONTEXT.md#reading) differ, `main` prints a line that blames the expectations before that one.
A test that gives another reading on each run can get that line too, in place of its outcome.
No title on `main` says what purba does with such a test.
That is a judgement.

Each run was on Linux with CPython 3.12.15.
Each count of differences counts the expectations whose two readings differ.
The prototype made the extra runs in pairs: one run reads the expectation in order, and one reads it alone.
Each score is a mean of three raters, and 5 is best.
A score compares only with the scores of its own rating.

| fact | source |
|---|---|
| each line of `main` for a difference names the expectations before it | [`order.rs` L252-L266 at `1fbce502`](https://github.com/kalonji-tools/purba/blob/1fbce502/crates/execution/src/order.rs#L252-L266) |
| on `main`, a test whose two threads race got `[readings-differ]` in 20 of 40 runs, and in 10 of the 20 the case had failed | [`main.txt` L16-L20](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/run-again-prototype/main.txt#L16-L20) and [`test_race.py`](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/run-again-prototype/test_race.py) at `ec0c2ae2` |
| with one, two and three pairs, each the same way round, purba named the wrong cause in 28.5%, 7.7% and 1.8% of the differences of four tests whose run was the cause | [`issuecomment-8152125197.md` L9-L14, L22](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/run-again-prototype/issuecomment-8152125197.md) |
| a compare of the local values of the two runs named the wrong cause in 99 of 99 differences where the expectation itself draws | [`issuecomment-8152125197.md` L12](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/run-again-prototype/issuecomment-8152125197.md) |
| with a clock of 10 ms and one run of purba at a time, three pairs the same way round named the wrong cause in 31 of 104 differences, and with the second pair reversed in 0 of 104 | [`order.txt` L19-L24](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/first-line-rating/order.txt#L19-L24) and [`visit.py`](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/first-line-rating/visit.py) at `ec0c2ae2` |
| with the second pair reversed, purba named the wrong cause in 4 of 433 differences that the run caused, and in 0 of 80 that an expectation caused | [`order.txt` L2-L3, L6-L7, L11, L13-L15, L20-L21 at `ec0c2ae2`](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/first-line-rating/order.txt) |
| in 215 of 400 runs of a test that draws a `uuid4`, no reading differed | [`order.txt` L2-L5 at `ec0c2ae2`](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/first-line-rating/order.txt#L2-L5) |
| where an expectation was the cause, the 6 extra runs took 124 ms for an act of 1 ms, and 1,276 ms for one of 200 ms, each a median of 5 | [`cost.txt` L3, L6 at `ec0c2ae2`](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/run-again-prototype/cost.txt#L3-L6) |
| a test that appends a row to a file outside its temporary directory left 2 rows on `main`, and up to 8 with the extra runs | [`leaves.txt` L1-L8 at `ec0c2ae2`](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/run-again-prototype/leaves.txt#L1-L8) |
| on what the name tells, `not-repeatable` scored 3.67, `runs-differ` 3.33 and `flaky` 3.00 | [`means.txt` L10-L12 at `ec0c2ae2`](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/first-line-rating/means.txt#L10-L12) |
| on a race and on a `uuid4`, a line with a hint scored 4.00, and one with none 3.00 | [`means.txt` L2, L5, L13, L16 at `ec0c2ae2`](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/first-line-rating/means.txt#L2-L16) |
| on a file that the act can make only once, the line with a hint scored 2.00, and the one with none 3.00 | [`means.txt` L21, L24 at `ec0c2ae2`](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/first-line-rating/means.txt#L21-L24) |
| on a count kept in a file, the hint scored 4.00, and 3.00 without "what the first run left behind" | [`means.txt` L8, L11 at `ec0c2ae2`](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/second-line-rating/means.txt#L8-L11) |
| where the other run raised, the exception with its message and its place scored 5.00, and its name alone 3.00 | [`means.txt` L28, L31 at `ec0c2ae2`](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/second-line-rating/means.txt#L28-L31) |
| on a race or a `uuid4`, "what the first run left behind" was one more false lead for each rater | [`issuecomment-8153032919.md` L22](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/second-line-rating/issuecomment-8153032919.md) |
| where the expectation itself draws, 28 of 99 lines for an expectation that held in the case showed no value, because a fork that reads an expectation alone sends none | [`fork.txt` L3-L4](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/second-line-rating/fork.txt#L3-L4) and [`test_uuid_reading.py`](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/second-line-rating/test_uuid_reading.py) at `ec0c2ae2` |
| a test that repeats got `[not-repeatable]` in 20 of 20 runs, where a function of `os.register_at_fork` changes what its expectation reads, and where a pool compares `os.getpid()` | [`issuecomment-8153731753.md` L5, L15-L19](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/repeat-limits-probe/issuecomment-8153731753.md) and [`issuecomment-8154203910.md` L5, L12-L14, L30-L31](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/repeat-limits-probe/issuecomment-8154203910.md) |
| a test with one expectation that draws, and a test that reads the order of a `set` of strings, each got no line in 40 runs | [`issuecomment-8153731753.md` L23-L25, L29-L31](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/repeat-limits-probe/issuecomment-8153731753.md) |
| an extra run whose process died before its reading gave `[not-repeatable]`, with no exception and no hint | [`issuecomment-8153896503.md` L10-L13](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/repeat-limits-probe/issuecomment-8153896503.md) |
| where the other reading raised, 11 of 35 lines named no exception, because only a fork had raised | [`issuecomment-8154203910.md` L8, L25-L29](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/repeat-limits-probe/issuecomment-8154203910.md) |
| a value of 400 characters gave a line of 608 | [`issuecomment-8153731753.md` L32-L34](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/repeat-limits-probe/issuecomment-8153731753.md) |

## Considered Options

- **`[readings-differ]`, as on `main`.** It hides a failure, and blames an expectation.
- **One line that names both causes.** The tester must find out which one it is.
- **Compare the local values of the two runs.** It names the wrong cause where the expectation itself draws.
- **One or two pairs.** They name the wrong cause more often than three.
- **Each pair the same way round.** It names the wrong cause more often where the test reads a clock.
- **Hand the replay the `uuid4` that the case drew.** It reaches no clock, no race and no file.
- **The names `runs-differ` and `flaky`.** Each scored lower than `not-repeatable`.
- **No hint.** It scored lower on a race and on a `uuid4`.
- **The hint without "what the first run left behind".** It scored lower on a count kept in a file.
- **The name of the exception alone.** It scored lower than the name with its message and its place.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution, strictness

**A test that gives another [reading](../../CONTEXT.md#reading) when purba runs it again keeps its outcome, and a line under it names the breach `[not-repeatable]`.**
The line hides no failure, and blames no expectation.

- **When the two readings of an expectation differ, purba runs the test up to 6 more times to find the cause.** It does so for the first such expectation of the [case](../../CONTEXT.md#case). Each extra run is a [replay](../../CONTEXT.md#replay). It reads the expectation alone, or in order, which is after the ones before it:

  | pair | first | then |
  |:-:|---|---|
  | 1 | in order | alone |
  | 2 | alone | in order |
  | 3 | in order | alone |

- **The first extra reading that differs from the earlier reading of its kind ends the search, and the cause is the run.** When none differs, an expectation is the cause, and the case gets `[readings-differ]`. The case gets that line too when an extra run gives no reading. A refused fork gives none, and no extra run follows one that left a stock changed. The case also gets that line when [purba asks for no replay](a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md#decision-outcome).

  An extra run whose process ends before its reading counts as one that raised, as [each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) says of a replay. An extra run can reach its time limit, meet an interrupt, or give a project error. The case then gets the line that any replay gives it. [A failure's kind is what the part that first sees it observes](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) holds that line.
- **Where the run is the cause, the case keeps its outcome, and a line under it names the breach.** The line gives the case's own reading, then what another run gave, then where to look:

  ```text
  test_guests.py::test_the_first_guest_is_the_only_one passed
  test_guests.py::test_the_first_guest_is_the_only_one project error: [not-repeatable] assert book.count == 1 holds, and reads 2 when purba runs the test again: look for a random value, a clock, a race or what the first run left behind
      a test can suppress it above its def: # purba: suppress[not-repeatable] <reason>
  1 case: 1 passed; 1 project error
  ```

  Where the expectation did not hold in the case, the line reads `does not hold, and holds when purba runs the test again`, with the same end.

  A fork that reads an expectation alone sends no value, and it runs no test again. So where only that fork read otherwise, the words are `holds, and does not hold when purba reads it again`, or `does not hold, and holds when purba reads it again`. The end is the same. Where only that fork raised, the line ends `and raises when purba reads it again`, with no hint.
- **Where the other run raised, the line names the exception and gives no hint.** Its message and its place stand below, as under a `raised` line:

  ```text
  test_till.py::test_a_new_till_is_open_and_empty project error: [not-repeatable] assert till.money == 0 holds, and raises FileExistsError when purba runs the test again
      a test can suppress it above its def: # purba: suppress[not-repeatable] <reason>
      FileExistsError: [Errno 17] File exists: '/var/lib/shop/till.lock'
      raised in __init__() at shop/till.py:12
  ```

- **The run exits 1 when the case failed, and 4 when it passed.** Either way, `.purba/failed.q` holds the case, as [purba picks a test by its name, and the tests of a run by one query](purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md#decision-outcome) says.
- **`not-repeatable` sits in the [practice tier](../../CONTEXT.md#practice-tier), so a test can suppress it with a reason.** `[readings-differ]` stays outside it. purba still makes the extra runs under a [suppression](../../CONTEXT.md#suppression), because only they tell the two apart.
- **purba never calls a suppression of `not-repeatable` unused.** A test that does not repeat can agree with itself in one run. If purba called its suppression unused, each such run would fail.
- **purba leaves `uuid4` and `secrets` as they are.** A replay draws its own values from them.

[Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) holds when purba reads an expectation alone.
[A failure's kind is what the part that first sees it observes](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) gives the case its line.
[A suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) holds the tier of each check.
[A line of a breach starts with its test, and a replay names its expectation on the row under it](a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it.md#decision-outcome) gives this line no such row.

**Downside:**

- **Each extra run repeats what the act writes outside purba's reach.**
- **Where an expectation is the cause, all 6 extra runs happen.** A slow test then takes several times as long.
- **purba can still name the wrong cause.** The readings of a test that does not repeat can agree by chance.
- **A test that repeats gets the line where a fork of the case reads otherwise than a replay.** Code that compares `os.getpid()` can do that, and so can a function of `os.register_at_fork`. The hint then names no true cause. This is an exception to [purba is always strict](purba-is-always-strict.md#decision-outcome).
- **No line does not mean that a test repeats.** purba looks only where two readings of one run differ. It reads the first expectation of a test once, so a test with one expectation never gets the line.
- **A cause that is fixed before the case starts gives no line.** The order of a `set` of strings is such a cause. [purba seeds each generator that a test leaves unseeded](purba-seeds-each-generator-that-a-test-leaves-unseeded.md#decision-outcome) makes the seed of a run repeat that order.
- **The hint names four causes, and on a race or a `uuid4` the fourth is one more false lead.**
- **Where the process of the other run died, or only a fork raised, the line names no exception and gives no hint.**
- **A long value fills the line.** [A failed expectation shows its expected value and its reading](a-failed-expectation-shows-its-expected-value-and-its-reading.md#decision-outcome) shows each value whole.
- **No run printed either block above whole.** The prototype has no row that says where a test suppresses the check. The first block leaves out the command that the run prints. In the run of the second block, the file sat in the temporary directory. [Each replay gets one of its own](a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md#decision-outcome), so such a file is no cause.
- **No rating scored three parts of these lines.** They are the row that says where a test suppresses the check, the words `when purba reads it again`, and a `raises` with no exception.
- **No run had a stock, an `async` test, a real suite, or more than one case at a time.**

## Confirmation

`mise run test:wheel` checks in `tests/not_repeatable.bats` the line under a case that passed and under one that failed, and the exit code of each.
It also checks there an extra run that reads otherwise, raises, reaches an assert, cannot build a stock or leaves a stock changed.
`mise run test:rust` checks in `crates/execution/src/outcome.rs` which run purba asks for next, and what each other end of an extra run gives. No test there starts a process.

[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) puts the extra runs in the module `outcome` of execution.
[The outcome asks for the next reading](the-outcome-asks-for-the-next-reading.md#decision-outcome) says how that module asks for each one.
Reporting's design in depth builds the line that says where a test suppresses a check.

[What does purba do when a replay draws other values than its case, from a source that no seed reaches, such as `uuid4`?](https://github.com/kalonji-tools/purba/issues/1836) decided this record.

## Evidence

- **[run-again-prototype](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/run-again-prototype/).** The agent's findings on [Can purba tell a test that gives another reading on each run from an expectation that changes the next one?](https://github.com/kalonji-tools/purba/issues/1915), as they read on 2026-12-28, and files of `proto/1915/` at `ec0c2ae2`. `README.md` says how the prototype works and what each script does. It names `raw/` and `scenarios/` for files that sit beside it here. The copy leaves out `screens.sh`, its output, and each scenario that no row links.
- **[first-line-rating](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/first-line-rating/).** The agent's findings on [How do raters who know nothing of the design score the line of a test that gives another reading on each run, with and without words that say where to look, and the name of its check?](https://github.com/kalonji-tools/purba/issues/1916), as they read on 2026-12-28, and files of `proto/1916/` at `ec0c2ae2`. Three raters of one model scored it, and the agent wrote each test but the raters' own. `order.sh` then counted the cause that purba names with each order of the pairs.
- **[second-line-rating](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/second-line-rating/).** The agent's findings on [How do raters who know nothing of the design score a fix for each gap in the line of a test that gives another reading on each run, called `not-repeatable`?](https://github.com/kalonji-tools/purba/issues/1918), as they read on 2026-12-28, and files of `proto/1918/` at `ec0c2ae2`. Three raters of one model scored it, and one of them had notes on purba in its context. The agent wrote each fix, and each test but the raters' own. Each `*.full-fix.txt` is a screen that the prototype printed. `fork.sh` ran `test_uuid_reading.py` 400 times.
- **[repeat-limits-probe](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/repeat-limits-probe/).** The agent's three probes on the pull request [docs(decisions): name a test that does not repeat](https://github.com/kalonji-tools/purba/pull/1919), as they read on 2026-12-28. Each ran on a wheel of `ec0c2ae2`.
- **[repeat-decision](../evidence/a-test-that-does-not-repeat-is-a-breach-of-its-case/repeat-decision/).** The agent's spec on [What does purba do when a replay draws other values than its case, from a source that no seed reaches, such as `uuid4`?](https://github.com/kalonji-tools/purba/issues/1836), as it read on 2026-12-28. It reads `main` at `ed50e64b`. The person agreed to it.
