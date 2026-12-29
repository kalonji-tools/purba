# purba starts the next test when a case ends, and prints the lines of the cases in the order of the tests

## Context and Problem Statement

[purba can run the cases of a module side by side from the module's zygote, and runs the modules in turn](purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md#decision-outcome) lets one [zygote](../../CONTEXT.md#zygote) fork up to N [cases](../../CONTEXT.md#case) of its module at once.
[purba runs one case of a module at a time, unless a flag, a variable or the project raises `cases-at-once`](purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once.md#decision-outcome) says what raises N above one.
No title on `main` says which test starts when a case ends, or in which order the lines of the cases print.
That is a judgement.

| fact | source |
|---|---|
| on the wheel of `078d703f`, a first test of 1 s and 39 tests of 50 ms took 1,044 ms at N=4 and at N=16 where the next test starts as a case ends, the median of 5 runs | [`places.sh` L2, L9, L14-L15, L24-L25 at `e169c440`](../evidence/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests/joint-prototype/places.sh), [`places.txt` L1, L4-L5 at `e169c440`](../evidence/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests/joint-prototype/places.txt), [`README.md` L6 at `e169c440`](../evidence/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests/joint-prototype/README.md) |
| on the first-hour wheel, the wheel of `f33d7e71` by a judgement, the same tests took 1,531 ms at N=4 where test k starts as test k−4 ends, and 3,168 ms at N=1 | [`places.sh` L4-L5, L8, L22-L23 at `e169c440`](../evidence/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests/joint-prototype/places.sh), [`places.txt` L2-L3 at `e169c440`](../evidence/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests/joint-prototype/places.txt), [`README.md` L5, L15-L16, L25 at `e169c440`](../evidence/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests/joint-prototype/README.md) |
| where test k starts as test k−4 ends, the first test and the 9 tests that wait for it run one after another: 1,450 ms, a sum and not a measure | [`places.sh` L14-L15 at `e169c440`](../evidence/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests/joint-prototype/places.sh) |
| the side-by-side prototype runs test k where test k−N ran | [`README.md` L3 at `e169c440`](../evidence/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests/joint-prototype/README.md) |
| the joint prototype starts the next test as a case ends, and reads each case in the order of the tests | [`issuecomment-8089245929.md` L41](../evidence/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests/joint-prototype/issuecomment-8089245929.md), [`README.md` L16 at `e169c440`](../evidence/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests/joint-prototype/README.md) |
| on the wheel of `078d703f`, a folder of sync tests, async tests and 5 tests that hang, with a time limit of 1000 ms, gave the same output over 3 runs each at N=1, N=4 and N=16 | [`final-t2.txt` L1-L3 at `e169c440`](../evidence/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests/joint-prototype/final-t2.txt), [`README.md` L4-L5 at `e169c440`](../evidence/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests/joint-prototype/README.md) |
| on the wheel of `078d703f`, at N=4, 4 tests that print 3 lines each gave the screen of N=1 | [`final-t2.txt` L1, L26-L27 at `e169c440`](../evidence/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests/joint-prototype/final-t2.txt), [`README.md` L4-L5 at `e169c440`](../evidence/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests/joint-prototype/README.md) |
| a case that takes a stock starts once each earlier case ends | [the record of a case that takes a stock, L46 at `cad75910`](https://github.com/kalonji-tools/purba/blob/cad75910/docs/decisions/a-case-that-takes-a-stock-runs-alone.md?plain=1#L46) |
| an answer that picks a form of the report of a run owes a blind rating | [a form that a tester meets is rated blind before it is decided, L34 at `cad75910`](https://github.com/kalonji-tools/purba/blob/cad75910/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L34) |
| purba stops a test that runs past a time limit; without one, a test that hangs while nobody sends an interrupt keeps the run alive | [the record of the time limit, L32-L33 at `cad75910`](https://github.com/kalonji-tools/purba/blob/cad75910/docs/decisions/purba-stops-a-test-that-runs-past-a-time-limit.md?plain=1#L32-L33) |

## Considered Options

- **Test k starts when test k−N ends, as on the side-by-side prototype.** A slow test holds back each test that waits for it.
- **The lines print as the cases end.** No line waits, but the order changes from run to run. The screen at N=4 then differs from the screen at N=1. That order is a form of the report, which a blind rating scores first.
- **A line says that purba waits for a case, such as `purba: waiting on test_0 (12 s), 300 cases ended`.** It is a new form, which a blind rating scores first. The screen at N=4 then differs from the screen at N=1.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution, interrupt handling

**purba starts the next test when a case ends, and prints the lines of the cases in the order of the tests.**
Where the next test started as a case ended, the run took about as long as its slow first test, at N=4 and at N=16.
The tests keep their order from run to run, so the lines keep their order too.
With the lines in the order of the tests, a run at N=4 gave the screen of N=1.
No build lands on today's execution.

- **A test that takes a stock still starts after each earlier case ends.** [A case that takes a stock runs alone](a-case-that-takes-a-stock-runs-alone.md#decision-outcome) holds that rule.
- **After a load that makes each test load the module, each case starts after the case before it, and each replay of that case, ends.** [Cases run one at a time if each test loads the module](cases-run-one-at-a-time-if-each-test-loads-the-module.md#decision-outcome) holds that rule.
- **A test that a suppression of `file-changed-in-tree` sits above starts after each earlier case ends, and no other case starts until it ends.** [Side by side, purba charges no case with a changed file](side-by-side-purba-charges-no-case-with-a-changed-file.md#decision-outcome) holds that rule.
- **No line says that purba waits for a case.** A case that hangs holds the line of each later case until the time limit stops the case that hangs. A folder with tests that hang gave the same output at N=1, N=4 and N=16 under a time limit. At N=1, a case that hangs holds the run in the same way.
- **A second interrupt prints the lines that wait, as [an interrupted run prints its count, and dies by the signal](an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome) says.**

[One case at a time has the debugger, and a line names the case at each stop](one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop.md#decision-outcome) says when purba holds each line back.

**Downside:**

- **A case that runs long holds the line of each later case, though the later case ended.** The screen stays still until the long case ends.
- **A SIGKILL to purba loses the line of each later case that ended while a case still ran.**
- **purba holds the outcome of each later case that ended while a case still runs.** In the prototype, purba asks the zygote for no more than a set count of tests ahead ([`README.md` L16, L23 at `e169c440`](../evidence/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests/joint-prototype/README.md)). The build decides how far ahead purba asks.
- **The times at N=4 of the two ways to start the next test come from two wheels.** The row of the sum rests on no wheel.

## Confirmation

No command checks it yet.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) puts it in the module `run` of execution.
[Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) builds it.

[Which test starts when a case ends, and in which order do the lines of the cases print?](https://github.com/kalonji-tools/purba/issues/1809) decided this record.
[Are the cases of a module side by side worth building, once execution follows their rules?](https://github.com/kalonji-tools/purba/issues/1812) measured the start of the next test and the order of the lines.

## Evidence

- **[next-test-answers](../evidence/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests/next-test-answers/).** The agent's table of the answers on [Which test starts when a case ends, and in which order do the lines of the cases print?](https://github.com/kalonji-tools/purba/issues/1809), as it read on 2026-12-27. Two marks at its end say that post passes 1 and 2 found breaches in it.
- **[next-test-decision](../evidence/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests/next-test-decision/).** The agent's spec on [Which test starts when a case ends, and in which order do the lines of the cases print?](https://github.com/kalonji-tools/purba/issues/1809), as it read on 2026-12-27. It reads `main` at `cad75910`. A mark at its end says that post pass 1 found breaches in it.
- **[joint-prototype](../evidence/purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests/joint-prototype/).** The agent's findings on [Are the cases of a module side by side worth building, once execution follows their rules?](https://github.com/kalonji-tools/purba/issues/1812), as they read on 2026-12-27. It holds `README.md`, `raw/places.txt`, `raw/final-t2.txt` and `scripts/places.sh` of the branch `proto/1812-joint` at `e169c440`. `places.sh` made `places.txt` L2-L3 on the first-hour wheel, and L4-L5 on the wheel that `README.md` L6 names `078d703f`. `21c6097e.diff` is the output of `git show 21c6097e`, the commit that starts the next test as a case ends.
