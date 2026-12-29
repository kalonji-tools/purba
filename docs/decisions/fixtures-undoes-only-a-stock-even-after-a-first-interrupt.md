# Fixtures undoes only a stock, even after a first interrupt

## Context and Problem Statement

[Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome), which ends after its case.
No record says what fixtures runs after a case for an input that is not a [stock](../../CONTEXT.md#stock).
No record says whether a first [interrupt](../../CONTEXT.md#interrupt) skips the undo of a stock.

| fact | source |
|---|---|
| a server that a case starts with `subprocess.Popen` outlives the run, and a later case cannot bind its port | [issuecomment-7671162121.md L3, L84](../evidence/fixtures-undoes-only-a-stock-even-after-a-first-interrupt/outliving-server-probe/issuecomment-7671162121.md) |
| no change that a test makes in memory reaches another test | [the record of a process for each test, L31](https://github.com/kalonji-tools/purba/blob/f2d35b47/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L31) |
| each case gets a temporary directory of its own; `TMPDIR` and `tempfile` point to it, and purba removes it after the case | [the record of a stock's undo, L90](https://github.com/kalonji-tools/purba/blob/f2d35b47/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L90) |
| the fixture of a stock subclasses `Fingerprints`, and `Samples`, `Checkpoints` or both; after its case, purba compares no fingerprint of a `Samples` stock | [the record of a stock's undo, L84](https://github.com/kalonji-tools/purba/blob/f2d35b47/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L84), [L88](https://github.com/kalonji-tools/purba/blob/f2d35b47/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L88) |
| each part leaves the process after an interrupt as a normal end leaves it | [the record of what an interrupt puts back, L35](https://github.com/kalonji-tools/purba/blob/f2d35b47/docs/decisions/an-interrupt-puts-back-no-more-than-a-normal-end-does.md?plain=1#L35) |
| a second interrupt skips the cleanup left, and ends the zygote and the test's process | [the record of an interrupt, L57](https://github.com/kalonji-tools/purba/blob/f2d35b47/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md?plain=1#L57), [L61](https://github.com/kalonji-tools/purba/blob/f2d35b47/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md?plain=1#L61) |
| the runner of the form prototype restores or discards each stock in the process of the case, in a `finally`, and its `try` around each stock catches `Exception` alone | [run.py L2438 at a112c624](../evidence/fixtures-undoes-only-a-stock-even-after-a-first-interrupt/prototype-runner/run.py#L2438), [run.py L2598-L2614 at a112c624](../evidence/fixtures-undoes-only-a-stock-even-after-a-first-interrupt/prototype-runner/run.py#L2598-L2614), [run.py L2617-L2629 at a112c624](../evidence/fixtures-undoes-only-a-stock-even-after-a-first-interrupt/prototype-runner/run.py#L2617-L2629) |
| flaskr's pytest fixture makes its database file with `tempfile`, then closes and removes it after the test; loguru's pytest fixture resets the logger after the test: the reset removes each handler, and sets a new `Core` and an empty context | [conftest.py L19-L32 at 7d7d4d03](../evidence/fixtures-undoes-only-a-stock-even-after-a-first-interrupt/flaskr-pytest-fixtures/conftest.py#L19-L32), [conftest.py L9-L18 at 7d7d4d03](../evidence/fixtures-undoes-only-a-stock-even-after-a-first-interrupt/loguru-pytest-fixtures/conftest.py#L9-L18) |
| eight of the thirteen runners surveyed run no teardown on an interrupt, because the signal kills them | [interrupt-runners.md L12 at f5a97741](../evidence/fixtures-undoes-only-a-stock-even-after-a-first-interrupt/runner-interrupt-survey/interrupt-runners.md#answer), [interrupt-runners.md L15 at f5a97741](../evidence/fixtures-undoes-only-a-stock-even-after-a-first-interrupt/runner-interrupt-survey/interrupt-runners.md#answer) |

## Considered Options

- **Any fixture may `yield`, and fixtures runs the rest after its case.** A stock would have a second form of an undo. purba would take no fingerprint after the code that follows a `yield`.
- **A first interrupt undoes each stock, and checks nothing.** purba does not see a stock that the undo left changed.
- **A first interrupt skips the undo.** A stock that the case changed stays changed after each interrupt.

## Decision Outcome

**Reach:** `crates/**` `tests/**` `/LANDSCAPE.md`

**Area:** fixtures, interrupt handling

**Fixtures undoes only a stock, even after a first interrupt.**

```python
class Server(Samples[Url], Fingerprints[Url]):
    def sample(self) -> Url: ...                       # starts the server, for each case
    def discard(self, value: Url, /) -> None: ...      # stops it, after the case
    def fingerprint(self, value: Url, /) -> object: ...

def test_get(url: Url = use(Server)) -> None: ...
```

- **The fixture of an input that is not a stock has no step after its case.** The state of that input lives in the process of the case, or in the temporary directory of the case. The process ends, and purba removes the directory. The reset of loguru changes the logger in memory, so fixtures needs no step for it. The database file of flaskr sits in the directory, so fixtures needs no step for its removal.
- **The fixture of a stock has a step after its case.** `Samples` gives it `discard`, and `Checkpoints` gives it `restore`. A fixture that starts a server is the fixture of a `Samples` or a `Shared` stock. In a `Samples` stock, `sample` starts the server for each case, and `discard` stops it. [The cases of a run can share one stock](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) says when a `Shared` stock starts and stops.
- **A first interrupt in a case still undoes each stock, and checks each `restore`, as a normal end does.** In the process of the case, the end goes in this order:
  1. Python unwinds the test, so its `finally` runs.
  2. Fixtures discards or restores each stock, and takes the fingerprint after each `restore`.
  3. Execution checks each child of the case's process.
  4. Execution writes the outcome.
- **A first interrupt that lands in the undo of a stock stops that undo alone.** Fixtures still takes the fingerprint after a `restore` that the interrupt stopped, and undoes each other stock.
- **A second interrupt ends the process of the case, and skips the undo, the fingerprint and the check of each child left alive.**

[purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) holds the undo of a stock, and what purba checks after a case.
[An interrupt puts back no more than a normal end does](an-interrupt-puts-back-no-more-than-a-normal-end-does.md#decision-outcome) holds the order of the end after an interrupt.
[Execution refuses a fixture whose function yields](execution-refuses-a-fixture-whose-function-yields.md#decision-outcome) holds what purba does with a fixture that yields.
[purba ends each child that the process of a case leaves alive](purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md#decision-outcome) holds what purba does with such a child.

**Downside:**

- **A server that a fixture starts needs a fingerprint,** because the fixture of a stock always subclasses `Fingerprints`.
- **A fixture that has no base of a stock, and that leaves a child of the case's process alive, charges its case with `process-left-alive`.**
- **A thread that is not a daemon and that a fixture starts holds the run,** as [the record of what an interrupt puts back](an-interrupt-puts-back-no-more-than-a-normal-end-does.md#decision-outcome) says of a test's thread.
- **A function that a fixture registers with `atexit` runs in the process of the case.** [Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) says so of a test's `atexit` function. purba does not see what the function does.
- **A second interrupt skips the undo of a stock that the case changed.** A later run does not know that the stock changed, as [the record of a stock's undo](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) says.

## Confirmation

`mise run test:wheel` checks in `tests/interrupt.bats` that after a first interrupt in a test's call, fixtures still undoes each stock in reverse order.
It checks that fixtures then still compares the two fingerprints of each `Checkpoints` stock.
It checks that after a first interrupt in a fixture, fixtures undoes each stock built before it.
It checks that after a first interrupt in a replay, fixtures still undoes each stock that the replay built.
It checks that a first interrupt in a `restore` stops that `restore` alone, while its fingerprint and each other undo still run.
It checks in `tests/stock.bats` that a `Samples` stock discards its value.

[Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) builds the check of each child that the process of a case leaves alive.

## Evidence

- **[prototype-runner](../evidence/fixtures-undoes-only-a-stock-even-after-a-first-interrupt/prototype-runner/).** The runner of a throwaway prototype of the test form, built for blind ratings. It began as a copy of an earlier form's runner, with eight changes that an API strategy agreed. Later prototypes changed it further.
- **[flaskr-pytest-fixtures](../evidence/fixtures-undoes-only-a-stock-even-after-a-first-interrupt/flaskr-pytest-fixtures/).** The pytest fixtures of the blog tests of Flask's tutorial, flaskr. The benchmark of the form kept them unchanged from the rating of an earlier form.
- **[loguru-pytest-fixtures](../evidence/fixtures-undoes-only-a-stock-even-after-a-first-interrupt/loguru-pytest-fixtures/).** The two pytest fixtures that loguru's conftest gives its test of the format option. The rating of an earlier form copied them from loguru as they are, and this benchmark kept them unchanged.
- **[runner-interrupt-survey](../evidence/fixtures-undoes-only-a-stock-even-after-a-first-interrupt/runner-interrupt-survey/).** A survey of what thirteen test runners do on a first and a second Ctrl-C, on SIGTERM and on SIGHUP. It read each runner's source at its newest release tag, and signalled a probe suite under each runner.
- **[outliving-server-probe](../evidence/fixtures-undoes-only-a-stock-even-after-a-first-interrupt/outliving-server-probe/).** The agent's probe on the pull request [docs(decisions): record that fixtures undoes only a stock](https://github.com/kalonji-tools/purba/pull/1496), as it read on 2026-12-13. It runs two cases on a wheel built from `3088186f`, then asks the kernel whether the server still lives.
