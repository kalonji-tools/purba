## Spec, read against `main` at `03d2170`

A thread that `_thread.start_new_thread` starts, and that raises, gives a project error, as a `threading.Thread` does.
purba reads the message on `sys.unraisablehook` to tell that thread's entry from the other entries, and every other entry gives no error.
The issue's `test_rawthread.py` still prints `passed` and exits 0 on `03d2170`, so the issue's facts hold.

### Your answers

- 2026-11-09: "agree", to the ★ pick of each question below.
  - **Q1.** Only a thread's entry on `sys.unraisablehook` counts.
  - **Q2.** purba tells that entry by CPython's message.

### Today and after

```
 a test's code raises where no call stack catches it
 │
 ├─ threading.Thread ─────► threading.excepthook ─► purba's hook ─► project error   (today)
 │
 ├─ _thread.start_new_thread ─┐                     AFTER: purba's hook keeps it ─► project error
 ├─ __del__ ──────────────────┤                                   then CPython's hook prints it
 ├─ weakref callback ─────────┼─► sys.unraisablehook ─►
 ├─ generator close ──────────┤                     AFTER: CPython's hook prints it, no error
 └─ atexit function ──────────┘                            (as today)
```

```
 test file                                TODAY, main 03d2170                AFTER (★ picks)
 ───────────────────────────────────────  ─────────────────────────────────  ──────────────────────────────
 test_rawthread.py of the issue           passed, exit 0                     passed, a project error:
                                                                               thread <id> raised
                                                                               ValueError: from a raw thread,
                                                                               exit 4
 a _thread thread calls os._exit          raised alone, exit 4               the same
 a _thread thread calls sys.exit          passed, exit 0                     the same: CPython prints nothing
 an object whose __del__ raises           passed, exit 0                     the same
 stderr of each                           CPython's "Exception ignored …"    the same
```

### The questions

**Q1. Which entries of `sys.unraisablehook` count as a project error?**

```
 none (main today)            ★ thread entries only           every entry in a call or a load
 ───────────────────────────  ──────────────────────────────  ──────────────────────────────────
 ✗ kinds L49 stays false      ✓ kinds L49 holds               ✓ no ignored exception is silent
 ✗ a pass hides an error      ✓ the issue's own question      ✗ __del__ runs at a collection, so
                              ✗ __del__ stays silent            it can charge a later test
                                                              ✗ a library's noise fails a run
                                                                that the tester cannot fix
```

**Q2. How does purba tell a thread's entry?**

```
 ★ CPython's message
 ───────────────────────────────────────────────────────────────────────────
 err_msg starts with "Exception ignored in thread started by"
   3.12.14 probed · 3.13 source · 3.14.7 probed
 `object` cannot tell it: 3.12 passes the function, 3.13 and later pass None
 ✗ CPython that rewords it hides the thread again; a bats case goes red on
   that arm of the matrix, which runs 3.12, 3.13, 3.14 and 3.14t
```

### The change

**Code**, `crates/execution/src/thread.rs`:

- `hook` also takes the place of `sys.unraisablehook`, once for the process, beside `threading.excepthook`.
- An entry whose message starts with `Exception ignored in thread started by` goes into the hook's own record, as a thread's exception does. The record skips `SystemExit` and `ExitInsideATest`, as it does today. The thread has no `threading` object, so the text names it by `threading.get_ident`.
- The hook then calls `sys.__unraisablehook__`, which prints the entry. purba hides no text, as [L25 of what an interrupt puts back](https://github.com/kalonji-tools/purba/blob/03d2170/docs/decisions/an-interrupt-puts-back-no-more-than-a-normal-end-does.md?plain=1#L25) requires.
- `crates/execution/src/lib.rs`: the comment of `attach` and the message of its `expect` name `sys.unraisablehook` too.

A thread that `_thread` starts has no entry in `threading.enumerate`. So its exception charges the test or the load that runs when it raises, as [L49 of the kinds record](https://github.com/kalonji-tools/purba/blob/03d2170/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L49) says of a thread with no owner.

**Records**

- A new record, because no title on `main` says which exceptions that CPython ignores count: *An exception that CPython ignores is a project error only when a thread raised it*. Area: errors. The Decision Outcome is yours; I draft it.
  - Its Downsides: a CPython that rewords its message hides the thread's exception; a `__del__`, a weakref callback or a generator that raises in a test gives no error; a tester who replaces `sys.unraisablehook` hides the thread's exception from purba.
  - Its Considered Options, each with its source:

    | option | source | in the record |
    |---|---|---|
    | no entry counts | the code on `main`: `thread.rs:99-113` takes only `threading.excepthook` | lost |
    | each entry of a thread that `_thread` started counts | the issue's Task line | chosen |
    | each entry in a call or a load counts | the issue: "The spec decides which entries of `sys.unraisablehook` count" | lost |

- [L49 of the kinds record](https://github.com/kalonji-tools/purba/blob/03d2170/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L49) links the new record for a thread that `_thread` starts. Its text becomes true, so it stays.
- `docs/README.md`, by `mise run fmt:index`.

### Tests, pushed alone first

| test | where | fails today because |
|---|---|---|
| `test_rawthread.py` of the issue prints `test_one passed`, then a project error of `test_one` that names `ValueError: from a raw thread`, and exits 4 | `tests/kinds.bats` | it prints no project error and exits 0 |
| a `_thread` thread that calls `os._exit` prints `raised` alone | the same | passes today; it guards the skip of `ExitInsideATest` |
| an object whose `__del__` raises in a test gives `passed` and exit 0 | the same | passes today; it guards Q1 |
| stderr of the first case holds `Exception ignored in thread started by` | the same | passes today; it guards that purba hides no text |
| an exception of a `_thread` thread charges the test that runs | `crates/execution/tests/thread.rs` | the hook keeps nothing from `sys.unraisablehook` |

**Done when** purba runs `test_rawthread.py` of the issue, prints a project error of `test_one` that names the `ValueError`, and exits 4.

### Probes

The wheel of `main` at `03d2170`, and a prototype of the ★ picks on it, with CPython 3.12.14 from `mise` on Linux: each test file above ran under purba. The message of each source of `sys.unraisablehook` ran under 3.12.14 and 3.14.7. On the prototype, `mise run test:wheel` passed 67 of 67 and `mise run test:rust` passed. On a wheel of the prototype for the free-threaded 3.14.7, the first, second and fourth files gave the same lines.

Assisted-by: Claude:claude-opus-5-5
