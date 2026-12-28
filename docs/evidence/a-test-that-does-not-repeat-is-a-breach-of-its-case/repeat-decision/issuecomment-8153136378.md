## Spec

**A test that gives another [reading](https://github.com/kalonji-tools/purba/blob/ed50e64b/CONTEXT.md?plain=1#L315-L317) when purba runs it again keeps its outcome, and a line under it names the breach `[not-repeatable]`.** The person decided it on 2026-12-28, in five rounds of this grilling, after [the prototype](https://github.com/kalonji-tools/purba/issues/1915#issuecomment-8152131071) and two blind ratings: [the picks of the first](https://github.com/kalonji-tools/purba/issues/1916#issuecomment-8152783877) and [of the second](https://github.com/kalonji-tools/purba/issues/1918#issuecomment-8153032919). Each purba line below is at `ed50e64b`. No line of `crates/` changes, and [What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides which part finds the cause.

Today such a test gets `[readings-differ]`, which blames the expectations before it and hides the outcome. In 40 runs of a test with a race, 10 of the 20 cases with that line had failed ([`main.txt` L16-L20](https://github.com/kalonji-tools/purba/blob/ec0c2ae2/proto/1915/raw/main.txt#L16-L20)).

### 1. One new record

[A new question gets a new record, L46](https://github.com/kalonji-tools/purba/blob/ed50e64b/docs/decisions/a-new-question-gets-a-new-record.md?plain=1#L46). [Each test runs in a process of its own, L46](https://github.com/kalonji-tools/purba/blob/ed50e64b/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L46) says that two readings that differ give a project error, and not what caused the difference.

**"A test that does not repeat is a breach of its case"** Area: execution, strictness.

- **When the two readings of an expectation differ, purba runs the test up to 6 more times to find the cause.** It does so for the first such expectation of the case. Each extra run is a [replay](https://github.com/kalonji-tools/purba/blob/ed50e64b/CONTEXT.md?plain=1#L339-L341). It reads the expectation in order, after the ones before it, or alone:

  | pair | first | then |
  |:-:|---|---|
  | 1 | in order | alone |
  | 2 | alone | in order |
  | 3 | in order | alone |

- **The first extra reading that differs from the earlier reading of its kind ends the search, and the cause is the run.** When none differs, an expectation is the cause, and the case gets `[readings-differ]` as today.
- **Where the run is the cause, the case keeps its outcome, and a line under it names the breach.** The line gives the case's own reading, then what another run gave, then where to look:

  ```text
  test_guests.py::test_the_first_guest_is_the_only_one passed
  test_guests.py::test_the_first_guest_is_the_only_one project error: [not-repeatable] assert book.count == 1 holds, and reads 2 when purba runs the test again: look for a random value, a clock, a race or what the first run left behind
      a test can suppress it above its def: # purba: suppress[not-repeatable] <reason>
  1 case: 1 passed; 1 project error
  ```

  Where the case did not hold, the line reads `does not hold, and holds when purba runs the test again`, with the same end.
- **Where the other run raised, the line names the exception and gives no hint.** Its message and its place stand below, as under a `raised` line:

  ```text
  test_till.py::test_a_new_till_is_open_and_empty project error: [not-repeatable] assert till.money == 0 holds, and raises FileExistsError when purba runs the test again
      a test can suppress it above its def: # purba: suppress[not-repeatable] <reason>
      FileExistsError: [Errno 17] File exists: '/var/lib/shop/till.lock'
      raised in __init__() at shop/till.py:12
  ```

- **The run exits 1 when the case failed, and 4 when it passed.** A case that passed gets no `rerun` line.
- **`not-repeatable` sits in the practice tier, so a test can suppress it with a reason.** `[readings-differ]` stays outside it. purba still makes the extra runs under a suppression, because only they tell the two apart.
- **purba never calls a suppression of `not-repeatable` unused.** A test that does not repeat can agree with itself in one run. In 215 of 400 runs of a test that draws a `uuid4`, no reading differed ([`order.txt` L2-L5](https://github.com/kalonji-tools/purba/blob/ec0c2ae2/proto/1916/order/order.txt#L2-L5)). Its suppression would fail each such run.
- **purba leaves `uuid4` and `secrets` as they are.** A replay draws its own values from them.
- **Considered Options.**
  - `[readings-differ]` as today: it hides a failure, and blames an expectation.
  - One line that names both causes: the tester must find out which one it is.
  - Compare the local values of the two runs: the wrong cause in 99 of 99 differences where the expectation draws ([findings](https://github.com/kalonji-tools/purba/issues/1915#issuecomment-8152125197)).
  - One or two pairs: the wrong cause in 28.5% and 7.7% of the differences, beside 1.8% for three.
  - Each pair the same way round: with a clock of 10 ms, the wrong cause in 31 of 104 differences, beside 0 of 104.
  - Hand the replay the `uuid4` that the case drew: it reaches no clock, no race and no file.
  - The names `runs-differ`, 3.33, and `flaky`, 3.00, beside 3.67.
  - No hint: 3.00, beside 4.00 on a race and on a `uuid4`. The hint without "what the first run left behind": 3.00, beside 4.00 on a count kept in a file. The name of the exception alone: 3.00, beside 5.00.
- **Downside.**
  - Each extra run repeats what the act writes outside purba's reach. A test left 2 rows in a file before, and leaves up to 8.
  - Where an expectation is the cause, all 6 extra runs happen. They took 124 ms for an act of 1 ms, and 1,276 ms for one of 200 ms.
  - purba can still name the wrong cause. With the second pair reversed, it did so in 4 of 433 differences that the run caused.
  - No line does not mean that a test repeats. purba looks only where two readings of one run differ.
  - A cause that is fixed for the life of a process gives no line, such as the order of a `set` of strings. [The spec of the seed](https://github.com/kalonji-tools/purba/issues/1835#issuecomment-8150712792) makes the seed of a run repeat that order.
  - The hint names four causes, and on a race or a `uuid4` the fourth is one more false lead (3 of 3 raters).
  - A long value fills the line, because [a value shows whole, at any length, L50](https://github.com/kalonji-tools/purba/blob/ed50e64b/docs/decisions/a-failed-expectation-shows-its-expected-value-and-its-reading.md?plain=1#L50).

### 2. Lines of other records that change

| record | today | with this decision |
|---|---|---|
| [a process of its own, L46](https://github.com/kalonji-tools/purba/blob/ed50e64b/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L46) | two readings that differ give a project error | links the new record for the cause |
| [the kinds, L53, L95 and L133](https://github.com/kalonji-tools/purba/blob/ed50e64b/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L95) | order 6: two readings that differ | order 6: where an expectation is the cause. Where the run is, the case keeps its line, and the breach stands under it |
| [the suppressions, L56](https://github.com/kalonji-tools/purba/blob/ed50e64b/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L56) | the practice tier | and `not-repeatable` |
| [the suppressions, L75](https://github.com/kalonji-tools/purba/blob/ed50e64b/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L75) | purba judges a suppression of a check that execution sees where it read the paths of the act | and never one of `not-repeatable` |
| [a replay, L81](https://github.com/kalonji-tools/purba/blob/ed50e64b/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md?plain=1#L81) | reads its one expectation, and passes by each other one | an extra run in order also reads the ones before it |
| [the seed, L57 and L65](https://github.com/kalonji-tools/purba/blob/ed50e64b/docs/decisions/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew.md?plain=1#L57-L65) | this issue decides what purba does where no seed reaches | links the new record |

[Pull request 1914](https://github.com/kalonji-tools/purba/pull/1914) is open. It changes the record of the seed too, and its new record of the generators names this issue. Whichever merges second takes the lines of the other.

The example screens of other records stay. In each of them an expectation is the cause (a judgement).

### 3. `CONTEXT.md`

- **[Replay, L341](https://github.com/kalonji-tools/purba/blob/ed50e64b/CONTEXT.md?plain=1#L341)** reads one expectation "alone". It becomes "alone, or after the ones before it".

### 4. The facts that the person weighed

| fact | source |
|---|---|
| the wrong cause at one, two and three pairs, and for the local values | [`count.txt`](https://github.com/kalonji-tools/purba/blob/ec0c2ae2/proto/1915/raw/count.txt), [`count2.txt`](https://github.com/kalonji-tools/purba/blob/ec0c2ae2/proto/1915/raw/count2.txt) |
| the time of the extra runs, and the rows that they leave | [`cost.txt`](https://github.com/kalonji-tools/purba/blob/ec0c2ae2/proto/1915/raw/cost.txt), [`leaves.txt`](https://github.com/kalonji-tools/purba/blob/ec0c2ae2/proto/1915/raw/leaves.txt) |
| the order of the extra runs | [`order.txt`](https://github.com/kalonji-tools/purba/blob/ec0c2ae2/proto/1916/order/order.txt) |
| the scores of the names, and of the words | [`means.txt` of the first rating](https://github.com/kalonji-tools/purba/blob/ec0c2ae2/proto/1916/means.txt), [of the second](https://github.com/kalonji-tools/purba/blob/ec0c2ae2/proto/1918/means.txt) |

### Disclosed

- **Three choices came from the agent after the last round, and the person agrees to them with this spec:**
  1. purba never calls a suppression of `not-repeatable` unused.
  2. Only a reading ends the search. When an extra run gives none, as after a refused fork or a stock that it left changed, the case gets today's line. The prototype counts a refused fork as a reading that differs.
  3. A fork that reads an expectation alone sends no value, and it runs no test again. So where only that fork read otherwise, the line ends `holds, and does not hold when purba reads it again`, or `does not hold, and holds when purba reads it again`. The prototype says "runs the test again" there. In 28 of 99 lines under a case that held, it had no value to show ([`fork.txt`](https://github.com/kalonji-tools/purba/blob/ec0c2ae2/proto/1918/probes/fork.txt)).
- **No rating scored two parts of these screens:** the words of choice 3, and the row that says where a test suppresses the check. [The refusal of a check in the practice tier, L34](https://github.com/kalonji-tools/purba/blob/ed50e64b/docs/decisions/the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it.md?plain=1#L34) asks for that row.
- **Two tests of the ratings leave a file in the temporary directory.** [Each replay gets one of its own, L86](https://github.com/kalonji-tools/purba/blob/ed50e64b/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md?plain=1#L86), and `main` does not build that yet. Once it does, such a file is no cause. A file or a database outside that directory and outside the tree still is.
- **Everything ran on Linux with CPython 3.12.15,** with one case at a time, and with no stock, no `async` test and no real suite.
- **Both ratings used three raters of one model.** One of the six says that its context held notes on purba. The agent wrote the tests and the fixes.

Assisted-by: Claude:claude-opus-5-6
