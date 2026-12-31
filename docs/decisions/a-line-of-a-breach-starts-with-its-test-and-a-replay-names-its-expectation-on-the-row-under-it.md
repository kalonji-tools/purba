# A line of a breach starts with its test, and a replay names its expectation on the row under it

## Context and Problem Statement

Records leave the layout of a line of a breach to the design in depth of assertion.
They hold a breach in a replay, a stock's method that raised, and a process that a case left alive.

| fact | source |
|---|---|
| three records leave the layout of these lines to the design in depth of assertion | [the record of a replay, L109](https://github.com/kalonji-tools/purba/blob/59d7169b/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md?plain=1#L109), [L121](https://github.com/kalonji-tools/purba/blob/59d7169b/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md?plain=1#L121); [the record of a stock's undo, L81](https://github.com/kalonji-tools/purba/blob/59d7169b/docs/decisions/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md?plain=1#L81), [L136](https://github.com/kalonji-tools/purba/blob/59d7169b/docs/decisions/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md?plain=1#L136); [the record of a child left alive, L71](https://github.com/kalonji-tools/purba/blob/59d7169b/docs/decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md?plain=1#L71) |
| on `main`, a stock's method that raised, a fingerprint that raised and a stock left changed each give `<test> project error: <reason>` under the line of the case; a blocked case names the case that left the stock | [`tests/stock.bats` L44-L62](https://github.com/kalonji-tools/purba/blob/59d7169b/tests/stock.bats#L44-L62), [L293-L305](https://github.com/kalonji-tools/purba/blob/59d7169b/tests/stock.bats#L293-L305), [L380-L386](https://github.com/kalonji-tools/purba/blob/59d7169b/tests/stock.bats#L380-L386) |
| on `main`, a replay whose build stops gives the line of the case's build, with no expectation; a raise in the undo of a replay prints nothing; a replay takes no fingerprint after its `restore`; no command checks a child left alive | [`tests/stock.bats` L582-L590](https://github.com/kalonji-tools/purba/blob/59d7169b/tests/stock.bats#L582-L590); [the record of a stock's undo, L137-L139](https://github.com/kalonji-tools/purba/blob/59d7169b/docs/decisions/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md?plain=1#L137-L139); [the record of a replay, L111](https://github.com/kalonji-tools/purba/blob/59d7169b/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md?plain=1#L111); [the record of a child left alive, L96](https://github.com/kalonji-tools/purba/blob/59d7169b/docs/decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md?plain=1#L96) |
| two records sketch the line with no test | [the record of a stock's undo, L72-L79](https://github.com/kalonji-tools/purba/blob/59d7169b/docs/decisions/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md?plain=1#L72-L79); [the record of a child left alive, L67-L69](https://github.com/kalonji-tools/purba/blob/59d7169b/docs/decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md?plain=1#L67-L69) |
| a line directly under the refusal of a check in the practice tier says where a test suppresses it; one refusal that names several checks is one line, joined by "; " | [the record of that line, L34-L47](https://github.com/kalonji-tools/purba/blob/59d7169b/docs/decisions/the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it.md?plain=1#L34-L47) |
| `process-left-alive`, `temporary-directory-left` and `file-left-in-tree` sit in the practice tier; `stock-left-changed` is never suppressed | [the record of a suppression, L54-L55](https://github.com/kalonji-tools/purba/blob/59d7169b/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L54-L55) |
| criterion 8, what the line tells, 5 best: in each rater's table, the four layouts score the same on each seed: 5.00, 5.00, 3.00 and 4.33; on seed 4, pytest scores 5.00 | [README.md L31-L38 at cbe2c863](../evidence/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it/breach-layout-blind-rating/README.md#the-scores) |
| seed 4, each layout: the count line says `1 refused · 1 project error` for one fault, and the case's two checks that held are gone (3 of 3); the runner marks the case refused, where `main` counts it blocked | [README.md L48 at cbe2c863](../evidence/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it/breach-layout-blind-rating/README.md#strong-and-weak-points), [README.md L76-L77 at cbe2c863](../evidence/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it/breach-layout-blind-rating/README.md#how-it-ran) |
| "main": a search for the mark of a breach loses the expectation that the replay read (rater 1); on seed 3, 24 lines repeat, one for each process (raters 2 and 3) | [README.md L49 at cbe2c863](../evidence/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it/breach-layout-blind-rating/README.md#strong-and-weak-points) |
| "indented": no line of a breach names its case (3 of 3); six lines under one test cannot be tied to its three cases (rater 2) | [README.md L50 at cbe2c863](../evidence/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it/breach-layout-blind-rating/README.md#strong-and-weak-points) |
| "tail": a line of about 150 characters (raters 1 and 3); the words follow the message of the exception after a comma, and blur where it ends (rater 2) | [README.md L51 at cbe2c863](../evidence/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it/breach-layout-blind-rating/README.md#strong-and-weak-points) |
| "joined": on seed 3, 12 lines and not 24 (3 of 3), and a count of project errors that equals the number of cases (raters 1 and 3) | [README.md L52 at cbe2c863](../evidence/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it/breach-layout-blind-rating/README.md#strong-and-weak-points) |
| criterion 8, for a replay in order whose undo raises, whose build raises and whose undo leaves a change: `as purba ran the test again, up to <expectation>` scored 4.00, 4.33 and 4.00; `as purba read <expectation> after the ones before it` 3.00, 2.67 and 3.00; `as purba read <expectation>` 3.00, 2.67 and 2.67; no row 2.33, 2.00 and 2.00 | [README.md L38-L43 at a5bf3af5](../evidence/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it/in-order-row-rating/README.md#the-scores) |
| criterion 8, for a replay of one expectation alone whose build raises, whose undo leaves a change and whose undo raises: `as purba ran the test again, for <expectation> alone` scored 4.00, 3.33 and 4.00; `as purba ran the test again, and read <expectation> alone` 3.67, 3.33 and 4.00; `as purba read <expectation> alone`, as on `main`, 2.67, 2.33 and 3.00 | [README.md L39-L43 at a5bf3af5](../evidence/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it/alone-row-rating/README.md#the-scores) |
| where the build of a stock raises, a row that says that the replay read an expectation is false, because it read nothing (3 of 3) | [README.md L50-L51 at a5bf3af5](../evidence/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it/alone-row-rating/README.md#what-the-raters-said) |
| one child still alive is one breach of the case | [the record of a child left alive, L57](https://github.com/kalonji-tools/purba/blob/59d7169b/docs/decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md?plain=1#L57) |

## Considered Options

- **The line under the line of the case, with no test, as the records sketch it ("indented").** No line of a breach names its case, and a rater could not tie the lines under one test to its cases.
- **The expectation at the end of the line ("tail"), as `main` puts it in the line of a fork that a wait took ([`tests/kinds.bats` L717-L719](https://github.com/kalonji-tools/purba/blob/59d7169b/tests/kinds.bats#L717-L719)).** The words follow the message of an exception after a comma, and blur where it ends. The line runs long.
- **The line number of the expectation alone.** It sends the tester to the file.
- **One line for each process that a case leaves alive ("main"), as the record of a child left alive counted one breach for each child.** The lines of a case repeat its test and its kind. Each line also takes its own line that says where a test suppresses the check.
- **`as purba read <expectation> after the ones before it`, for a replay in order.** It also describes the case's own process, and does not say that this is a second run.
- **`as purba read <expectation>`, or no row, for a replay in order.** The first can mean a reading alone. With no row, nothing says which run failed.
- **`as purba ran the test again, and read <expectation> alone`.** It is false where the build of a stock raises.
- **`as purba read <expectation> alone`, as on `main`.** It is false where the build of a stock raises. It does not say that this is a second run.
- **The row of a replay's expectation above the line that says where a test suppresses the check.** It moves that line from directly under the refusal, where the record of that line puts it.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** assertion, errors

**A line of a breach starts with its test, and a replay names its expectation on the row under it.**
It won because the raters scored each layout the same on what its lines tell.
It keeps the test on each line, and the line short.
It also gives a case one line for the processes that it leaves alive.

On a build that raises in a replay, pytest scored higher.
The raters marked down a count of refused, which only the prototype printed.
They also missed the checks that held, which `main` leaves out when a build stops in a replay.

- **Each line of a breach starts with its test, as `<test> project error: <reason>`.** Where the case keeps its outcome, the line sits under the line of the case. A search for the test finds each line of its breaches. Where purba names no case as the cause, the line of a `Shared` stock starts with the module, as [the cases of a run can share one stock](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) says. The line of a file that changed while cases ran side by side starts with the module too, as [Side by side, purba charges no case with a changed file](side-by-side-purba-charges-no-case-with-a-changed-file.md#decision-outcome) says.
- **The row under a line that a replay gives says that purba ran the test again, and names the expectation that the replay read.** It reads `as purba ran the test again, for <expectation> alone`. Where the replay read the expectations before it too, it reads `as purba ran the test again, up to <expectation>`. Only the line that says where a test suppresses a check of the [practice tier](../../CONTEXT.md#practice-tier) sits above it. Each other row of the line follows it. The line of [a test that does not repeat](a-test-that-does-not-repeat-is-a-breach-of-its-case.md#decision-outcome) names its expectation itself, and gets no such row.
- **The processes that a case leaves alive share one line, and "; " joins them.** One process keeps the words that an earlier rating scored, in [issuecomment-7675066128.md L3, L13, L19](../evidence/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it/case-name-line-rating/issuecomment-7675066128.md). Several take the words that the rating of this layout scored, in [issuecomment-7881323476.md L5, L13](../evidence/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it/breach-layout-rating-resolution/issuecomment-7881323476.md). A process that the case's load leaves alive takes the words of the load, as [a load that leaves a process alive makes each test load its module, and the process is a breach of each case](a-load-that-leaves-a-process-alive-makes-each-test-load-its-module-and-the-process-is-a-breach-of-each-case.md#decision-outcome) says. The line is one breach of the case, as [the record of a child left alive](purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md#decision-outcome) says.
- **The line names its kind after the test,** as `<test> project error: [process-left-alive] …`.
- **The line of a case that a stock blocks names the case that left the stock, and no replay.**
- **A build that stops in a replay gives the line of its case, which is blocked.** The row under it names the expectation too.
- **A file that the walk after the last replay finds gives a line that names the case alone.** When [each test loads its module](cases-run-one-at-a-time-if-each-test-loads-the-module.md#decision-outcome), purba walks after each replay, so the line names the expectation.

```text
tests/test_blog.py::test_update passed
tests/test_blog.py::test_update project error: UsersDb.restore raised OperationalError: database is locked
    as purba ran the test again, for assert post['title'] == 'updated' alone
    raised in restore() at tests/test_blog.py:47
tests/test_blog.py::test_create passed
tests/test_blog.py::test_create project error: [stock-left-changed] UsersDb after restore at tests/test_blog.py:45
    as purba ran the test again, up to assert count == 2
    expected  []
    reading   [(1, 'created')]
tests/test_blog.py::test_create project error: [not-repeatable] assert count == 2 holds, and reads 3 when purba runs the test again: look for a random value, a clock, a race or what the first run left behind
    a test can suppress it above its def: # purba: suppress[not-repeatable] <reason>
tests/test_blog.py::test_delete blocked: tests/test_blog.py::test_create left UsersDb changed
tests/test_blog.py::test_index passed
tests/test_blog.py::test_index project error: [process-left-alive] the case left 2 processes alive (pid 4242: python -m http.server 0 --bind 127.0.0.1; pid 4243: a fork of the case's process), which are ended
    a test can suppress it above its def: # purba: suppress[process-left-alive] <reason>
```

[A replay runs to the end of its test and undoes each stock, and what it leaves is a breach of its case](a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md#decision-outcome) holds each breach of a replay.
[Fixtures undoes stocks in reverse order, and a stock's method that raises is a project error](fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md#decision-outcome) holds the words of a stock's method that raised.

**Downside:**

- **A search for `project error` misses the expectation that a replay read,** which sits on the row under the line.
- **A case that leaves many processes alive gives one long line.**
- **The row of a replay's expectation is the second row under a check of the practice tier, and the first under any other line.**
- **`up to` can seem to leave out the expectation that it names.**
- **`for` does not say how much of the test the replay read.**
- **Where the build of a stock raises in a replay, the row names an expectation that the replay did not reach.**
- **No rating scored the line that says where a test suppresses a check beside a line of a breach.** Its place above the row of a replay's expectation, and under a line that joins processes, is a judgement.

## Confirmation

`mise run test:wheel` checks in `tests/stock.bats` that each line of a stock's undo in the case starts with its test.
It checks a `restore` that raised, a fingerprint that raised and a stock left changed.
It checks that the line of a blocked case names the case that left the stock.
It checks that each line of a replay names its expectation on the row under it.
It checks a build that stops, a `restore` that raised and a stock left changed.

`mise run test:wheel` checks in `tests/not_repeatable.bats` the row of a replay that read the expectations before its own.
It checks in `tests/process_left_alive.bats` the line of one process, of several, and of the load beside the case.

Reporting's design in depth builds the line that says where a test suppresses a check.

[What layout do the lines of a breach take: in a replay, of a stock's method that raised, and of a process left alive?](https://github.com/kalonji-tools/purba/issues/1606) decided the layout.
[What does the row under a line of a breach say, when the replay read the expectations before its own?](https://github.com/kalonji-tools/purba/issues/1921) and [Does the row under a line of a breach say that purba ran the test again, when the replay read one expectation alone?](https://github.com/kalonji-tools/purba/issues/2004) decided the words of the row.

## Evidence

- **[breach-layout-blind-rating](../evidence/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it/breach-layout-blind-rating/).** The report of a blind rating of four layouts of the lines of a breach, beside pytest and oxitest. Three raters, each in a fresh context, seeded four faults one at a time, and scored each version.
- **[case-name-line-rating](../evidence/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it/case-name-line-rating/).** The agent's resolution of [How do raters who know nothing of the design score a line that names the case that left a process alive, beside the line of the later case that the process breaks?](https://github.com/kalonji-tools/purba/issues/1495), as it read on 2026-12-13. On what the line tells, three raters gave the line of a process left alive 4.00, and pytest and oxitest 2.00.
- **[breach-layout-rating-resolution](../evidence/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it/breach-layout-rating-resolution/).** The agent's resolution of [How do raters who know nothing of the design score the layout of the lines of a breach: the test at the head of each line, a row that names the expectation of a replay, and a line for each process left alive?](https://github.com/kalonji-tools/purba/issues/1637), as it read on 2026-12-20. Three raters scored four versions blind, beside pytest and oxitest, and the four tied on each seed.
- **[in-order-row-rating](../evidence/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it/in-order-row-rating/).** The report and the means of a blind rating of 2026-12-30. It scored four rows under a line of a replay that read the expectations in order. Three raters, fresh agents of one model, scored each row beside pytest and oxitest. Each scored tests that the agent wrote, and one test of its own. The raters' reports, the prompt and the tests are in `proto/1921` of the branch `proto/2004-replay-alone-row`, at `a5bf3af5`.
- **[alone-row-rating](../evidence/a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it/alone-row-rating/).** The report and the means of a second blind rating of that day. It scored three rows under a line of a replay that read one expectation alone. It ran as the first one did. The rest is in `proto/2004` of the same branch.
