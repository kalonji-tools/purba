# When purba dies by SIGKILL, a guard process ends the run

## Context and Problem Statement

purba forks a [zygote](../../CONTEXT.md#zygote) for a module, and the zygote forks a process for each test.
When SIGKILL ends purba alone, nothing on `main` ends those processes.
No title on `main` says what ends a run whose purba died.
That is a judgement.

| fact | source |
|---|---|
| in `out=$(timeout -s KILL 2 …)`, SIGKILL ends purba after 2 s, and the shell goes on after 12.0 s, the time of the test; with pytest, it goes on after 2.0 s; the version is 9.2.0 on the agent's machine, which no link reaches | [`main-today.txt` L1-L3 at 9a95e4ba](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-prototype/main-today.txt) |
| while the test runs on, a second run fails on the row that the stock of that test holds | [`main-today.txt` L4-L13 at 9a95e4ba](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-prototype/main-today.txt) |
| SIGKILL to each process leaves the row, and the next run fails; SIGTERM to the test's process undoes it, and the next run passes | [`main-today.txt` L14-L27 at 9a95e4ba](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-prototype/main-today.txt) |
| the guard ends the run in each of 12 scenarios, on Linux and on macOS; where only the zygote polls for the death of purba, a load that hangs lives on | [`scenarios-linux.txt` L2-L73 at 9a95e4ba](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-prototype/scenarios-linux.txt), [`scenarios-macos.txt` L1-L62 at 9a95e4ba](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-prototype/scenarios-macos.txt) |
| after a kill at a random moment, 71 of 80 runs left a process as on `main`, 8 where only the zygote polls for the death of purba, and 0 with the guard; on macOS, 54, 6 and 0 of 60 | [`stress-linux.txt` L1-L3, L5 at 9a95e4ba](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-prototype/stress-linux.txt), [`scenarios-macos.txt` L74-L76, L78 at 9a95e4ba](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-prototype/scenarios-macos.txt) |
| where a thread of the zygote polls for the death of purba during the load, purba refuses a module that forks as it loads | [`scenarios-linux.txt` L81-L84 at 9a95e4ba](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-prototype/scenarios-linux.txt) |
| `PR_SET_PDEATHSIG`, by which the kernel sends the zygote SIGTERM as purba dies, works on Linux only | [`README.md` L9 at 9a95e4ba](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-prototype/README.md) |
| purba's own suite passes with the guard: 557 of 557 tests on macOS, and 556 on Linux; `fork.bats` holds the test that fails, and passes once purba runs on after the operating system refuses the guard | [`suite-macos.txt` L1-L2 at 9a95e4ba](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-prototype/suite-macos.txt), [`suite-linux.txt` L7-L22 at 9a95e4ba](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-prototype/suite-linux.txt) |
| at N=4 on Linux, where the kernel does not kill a case as its zygote ends, the guard gives each case its grace and leaves no process; where only the zygote polls for the death of purba, the two cases that block SIGTERM live on; a judgement: the wheel is that of `89785fac`, because no later commit of `proto/1874-side-by-side` changes the crates | [`side-by-side-linux.txt` L1, L14-L25 at dcf1124d](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-prototype/side-by-side-linux.txt) |
| in 20 runs on Linux that end by themselves, the guard outlives purba by at most 30 ms; it holds at most 204 kB of memory of its own | [`guard-ends-linux.txt` L1-L2 at 9a95e4ba](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-prototype/guard-ends-linux.txt) |
| the grace of the prototype was 700 ms in the scenarios and at N=4, 300 ms in the kills at a random moment, and 1 s where a run named none | [`scenarios-linux.txt` L1 at 9a95e4ba](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-prototype/scenarios-linux.txt), [`side-by-side-linux.txt` L1 at dcf1124d](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-prototype/side-by-side-linux.txt), [`stress-linux.txt` L1 at 9a95e4ba](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-prototype/stress-linux.txt), [`scenarios-macos.txt` L2, L74 at 9a95e4ba](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-prototype/scenarios-macos.txt), [`README.md` L13 at 9a95e4ba](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-prototype/README.md) |
| cargo-nextest, Buildkite and `docker stop` wait 10 s before SIGKILL | [`interrupt-runners.md` L40, L173-L174 at `f5a97741`](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/runner-interrupt-survey/interrupt-runners.md) |
| a second interrupt skips the check for children, so each child that the case left outlives the run | [the record of a process left alive, L89 at `70e222b2`](https://github.com/kalonji-tools/purba/blob/70e222b2/docs/decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md?plain=1#L89) |

## Considered Options

- **The run goes on, as on `main`.** The test runs on, and a second run reads the stock that the test changed. A shell that reads purba's output waits for the end of the test.
- **SIGKILL at once.** The stock stays changed, and the next run fails.
- **SIGTERM alone.** A test that blocks SIGTERM lives on.
- **Linux alone, by `PR_SET_PDEATHSIG`.** On macOS, the processes outlive purba.
- **The zygote polls for the death of purba while it waits for a test, and a thread of it polls during the load.** purba then refuses a module that forks as it loads.
- **Only the zygote polls for the death of purba, with no thread.** A load that hangs lives on.
- **A grace of 1 s between SIGTERM and SIGKILL.** It cuts an undo that takes longer, and the stock stays changed.
- **The guard removes the temporary directory and ends the children.** It is a second rule beside that of a second interrupt. Nobody measured it.
- **One line that names SIGKILL and the test.** It lands after the shell's next prompt, which is a judgement. It also owes a blind rating.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution, interrupt handling

**When purba dies by SIGKILL, a [guard](../../CONTEXT.md#guard) process ends the run.**
Else the test runs on, and a second run can fail on the stock that the test changed.

- **The test's process gets SIGTERM, and SIGKILL after a grace.** So the undo of its stocks runs. The undo of one that sits on a `Shared` stock fails, as [the cases of a run can share one stock](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) says.
- **Linux and macOS get the same promise.** The guard ended the run in each scenario on both.
- **A guard process sees that purba died.** purba forks it before the first [holder](../../CONTEXT.md#holder) and the first zygote. It runs beside them, so it also ends a load that hangs.
- **The grace is 10 s.** cargo-nextest, Buildkite and `docker stop` give a process the same time.
- **After the guard's SIGKILL, what a second interrupt leaves stays: a changed stock, the case's temporary directory, and each child of the test.** So one rule says what stays.
- **purba prints no line.** A line would land after the shell's next prompt. That is a judgement.
- **With cases side by side, the kernel does not kill a case as its zygote ends.** Else the first case that ends takes the zygote with it, and the kernel cuts the grace of each other case.

```mermaid
sequenceDiagram
  participant purba
  participant guard as the guard
  participant holder as the holder
  participant zygote as the zygote
  participant case as the test's process
  purba->>guard: forks it before the first holder
  purba->>holder: forks it for the libraries of a module
  holder->>zygote: forks it for the module
  zygote->>case: forks it for a test
  Note over purba: SIGKILL ends purba
  purba-->>guard: the pipe that only purba holds ends
  purba-->>holder: its socket ends, so it ends after the zygote
  guard->>case: SIGTERM
  guard->>zygote: SIGTERM
  case->>case: undoes each stock
  opt each process still alive after 10 s
    guard->>case: SIGKILL
    guard->>zygote: SIGKILL
  end
```

The guard works in this way:

- **It runs no Python, and blocks each signal that it can block, except SIGTSTP.** So a Ctrl-C does not end it. A Ctrl-Z stops it and its clock with the rest of the run.
- **It reads a pipe whose write end only purba holds.** This pipe ends only when purba ends. The pipe of test names cannot show that purba ended, because purba closes it as each module ends ([`zygote.rs` L641-L644 at `70e222b2`](https://github.com/kalonji-tools/purba/blob/70e222b2/crates/execution/src/zygote.rs#L641-L644)).
- **It holds the pid of the zygote, each test's process, each [replay](../../CONTEXT.md#replay) and each fork that reads one expectation alone.** It also holds that of the holder that loads a library. It holds the pid of each process that holds a `Shared` stock too, as [the cases of a run can share one stock](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) says. The guard holds no pid of a holder that waits, because such a holder ends by itself once purba ended. When purba ended, the guard ends once it found none of them alive for 0.1 s. A zygote can fork as it ends, which is a judgement.
- **When purba ended, the guard sends each of them SIGTERM, which each takes as a first interrupt.** [An interrupt stops the run, and a second one exits at once](an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md#decision-outcome) says what a first interrupt does. After 10 s, the guard sends SIGKILL to each one still alive.
- **Once it saw a process end, it sends that pid no signal again.** The operating system can give that pid to another process.

[purba stops a test that runs past a time limit](purba-stops-a-test-that-runs-past-a-time-limit.md#decision-outcome) holds what ends a test that hangs while purba lives.

**Downside:**

- **Each run has one process more, with memory of its own.** At a third interrupt, or when the 1 s to print after a second one runs out, the guard outlives purba for a moment. That is an exception to [an interrupt stops the run, and a second one exits at once](an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md#decision-outcome) and to [a first interrupt stops each case that runs, and a second one ends each process of the run](a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run.md#decision-outcome).
- **A test that hangs in C code, or that blocks SIGTERM, lives up to 10 s more, and then its stock stays changed.** The next run can fail on it.
- **After the guard's SIGKILL, each child of the test lives on, and the case's temporary directory stays.**
- **The case's temporary directory stays after the guard's SIGTERM too.** purba's own process removes it, as [purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) says. A dead purba removes nothing.
- **Without its guard, a run whose purba dies by SIGKILL leaves its processes alive.** The operating system can refuse the guard, and something can kill it. No line says that the run has no guard. No run looked at what stays alive when purba dies after its guard. So it is a judgement that the processes then stay alive.
- **The guard can signal a process that is not of the run.** Between the end of a process and the guard's next look at its pid, the operating system can give that pid to another process. That is a judgement.
- **A shell that reads purba's output goes on before the undo ends.** The processes of the run write to a file of purba's, so none of them holds purba's stdout. The guard still ends them, and the undo still runs.

## Confirmation

`mise run test:wheel` runs `tests/guard.bats`, which ends purba by SIGKILL.
It does so while a test, a load or a replay runs, and while a process reads one expectation alone.
It checks that the run ends, and that the undo of each stock runs.
It checks that a test that blocks SIGTERM ends 10 s later, and that its stock stays changed.
It checks that those 10 s stand still during a Ctrl-Z.

`tests/guard.bats` also checks that a signal to each process of the run does not end the guard.
It checks that the guard of a run that ends by itself ends before purba.

`mise run test:wheel` also checks, in `tests/fork.bats`, that a run goes on when the operating system refuses the guard.

`mise run test:rust` runs the tests of `crates/execution/src/process/guard.rs`.
They check that the guard sends no signal to the pid of an ended process.

`tests/guard.bats` checks that the guard ends the process that holds a `Shared` stock, in a case and in the `start` of the stock.

It checks that the guard ends each case that runs side by side, after that case's own cleanup.

It checks that each holder ends, as one loads a library and as a test runs.

[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) puts the guard in the module `process` of execution.
[purba waits in one loop, and the guard holds the clock](purba-waits-in-one-loop-and-the-guard-holds-the-clock.md#decision-outcome) gives the guard a second job.

[Do the zygote and the test's process end when purba dies by SIGKILL?](https://github.com/kalonji-tools/purba/issues/1821) decided this record.
[Do the candidates for a run whose purba dies by SIGKILL hold?](https://github.com/kalonji-tools/purba/issues/1874) measured the guard, the zygote that polls, its thread and `PR_SET_PDEATHSIG`.

## Evidence

- **[guard-answers](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-answers/).** The agent's table of the answers on [Do the zygote and the test's process end when purba dies by SIGKILL?](https://github.com/kalonji-tools/purba/issues/1821), as it read on 2026-12-27.
- **[guard-decision](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-decision/).** The agent's spec on [Do the zygote and the test's process end when purba dies by SIGKILL?](https://github.com/kalonji-tools/purba/issues/1821), as it read on 2026-12-27. It reads `main` at `70e222b2`. A mark at its end says that post pass 1 found breaches in it.
- **[guard-prototype](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/guard-prototype/).** The agent's findings and answer on [Do the candidates for a run whose purba dies by SIGKILL hold?](https://github.com/kalonji-tools/purba/issues/1874), as they read on 2026-12-27. `README.md` of the branch `proto/1874-purba-dies` names the wheel of each run on that branch. Each file that it names `raw/…` sits beside it here. `death.rs` is the code of the guard and of each other candidate, from the same branch. `side-by-side-linux.txt` comes from the branch `proto/1874-side-by-side`.
- **[runner-interrupt-survey](../evidence/when-purba-dies-by-sigkill-a-guard-process-ends-the-run/runner-interrupt-survey/).** A survey of what thirteen test runners do on a first and a second Ctrl-C, on SIGTERM and on SIGHUP. It read each runner's source at its newest release tag, and signalled a probe suite under each runner.
