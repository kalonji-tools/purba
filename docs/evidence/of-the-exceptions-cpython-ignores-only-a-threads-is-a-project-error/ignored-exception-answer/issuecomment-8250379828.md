## Answer

**purba refuses the case.** An exception that CPython ignores in a case is a project error of that case, `[ignored-exception]`. So the count at the end names it as a project error, and the run does not exit 0. A `SyntaxWarning` still [never counts](https://github.com/kalonji-tools/purba/blob/041fe17c/docs/decisions/a-warning-that-the-test-does-not-expect-is-a-project-error-of-its-case.md?plain=1#L45).

The person picked this on 2026-12-31, in the agent's session, which no link reaches. The other two choices were a count with no refusal, and the text alone.

This test leaves a connection open, and its `__del__` raises:

```python
def test_announces_a_word() -> None:
    sent = announce("Hello")
    assert sent == 5
```

`main` [lets such a case pass, and exits 0](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/scenarios/main.txt#L71-L85). [The prototype](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/round2/screens/post.names-raiser-or-step.txt) exits 4:

```text
test_post.py::test_announces_a_word project error: [ignored-exception] Connection.__del__ raised RuntimeError: the connection to db-1 was never closed (shop/post.py:18) at line 5 of the test, and Python ignored it
    wrote:
      send to db-1: Hello
      Exception ignored while calling deallocator <function Connection.__del__ at 0x...>:
      ...
2 cases: 1 passed, 1 blocked; 1 project error
```

In six real suites, [none of the 26,595 cases that pass gave one](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/count/result.txt). That count holds no exception of an import, and none at the end of a process.

### The words

| where it came from | the words after `[ignored-exception]` |
|---|---|
| a function in Python | `<function> raised <error> (<file>:<line>) <when>, and Python ignored it` |
| CPython's own code, such as a file that it closes on a full disk | `<error> came <when>, while finalizing file <...>, and Python ignored it` |

| when | its words |
|---|---|
| a line of the test led to it | `at line 5 of the test` |
| a line of a fixture, or of a stock's method | [`at line 23 of shelf`](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/scenarios/prototype.txt#L67), [`at line 21 of Drawer.restore`](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/scenarios/prototype.txt#L2) |
| no line of the test led to it, as in [a thread](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/scenarios/prototype.txt#L60) or [as the call lets go of its variables](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/scenarios/prototype.txt#L150) | `in the call of the test` |
| the test's process ends | [`as its process ended`](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/scenarios/prototype.txt#L10) |
| the module loads | [`as the file loaded`](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/scenarios/prototype.txt#L53) |

[Two exceptions join by `; `](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/scenarios/prototype.txt#L101), and [two of the same words show once](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/scenarios/prototype.txt#L113).

### What the case gets

- **A raise that ends the call wins.** The case is [`raised`](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/scenarios/prototype.txt#L86), and the ignored exception shows only below `wrote:`. The check joins [row 5 of the order](https://github.com/kalonji-tools/purba/blob/041fe17c/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L95), beside `unexpected-warning`.
- **It hides whether the assert held.** So [a failed assert](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/scenarios/prototype.txt#L94) and [a known failure](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/scenarios/prototype.txt#L125) get this line too, as each breach of row 5 does.
- **One that comes as the test's process ends gets a line of its own.** The case keeps its outcome, and [the project error stands beside it](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/scenarios/prototype.txt#L9-L10).
- **A suppression with a reason lets the case pass.** The check sits in the practice tier. [The exception then shows under the case](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/scenarios/prototype.txt#L132-L134).
- **A fork or a replay that reads an expectation alone adds no second line,** as [a test with three expectations](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/scenarios/prototype.txt#L143) shows.
- **One in the load is a project error of the module, and blocks each of its tests.** A module's suppression lets them run, as it does for `unexpected-warning`. The prototype does not hold that suppression yet.
- **An exception in a thread that `_thread` starts keeps its rule,** as [the record](https://github.com/kalonji-tools/purba/blob/041fe17c/docs/decisions/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error.md?plain=1#L30-L33) has it.

### purba collects garbage once as a module's load ends

The load can leave an object in a cycle. CPython then collects it later, in the process of each test. On `main`, a warning of such an object [refuses each test of the module](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/scenarios/main.txt#L50-L51), also one that has no part in it. An ignored exception would do the same.

So purba calls `gc.collect()` as the load ends, and the module gets the charge, for [an ignored exception](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/scenarios/prototype.txt#L36) and for [a warning](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/scenarios/prototype.txt#L45). This also mends `unexpected-warning`. One call took [0.7 ms to 8.8 ms](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/count/collect.txt), with 5,342 to 28,833 objects.

### The blind ratings

Two rounds of three raters scored the line. The first criterion is how surely the screen tells that the test left a fault behind. The agent added the second, what the line tells, after the person agreed to the first. Below is [the second round](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/round2/README.md?plain=1), which holds the words above. Each cell is the mean over six files, with the mean of each rater beside it. A round compares only with itself.

| form | the fault shows | what the line tells |
|---|---|---|
| the words above | 5.00 (5.00, 5.00, 5.00) | 4.33 (4.33, 4.33, 4.33) |
| `names-the-raiser`, the best of the first round | 5.00 (5.00, 5.00, 5.00) | 3.39 (3.50, 3.33, 3.33) |
| `names-the-line`, in the style of `unexpected-warning` | 5.00 (5.00, 5.00, 5.00) | 3.17 (3.50, 2.67, 3.33) |
| pytest | 2.83 (2.83, 2.83, 2.83) | 2.94 (2.83, 2.83, 3.17) |
| oxitest | 2.11 (2.17, 2.00, 2.17) | 2.44 (2.00, 2.50, 2.83) |

- **The words above.** Strong: both line numbers are clear, and [the line blames nobody falsely](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/round2/ratings/rater1.md?plain=1#L35-L37). Weak: [no next step](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/round2/ratings/rater2.md?plain=1#L52), and the line of the full disk takes three rows.
- **`names-the-raiser`.** Strong: it names the function first. Weak: on the full disk it says that the test raised, which [is false](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/round2/ratings/rater3.md?plain=1#L33).
- **`names-the-line`.** Strong: the line of the test comes first. Weak: ["gave" is vague](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/round2/ratings/rater3.md?plain=1#L37), and the function comes last.
- **pytest.** Strong: only it shows the `GeneratorExit` of a generator. Weak: it says `2 passed` and exits 0.
- **oxitest.** Strong: it shows CPython's own text. Weak: it says `2 passed` and exits 0.

[The first round](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/README.md?plain=1) also scored a line that gives advice, and its advice often did not fit. The score of each rater is in `means.txt` of each round, and each round holds its prompt, its tests and the three reports.

The raters were not fully blind, since the screens name each tool. No rater saw the words for a fixture, a stock, a thread or a load.

### What stays a limit

- **purba does not see an object in a cycle that nothing collects before the process ends.** [Such a test passes](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/scenarios/prototype.txt#L157).
- **The line does not name the function that forgot the cleanup.** [A rater asked for it](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/round2/ratings/rater2.md?plain=1#L59) on three files.
- **One suppression covers each ignored exception of its test,** also a new one.
- **CPython 3.12 gives [`[unexpected-warning]`](https://github.com/kalonji-tools/purba/blob/1bef8bd8/proto/1885/mended/3.12.test_mine.rater3.txt#L1-L2) for the file on a full disk.** So the case is refused there too.

The scenarios give the same lines on CPython 3.12, 3.13 and 3.14, on Linux, apart from CPython's own text. None ran on macOS.

### The records and the tests

The code lands in the pull request of [the build that shows the text of a pass](https://github.com/kalonji-tools/purba/issues/1967).

- **[Of the exceptions CPython ignores, only a thread's is a project error](https://github.com/kalonji-tools/purba/blob/041fe17c/docs/decisions/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error.md?plain=1#L28)** no longer holds. It becomes "An exception that CPython ignores is a project error". It keeps the rules of a thread that `_thread` starts, and gets the rules and the limits above.
- **[A warning that the test does not expect is a project error of its case](https://github.com/kalonji-tools/purba/blob/041fe17c/docs/decisions/a-warning-that-the-test-does-not-expect-is-a-project-error-of-its-case.md?plain=1#L50)** gets the collection as the load ends.
- **[A failure's kind](https://github.com/kalonji-tools/purba/blob/041fe17c/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L95)** gets the check in row 5, and **[a suppression is an outcome](https://github.com/kalonji-tools/purba/blob/041fe17c/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L56)** gets its name in the practice tier.
- **[What a case wrote prints under its line](https://github.com/kalonji-tools/purba/blob/041fe17c/docs/decisions/what-a-case-wrote-prints-under-its-line-below-wrote.md?plain=1#L62)** loses the link to this question. Its first limit then holds only under a suppression or beside a raise.
- **[The test that such an exception gives no error](https://github.com/kalonji-tools/purba/blob/041fe17c/tests/skeleton.bats#L549)** turns around. A new file, `tests/ignored_exception.bats`, checks each place above, and `tests/strictness.bats` gets the refusal and the suppression.

Assisted-by: Claude:claude-opus-5-6
