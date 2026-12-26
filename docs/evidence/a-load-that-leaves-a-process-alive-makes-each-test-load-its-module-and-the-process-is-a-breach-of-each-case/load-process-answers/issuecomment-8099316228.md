## The answers of the grilling

The person answered in four rounds on 2026-12-26, with "agree" to each. Round 1 put "each test loads its module" as the candidate to beat. [Do the candidates for a process that a module's load leaves alive hold?](https://github.com/kalonji-tools/purba/issues/1834) built the candidates, and round 2 decided on what it found. Round 3 decided the details, and asked for a rating of two lines. [How do raters who know nothing of the design score a line that names the load that left a process alive, beside the line that names only the case?](https://github.com/kalonji-tools/purba/issues/1838) rated them, and round 4 picked the words.

| | the decision | weighed and not chosen | where it lands |
|---|---|---|---|
| D1 | A load that leaves a process alive makes each test load the module in its own process, as a load that leaves a Python thread, a file descriptor or a shared mapping does. The first zygote is a subreaper, and lists its children just after the load. | the tests share the process, and the zygote ends it after the last test; refuse the module; see nothing, as on `main` | the record of this issue |
| D2 | The first zygote ends each child of its load before its `atexit` functions run, with the waits and the signals of the check of a case. So a `multiprocessing.Process` that is not a daemon no longer holds the run. | end them after the `atexit` functions | the record |
| D3 | The process that a case's load starts is one breach of the case, under `process-left-alive`, as a child of the case is. The load of the first zygote gets no line and no count. | a breach of the load; a breach of the load and of each case | the record |
| D4 | The line names the load: `the load of tests/activesoup/test_forms.py left a process alive in the case (pid …: …), which is ended`. A child that the test started keeps the words of the case. | the words of the case for each child: `the case left a process alive (pid …: …), which is ended` | the record |
| D5 | After a load that fails, the first zygote ends each child of the load before it ends, and prints no line. The run already fails on the load, and the next load that succeeds prints the line of D4. | end them, with a line that owes a rating; leave them alive, as on `main` | the record |
| D6 | Execution charges each case for the helpers of `multiprocessing` that its load starts under `forkserver` or `spawn`, as [the record of a child left alive, L85](https://github.com/kalonji-tools/purba/blob/f6947c74/docs/decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md?plain=1#L85) does for a case. A tester suppresses `process-left-alive` with a reason. | leave out the helpers of `multiprocessing` | the record |
| D7 | On macOS, a zygote and a case's process see only their own children, as [L84](https://github.com/kalonji-tools/purba/blob/f6947c74/docs/decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md?plain=1#L84) says for a case. It is a Downside. | a probe on the macOS runner of CI | the record |
| D8 | A later case can still fail to bind the port of a server that purba ended, as [L90](https://github.com/kalonji-tools/purba/blob/f6947c74/docs/decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md?plain=1#L90) says for a case. It is a Downside. | a network namespace for each case | the record |
| D9 | A test owns the process that its own load started, so its `poll()`, `terminate()` and `os.kill` reach no other case. A test that needs a server gets it from a `Samples` stock, as on `main`: `sample` starts the server in each case, and `discard` stops it. | | the record; whether many cases share one stock goes to [Does purba let the cases of a run share one stock, such as a server?](https://github.com/kalonji-tools/purba/issues/1841) |
| D10 | This issue closes through a pull request of its record, as [On which loop and in which task does purba run an async test and an async fixture?](https://github.com/kalonji-tools/purba/issues/1781) did. | | this issue |

### What each candidate gave

From [the findings of the candidates](https://github.com/kalonji-tools/purba/issues/1834#issuecomment-8097425220), on CPython 3.12.14 on Linux:

| | `main` | the tests share | each test loads | refuse |
|---|---|---|---|---|
| scenarios with the outcome of the module's code alone | 2 of 12 | 8 of 12 | 11 of 12 | none, as no test runs |
| a load that starts a server, 20 tests, median of 5 runs | 0.329 s | 0.444 s | 3.849 s | 0.191 s |

When the tests share the process, a test's change to it reaches the next test, and its `poll()` and `terminate()` give wrong answers. A test that ends it breaks the next test. A port in `TIME-WAIT` failed each candidate.

### What the raters scored

Criterion 8, "what the line tells", the mean of three raters ([`means.txt`](https://github.com/kalonji-tools/purba/blob/6dae4f4f/proto/1838/ratings/means.txt)):

| seed | pytest | oxitest | the words of the case | the words of the load |
|---|--:|--:|--:|--:|
| 1. the server starts at the module's top | no fault | no fault | 2.00 | 3.00 |
| 2. a `Popen` at the module's top, never ended | 1.00 | 1.67 | 3.00 | 3.67 |
| 3. a fixture starts a server, and nothing ends it | 1.00 | 2.33 | 3.67 | 3.67 |

### What a server in each case costs

activesoup's `tests/test_forms.py`, 5 cases, median of 5 runs, on a wheel of `e4b4a920` ([`overhead.out`](https://github.com/kalonji-tools/purba/blob/76676845/proto/1838/overhead/overhead.out)):

| | purba, a `Samples` stock | pytest, a fixture of the session |
|---|--:|--:|
| as activesoup has it: a poll of the server each 1 s | 5.26 s | 1.23 s |
| a poll each 20 ms | 0.45 s | 0.29 s |

