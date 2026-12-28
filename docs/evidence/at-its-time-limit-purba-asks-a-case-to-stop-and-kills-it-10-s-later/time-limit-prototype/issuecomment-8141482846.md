## Findings of the prototype

The branch is [`proto/1897-time-limit` at `b623e9de`](https://github.com/kalonji-tools/purba/tree/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897). Its [README](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/README.md) says how to run each probe. [`limit.rs`](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/crates/execution/src/limit.rs) holds the clock, and [`proto_soft.py`](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/crates/execution/src/proto_soft.py) holds the handler of the ask.

The guard process holds the clock, and not the zygote as in the joint prototype. The guard runs beside a zygote that loads, so it also stops a load that hangs in C code. At the limit it sends SIGUSR1, the ask. After the grace it sends SIGKILL.

Each scenario ran with a limit of 1 s and a grace of 1 s or 1.5 s, on CPython 3.14.4 and the wheel of `674631a7`.

### What each scenario gives

[`linux-1.txt`](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt). In each one the run goes on after the limit, and exits 4 when no Ctrl-C ends it.

| scenario | how it ends | its stock |
|---|---|---|
| ① a hang in a test, in an `await`, or in the build of an input ([L1](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L1-L21)) | at the ask | undone, where the test took one |
| ① a hang in an undo ([L383](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L383-L390)) | killed | unchecked, so a later case of it is blocked |
| ② a test that catches the ask, and then ends ([L45](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L45-L59)) | at the ask; it still counts as timed out | – |
| ② a test that catches the ask and goes on, blocks SIGUSR1, handles SIGUSR1 itself, or hangs in C code (same lines) | killed | – |
| ③ a test that waits for a child ([L175](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L175-L194)) | at the ask, or killed in C code | – |
| ④ a killed case that changed a stock ([L149](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L149-L160)) | killed | stays changed; purba blocks the later case of it, and runs the others |
| ⑤ a load that hangs in Python ([L217](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L217-L224)) or in C code ([L235](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L235-L242)) | a project error of the module; the next module runs | – |
| ⑥ a replay ([L253](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L253-L260)), or a fork that reads one expectation alone ([L271](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L271-L277)) | at the ask; the case is timed out | – |
| ⑦ a case 3 s at the prompt, and a case that waits 3 s for its turn ([L563](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L563-L582)) | each passes; a test that hangs beside them is timed out | – |
| ⑧ a Ctrl-Z of 3 s, then `fg` ([L317](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L317-L323)) | a test that needs 0.6 s passes | – |
| ⑨ a first Ctrl-C as the undo runs in the grace ([L471](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L471-L480)) | the Ctrl-C stops that undo; the case is timed out | changed, with its own error line |
| ⑨ a second Ctrl-C in the grace of a test in C code ([L545](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L545-L552)) | the run ends at once | stays changed |
| ⑩ a known failure that hangs ([L287](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L287-L293)) | at the ask; it is timed out, and no known failure | – |

- **Two runs give the same lines**, apart from pids and times ([`linux-2.txt`](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-2.txt)). Each of the 25 scenarios gives the same lines at N=1 and at N=4.
- **The line of a case names where it waited**, as `in test_sleeps() at test_waits.py:20`. A test that blocks SIGUSR1 or handles it itself gets no such line ([L53, L56](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L53-L56)).
- **A child lives on after `Popen(…).wait()` and after `os.fork()`**, both at the ask and at the kill. `subprocess.run` ends its own child at the ask. A test that ends by itself leaves its child too, with no limit at all. What ends such a child is left to [purba ends each child that the process of a case leaves alive, and prints the line of a process left alive](https://github.com/kalonji-tools/purba/issues/1786).

### Three choices that the first round did not see

**The limit can pass while an undo already runs.** The test ends at 0.6 s, and its undo needs 0.8 s more.

| the ask in an undo | the undo | the next case of that stock |
|---|---|---|
| raises there ([L355](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L355-L367)) | stops halfway; two project errors beside the outcome | blocked |
| waits for the undo ([L333](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L333-L342)) | ends in the grace; the stock is clean | passes |

The same holds after a Ctrl-C: with the first, the limit cuts the undo that the Ctrl-C started ([L447](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L447-L457)), and with the second that undo ends ([L429](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L429-L436)). What the second costs: an undo that never ends takes the grace, and its stock is unchecked. Each other row above ran with the second.

**A cancel does not stop an async test that holds the loop**, as `time.sleep` in an `async def` does.

| the ask in an async test | `time.sleep` in the test, or in a task that it awaits |
|---|---|
| only cancels the task of the test ([L77](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L77-L92)) | killed, with no undo |
| also raises in the task that holds the loop ([L111](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L111-L128)) | ends at the ask, and the undo runs |

An async test that swallows the cancel and awaits again is killed under both.

**An `atexit` function of a module can hang after its last test.** The guard stops it too ([L303](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L303-L308)). The prototype prints a line for it on stderr, and the run exits 0. What it counts as is not decided.

### A Ctrl-C and a test in C code

A first Ctrl-C does not end C code. The limit now ends it, so one Ctrl-C ends such a run at the limit plus the grace ([L531](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/linux-1.txt#L531-L536)). The case is then `interrupted`, since the Ctrl-C came first.

### Close to the limit

40 tests sleep from 0.90 s to 1.29 s, 10 ms apart, eight at a time, under a limit of 1 s. In four runs, no case was stopped before its process had run for 1 s, and none that ran for more than 1,024 ms passed ([`near-linux.txt`](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/near-linux.txt)). The guard looks once a tick, so a stop comes up to two ticks late, here at most 53 ms. A tick is a twentieth of the limit, and at most 100 ms.

### What it costs

960 tests that do nothing take a median of 5,408 ms with a limit of 60 s, and 5,231 ms with none, at N=1. At N=4 they take 1,371 ms and 1,323 ms ([`cost-linux.txt`](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/cost-linux.txt)). That is 3% to 4%, or 0.05 ms to 0.2 ms a case. Each way ran five times. Other work shared the machine, and the times of one way vary by more than that.

### purba's own suite

The same 40 of its 557 end-to-end tests fail with a limit of 60 s and with none, on CPython 3.12.14 ([`suite-linux.txt`](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/suite-linux.txt)). I read the reason of five of the 40. It is the held output or `pidfd_open` of the prototypes below this one, or a `python` of my machine that has no purba. One more test failed under the limit, because both suites ran side by side and share `tests/case/.purba/failed.q`. It passes alone, 6 of 6.

### macOS

The scenarios ran on `macos-26-intel` at `fcec204d` ([`macos-intel.txt`](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/macos-intel.txt)) and on `macos-latest`, which is ARM, at `674631a7` ([`macos-arm.txt`](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/macos-arm.txt)). Both ran macOS 26.7.3 and CPython 3.13, with each time three times as long. `crates/` is the same at both commits.

- **Each scenario has the same outcomes as on Linux**, at N=1 and at N=4.
- The limit causes none of the differences that a `diff` shows:
  - The debugger stops one line later: [On CPython 3.13, the first `breakpoint()` of a case shows the statement after it](https://github.com/kalonji-tools/purba/issues/1898).
  - The Ctrl-Z lands after the short test, since each time is longer.
  - On ARM, the two cases at the prompt and the two children left alive come in the other order.
  - A line of CPython's own `subprocess.py` has another number.
- The zygote of the joint prototype watches its cases with `pidfd_open`, which Linux alone has. Here a kqueue does that on macOS.
- **No case is stopped early there either.** On `macos-latest`, the first stop came once the process had run for 1,023 ms, in three runs of the 40 tests ([`near-and-cost-macos-arm.txt`](https://github.com/kalonji-tools/purba/blob/b623e9dea1ab6faf361c0e072985cead18da0406/proto/1897/raw/near-and-cost-macos-arm.txt)). No cost shows there, and the times of one way vary by almost two times.

### What the prototype does not show

- The real values. No run waited 60 s, or 10 s for the kill.
- A laptop that sleeps. The guard counts a long tick as two short ones, so the sleep should not use up the limit. That is unmeasured.
- The refusal of 0, which is the dial's, and each word of the lines. `timed out` and `ran past` are drafts for the rating.
