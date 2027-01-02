# A first interrupt stops each case that runs, and a second one ends each process of the run

## Context and Problem Statement

[purba can run the cases of a module side by side from the module's zygote, and runs the modules in turn](purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md#decision-outcome) lets one [zygote](../../CONTEXT.md#zygote) fork up to N [cases](../../CONTEXT.md#case) of its module at once.
So an [interrupt](../../CONTEXT.md#interrupt) can land while several cases run.
No title on `main` says which cases it reaches.
That is a judgement.

The prototype ran two designs: one process group for the whole run, and a process group for each case ([issuecomment-8138085210.md L3, L18, L22](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/interrupt-reach-prototype/issuecomment-8138085210.md)).
Up to four cases ran at once, unless a row gives another count.

| fact | source |
|---|---|
| with 4 cases at once, the interrupt and a second interrupt were two of the six places where the Rust code of execution broke | [the record of the cases side by side, L18 at `5426435f`](https://github.com/kalonji-tools/purba/blob/5426435f/docs/decisions/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md?plain=1#L18) |
| the zygote, each test's process and each replay stay in purba's process group, and purba forwards a first interrupt to one of them | [the interrupt record, L58-L59 at `5426435f`](https://github.com/kalonji-tools/purba/blob/5426435f/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md?plain=1#L58-L59) |
| a Ctrl-C while a test reads `/dev/tty` ends the run in 0.02 s with one process group; with one for each case, the run still goes on after 8 s | [`plain.txt` L133-L140 at 0d82d108](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/interrupt-reach-prototype/plain.txt) |
| a Ctrl-C while a fork reads a slow expectation alone ends the run in 0.02 s with one process group; with one for each case, the run still goes on after 8 s | [`held-and-random.txt` L1-L8 at 0d82d108](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/interrupt-reach-prototype/held-and-random.txt) |
| a Ctrl-C while a replay runs ends the run in 0.01 s in both designs | [`held-and-random.txt` L9-L17 at 0d82d108](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/interrupt-reach-prototype/held-and-random.txt) |
| when a test interrupts itself, one process group interrupts the other cases and starts no later test, and the run takes 0.6 s; with one for each case, the other cases pass, the later test starts, and the run takes 4.1 s | [`plain.txt` L142-L157 at 0d82d108](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/interrupt-reach-prototype/plain.txt) |
| after a Ctrl-C, a test that never started is unreached with one process group; with one for each case, it gives a project error, `the module's process exited 0` | [`plain.txt` L1-L16 at 0d82d108](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/interrupt-reach-prototype/plain.txt) |
| a Ctrl-C just before the zygote forks a case interrupts that case too with one process group, and each later test is unreached | [`held-and-random.txt` L95-L101 at 0d82d108](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/interrupt-reach-prototype/held-and-random.txt) |
| Ctrl-Z stops 7 of 8 processes with one process group, all but the guard, and 2 of 8 with one for each case; after `fg`, each test passes in both designs | [`plain.txt` L52-L73 at 0d82d108](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/interrupt-reach-prototype/plain.txt), [issuecomment-8138085210.md L30](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/interrupt-reach-prototype/issuecomment-8138085210.md) |
| when each case holds the first interrupt back, a second Ctrl-C or SIGTERM leaves no process with one process group, and 2 processes of purba with one for each case | [`held-and-random.txt` L18-L27 at 0d82d108](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/interrupt-reach-prototype/held-and-random.txt) |
| after a SIGTERM to purba alone, a `sleep` that a test started lives on with one process group, and ends with one for each case | [`plain.txt` L74-L107 at 0d82d108](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/interrupt-reach-prototype/plain.txt) |
| with 1, 4 and 16 cases at once, a Ctrl-C interrupts each case that runs and does not ignore SIGINT; with 4 and 16, a test that ignores SIGINT holds the run for 3.6 s | [`plain.txt` L1-L8, L17-L21, L26-L34 at 0d82d108](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/interrupt-reach-prototype/plain.txt) |
| with one process group, a test that has its own signal handler took one Ctrl-C no more than twice, in each of 5 runs | [`held-and-random.txt` L28-L69 at 0d82d108](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/interrupt-reach-prototype/held-and-random.txt) |
| with one process group, one Ctrl-C, two Ctrl-C and one SIGTERM at a random time leave no process alive, in 40 runs of 400 tests for each | [`held-and-random.txt` L117-L122, L2376-L2380, L2385-L2389 at 0d82d108](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/interrupt-reach-prototype/held-and-random.txt) |
| with one process group, after one Ctrl-C at a random time, 39 of the 40 runs counted each test as passed, interrupted or unreached; the other run met an internal error that `main` has too | [`held-and-random.txt` L118-L135 at 0d82d108](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/interrupt-reach-prototype/held-and-random.txt), [issuecomment-8138085210.md L38](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/interrupt-reach-prototype/issuecomment-8138085210.md) |
| with one process group, a test interrupts itself while a test beside it ignores SIGINT; one Ctrl-C then ends the run when the test that interrupts itself comes first in the module, and two when it comes second | [issuecomment-8138789176.md L9-L10](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/one-process-interrupt-probe/issuecomment-8138789176.md) |
| with one process group and one case at once, the parent masks SIGINT, and a SIGINT reaches only a fork that reads an expectation alone; when the test unmasked it, the test is `interrupted`, and purba dies by SIGINT | [issuecomment-8138789176.md L11](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/one-process-interrupt-probe/issuecomment-8138789176.md) |
| with one process group and one case at once, the parent masks SIGINT, and only the fork that reads an expectation alone unmasks it; the later test is then unreached, and purba exits 4; on `main`, the later test passes | [issuecomment-8138789176.md L12](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/one-process-interrupt-probe/issuecomment-8138789176.md) |
| with one process group, a test that sends SIGTERM to a child that C code forked ends the run by SIGTERM; on `main`, which runs one case at a time, the run goes on | [issuecomment-8138789176.md L13, L263-L268](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/one-process-interrupt-probe/issuecomment-8138789176.md) |
| with the rule that a process other than purba off the list of the run's pids signals nobody, a test that sends SIGTERM to a child that C code forked does not end the run, and a SIGTERM to purba alone still interrupts each case that runs | [issuecomment-8139098881.md L5-L13, L40-L56](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/listed-process-probe/issuecomment-8139098881.md) |
| with one process group and one case at once, the parent masks SIGINT, and only the fork that reads an expectation alone unmasks it and catches it; purba then exits 0 with the later test unreached, and on `main`, the later test passes | [issuecomment-8139320208.md L5-L21](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/stopped-run-probe/issuecomment-8139320208.md) |
| with the rule that purba takes as its own an interrupt that stopped the run, with one process group and one case at once, purba dies by SIGINT, whether the fork that reads an expectation alone catches the signal or not | [issuecomment-8139320208.md L24-L31, L53-L60](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/stopped-run-probe/issuecomment-8139320208.md) |
| when a wrong test holds the interrupt back, and no process reads its later expectation alone, that test passes | [`own-handler.txt` L7-L9 at `dc238011`](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/own-handler-before-the-rule/own-handler.txt) |
| with the rule that such a case is `interrupted`, a wrong test does not pass, and a right one is `interrupted` too | [`own-handler.txt` L5-L8, L18-L21 at `dc238011`](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/own-handler-with-the-rule/own-handler.txt) |
| when the parent masks SIGINT, and only the fork that reads the last expectation alone unmasks it and raises, the case gets a false `[not-repeatable]` | [`last-reader.txt` L78-L82 at `1e587d6c`](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/last-reader-probe/last-reader.txt) |
| with the rule that a fork reads no expectation alone when it raises after the interrupt, that case is `interrupted`, and so is a test whose own code raises in that fork; a test whose fork reads to its end keeps its outcome | [`last-reader.txt` L86-L89, L109-L112, L130-L133 at `1e587d6c`](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/last-reader-probe/last-reader.txt) |
| where only that fork unmasks the SIGINT, and the SIGINT has the default action there, the case still gets the false `[not-repeatable]` with that rule | [`last-reader.txt` L17-L21 at `1e587d6c`](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/last-reader-probe/last-reader.txt) |
| after a second interrupt, the guard ends before purba; at a third one, or when the 1 s to print runs out, it ends 0.09 s after purba | [`guard-end.txt` L6-L10, L16-L20, L27-L31 at `77f92725`](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/guard-end-probe/guard-end.txt) |

## Considered Options

- **The cases that run go on to their end, and no new case starts.** A case that hangs then holds the run until a second interrupt.
- **Each case takes a process group of its own.** A test that reads `/dev/tty` then freezes, and one Ctrl-C does not end the run. Ctrl-Z pauses purba, and the cases run on. After a SIGTERM to purba alone, this option ends a process that a test started, and one process group does not.
- **A test that interrupts itself stops alone.** The other cases ran to their end, and a later test started. So the run took longer.
- **A child that C code forked signals the other processes too.** A test that sends SIGTERM to that child then stops the run.
- **purba learns of an interrupt only from a process that passes it on.** purba can then exit 0 with an unreached test.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution, interrupt handling

**A first interrupt stops each case that runs, and a second one ends each process of the run.**
Else a case that hangs holds the run until its time limit or a second interrupt.

- **The first process that an interrupt reaches signals each other process of the run, once.** So a test that interrupts itself stops the other cases too. A case signals each [holder](../../CONTEXT.md#holder), the zygote and the other cases, and never purba. So purba still gets one copy of each Ctrl-C. At a first interrupt, no process signals the one that holds a `Shared` stock, unless its `start` or its `fingerprint` runs.
- **At a second interrupt, purba sends SIGKILL to each process of the run, and then it dies.** [An interrupted run prints its count, and dies by the signal](an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome) says what purba prints before it dies. The guard of [when purba dies by SIGKILL, a guard process ends the run](when-purba-dies-by-sigkill-a-guard-process-ends-the-run.md#decision-outcome) is an exception at a third interrupt, or when the 1 s to print runs out. It then outlives purba for a moment.
- **Each holder, zygote, case, [replay](../../CONTEXT.md#replay) and fork that reads an expectation alone stays in purba's process group.** So Ctrl-Z pauses the cases, and a test that reads the terminal does not freeze. The process that holds a `Shared` stock has a group of its own, as [the cases of a run can share one stock](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) says.
- **After a first interrupt, the zygote starts no case, and a case starts no fork that reads an expectation alone.** A holder then starts no zygote. A test that never started is [unreached](../../CONTEXT.md#unreached-test). That a case starts no such fork is an exception to [each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome).
- **A case is `interrupted` when an interrupt leaves an expectation that no process read alone.** A test that holds the interrupt back goes on, so it can leave one. A fork that raises after the interrupt leaves one too, because purba cannot tell whether the interrupt caused the raise. When a fork sent a project error, the error stays, because that fork did not raise.
- **One rule holds for each number of cases at once.**
- **purba signals no pid of a process that ended.** Each holder, zygote, case, replay and fork that reads an expectation alone puts its pid on a list that the run shares. The process that forked it takes the pid off the shared list before it reaps it.
- **A process other than purba that is not on the run's shared list signals nobody.** This is an exception to the first rule above, and holds when an interrupt reaches that process. A child that C code forked can keep purba's signal handler, as [a process that a test forks has the signal handlers it has without purba](a-process-that-a-test-forks-has-the-signal-handlers-it-has-without-purba.md#decision-outcome) says. So a test can send that child an interrupt signal, and the run goes on. The guard signals the run when purba dies, and not at an interrupt.
- **When an interrupt stopped the run, purba takes it as its own, even if no process passed it on.** A fork that reads an expectation alone can be the only process that takes the interrupt, and it sends purba no interrupt that it kept. So purba dies by the signal, and does not exit 0 with an unreached test.

[An interrupt stops the run, and a second one exits at once](an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md#decision-outcome) says which signals are an interrupt, and what each one does to a case.
[An interrupted run prints its count, and dies by the signal](an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome) says what the tester reads of each case that the interrupt lands in.
[purba interrupts each case that still runs at a refused write](purba-interrupts-each-case-that-still-runs-at-a-refused-write.md#decision-outcome) stops those cases as a first interrupt does.

**Downside:**

- **A test that ignores the interrupt holds the run until it ends, as with one case.**
- **A test with its own signal handler can get one Ctrl-C twice, as with one case.**
- **After a test interrupted itself, the tester's first Ctrl-C can be the first that reaches purba.** purba takes the interrupt of that test as its own only once it reads that test's case. So a case that holds the interrupt back can need two more Ctrl-C.
- **A test whose own code raises in a fork that reads an expectation alone, after an interrupt, is `interrupted`.** Its line does not name the raise.
- **When no process passed an interrupt on, the interrupt line can come late.** In the prototype, purba learns of that interrupt once the module's zygote ended, and prints the line then.
- **No run measured the time that these rules cost on a real suite.**
- **No run used a test that leaves purba's process group.**
- **No run sent an interrupt to a case before the case put its pid on the list.** Until then, the case signals nobody.

## Confirmation

In `tests/interrupt.bats`, `mise run test:wheel` checks that an interrupt stops the test that runs, and the run.
It sends one to purba alone, one to the zygote alone, and one only to the fork that reads an expectation alone.
It sends one to the zygote while no case runs. It then checks that no case starts, and that purba dies by that signal.

It checks that a case is `interrupted` when its test holds the interrupt back, and the interrupt leaves an expectation that no process read alone.
It checks the same when the fork that reads the last expectation alone raises, or when the signal ends that fork.
It checks that the test keeps its outcome when that fork reads to its end, or raised before the interrupt. It checks that a project error of that fork stays.
It checks that a second interrupt leaves no process of the run alive, and does not end a process that the case leaves alive.

In `crates/execution/src/process/guard.rs`, `mise run test:rust` checks which processes each process signals, and that a process that is not on the list signals nobody.
In `crates/execution/src/process.rs`, it checks that a process takes the pid of its child off the list before it reaps that child.

`tests/interrupt.bats` checks a first and a second interrupt with a `Shared` stock: in the case, in `start`, in `fingerprint` and in `stop`.
A test in `crates/execution/src/process/guard.rs` checks that a first one signals the process that holds the stock only while its `start` or its `fingerprint` runs.

`tests/interrupt.bats` checks a first and a second interrupt while cases run side by side.
There, a first one is a Ctrl-C, a SIGTERM to purba alone, or the signal of a case that interrupts itself.
`tests/interrupt.bats` also checks that a SIGTERM to purba alone stops each process that reads an expectation alone.

No command checks the rules for a holder, and no build lands them yet.
[Execution stays one part, with a module for each job](execution-stays-one-part-with-a-module-for-each-job.md#decision-outcome) puts them in the module `process` of execution.
[Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) builds them.

[Which cases does an interrupt reach while cases run side by side?](https://github.com/kalonji-tools/purba/issues/1807) decided this record.

## Evidence

- **[interrupt-reach-prototype](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/interrupt-reach-prototype/).** The agent's findings on [Which cases does an interrupt reach while cases run side by side?](https://github.com/kalonji-tools/purba/issues/1807), as they read on 2026-12-28, with the six answers that the person agreed to. `README.md` of the branch `proto/1807-interrupt-each-case` says how the prototype works, and names `raw/` for the two `.txt` files beside it. Those files hold the output of 20 of the 22 scenarios of its probe, on a wheel of `ddf6ac74`, on Linux with CPython 3.13.13. Most of `held-and-random.txt` is project errors of tests that never started, from the design with a process group for each case. `death.rs`, from the same branch, holds the pids and sends the signals.
- **[one-process-interrupt-probe](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/one-process-interrupt-probe/).** The agent's probe on the pull request [docs(decisions): decide which cases an interrupt reaches](https://github.com/kalonji-tools/purba/pull/1892), as it read on 2026-12-28. It sends an interrupt to one process first, in five cases on the same wheel, and in three of them on a wheel of `fbb241cc`. It holds its scripts, its tests and their output.
- **[listed-process-probe](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/listed-process-probe/).** The agent's second probe on the same pull request, as it read on 2026-12-28. It runs the rule about a process that is not on the shared list, on a wheel of `0d82d108` with the patch that it holds. The person agreed to that rule after the first probe.
- **[stopped-run-probe](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/stopped-run-probe/).** The agent's third probe on the same pull request, as it read on 2026-12-28. It sends SIGINT to a fork that reads one expectation alone and catches the signal. It runs that on `main`, on the prototype, and on the prototype with the rule that purba takes such an interrupt as its own. It holds the patch of that rule. The person agreed to the rule.
- **[interrupt-reach-decision](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/interrupt-reach-decision/).** The agent's spec on [Which cases does an interrupt reach while cases run side by side?](https://github.com/kalonji-tools/purba/issues/1807), as it read on 2026-12-28. It reads `main` at `fbb241cc`. The person agreed to it. Its last line is a later mark, which links the post pass that found three breaches in it.
- **[own-handler-before-the-rule](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/own-handler-before-the-rule/).** What a prototype of the rules above printed for a wrong test, on Linux, on 2027-01-01. The signal handler of that test holds a SIGINT back while purba reads an expectation alone. Its last expectation holds only after the ones before it. That prototype did not have the rule on an expectation that no process read alone.
- **[own-handler-with-the-rule](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/own-handler-with-the-rule/).** What a prototype with that rule printed for the same test, on a wheel of `8824a18a` with CPython 3.14.4, on the same day. The file also holds a right test, and two tests whose mask holds the SIGINT back.
- **[last-reader-probe](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/last-reader-probe/).** What purba printed for seven tests, on Linux with CPython 3.14.4, on 2027-01-01. A SIGINT reaches each test while a fork reads an expectation alone. "main" is a wheel of `76ce1344`, and "pull-request" is one of `08e65eb7`. "repair" adds the rule on a fork that raised. The branch `proto/1969-interrupt-reach` holds the tests and the patch in `proto/1969/options/`.
- **[guard-end-probe](../evidence/a-first-interrupt-stops-each-case-that-runs-and-a-second-one-ends-each-process-of-the-run/guard-end-probe/).** When purba and each process that it started ended after two or three SIGTERM, on Linux with CPython 3.14.4, on 2027-01-01. "main" is a wheel of `76ce1344`, and "pull-request" is one of `564b2b30`. The branch `proto/1969-interrupt-reach` holds the script in `proto/1969/guard-end/`.
