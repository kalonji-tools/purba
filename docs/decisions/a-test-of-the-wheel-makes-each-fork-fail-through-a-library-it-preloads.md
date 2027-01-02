# A test of the wheel makes each fork fail through a library it preloads

## Context and Problem Statement

purba prints a line at each place where it meets a refused fork.
No test of the wheel reached any of those places.

| fact | source |
|---|---|
| purba meets a refused fork at four places: main forks the zygote, the zygote forks a test's process or a replay, and a test's process forks to read an expectation alone | [`zygote.rs` L590](https://github.com/kalonji-tools/purba/blob/50a85ffe/crates/execution/src/zygote.rs#L590), [L1131-L1136](https://github.com/kalonji-tools/purba/blob/50a85ffe/crates/execution/src/zygote.rs#L1131-L1136), [`load.rs` L663-L667](https://github.com/kalonji-tools/purba/blob/50a85ffe/crates/assertion/src/load.rs#L663-L667) |
| no file under `tests/` held "cannot fork" | [issuecomment-7109790442.md L8-L10](../evidence/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads/wheel-fork-test-review/issuecomment-7109790442.md) |
| a library that refused `fork` once a file existed, preloaded into purba, reached all four places on Linux | [issuecomment-7108457009.md L6, L8-L9, L19, L22, L34, L36, L38](../evidence/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads/wheel-fork-decision/issuecomment-7108457009.md) |
| on macOS, `DYLD_INSERT_LIBRARIES` loaded the library, `__DATA,__interpose` replaced `fork`, and each case passed on 3.12, 3.13, 3.14 and 3.14t | [1_wheel macos-latest py3.12+3.14t.txt L709-L718 in run 45219710905, job 137861225476](../evidence/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads/interposed-fork-on-macos/1_wheel%20macos-latest%20py3.12%2B3.14t.txt#L709-L718), [2_wheel macos-latest py3.13+3.14.txt L651-L660 in run 45219710905, job 137850506981](../evidence/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads/interposed-fork-on-macos/2_wheel%20macos-latest%20py3.13%2B3.14.txt#L651-L660), [2_wheel macos-latest py3.13+3.14.txt L939-L948 in run 45219710905, job 137850506981](../evidence/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads/interposed-fork-on-macos/2_wheel%20macos-latest%20py3.13%2B3.14.txt#L939-L948), [1_wheel macos-latest py3.12+3.14t.txt L999-L1008 in run 45219710905, job 137861225476](../evidence/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads/interposed-fork-on-macos/1_wheel%20macos-latest%20py3.12%2B3.14t.txt#L999-L1008) |
| each of five mutants turned at least one case red | [issuecomment-7109790442.md L25-L31](../evidence/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads/wheel-fork-test-review/issuecomment-7109790442.md) |
| a replay's refusal sent as a project error printed the same line, so only the case with a raise turned red | [issuecomment-7109790442.md L25, L29, L33](../evidence/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads/wheel-fork-test-review/issuecomment-7109790442.md) |
| in the order of a case, a raise comes before a refused fork, and a refused fork comes before a failure and a pass | [`order.rs` L227-L244 at `50a85ffe`](https://github.com/kalonji-tools/purba/blob/50a85ffe/crates/execution/src/order.rs#L227-L244) |
| on Linux, a refused replay printed its line when each expectation held, and when the first did not | [issuecomment-7109295100.md L23, L126-L131, L135](../evidence/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads/wheel-fork-test-review/issuecomment-7109295100.md) |
| with no `Ended(0)` after a refusal, cases 2, 3 and 4 failed, the run took 91 seconds where each other mutant took 1, and no purba process was left | [issuecomment-7109790442.md L22, L25-L31](../evidence/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads/wheel-fork-test-review/issuecomment-7109790442.md) |
| `timeout` that carried the library could not fork once the file existed | [issuecomment-7108457009.md L19, L22](../evidence/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads/wheel-fork-decision/issuecomment-7108457009.md) |
| the compile of the library took 57 ms on Linux | [issuecomment-7108457009.md L6, L16](../evidence/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads/wheel-fork-decision/issuecomment-7108457009.md) |

## Considered Options

- **No test, and the fakes of `run_on` only.** The four places stay unchecked in the wheel that a tester installs.
- **A test of a refused replay only.** The other three places stay unchecked. The order of a raise and a refused replay also stays unchecked.
- **A test on Linux only.** [The record of platforms](purba-runs-on-linux-and-macos.md#confirmation) says that CI checks on macOS each test that a [zygote](../../CONTEXT.md#zygote) forks. The library works on macOS.
- **A switch in the `fault` wheel that refuses a fork.** That switch causes an error that purba never expects, and a refused fork is one that purba expects. The switch adds code to a crate. The `fault` wheel also differs from the wheel that a tester installs.
- **A test of an interrupt while a fork fails.** A refused fork and the end of the module's process reach [one check of an interrupt](https://github.com/kalonji-tools/purba/blob/50a85ffe/crates/execution/src/zygote.rs#L880). A test of an interrupt already reaches that check, in [issuecomment-7108457009.md L6, L17, L24, L30](../evidence/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads/wheel-fork-decision/issuecomment-7108457009.md).

## Decision Outcome

**Reach:** `tests/fork.bats` `tests/fork/**` `crates/execution/src/process.rs` `crates/execution/src/process/guard.rs` `crates/execution/src/process/holder.rs` `crates/execution/src/run.rs` `crates/execution/src/run/shared.rs` `crates/execution/src/worker.rs` `crates/assertion/src/hooks.rs` `crates/assertion/src/readers.rs`

**Area:** errors, tooling

**A test of the wheel makes each fork of purba fail, through a library that the test preloads into purba.**

- **`tests/fork/refuse-fork.c` makes `fork` fail with `EAGAIN` once the file that `REFUSE_FORK_FILE` names exists.** Linux loads it with `LD_PRELOAD`. macOS loads it with `DYLD_INSERT_LIBRARIES`.
- **A case makes the file where it wants the next fork to fail.**

  | place | the file appears |
  |---|---|
  | purba's main process forks the [guard](../../CONTEXT.md#guard) | before the run, until the fork of the zygote |
  | purba's main process forks the zygote | before the run |
  | purba's main process forks a [holder](../../CONTEXT.md#holder) | in a fork hook of Python, which counts the forks, until the next fork |
  | a holder forks a further holder | in the same hook |
  | a holder forks the zygote | in the same hook |
  | the zygote forks a test's process | in the module's body |
  | purba's main process forks the process of a stock that [the cases of a run share](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) | in the `start` of another such stock |
  | the zygote forks a [replay](../../CONTEXT.md#replay) | in the test, while a thread is alive |
  | a test's process forks to read an expectation alone | in the test, with no thread, no file descriptor that the case opened, and no shared mapping that it made |

  In the cases of the replay and of the read alone, the first expectation does not hold, so the refused fork beats a failure.
  A second case of the replay adds a raise, and the raise decides the case.
- **`tests/fork.bats` compiles the library with `cc` once, before its first test.** purba already needs a C compiler on the host, as [purba carries no tool manager beside mise, and no compiler of its own](purba-carries-no-tool-manager-beside-mise-and-no-compiler-of-its-own.md#decision-outcome) says.
- **Only purba gets the library.** Python starts purba in a session of its own. It kills that session when purba ends, or when a time limit runs out.

**Downside:**

- **No case reaches a refused pipe of the zygote.** That pipe prints the line of a refused fork ([`zygote.rs` L590-L592](https://github.com/kalonji-tools/purba/blob/50a85ffe/crates/execution/src/zygote.rs#L590-L592)), and the library refuses `fork` alone.
- **The number of the error at the end of each line differs by platform.** The test reads it from Python's `errno`.
- **No gate compiles or formats `tests/fork/refuse-fork.c`.** Only the run of `tests/fork.bats` compiles it.

## Confirmation

`mise run test:wheel`, and the `wheel` job of `ci.yml` on each Linux cell, run `tests/fork.bats`.
The `wheel` job of `daily.yml` runs it on each macOS cell.
It checks the line of each place that prints one, and the case of a raise before a refused replay.
It checks that a refused guard or a refused holder prints no line, and that the run goes on.
Each case checks that stderr is empty, or, where an interrupt ends the run, that stderr ends with the line of the kept interrupt.

A run with no file reaches each place but those of a holder and the process of a shared stock, and refuses no fork.
[`load.rs` L649-L654](https://github.com/kalonji-tools/purba/blob/50a85ffe/crates/assertion/src/load.rs#L649-L654) decides that reach.
A test with a thread alive at its first expectation replays each later one.
A test with no thread, no file descriptor that its case opened, and no shared mapping that it made, forks to read each later one.

[Should a test of the installed wheel make the zygote's fork fail?](https://github.com/kalonji-tools/purba/issues/1154) asks the question.
[A test causes an internal error through a switch that only a test build carries](a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries.md#decision-outcome) causes the error that purba never expects.

## Evidence

- **[interposed-fork-on-macos](../evidence/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads/interposed-fork-on-macos/).** The logs of the two macOS wheel jobs of `CI` run 45219710905: `py3.13+3.14` in the first attempt, and `py3.12+3.14t` in the second. In each, the `preload` and `fault` tests of a refused fork passed.
- **[wheel-fork-test-review](../evidence/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads/wheel-fork-test-review/).** The agent's test critique and probes on the pull request [test: make each fork of purba fail in a test of the wheel](https://github.com/kalonji-tools/purba/pull/1210), as they read on 2026-11-23. The critique reads the tests at `6cbb66a3`. The probes run `tests/fork.bats` on a wheel of `50a85ffe` under one mutant at a time, on Linux.
- **[wheel-fork-decision](../evidence/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads/wheel-fork-decision/).** The agent's resolution of [Should a test of the installed wheel make the zygote's fork fail?](https://github.com/kalonji-tools/purba/issues/1154), as it read on 2026-11-23. It decides that a test of the installed wheel makes each fork of purba fail, through a library that the test preloads. The test checks each of the four places where purba meets a refused fork.
