# purba ends each child that the process of a case leaves alive

## Context and Problem Statement

[Fixtures undoes only a stock, even after a first interrupt](fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md#decision-outcome) gives the fixture of an input that is not a stock no step after its case.
A process that such a fixture starts outlives the case.
That record says that purba does not see such a process ([L59 at `923edb01`](https://github.com/kalonji-tools/purba/blob/923edb01/docs/decisions/fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md?plain=1#L59)).

| fact | source |
|---|---|
| on `main`, a server that a case starts outlives the run; a later case that binds its port raises, and its line names that later case | [issuecomment-7670493460.md L13, L40-L49](../evidence/purba-ends-each-child-that-the-process-of-a-case-leaves-alive/left-alive-probe/issuecomment-7670493460.md) |
| on `main`, the process of a test sends the facts of its case, joins each thread that is not a daemon, runs its `atexit` functions, and ends | [`zygote.rs` L899-L921 at `923edb01`](https://github.com/kalonji-tools/purba/blob/923edb01/crates/execution/src/zygote.rs#L899-L921), [L936-L952](https://github.com/kalonji-tools/purba/blob/923edb01/crates/execution/src/zygote.rs#L936-L952) |
| in an `atexit` function, `multiprocessing` joins each child that is not a daemon | [`util.py` L420-L428 at `v3.13.13`](https://github.com/python/cpython/blob/v3.13.13/Lib/multiprocessing/util.py#L420-L428), [L433](https://github.com/python/cpython/blob/v3.13.13/Lib/multiprocessing/util.py#L433) |
| on `main`, a case that leaves a `multiprocessing.Process` that is not a daemon prints no line, and the run is still alive after 10 s; so does a case that leaves a server whose output a thread that is not a daemon reads | [issuecomment-7673968601.md L1, L7, L11, L18](../evidence/purba-ends-each-child-that-the-process-of-a-case-leaves-alive/left-alive-line-rating/issuecomment-7673968601.md), [issuecomment-7675351664.md L18, L23, L60-L71](../evidence/purba-ends-each-child-that-the-process-of-a-case-leaves-alive/left-alive-probe/issuecomment-7675351664.md) |
| a Linux subreaper that lists its children sees each of six leaks, two of them double forks, for 0.369 ms a case; `waitpid` with no subreaper misses the two double forks | [issuecomment-7670493460.md L80, L82, L91-L101, L105, L107](../evidence/purba-ends-each-child-that-the-process-of-a-case-leaves-alive/left-alive-probe/issuecomment-7670493460.md) |
| a child that `terminate()` ended with no `wait()` is alive at once in 100 of 100 rounds, and in 0 of 100 after 10 ms | [issuecomment-7670493460.md L113-L115](../evidence/purba-ends-each-child-that-the-process-of-a-case-leaves-alive/left-alive-probe/issuecomment-7670493460.md) |
| SIGTERM, a wait of 100 ms, then SIGKILL ended each of four leaks within 104 ms, and left none | [issuecomment-7670493460.md L120-L127](../evidence/purba-ends-each-child-that-the-process-of-a-case-leaves-alive/left-alive-probe/issuecomment-7670493460.md) |
| purba names a file that a case left, and keeps the file | [the record of a stock's undo, L92](https://github.com/kalonji-tools/purba/blob/923edb01/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L92) |
| a case with a suppressed check gets the outcome that it would get without that check | [a suppression is an outcome and not a switch, L59](https://github.com/kalonji-tools/purba/blob/923edb01/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L59) |
| on what the line tells, the form whose runner names each process that a case left alive, under the case, and ends it, scored 4.00; pytest and oxitest 2.00; the form that sees nothing 1.00 | [issuecomment-7675066128.md L3, L11, L13](../evidence/purba-ends-each-child-that-the-process-of-a-case-leaves-alive/left-alive-line-rating/issuecomment-7675066128.md) |

## Considered Options

- **purba sees nothing, as on `main`.** A later case fails on the process, and its line names that case, and not the case that left it.
- **A cost in the Downside, and no breach.** No line names the case that left the process.
- **purba keeps the process, as it keeps a file that a case left in the tree.** The process holds its port, and the next case or run fails on it.
- **The check runs after the case's `atexit` functions.** On `main`, the join of a `multiprocessing` child that is not a daemon, in an `atexit` function, holds the case with no line. So does the join of a thread that reads the process's output.
- **The check answers `unknown` where it cannot see.** Each case where the check sees no process would show `unknown`, on Linux as on macOS. A thread or an `atexit` function can start a process after the check.
- **The check is an exception to `unknown`, as the walk is.** Its clean would claim each process that a case leaves. The check cannot see each one, and [purba is always strict](purba-is-always-strict.md#decision-outcome) never shows `unknown` as clean.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution, strictness, interrupt handling

**purba ends each child that the process of a [case](../../CONTEXT.md#case) leaves alive, and those children are one breach of the case.**
Else a later case fails on the child, and its line names that later case.

```python
SERVERS = []

def server() -> int:                                   # no base of a stock
    SERVERS.append(subprocess.Popen(["python", "-m", "http.server", "8001"]))
    return 8001

def test_get(port: int = use(server)) -> None: ...     # keeps its outcome, and gets process-left-alive
```

- **Execution sees each child of the case's process alive at the check.** On Linux, the case's process is a subreaper, so a double fork that the case starts becomes its child. The case's process lists its children. On macOS, it sees only its own children. No probe ran on macOS, so that is a judgement.
- **The check runs after the undo of each stock, and before the case's process joins its threads and runs its `atexit` functions.** A join there can hold the case while the process lives. The join of a thread that reads the process's output is one. The join of each `multiprocessing` child that is not a daemon, in an `atexit` function, is another. In the process of the case, the end goes in this order:
  1. Python unwinds the test, so its `finally` runs.
  2. Fixtures discards or restores each stock, and takes the fingerprint after each `restore`.
  3. Execution checks each child of the case's process.
  4. Execution writes the outcome.
  5. The case's process joins each thread that is not a daemon, runs its `atexit` functions, and ends.
- **The check waits for each child to end.** The children still alive then are one breach of the case, under `process-left-alive`. The breach is a [project error](../../CONTEXT.md#project-error) in the [practice tier](../../CONTEXT.md#practice-tier). The case keeps its outcome.
- **Execution then ends the child: SIGTERM, then SIGKILL after a second wait.** On Linux, each child of a process that execution ends becomes a child of the case's process. After the second wait, execution lists the children again, and sends SIGKILL to each one still alive, a new one too. Part 4 of the probe did the same, in [issuecomment-7670493460.md L120, L125, L129](../evidence/purba-ends-each-child-that-the-process-of-a-case-leaves-alive/left-alive-probe/issuecomment-7670493460.md). Execution ends the child under a suppression of `process-left-alive` too, because [a suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome).

  | wait | at most |
  |---|---|
  | for each child to end, before the breach | 100 ms |
  | between SIGTERM and SIGKILL | 100 ms |

- **The line sits under the case, and says that purba ended each child.** It names a child by its pid and its command, or as "a fork of the case's process". These are the words that the raters scored, in [issuecomment-7675066128.md L3, L17, L19, L21](../evidence/purba-ends-each-child-that-the-process-of-a-case-leaves-alive/left-alive-line-rating/issuecomment-7675066128.md):

  ```text
  [process-left-alive] the case left a process alive (pid 4242: a fork of the case's process), which is ended
  ```

  [A line of a breach starts with its test, and a replay names its expectation on the row under it](a-line-of-a-breach-starts-with-its-test-and-a-replay-names-its-expectation-on-the-row-under-it.md#decision-outcome) gives the layout of the line, and its words for several children.
  A child that the case's load leaves alive takes the words of the load, as [a load that leaves a process alive makes each test load its module, and the process is a breach of each case](a-load-that-leaves-a-process-alive-makes-each-test-load-its-module-and-the-process-is-a-breach-of-each-case.md#decision-outcome) says.
- **What the check misses sits in the Downside,** as a write outside the tree does for the walk of [the record of a stock's undo](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome). So [purba is always strict](purba-is-always-strict.md#decision-outcome) needs no exception for the check.

- **A first [interrupt](../../CONTEXT.md#interrupt) in a case still runs the check, and a second one skips it.** [Fixtures undoes only a stock, even after a first interrupt](fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md#decision-outcome) has the same rule for the undo of each stock.

[A replay runs to the end of its test and undoes each stock, and what it leaves is a breach of its case](a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md#decision-outcome) holds what purba does with a child that a replay's process leaves alive.
[Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) names the subreaper among what purba adds to a test.

**Downside:**

- **Execution charges the case with `process-left-alive` for a process that a thread or an `atexit` function of the case would stop, and ends it.** activesoup stops its server in an `atexit` function ([`conftest.py` L118 at `3ae6c830`](https://github.com/jelford/activesoup/blob/3ae6c8301222824bb4fed151e8ca77ebebbbac66/tests/conftest.py#L118)).
- **Execution does not see a process that a thread or an `atexit` function starts after the check,** and the process outlives the run.
- **The line calls a `multiprocessing.Process` only "a fork of the case's process".** It names neither the fixture that started the process nor the stock whose `discard` left it, and says nothing of what to change.
- **On macOS, a double fork that a case starts, and a process whose parent execution ends, outlive the run.** No probe ran on macOS.
- **Execution charges a case that starts a `multiprocessing.Process` for the helpers of `multiprocessing`, under the start method `forkserver` or `spawn`.** `forkserver` is the default of CPython 3.14 on Linux. A case that joins each process that it starts still leaves the resource tracker, and under `forkserver` the fork server too (the probe, in [issuecomment-7678441552.md L1, L12-L14, L24-L25, L29-L30](../evidence/purba-ends-each-child-that-the-process-of-a-case-leaves-alive/multiprocessing-helpers-probe/issuecomment-7678441552.md)). The probe ran a script that forks as purba does, so that a case of purba leaves the same is a judgement. The resource tracker outlives SIGTERM, so SIGKILL ends it after the second wait. A tester suppresses `process-left-alive` with a reason.
- **Under `fork`, a suppression of `process-left-alive` for those helpers is unused.** `fork` is the default of CPython 3.13 on Linux (the probe, in [issuecomment-7678441552.md L1, L7, L33](../evidence/purba-ends-each-child-that-the-process-of-a-case-leaves-alive/multiprocessing-helpers-probe/issuecomment-7678441552.md)). An unused suppression is a project error, as [a suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) says, so one test cannot carry the suppression and pass under both start methods.
- **Execution charges each case for a process that a module's load leaves alive.** [A load that leaves a process alive makes each test load its module, and the process is a breach of each case](a-load-that-leaves-a-process-alive-makes-each-test-load-its-module-and-the-process-is-a-breach-of-each-case.md#decision-outcome) holds it.
- **A second interrupt skips the check, and so does a kill [at the time limit](at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later.md#decision-outcome).** Each child that the case's process left then lives on.
- **A test can see the subreaper.** A double fork that ends stays an unreaped child of the case's process until the check, so an `os.wait()` in the test can return it. That is a judgement.
- **A later case can still fail to bind the port of a server that purba ended.** After a server that served a request ends, a bind with no `SO_REUSEADDR` fails (the probe, part 5, in [issuecomment-7670493460.md L138, L142](../evidence/purba-ends-each-child-that-the-process-of-a-case-leaves-alive/left-alive-probe/issuecomment-7670493460.md)).
- **Each case pays the listing of its children.**
- **A case that leaves a child alive takes both waits of the check.**

## Confirmation

No command checks this record yet.
[Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) builds it.

## Evidence

- **[left-alive-probe](../evidence/purba-ends-each-child-that-the-process-of-a-case-leaves-alive/left-alive-probe/).** The agent's probe on [Does purba see a process that a case leaves alive?](https://github.com/kalonji-tools/purba/issues/1487), and its resolution, as they read on 2026-12-13. The probe runs a wheel of `3088186f` on a case that leaves a server alive. It compares five ways to see such a process, and ends four such processes by SIGTERM, then SIGKILL. The resolution holds what the person decided in three rounds: execution names each such process under `process-left-alive`, and ends it.
- **[left-alive-line-rating](../evidence/purba-ends-each-child-that-the-process-of-a-case-leaves-alive/left-alive-line-rating/).** The agent's probe on [How do raters who know nothing of the design score a line that names the case that left a process alive, beside the line of the later case that the process breaks?](https://github.com/kalonji-tools/purba/issues/1495), and its resolution, as they read on 2026-12-13. The probe runs activesoup's `tests/test_forms.py` under pytest, and a case that leaves a `multiprocessing.Process` alive on a wheel of `3088186f`. Three raters scored the line, beside pytest, oxitest and the form with no check.
- **[multiprocessing-helpers-probe](../evidence/purba-ends-each-child-that-the-process-of-a-case-leaves-alive/multiprocessing-helpers-probe/).** The agent's probe on the pull request [docs(decisions): record that purba ends each process left alive](https://github.com/kalonji-tools/purba/pull/1515), as it read on 2026-12-13. A script that forks a case as purba does starts and joins one `multiprocessing.Process`, then lists the children still alive. Under `forkserver` on CPython 3.14, the resource tracker and the fork server stay, and the tracker outlives SIGTERM.
