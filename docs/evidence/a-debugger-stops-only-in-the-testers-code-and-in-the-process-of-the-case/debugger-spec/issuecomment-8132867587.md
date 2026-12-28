## Spec, read against `main` at `533e3822`

A debugger that a tester starts in a test stops in the tester's code, and in the process of the case. It never stops in Python code that purba runs for itself, and never in a fork that purba makes to read an expectation alone.

The title of this issue names one of three faults with one cause: purba runs its own work under the tester's debugger.

### The cause

After each statement before the first expectation, [`Read::step`](https://github.com/kalonji-tools/purba/blob/533e3822/crates/assertion/src/hooks.rs#L537-L540) asks what the case replaced. That reads [`warnings._get_filters`](https://github.com/kalonji-tools/purba/blob/533e3822/crates/kit/src/expect.rs#L48-L53), a name that Python has from 3.14 on.

| CPython | what the read does | what the tester sees |
|---|---|---|
| 3.12.15 | raises `AttributeError`, with no Python code | nothing |
| 3.13.13 | raises it too, and CPython calls `has_location()`, which is Python code, as it builds the error | `breakpoint()` stops there: this issue |
| 3.14.4 | calls `_get_filters()`, which is Python code | `s` steps into it |

A script with no purba shows the 3.13 row: with a function of `sys.settrace` set, `getattr(warnings, "_get_filters")` reports a call of `has_location`.

### Two more faults of the same cause

- **On 3.12 and 3.13, `n` past the first expectation puts the tester in another process.** purba forks a process for each later expectation, and each fork inherits the debugger. In a test with three expectations on 3.12.15, the prompt after the first `n` past the first expectation was in process 55368, then in 55369, and only then in the case's own, 55365. What the tester changes at the first two prompts is lost.
- **After the test returns, `n` steps through `dis`.** purba compares the paths of the case there.

### Today and after

`n` typed at each prompt, in that test with three expectations, on 3.12.15. `*` marks a prompt in a fork:

```
 TODAY   line 8 → 9 → 10* → 10* → 11* → 10 → 11 → return → dis.py, more than 80 stops
 AFTER   line 8 → 9 → 10  → 11  → return → 1 case: 1 passed
```

### The change

**Kit**: a new type, `DebuggerOff`. While it lives, the debugger is off. Its drop puts the debugger back.

- It takes off the function of `sys.settrace`, and the events of the tool `sys.monitoring.DEBUGGER_ID`. `pdb` on 3.12 and 3.13 uses the first. `breakpoint()` on 3.14 uses the second.
- With no debugger, it changes nothing.

**Where purba holds it**, four places:

| place | why |
|---|---|
| [`Read::step`](https://github.com/kalonji-tools/purba/blob/533e3822/crates/assertion/src/hooks.rs#L537) | the title of this issue |
| [`Read::reads`](https://github.com/kalonji-tools/purba/blob/533e3822/crates/assertion/src/hooks.rs#L432) | the check for threads, and the forks. In a fork that reads an expectation alone, the debugger stays off |
| [`Watch::finish`](https://github.com/kalonji-tools/purba/blob/533e3822/crates/execution/src/paths.rs#L661) | `dis` after the test |
| [`Hook::others`](https://github.com/kalonji-tools/purba/blob/533e3822/crates/execution/src/thread.rs#L131) | the check for threads after the test |

The debugger stays on wherever purba runs the tester's own code: the test, a fixture, and the `==` of an expectation. `s` still enters a tester's `__eq__`.

**Record**: a new one, which holds the rule in the first paragraph of this spec.

### The tests

`tests/debugger.bats`, two cases. Each test module sets a debugger of its own, which writes the file and the process of each call that it sees. No terminal is needed. Each then has three expectations.

| case | how it watches | on `main`, 3.12.15 / 3.13.13 / 3.14.4 | after |
|---|---|---|---|
| a function of `sys.settrace` | each event | sees `dis.py` and `threading.py`, and 174 / 182 / 118 events in forks | only the test's own file, none in a fork |
| the tool `DEBUGGER_ID` | each start of a function | sees the same files, and 24 / 28 / 18 events in forks | the same |

### Your answers

2026-12-28: "agree, let the breakpoint() skip ride along".

- **Q1. Does a replay skip `breakpoint()` in this change?** Yes. A replay's `sys.breakpointhook` does nothing.

When a case holds a file that it opened, purba runs the whole test again for each later expectation, with its output hidden. The second run reaches `breakpoint()` and waits at a prompt that nobody sees. On uv's CPython 3.14.4 that is every test with a `breakpoint()` and two expectations, because the import of `pdb` there leaves `/dev/urandom` open. The skip ends that hang on all three CPythons: built and probed.

[Does purba hide what a passing test writes?](https://github.com/kalonji-tools/purba/issues/1810#issuecomment-8132672204) decides the same for a replay in D11, for `pdb.set_trace()` too. `pdb.set_trace()` in a replay still hangs after this change. The other answer was to leave both to that issue.

### Weighed

- **Read the filters with no Python code, and change nothing else.** It mends the title of this issue in about 8 lines. The prompts in forks stay. Built and probed.
- **Suspend tracing with `PyThreadState_EnterTracing`.** It covers each debugger at once. It is outside the stable ABI, which purba's wheel promises. Built and probed.

### Disclosures

- **On 3.14, another thread's breakpoint can be missed while purba does its own work.** The events of a tool belong to the process, and not to a thread.
- **A debugger that takes another tool id than `DEBUGGER_ID` still sees purba's work.**
- **Coverage tools were not run.** One that uses `sys.settrace` is off in the same places.
- **After the last line of a test on 3.14, `n` goes on into Python's own shutdown.** A plain call of the test, with no purba, goes on into Python's shutdown too.

### Probed

On Linux, on wheels of `533e3822` with and without the change, on CPython 3.12.15, 3.13.13 and 3.14.4, each with the GIL:

- `n` and `s` through five tests: with the change, no stop in purba's own work and none in a fork.
- purba's own tests on 3.12, with the change and without Q1's: each Rust test passes, and 567 of 567 tests of the wheel.
- 300 tests of 20 lines on 3.12, five rounds in turn, median: 1,414 ms on `main`, 1,434 ms with the change. The rounds overlap.

macOS was not probed.

### Not in this change

- [An editor's breakpoint hangs the run](https://github.com/kalonji-tools/purba/issues/1886).
- [A run hangs after `c` in `ipdb`](https://github.com/kalonji-tools/purba/issues/1887).
- [A terminal that closes at the prompt](https://github.com/kalonji-tools/purba/issues/1880).
