# An interrupt stops the run, and a second one exits at once

## Context and Problem Statement

[The concern interrupt handling](../../LANDSCAPE.md#the-cross-cutting-concerns) stops the run on Ctrl-C, and tears down what the run built.
No record says what an interrupt stops, what a second one does, or which signals count.

| fact | source |
|---|---|
| Ctrl-C ends only the test that runs, and SIGTERM ends purba with no line and no `finally` | [issuecomment-6626393301.md L1, L5, L8, L10, L12-L13](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/interrupt-handling-today/issuecomment-6626393301.md) |
| a Ctrl-C between two tests gives the next test `raised: KeyboardInterrupt:` before its first line runs | [signal-delivery.md L11 at 20b90a1a](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/signal-delivery-study/signal-delivery.md#answer) |
| a test that catches the `KeyboardInterrupt` passes, and the next test runs | [signal-delivery.md L120 at 20b90a1a](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/signal-delivery-study/signal-delivery.md) |
| a signal handler that a test installs outlives its test | [signal-delivery.md L119 at 20b90a1a](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/signal-delivery-study/signal-delivery.md) |
| a shell without job control starts a background job with SIGINT ignored, and CPython keeps the ignore | [signal-delivery.md L56 at 20b90a1a](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/signal-delivery-study/signal-delivery.md) |
| twelve of thirteen runners stop the test that runs on the first Ctrl-C; only pytest, pytest-xdist and RSpec run the suite's teardown in every mode | [interrupt-runners.md L12-L14 at f5a97741](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/runner-interrupt-survey/interrupt-runners.md#answer) |
| where a runner has a gentle first stage, a second Ctrl-C skips it | [interrupt-runners.md L19 at f5a97741](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/runner-interrupt-survey/interrupt-runners.md#answer) |
| every Python runner surveyed dies on SIGTERM with no teardown; five of seven CI cancels and container stops send SIGTERM first | [interrupt-runners.md L21-L22 at f5a97741](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/runner-interrupt-survey/interrupt-runners.md#answer) |
| GitHub Actions sends the step's entry process SIGINT, SIGTERM 7.5 s later, and SIGKILL 2.5 s after that | [interrupt-runners.md L168 at f5a97741](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/runner-interrupt-survey/interrupt-runners.md) |
| macOS keeps one sender for each process, and records none for a signal that arrives while the handler masks it | [XNU's `kern_sig.c`](https://github.com/apple-oss-distributions/xnu/blob/xnu-12377.121.6/bsd/kern/kern_sig.c#L2253-L2256), [L2338-L2346](https://github.com/apple-oss-distributions/xnu/blob/xnu-12377.121.6/bsd/kern/kern_sig.c#L2338-L2346) |
| on `macos-latest`, a child that told purba's copy apart from a second interrupt by its sender took one Ctrl-C as two in 60 of 60 rounds | [0_probe (macos-latest).txt L127 in run 43694218096, job 132751084290](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/interrupt-forwarding-on-macos/0_probe%20%28macos-latest%29.txt#L127) |
| cargo-nextest, the JVM and RSpec handle SIGHUP as they handle SIGTERM | [interrupt-runners.md L125-L138 at f5a97741](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/runner-interrupt-survey/interrupt-runners.md) |
| when a terminal closes and bash started purba, purba gets two SIGHUPs: bash sends one, and then the kernel sends one | [issuecomment-8139963689.md L39-L51](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/closed-terminal-probe/issuecomment-8139963689.md) |
| where each of the two counts as an interrupt, a `finally` of 1 s ends in 0 of 6 runs from bash and zsh | [issuecomment-8139963689.md L26-L27](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/closed-terminal-probe/issuecomment-8139963689.md) |
| with no deadline, and where no shell started purba, a test that waits at `pdb` lives on after its terminal closed, in 3 of 3 runs, and so does a test in C code | [issuecomment-8139963689.md L22](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/closed-terminal-probe/issuecomment-8139963689.md), [issuecomment-8140737710.md L69-L71](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/closed-terminal-probe/issuecomment-8140737710.md) |
| at its prompt, CPython looks for a signal only when `select` fails with `EINTR`, and with libedit, a closed terminal there reads as ready with 0 bytes, without end | [CPython's `readline.c`](https://github.com/python/cpython/blob/v3.14.4/Modules/readline.c#L1480-L1492), [issuecomment-8140829488.md L82-L95](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/closed-prompt-probe/issuecomment-8140829488.md) |
| after its terminal closed, a plain Python at a prompt lives on with a whole core in 9 of 9 runs with libedit, and ends at once in 6 of 6 runs with GNU readline | [issuecomment-8140244529.md L89-L103](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/closed-prompt-probe/issuecomment-8140244529.md) |
| the prompt of `pdb` turns the echo off while it reads a line, in 162 of 162 runs with libedit | [issuecomment-8163971946.md L41-L51](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/terminal-settings-probe/issuecomment-8163971946.md) |
| the prompt of CPython changes the settings of the terminal only where stdin and stdout are both terminals | [CPython's `myreadline.c`](https://github.com/python/cpython/blob/v3.14.4/Parser/myreadline.c#L399-L400) |
| the kernel sends SIGTTOU to a background process that changes the settings of its terminal | [POSIX, `tcsetattr`](https://pubs.opengroup.org/onlinepubs/9699919799/functions/tcsetattr.html) |
| a program that starts in the background finds the echo off at the prompt of zsh | [issuecomment-8163659293.md L23](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/terminal-settings-probe/issuecomment-8163659293.md) |
| in `purba \| less`, a purba that puts back the settings that it found leaves the echo off after `less` ends, in 3 of 3 runs | [issuecomment-8163659293.md L15-L17](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/terminal-settings-probe/issuecomment-8163659293.md) |
| Python calls a signal handler with the number of the signal and the frame that it interrupted | [CPython's `signalmodule.c`](https://github.com/python/cpython/blob/v3.13.13/Modules/signalmodule.c#L1849-L1858) |

## Considered Options

- **What runs carries the interrupt, as today.** A Ctrl-C in a load reads as a project error. One between two tests reads as the next test's raise.
- **The test that runs finishes, and no later test starts, as RSpec does.** A test that hangs never stops on the first interrupt.
- **SIGTERM ends purba by its default action, as today.** A CI cancel then leaves all that the run built.
- **A second interrupt raises again, as the first does.** Each press ends one cleanup, so the tester presses once for each.
- **purba's Python signal handler ends purba on a second interrupt.** It runs only at the next line of Python, so a cleanup that loops in C code keeps purba alive.
- **The first interrupt gives each interrupt signal its default action in purba's Python signal handler, as today.** That handler runs only at the next line of Python, so a second interrupt waits while purba or a test runs C code.
- **A test that catches the `KeyboardInterrupt` continues the run, as today.** The test swallows the tester's Ctrl-C. The run can then exit 0.
- **A signal handler that a test or a module installs outlives its call or its load, as today.** One test or one module disarms Ctrl-C for each later test.
- **What a test or a module gives an interrupt signal beyond what `signal.getsignal` shows outlives its call or its load, as today.** After a test registers `faulthandler` for SIGINT, a Ctrl-C in a later test is lost, and the run can pass. A test that calls `signal.siginterrupt` with `False` makes a later Ctrl-C wait until a read returns.
- **The first interrupt gives the default action to a signal whose signal handler a test installed through Python's `signal` module.** The test asked for that signal handler. The default action would replace that signal handler for the rest of the call.
- **The first interrupt gives each interrupt signal its default action as the signal arrives.** purba's forwarded copy of a Ctrl-C would then end the test's process before its `finally` runs.
- **The zygote and each test's process take a process group of their own.** A test that reads the terminal then stops on SIGTTIN.
- **A zygote or a test's process tells purba's copy apart from a second interrupt by its sender.** macOS records no sender for a copy that arrives while the handler masks the signal, so the copy reads as a second interrupt.
- **A zygote or a test's process judges its own second interrupt.** One Ctrl-C reaches it twice, so it must count purba's copies on a page that purba shares with it. purba already judges each second interrupt itself.
- **purba forwards SIGUSR2, which the terminal never sends.** A test that uses SIGUSR2 then takes purba's copy.
- **purba forwards no interrupt to the test's process.** An interrupt that another process sends to purba alone then misses the test.
- **A SIGHUP after a SIGHUP is a second interrupt.** A terminal that closes under bash or zsh then cuts the cleanup.
- **The first SIGHUP exits at once.** No `finally` runs then.
- **A deadline of 1 s after a first SIGHUP.** It cuts a slow undo.
- **An `_Avoid_` line for `cancel` and `abort`.** `typos` rewrites each word in every tracked file. GitHub reads `cancel-in-progress` as a key.

## Decision Outcome

**Reach:** `crates/**` `tests/**` `/CONTEXT.md`

**Area:** interrupt handling

**An [interrupt](../../CONTEXT.md#interrupt) stops the run, and a second one exits at once.**

- **The first interrupt stops the run wherever it lands.** No test or module carries it. No test starts after it, and no module loads. It is no [kind of failure](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome).
- **Each test that runs stops at once, unless its own signal handler, flag or mask holds the interrupt back.** Python unwinds it, so its `finally` runs. An async test stops at its next `await` instead, as [purba runs an async case on a loop of its own](purba-runs-an-async-case-on-a-loop-of-its-own-in-one-task-from-its-first-input-to-its-last-undo.md#decision-outcome) says.
- **A raise of a signal handler inside purba's own code reaches the test that runs.** This holds for purba's signal handler, and for one that the test installed. Where purba runs the tester's code, such as a `__repr__`, it knows such a raise by the traceback. Python hands a signal handler the number of the signal and the frame that it interrupted. purba also knows a function or a method that deleted one of the two, while it handles the signal.
- **SIGTERM and SIGHUP do what SIGINT does.** A CI cancel and a closed terminal each get the cleanup.
- **One closed terminal is one interrupt.** purba can get two SIGHUPs from it: the shell sends one, and the kernel sends one. So while the run goes on, a SIGHUP after a first SIGHUP is no second interrupt.
- **A first SIGHUP gives the run a deadline of 10 s.** The 10 s start when purba gets that SIGHUP, or takes it as its own. At the deadline, purba does what a second interrupt does. Nobody can press Ctrl-C in a closed terminal. A test that is stuck in C code may never end by itself. [The guard](when-purba-dies-by-sigkill-a-guard-process-ends-the-run.md#decision-outcome) gives a process the same time.
- **After each call and each load, each interrupt signal gets back the ignore and the mask that the parent gave it.**
- **The run stops even when a test catches the `KeyboardInterrupt`.** It stops when the test returns.
- **What a test's call or a module's load gives an interrupt signal lives only for that call or load.** This holds in Python and below it, and for the mask of the thread that runs the tests. When the call or the load returns, purba gives each interrupt signal back purba's signal handler, or the ignore that the parent gave it. purba's signal handler or the parent's ignore replaces each signal handler, ignore or flag that the operating system holds for the signal. purba then masks again each interrupt signal that the parent masks, and unmasks the rest. Then purba puts its native handler again in front of each interrupt signal that has purba's signal handler.
- **A second interrupt skips the cleanup left, and exits at once.** A cleanup that hangs cannot trap the tester, except in each case that the Downside list below names. Any two interrupts count, such as SIGINT and then SIGTERM, but for a SIGHUP after a SIGHUP. purba's native handler takes each interrupt signal as it arrives. At the second, it ends each other process of the run, and gives purba 1 s at most to print the lines and the count. So the second ends purba even while purba or a test runs C code.
- **Each [holder](../../CONTEXT.md#holder), the [zygote](../../CONTEXT.md#zygote), each test's process, each [replay](../../CONTEXT.md#replay) and each fork that reads one expectation alone stay in purba's process group.** A Ctrl-C reaches purba and each of them at once.
- **The first process that an interrupt reaches signals each other process of the run but purba, once.** An interrupt that another process sends to purba alone reaches each test that runs too. At a first interrupt, no process signals the one that holds a `Shared` stock, unless its `start` or its `fingerprint` runs, as [the cases of a run can share one stock](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) says. No process signals a holder that waits, as [a first interrupt stops each case that runs, and a second one ends each process of the run](a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run.md#decision-outcome) says.
- **purba alone judges the second interrupt.** It gets one copy of each Ctrl-C, and each process that the first process signals can get two. Those processes ignore each interrupt after their first.
- **A second interrupt ends each process of the run, and then it ends purba.** No process of the run outlives it.
- **A second interrupt gives the terminal back the settings that purba found as it started.** The prompt of `pdb` turns the echo off while it reads a line, and a killed process cannot turn it on again. purba does this only in the foreground of the terminal, since the kernel stops a background process that changes the settings. This is an exception to [an interrupt puts back no more than a normal end does](an-interrupt-puts-back-no-more-than-a-normal-end-does.md#decision-outcome).
- **purba takes as its own the first interrupt that a holder, a zygote, a test's process or a replay kept.** It also takes as its own an interrupt that stopped the run, even if no process passed it on. A mask of the parent's can hold the signal from purba alone. A holder, a zygote, a test's process or a replay that an interrupt signal ends does not end purba. purba dies by a signal only when it takes an interrupt as its own.

[A KeyboardInterrupt that no signal caused is the test's own raise](a-keyboardinterrupt-that-no-signal-caused-is-the-tests-own-raise.md#decision-outcome) says when a `KeyboardInterrupt` does not stop the run.
[An interrupt puts back no more than a normal end does](an-interrupt-puts-back-no-more-than-a-normal-end-does.md#decision-outcome) says what each part puts back.
[A process that a test forks has the signal handlers it has without purba](a-process-that-a-test-forks-has-the-signal-handlers-it-has-without-purba.md#decision-outcome) says what a process that a test forks gets for a signal.

The guard of [when purba dies by SIGKILL, a guard process ends the run](when-purba-dies-by-sigkill-a-guard-process-ends-the-run.md#decision-outcome) is an exception to the rule that no process of the run outlives a second interrupt. It outlives purba for a moment at a third interrupt, or when the 1 s to print runs out. So does a [holder](../../CONTEXT.md#holder) that waits, which [ends by itself](a-holder-loads-the-libraries-at-the-top-of-a-module.md#decision-outcome) once purba ended.
[A first interrupt stops each case that runs, and a second one ends each process of the run](a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run.md#decision-outcome) says how an interrupt reaches each case while cases run side by side, and which process signals nobody.

**Downside:**

- **A second interrupt leaves built what the skipped cleanup would tear down.**
- **A purba that starts in the background does not give the terminal back its settings, even if it comes to the foreground later.** The settings that it finds as it starts can be those of the shell's own prompt.
- **Where purba's stdout is no terminal, purba puts back the settings only after a debugger got the terminal.** Another program, such as `less`, can own the settings there. So a test that turns the echo off itself can leave it off. After a debugger in `purba | less`, purba can put back the settings of `less`, and the echo then stays off.
- **purba also puts back settings that another program changed just before purba started.** The echo is then off after a second interrupt, if that program turned it off.
- **When a program calls `_main` twice, a second interrupt gives the terminal the settings that the first run found.** A setting that the program changed between the runs is then lost.
- **A Ctrl-C during a test that installed its own signal handler, in Python or below it, does not stop that test.** The test's signal handler takes it, as the test asked. A test that registers `faulthandler` for SIGINT can then pass, when purba read each of its later expectations alone. Else it is `interrupted`, as [a first interrupt stops each case that runs, and a second one ends each process of the run](a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run.md#decision-outcome) says. The run stops when the test returns.
- **A Ctrl-C during a test that called `signal.siginterrupt` with `False` waits until the system call that it lands in returns.** That flag holds for the call, as the test asked.
- **When a test's mask, and not the parent's, holds a Ctrl-C until the call returns, the run stops only then.** The test keeps its outcome when purba read each of its later expectations alone. Else it is `interrupted`.
- **An interrupt signal that the parent's ignore or mask holds from purba can end a process that gives it its default action.** Under the mask, that process must also unmask it. A test then has the outcome `raised`, a load gives a project error, and a fork that reads an expectation alone gives a false `[not-repeatable]`. The run goes on. The process dies before it can note the interrupt, so purba cannot tell the signal from that process's own. This Downside is an exception to [the line of a load](a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md#decision-outcome), [the kind of an interrupt](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) and [the outcome of an interrupted test](an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome).
- **A second interrupt that the parent's ignore or mask holds does not exit at once.** It never arrives, so a cleanup that hangs traps the tester until its time limit ends it. purba dies by the first interrupt's signal once Python finalizes, as [an interrupted run prints its count, and dies by the signal](an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome) says.
- **A second interrupt can take up to 1 s to end purba.** purba prints the lines that wait, the count and the lines of the seed before it dies, and a write can block. [An interrupted run prints its count, and dies by the signal](an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome) holds this exception.
- **On macOS, one Ctrl-C at the prompt of `pdb` can count as two.** The prompt sends the signal to each process of purba's process group again, so the run can end with no undo. [On macOS, one Ctrl-C at the prompt of pdb can end the run](https://github.com/kalonji-tools/purba/issues/2046) holds that bug.
- **Two interrupts that a test's process sends itself count as one.** Only purba judges a second.
- **A second interrupt that reaches the test's process alone, and not purba, does not end it.** A Ctrl-C and an interrupt sent to purba both reach purba.
- **A CI that sends purba SIGINT and then SIGTERM ends the cleanup at the SIGTERM.** GitHub does so when purba is the step's entry process. The time before its SIGKILL goes unused.
- **purba cuts an undo that still runs at the deadline.** So a stock that the test changed can stay changed.
- **When a terminal closes at the prompt of `pdb`, the `finally` of the test may not run.** With libedit, CPython's prompt never gets back to Python. The test's process then takes a whole core until the deadline.
- **Two SIGHUPs that no closed terminal caused do not exit at once.** The run goes on until its cleanup ends, or until the deadline. SIGINT or SIGTERM after a SIGHUP ends the run at once.
- **SIGINT and SIGTERM give the run no deadline.** A test that is stuck in C code lives on after one of them, until its time limit ends it. [At its time limit, purba asks a case to stop, and kills it 10 s later](at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later.md#decision-outcome) says how.
- **Where purba's parent masks SIGALRM, the deadline never comes.** purba counts the 10 s with `alarm`.
- **A SIGHUP that reaches only the test's process gives that test no deadline.** purba learns of it when that process ends.
- **A program that sets an alarm and then calls `_main` loses that alarm when a SIGHUP comes during the run.** A process has only one timer for `alarm`.
- **A C extension that gives an interrupt signal a signal handler when a test module imports it loses that signal handler before the first test.** One that a test imports in its call loses it when the call returns.
- **A test that installs its own signal handler for an interrupt signal can get one Ctrl-C twice.** The terminal sends one, and the first process that the Ctrl-C reaches sends one.
- **Where purba runs the tester's code, it can lose an `Exception` of a signal handler.** It loses one of a signal handler that is C code. It also loses one of a signal handler that deletes or replaces what Python handed it. A function or a method that only deletes it, or replaces only the number, keeps its raise while it handles the signal. purba reads a lost raise as one of the tester's code.
- **Where purba runs the tester's code, it can take an `Exception` of that code for one of a signal handler.** It does so when the arguments of a helper hold a whole number, and next the frame of its caller. It does so when that code calls a function that handles a signal and deletes what it took. It does so when that code shares a decorator with a signal handler, and the wrapper deletes what it took. It does so when that code raises again an exception that a signal handler raised. The test then gets the raise, also in a call where such an `Exception` fails no test.

## Confirmation

`mise run test:wheel` checks that a first interrupt starts no later test, and that purba dies by SIGINT.
It checks that the test the interrupt lands in is `interrupted`, and that an interrupt in a load leaves each test unreached.
It checks that a load whose process exits after the interrupt gives no error.
It checks that a second interrupt ends purba at once by that interrupt's signal, even while a cleanup runs C code.
It checks that SIGTERM and SIGHUP do what SIGINT does.
It checks that a Ctrl-C ends the wait for a thread that a test left alive, and lets a test's `atexit` function finish.

`mise run test:wheel` checks that a Ctrl-C that lands as purba starts again ends purba, and that no test runs.

`mise run test:wheel` also checks that an interrupt that another process sends to purba alone makes the test `interrupted`, and that its `finally` runs.
It checks that a second Ctrl-C in a test that catches the first leaves no process of the run alive.
It checks that a Ctrl-C that reaches a process of the run after purba forwarded it counts once.
It checks that two signals that wait at once in a test's process count as one interrupt.

`mise run test:wheel` also checks that an interrupt that reaches purba alone before the fork of a test makes that test `interrupted`.
It checks the same for one that reaches purba alone as the zygote forks that test.
It checks that one that reaches purba alone before the fork of a replay, or as the zygote forks it, stops the replay.
It checks that a test that the first interrupt did not stop keeps its outcome through its replays.
It checks that a second interrupt ends such a replay.

`mise run test:wheel` also checks that no module loads, and no fixture or test starts, when an interrupt lands as purba prepares it.
It checks that an interrupt that lands as a replay looks its case up stops the replay.
It checks that purba undoes the stock that it built for a test when an interrupt lands just before the test's call.
It checks that, after a fixture catches the interrupt, no later fixture starts.
It checks that a replay whose fixture catches the interrupt does not start its call.

`mise run test:wheel` also checks that an interrupt that reaches purba alone before the fork of the zygote, or as purba forks it, stops the load.
It checks that an interrupt that ends the load as purba forks the zygote gives no error.
It checks that purba waits for a thread of a test that an interrupt stopped.

`mise run test:wheel` also checks that a second interrupt ends purba at once when the first lands while a test runs C code.
It checks that a second interrupt ends a test's process that runs a fork hook of the module.

`mise run test:wheel` also checks that a first interrupt ends the fork that reads one expectation alone, and that the `finally` of the reading runs.
It checks the same for a SIGINT and a SIGTERM that another process sends to purba alone.
It checks that, after a first interrupt that raises `KeyboardInterrupt`, no other such fork starts, even when the test catches it.
It checks that a second Ctrl-C ends such a fork that catches the first.
It sends a SIGINT to purba alone while a test has its own signal handler. It checks that each process of that test gets the signal once.

`mise run test:wheel` also checks that two SIGHUPs count as one interrupt, and that the `finally` of the test ends.
It checks that the deadline ends a load, a test, a cleanup and a zygote, and leaves no process of the run alive.
It checks that the deadline ends a fork that reads one expectation alone.
It checks that the deadline starts when purba takes as its own a SIGHUP that a test sent itself.

`mise run test:wheel` also checks that a program that calls `_main` outlives the deadline, and that its next SIGHUP ends it.
It checks that this program keeps its own signal handler for SIGALRM.
It checks that it keeps an alarm that it sets after a SIGHUP, or before a run with no SIGHUP.
It checks that its second run counts two SIGHUPs as one interrupt.

`mise run test:wheel` also checks that each other pair of interrupts ends purba at once by the second.
It checks that a cleanup of 13 s ends after a Ctrl-C and after a SIGTERM.
It checks that a SIGHUP that the parent ignores stays ignored.
It checks that a test's own `alarm` still ends that test.

`mise run test:wheel` also checks that a signal handler of a test or a module lives only for its call or its load.
It checks that a signal handler of a test lives only for its call, even when the test patches `signal.signal`, `_signal.signal` and `_signal.getsignal`.
It checks that a mask of a test or a module lives only for its call or its load.
It checks that a Ctrl-C that a test's mask holds stops the run when the call returns, though the test has its own signal handler.
It checks that a signal that the parent ignores gets the ignore back after the call of a test that gives it a signal handler.
It checks that purba masks again a signal that the parent masks, after the call of a test that unmasks it.

`mise run test:wheel` also checks that a signal handler and an ignore that a test gives SIGINT below Python live only for its call.
It checks that the flag that a test gives SIGINT through `signal.siginterrupt` lives only for the test's call.
It checks that the parent's ignore comes back after a test gives SIGINT its default action below Python.

`mise run test:wheel` also checks that a test or a load that its own interrupt signal ends does not end purba, and that the run goes on.
It checks the same for an interrupt signal that the parent's mask holds, in a test or a load that unmasks it and sets `SIG_DFL`.
It checks the same for a SIGINT that the parent's ignore holds, in a test or a load that sets `SIG_DFL`.

`mise run test:wheel` also checks that a Ctrl-C stops the test when it lands while purba compares the warning filters, or lists the threads.
It checks the same while purba asks whether a value is an iterator, and for the class of the value.
It checks the same as a `raises` ends, and while purba looks up the entry of a `with` item.
It checks that a raise of the test's own signal handler reaches the test while purba compares the filters, and as a `raises` fails.
It checks that a raise of that signal handler as a `warns` ends reaches the test after the cleanup of the `warns`.
It checks that a raise of a module's own signal handler as purba compares the filters ends the load.

`mise run test:wheel` also checks that purba imports nothing while a test runs. CPython can lose an interrupt that lands in an import.

`mise run test:wheel` also checks that a raise of a signal handler reaches the test where purba runs the tester's code.
It checks this for a signal handler that is an object, a method or a `partial`.
It checks this for a function that deletes what Python handed it.
It checks that an `Exception` of the tester's own code there keeps its meaning, also when that code shares a decorator with a signal handler.
It checks that purba runs no `__import__` of the test for `threading` while it checks `threading.excepthook` and `sys.unraisablehook`.
It checks that purba runs no `__eq__` of an object that a test puts in the place of `sys.unraisablehook`.

`mise run test:wheel` also checks that a warning filter whose comparison raises gives that raise to the test.
It checks that a module loads again for each test when Python cannot list the threads after the load.
It checks that a caught raise from the list of the threads leaves each later expectation read alone.
It checks that a test prints a project error when Python cannot list the threads that purba joins.
It checks that a value whose `__iter__` raises is no iterator.
It checks that a `with` item whose class raises as purba looks up its entry runs as Python runs it.

`mise run test:wheel` also checks that a second interrupt at the prompt of `pdb` puts the settings of the terminal back.
It checks that for a stdout that is a terminal, and for one that is not.
It checks that a first interrupt keeps the settings that a test gave the terminal.
It checks that a second interrupt ends a purba that moved to the background, and changes no setting of the terminal.
It checks that a purba that started in the background changes no setting at a second interrupt.
It checks the same for a purba whose stdout is no terminal.

## Evidence

- **[signal-delivery-study](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/signal-delivery-study/).** A study of how a Ctrl-C or other signal reaches a test that purba runs from Rust. It read the CPython and PyO3 sources, and sent signals to a purba wheel on CPython 3.12 and 3.14. Its Windows part rests on documents and source alone.
- **[runner-interrupt-survey](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/runner-interrupt-survey/).** A survey of what thirteen test runners do on a first and a second Ctrl-C, on SIGTERM and on SIGHUP. It read each runner's source at its newest release tag, and signalled a probe suite under each runner.
- **[interrupt-forwarding-on-macos](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/interrupt-forwarding-on-macos/).** The log of the `probe (macos-latest)` job of run 43694218096. The job ran `forward.c` for 60 rounds in each of five modes, and counted each interrupt that the child missed or took twice.
- **[interrupt-handling-today](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/interrupt-handling-today/).** The agent's probe on [Wayfinder: purba's interrupt handling, stopping the run and tearing down what it built](https://github.com/kalonji-tools/purba/issues/765), as it read on 2026-11-04. On a wheel built from `79288dc`, it sends SIGINT and SIGTERM to purba's process group. It shows the stdout and the exit code of each run. A second table shows what a process can do against SIGTERM and against SIGKILL.
- **[closed-terminal-probe](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/closed-terminal-probe/).** The agent's probe on the pull request [fix: end the run once when its terminal closes](https://github.com/kalonji-tools/purba/pull/1893), as it read on 2026-12-28. It closes a real terminal under purba, with and without a shell, on wheels of `b92a0915` and of `d8cdf74a`. It shows how long each run lives, whether the `finally` of the test ends, and the signals that `strace` saw. A second comment repeats the runs on a wheel of `8f0849d5`, with a longer test in C code.
- **[closed-prompt-probe](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/closed-prompt-probe/).** The agent's probe on the pull request [fix: end the run once when its terminal closes](https://github.com/kalonji-tools/purba/pull/1893), as it read on 2026-12-28. Its last part closes a real terminal under a plain Python that waits at `input()`, with no purba. It ran three times on each of three Pythons with libedit and two with GNU readline. A second comment shows the same prompt under `strace`.
- **[terminal-settings-probe](../evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/terminal-settings-probe/).** The agent's probe on the pull request [fix: put the terminal back at a second interrupt](https://github.com/kalonji-tools/purba/pull/1938), as it read on 2026-12-28. It runs purba into the real `less`, and reads the settings of the terminal at the prompt of zsh. A second comment shows the echo at the prompt of `pdb` before and after two interrupts. The first comment also runs the five tests on two wheels of purba's code and on four mutants.
