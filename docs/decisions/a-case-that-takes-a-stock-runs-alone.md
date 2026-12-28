# A case that takes a stock runs alone

## Context and Problem Statement

[purba can run the cases of a module side by side from the module's zygote, and runs the modules in turn](purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md#decision-outcome) lets one [zygote](../../CONTEXT.md#zygote) fork up to N [cases](../../CONTEXT.md#case) of its module at once.
No title on `main` says which cases may run beside a case that takes a [stock](../../CONTEXT.md#stock).
That is a judgement.

| fact | source |
|---|---|
| after the load, the zygote of the prototype reads the signature of each test, follows each `use(…)` default, calls no fixture, and names each test that reaches the class of a stock | [`issuecomment-8089245929.md` L15](../evidence/a-case-that-takes-a-stock-runs-alone/joint-prototype/issuecomment-8089245929.md), [`0fead672.diff` L130-L132](../evidence/a-case-that-takes-a-stock-runs-alone/joint-prototype/0fead672.diff) |
| where a case that takes a stock runs alone, 20 runs of `tests/stock` gave one summary at N=1, N=4 and N=16 | [`final-t2.txt` L21-L24 at `e169c440`](../evidence/a-case-that-takes-a-stock-runs-alone/joint-prototype/final-t2.txt), [`README.md` L13 at `e169c440`](../evidence/a-case-that-takes-a-stock-runs-alone/joint-prototype/README.md) |
| at N=4, where a case that takes a stock ran beside the others, 20 runs gave six summaries, and `main` gave one; a later 20 runs of the same commit gave two | [`issuecomment-8066871512.md` L9, L85](../evidence/a-case-that-takes-a-stock-runs-alone/side-by-side-prototype/issuecomment-8066871512.md), [`final-t2.txt` L25 at `e169c440`](../evidence/a-case-that-takes-a-stock-runs-alone/joint-prototype/final-t2.txt), [`issuecomment-8089245929.md` L5, L17](../evidence/a-case-that-takes-a-stock-runs-alone/joint-prototype/issuecomment-8089245929.md) |
| on the wheel of `078d703f`, 200 tests of 20 ms, 20 of which take a stock, took 4,871 ms at N=1, 1,954 ms at N=4 and 1,075 ms at N=16, the median of 5 runs | [`final-t2.txt` L1, L36, L43-L45 at `e169c440`](../evidence/a-case-that-takes-a-stock-runs-alone/joint-prototype/final-t2.txt), [`README.md` L4-L5 at `e169c440`](../evidence/a-case-that-takes-a-stock-runs-alone/joint-prototype/README.md), [`issuecomment-8089245929.md` L10](../evidence/a-case-that-takes-a-stock-runs-alone/joint-prototype/issuecomment-8089245929.md) |
| of those, the 20 tests that take a stock run one at a time, so they take 400 ms at each count: a sum of 20 times 20 ms, and not a measure | [`final-t2.txt` L43-L45 at `e169c440`](../evidence/a-case-that-takes-a-stock-runs-alone/joint-prototype/final-t2.txt), [`0fead672.diff` L80-L88](../evidence/a-case-that-takes-a-stock-runs-alone/joint-prototype/0fead672.diff) |
| with what the prototype adds, a run at N=4 and at N=16 gives the screen of N=1 | [`issuecomment-8089310632.md` L3](../evidence/a-case-that-takes-a-stock-runs-alone/joint-prototype/issuecomment-8089310632.md) |
| a changed stock blocks a later case that takes it directly, through the default of a fixture, or through another stock | [the record of a stock's undo, L129 at `314b40ab`](https://github.com/kalonji-tools/purba/blob/314b40ab/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L129) |
| a `Samples` stock blocks no case, and a reading that changed a stock is a breach of its case | [the record of a stock's undo, L130-L131 at `314b40ab`](https://github.com/kalonji-tools/purba/blob/314b40ab/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L130-L131) |
| `Server.sample` returns `"url"` in each case | [`tests/stock/stocks.py` L13-L16 at `314b40ab`](https://github.com/kalonji-tools/purba/blob/314b40ab/tests/stock/stocks.py#L13-L16) |
| a load that leaves a file descriptor, a shared mapping or a thread makes each test load the module in its own process | [the record of such a load, L34-L35 at `314b40ab`](https://github.com/kalonji-tools/purba/blob/314b40ab/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md?plain=1#L34-L35) |
| no tester writes a new form to set the count | [the record of cases at once, L57 at `314b40ab`](https://github.com/kalonji-tools/purba/blob/314b40ab/docs/decisions/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once.md?plain=1#L57) |
| an answer that picks or changes a form owes a blind rating | [a form that a tester meets is rated blind before it is decided, L28 at `314b40ab`](https://github.com/kalonji-tools/purba/blob/314b40ab/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L28) |

## Considered Options

- **The tests that take a stock run one at a time in one lane, and the other cases run beside them.** No probe measured it. A case beside them can change a stock's file without the stock, and purba then charges the case that took the stock. That charge is a judgement. A file that changes while a case runs is the question of [Which case does the walk of the tree charge with a file that changed while cases ran side by side?](https://github.com/kalonji-tools/purba/issues/1806)
- **The cases of one stock run in turn, and other cases run beside them.** Two stocks over one file race, and purba cannot see that they share it. That is a judgement.
- **"Later" means a case that starts after the stock's outcome.** Where a case that takes a stock ran beside the others, runs of one commit gave different summaries.
- **A case tells purba that it takes a stock as it opens the stock.** It already runs beside other cases.
- **The tester marks the test.** It is a new form, and no tester writes a new form.
- **A test that takes a `Samples` stock runs beside other cases.** Two cases at once can get the same value, and purba cannot see before the fork whether the values differ.
- **A line under the summary, such as `3 took a stock, ran alone`.** The screen at N=4 then differs from the screen at N=1, where the prototype gave the same screen at both. The line is a new form, which a blind rating scores first.
- **Each test of a module that a load sends to a zygote that loads nothing runs alone.** The count drops to one there, and no line says so. It also decides [May the cases of a module whose load leaves a process alive run side by side?](https://github.com/kalonji-tools/purba/issues/1843) from here.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution

**A case that takes a stock runs alone.**
Where a case that takes a stock ran alone, each count gave the same summary in each run.
No build lands on today's execution.

- **purba starts a case that takes a stock after each earlier case ends, and starts no other case of the module until it ends. So "later" in [the record of a run, L41 at `314b40ab`](https://github.com/kalonji-tools/purba/blob/314b40ab/docs/decisions/execution-runs-the-modules-of-a-run.md?plain=1#L41) keeps the order of the tests, as on `main`.** A case beside a case that takes a stock can change the stock's file, and purba then charges the wrong case. That charge is a judgement. Where the next test takes no stock, purba starts it as soon as a case ends, as [purba starts the next test when a case ends, and prints the lines of the cases in the order of the tests](purba-starts-the-next-test-when-a-case-ends-and-prints-the-lines-of-the-cases-in-the-order-of-the-tests.md#decision-outcome) says.
- **purba knows before it forks which tests take a stock.** After the load, the zygote reads the signature of each test and follows each `use(…)` default. It calls no fixture. It names each test that reaches the class of a stock directly, through the default of a fixture, or through another stock. A changed stock blocks a later case in the same ways ([the record of a stock's undo, L129 at `314b40ab`](https://github.com/kalonji-tools/purba/blob/314b40ab/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L129)). purba can then hold back a case that takes a stock until each earlier case ends.
- **A test that takes a `Samples` stock runs alone too, though a `Samples` stock blocks no later case ([the record of a stock's undo, L130 at `314b40ab`](https://github.com/kalonji-tools/purba/blob/314b40ab/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L130)).** Each case gets its value in a fork of the zygote, so two cases at once can get the same value. `Server.sample` returns `"url"` in each case.
- **No line says that a case ran alone.** A run at N=4 then gives the screen of N=1.
- **Where a load sends a module to a zygote that loads nothing, the first zygote names the tests that take a stock before it ends.** A case that takes a stock then runs alone in the zygote that loads nothing too. Otherwise each test of such a module runs alone, and no line says so.

The walk of the prototype names a test where it meets a broken class of a stock ([`0fead672.diff` L132, L139-L141](../evidence/a-case-that-takes-a-stock-runs-alone/joint-prototype/0fead672.diff)).
It also names a test where it passes its limit of depth ([L136-L138](../evidence/a-case-that-takes-a-stock-runs-alone/joint-prototype/0fead672.diff)).
It finds no stock through a callable whose signature `inspect` cannot read ([`0fead672.diff` L143-L150](../evidence/a-case-that-takes-a-stock-runs-alone/joint-prototype/0fead672.diff)).
The build decides each of these.

**Downside:**

- **A module whose tests each take a stock saves nothing when the count rises.** That is a judgement. The row of the 200 tests gives the times where some tests take a stock. The row of the tests among them that take a stock gives a sum, and not a measure.
- **A test whose `Samples` stock gives a new value in each case still runs alone.** That is a judgement.
- **The walk names a test, not a case.** A case that gives the stock's parameter a value of its own still runs alone ([`0fead672.diff` L131-L132](../evidence/a-case-that-takes-a-stock-runs-alone/joint-prototype/0fead672.diff)).
- **No line tells the tester why a raised count saved less time.**
- **No probe ran a test that takes a stock in a module that a load sends to a zygote that loads nothing.** The prototype writes the list of the tests that take a stock only in the first zygote. With no list, it runs each test alone ([`0fead672.diff` L26-L28, L100-L101](../evidence/a-case-that-takes-a-stock-runs-alone/joint-prototype/0fead672.diff)).

## Confirmation

No command checks it yet.
[What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides which part holds it.
After a load that leaves a process alive, the cases of its module run one at a time, as [cases run one at a time if a load leaves a process alive](cases-run-one-at-a-time-if-a-load-leaves-a-process-alive.md#decision-outcome) says. [May the cases of a module whose load leaves a thread, a file descriptor or a shared mapping run side by side?](https://github.com/kalonji-tools/purba/issues/1857) decides whether the cases run side by side after any other load that sends a module to a zygote that loads nothing. The item on such a module under Decision Outcome holds only where the cases of that module run side by side.
[purba runs one case of a module at a time, unless a flag, a variable or the project raises `cases-at-once`](purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once.md#decision-outcome) leans on this record, where a test that cannot run beside another takes a stock.

[Which cases may run beside a case that takes a stock?](https://github.com/kalonji-tools/purba/issues/1805) decided this record.
[Are the cases of a module side by side worth building, once execution follows their rules?](https://github.com/kalonji-tools/purba/issues/1812) measured it.

## Evidence

- **[stock-alone-answers](../evidence/a-case-that-takes-a-stock-runs-alone/stock-alone-answers/).** The agent's table of the answers on [Which cases may run beside a case that takes a stock?](https://github.com/kalonji-tools/purba/issues/1805), as it read on 2026-12-27.
- **[stock-alone-decision](../evidence/a-case-that-takes-a-stock-runs-alone/stock-alone-decision/).** The agent's spec on [Which cases may run beside a case that takes a stock?](https://github.com/kalonji-tools/purba/issues/1805), as it read on 2026-12-27. It reads `main` at `314b40ab`.
- **[joint-prototype](../evidence/a-case-that-takes-a-stock-runs-alone/joint-prototype/).** The agent's findings and answer on [Are the cases of a module side by side worth building, once execution follows their rules?](https://github.com/kalonji-tools/purba/issues/1812), as they read on 2026-12-27. It holds `README.md` and `raw/final-t2.txt` of the branch `proto/1812-joint` at `e169c440`. `README.md` L4-L5 says that `final-t2.txt` ran on the wheel of `078d703f`, on CPython 3.13.13, on Linux. `0fead672.diff` is the output of `git show 0fead672`, the commit that names the tests that take a stock and runs each alone.
- **[side-by-side-prototype](../evidence/a-case-that-takes-a-stock-runs-alone/side-by-side-prototype/).** The agent's answer to [How much time does purba save when it runs modules or cases side by side, and what breaks in its Rust code?](https://github.com/kalonji-tools/purba/issues/1802), as it read on 2026-12-27. It times a grid of 960 tests on `main` and on a prototype that runs cases side by side, and probes what breaks.
