## Findings

The prototype is on [`proto/1915-run-again` at `e3f9f1b9`](https://github.com/kalonji-tools/purba/tree/e3f9f1b9/proto/1915), over `main` at `ed50e64b`. One switch picks the candidate. Each run was on Linux x86_64 with CPython 3.12.15, on 2026-12-28.

### 1. Which cause each candidate names

Each cell holds the differences whose line names the wrong cause, of the differences seen ([`count.txt`](https://github.com/kalonji-tools/purba/blob/e3f9f1b9/proto/1915/raw/count.txt), [`count2.txt`](https://github.com/kalonji-tools/purba/blob/e3f9f1b9/proto/1915/raw/count2.txt)). "Name both causes" picks none, so it has no column.

| scenario | the cause | run it again, `k` = 1 | `k` = 2 | `k` = 3 | compare the acts |
|---|---|---:|---:|---:|---:|
| a `uuid4` that the act drew | the run | 29 of 107 | 9 of 98 | 1 of 100 | 0 of 90 |
| a `uuid4` that the expectation draws | the run | 25 of 101 | 10 of 106 | 2 of 98 | 99 of 99 |
| the clock | the run | 38 of 101 | 6 of 98 | 2 of 91 | 0 of 105 |
| a race, two threads among the test's local values | the run | 21 of 87 | 6 of 103 | 2 of 96 | 0 of 92 |
| the same race, no thread there | the run | not run | not run | 0 of 42 | 42 of 42 |
| a test that fails in 1 run of 20 | the run | 3 of 54 | not run | 0 of 65 | 0 of 60 |
| a file that the act can make only once | the run | 0 of 40 | not run | 0 of 40 | 0 of 40 |
| an expectation that changes the next one, read by a fork | the expectation | 0 of 40 | not run | 0 of 40 | 0 of 40 |
| the same, read by a replay | the expectation | 0 of 40 | not run | 0 of 40 | 0 of 40 |
| the same, and the act also keeps the time | the expectation | 0 of 40 | not run | 0 of 40 | 40 of 40 |

- **"Run it again" holds.** Over the first four rows, it named the wrong cause in 28.5%, 7.7% and 1.8% of the differences. The computed limits are 25%, 6.25% and 1.6%, so the measured shares lie near them. It named the run in none of the 240 differences that an expectation caused.
- **"Compare the acts" fails.** It sees nothing where the expectation itself draws, or where the `repr` of a value hides what changed. It blames the run for a time that no expectation reads.
- **A test with both faults** gets the line of the run in 86 of 88 differences at `k` = 3, and either line is true there.

### 2. What the screen shows

The words are a sketch ([`screens.txt` L35-L48](https://github.com/kalonji-tools/purba/blob/e3f9f1b9/proto/1915/raw/screens.txt#L35-L48)):

```text
test_race.py::test_two_threads_add failed
    assert counter.value == 2
      expected  2
      reading   1
test_race.py::test_two_threads_add project error: [run-differs] assert counter.value == 2 holds in one run of this test, and not in another
1 case: 1 failed; 1 project error
rerun 1 failed: purba @.purba/failed.q
```

A case that failed exits 1. A case that passed keeps `passed`, exits 4, and gets no `rerun` line. Where an expectation is the cause, the screen is the one of `main`.

### 3. What it costs

| | `k` = 1 | `k` = 2 | `k` = 3 |
|---|---:|---:|---:|
| an act of 1 ms: the extra time of the case, median of 5 | 45 ms | 76 ms | 124 ms |
| an act of 200 ms | 435 ms | 852 ms | 1,276 ms |

- That is the most it can take, because an expectation is the cause there, so each of the `2k` runs happens. Where the run is the cause, the first reading that differs ends the search ([`cost.txt` L1-L6](https://github.com/kalonji-tools/purba/blob/e3f9f1b9/proto/1915/raw/cost.txt#L1-L6)).
- A run in which no reading differs makes no extra run. 200 tests took 2.7 s to 3.5 s without the switch, and 2.7 s to 3.6 s with it ([L7](https://github.com/kalonji-tools/purba/blob/e3f9f1b9/proto/1915/raw/cost.txt#L7)).

### 4. What the extra runs leave

A test appends a row to a file outside its temporary directory. `main` leaves 2 rows, one from the case and one from its replay. At `k` = 3, a test whose expectation is the cause leaves 8. A test whose `uuid4` is the cause left 2 rows in 20 of 40 runs, where nothing differed, and 3 to 8 in the others ([`leaves.txt`](https://github.com/kalonji-tools/purba/blob/e3f9f1b9/proto/1915/raw/leaves.txt)).

[The record of a replay, L88](https://github.com/kalonji-tools/purba/blob/ed50e64b/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md?plain=1#L88) says that a case that leaves a file in the tree gets no replay. When that is built, these rows in the tree stop at 1. A row in a database outside the tree does not.

### Limits

- Nothing ran on macOS, on another Python, on a real suite, with a stock, in an `async def` test, or with more than one case at a time.
- The prototype does not handle an interrupt that arrives during the extra runs.
- It looks at the first expectation of a case whose readings differ, and at no later one.
- `count.sh` ran 12 purba processes at once, and that load can change how the race and the clock behave.

Assisted-by: Claude:claude-opus-5-6
