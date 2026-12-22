## Spec, read against `main` at `8d5712a`

A process that a test forks gets back the signal handler that each interrupt signal had before purba gave it purba's.
The child then dies by SIGTERM, raises `KeyboardInterrupt` on SIGINT, and prints no line of purba, as it does under `python`.
`crates/execution/src/interrupt.rs` and the records it cites are unchanged since `e2ccac8`, so the issue's facts still hold.

### Your answers

- 2026-11-08: "agree", to the ★ pick below.
  - **Q1.** purba gives back each signal's old handler at the fork, through `os.register_at_fork(after_in_child=…)`.

### Today and after

```
 purba (one process)                          the child of os.fork()
 ───────────────────────────────────────────  ─────────────────────────────────────────────
 install: SIGINT, SIGTERM, SIGHUP             TODAY, main 8d5712a
   → purba's signal handler                     inherits purba's signal handler
 test_child_dies_by_sigterm()                   SIGTERM → KeyboardInterrupt (a call runs)
   os.fork() ───────────────────────────────▶   unwinds into purba's loop in the child
   os.kill(pid, SIGTERM)                        prints "interrupted" and a second count
                                                stderr: purba: interrupt: SIGTERM; …

                                              AFTER (★ pick)
                                                Python's own handlers, as under python
                                                SIGTERM → its default action → dies
```

```
 test file                                  TODAY, main 8d5712a                   AFTER (★ pick)
 ─────────────────────────────────────────  ────────────────────────────────────  ──────────────────────
 test_fork_term.py of the issue             two reports, the interrupt line,      the three lines of
                                              exit 0                                "Done when", exit 0
 multiprocessing "fork" Process,            failed, and the child's traceback     passed
   terminate(), exitcode == -SIGTERM          ends in KeyboardInterrupt
 the child reads signal.getsignal for       failed: purba's signal handler        passed
   SIGINT, SIGTERM, SIGHUP
 the test gives SIGTERM its own signal      passed                                passed
   handler, then forks
```

### The question

**Q1. How does purba tell a fork of a test's from a fork of its own?**

```
 ★ GIVE BACK AT THE FORK                      COMPARE THE PROCESS ID
   os.register_at_fork(after_in_child=…)        in each of purba's handlers, as the guard
   gives back each signal that still has        of os._exit does (lib.rs:218)
   purba's signal handler
 ───────────────────────────────────────────  ─────────────────────────────────────────────
 child: getsignal(SIGTERM) → SIG_DFL          child: getsignal(SIGTERM) → purba's handler
 os.fork, multiprocessing, pty.fork     ✓     os.fork, multiprocessing, pty.fork     ✓
 a fork from C code, with no os.fork    ✗     a fork from C code                     ✓
   (probed: two reports, as today)
 the child holds Python's own handlers  ✓     purba's Python and native handlers act  ✗
                                                as each signal's old handler
 purba's own fork (the zygote) calls          purba's own fork records its new process
   install again in each child                  ID in each child
 built and probed                             not built
```

★ give back at the fork. The child then holds what `python` gives it, and purba imitates nothing. A fork from C code skips Python's at-fork functions. That child keeps purba's signal handler, as every child does today.

[Each test runs in a process of its own, forked from a zygote that loaded its module once](https://github.com/kalonji-tools/purba/issues/694) forks purba's own processes, and is not built. purba forks nothing today. Either pick needs one call from the zygote in each child, so the pick does not move that issue.

### The change

**Code**, `crates/execution/src/interrupt.rs`:

- `install` reads the Python signal handler of each interrupt signal before it gives that signal purba's, and keeps it once.
- The first `install` registers a function with `os.register_at_fork(after_in_child=…)`. In the child, it gives each signal that still has purba's signal handler the handler that it kept. `_signal.signal` also gives the operating system CPython's C handler or the default action, so the native handler goes too.
- A signal that the test gave its own handler keeps it in the child. A signal that the parent ignores was never given purba's handler, and keeps the ignore. The child inherits the forking thread's mask, as under `python`.

**Records**

- A new record, because no title on `main` says what a process that a test forks gets for a signal: *A process that a test forks has the signal handlers it has without purba*. Area: interrupt handling. Its Considered Options: today's inheritance, the comparison of the process ID, and the pick. The Decision Outcome is yours; I draft it.
- `docs/README.md`, by `mise run fmt:index`.
- [A KeyboardInterrupt that no signal caused is the test's own raise](https://github.com/kalonji-tools/purba/blob/8d5712a/docs/decisions/a-keyboardinterrupt-that-no-signal-caused-is-the-tests-own-raise.md?plain=1#L45) tells a tester to "signal a child process". That advice becomes true, so the line stays.

### Tests, pushed alone first

| test | where | fails today because |
|---|---|---|
| `test_fork_term.py` of the issue prints the three lines of "Done when", nothing on stderr, and exits 0 | `tests/interrupt.bats` | the child prints a second report, and stderr holds the interrupt line |
| a child that `multiprocessing` forks, after `terminate()`, has the exit code `-SIGTERM` | the same | the child raises `KeyboardInterrupt`, so the test fails |
| the child's `signal.getsignal` gives `default_int_handler` for SIGINT, and `SIG_DFL` for SIGTERM and SIGHUP | the same | it gives purba's signal handler |
| a test gives SIGTERM its own handler, forks, and its child runs that handler on SIGTERM | the same | passes today; it guards that purba gives back only its own handler |

**Done when** purba runs `test_fork_term.py` of the issue, prints its three lines and nothing on stderr, and exits 0.

### Probes

CPython 3.12.14 from `mise`, Linux, the wheel of `main` at `8d5712a` and a prototype of the ★ pick on it. Each test file above, one whose child reads its handler after `pty.fork()`, and one that forks with `ctypes` `libc.fork()`, ran under purba and under `python`. On the prototype, `bats tests/interrupt.bats tests/skeleton.bats` passed 41 of 41, and `mise run test:rust` passed.

Assisted-by: Claude:claude-opus-5-5
