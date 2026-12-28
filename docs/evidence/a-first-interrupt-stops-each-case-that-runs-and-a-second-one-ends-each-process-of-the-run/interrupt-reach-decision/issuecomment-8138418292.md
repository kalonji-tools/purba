## Spec

**A first interrupt stops each case that runs, and a second one ends each process of the run.** The person agreed to the six answers in [the findings of the prototype](https://github.com/kalonji-tools/purba/issues/1807#issuecomment-8138085210), and A1 to A6 below are its rows. Each purba line below is at `fbb241cc`. No line of `crates/` changes.

1. **One new record holds the decision, as [a new question gets a new record, L46](https://github.com/kalonji-tools/purba/blob/fbb241cc/docs/decisions/a-new-question-gets-a-new-record.md?plain=1#L46) asks.** No title on `main` says which cases an interrupt reaches (a judgement). The draft title is the sentence in bold above.
   - **Decision Outcome.** Reach: `crates/**` `tests/**`. Area: execution, interrupt handling. No build lands on today's execution. The bold sentence, then:
     - **The first process that an interrupt reaches signals each other process of the run, once.** So a test that interrupts itself stops the other cases too (A1, A2). A case signals the zygote and the other cases, and never purba. So purba still gets one copy of each Ctrl-C.
     - **At a second interrupt, purba sends SIGKILL to each process of the run, and then it dies** (A3).
     - **Each zygote, case, replay and fork that reads an expectation alone stays in purba's process group** (A4). So Ctrl-Z pauses the cases, and a test that reads the terminal does not freeze.
     - **After a first interrupt, the zygote starts no case, and a case starts no fork that reads an expectation alone.** A test that never started is unreached (A5).
     - **One rule holds for each number of cases at once** (A6).
     - **purba signals no pid of a process that ended.** The process that forked it takes the pid off the shared list before it reaps it.
   - **Considered Options.**
     - **The cases that run go on to their end, and no new case starts.** A case that hangs then holds the run until a second interrupt.
     - **Each case takes a process group of its own.** A test that reads `/dev/tty` then freezes, and one Ctrl-C does not end the run. Ctrl-Z pauses purba, and the cases run on. It ends a process that a test started, which one group does not.
     - **A test that interrupts itself stops alone.** The other cases ran to their end, and a later test started: 4.1 s, and not 0.6 s.
   - **Downside.**
     - A test that ignores the interrupt holds the run until it ends, as with one case.
     - A test with its own signal handler can get one Ctrl-C twice, as with one case.
     - A process that a test started outlives a SIGTERM to purba alone, until [purba ends each child that the process of a case leaves alive, and prints the line of a process left alive](https://github.com/kalonji-tools/purba/issues/1786) is built.
     - After a test interrupted itself, the tester's first Ctrl-C is the first that reaches purba. So a case that holds the interrupt back needs two more (a judgement, from the code of the prototype).
     - No run took place on macOS.
   - **Confirmation.** No command checks it yet. [What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides which part holds it. [Which cases does an interrupt reach while cases run side by side?](https://github.com/kalonji-tools/purba/issues/1807) decided this record.
   - **Evidence.** A copy of the findings and of this spec, with the `README.md` and `raw/` of the prototype at `0d82d108`.
2. **[The record of an interrupt](https://github.com/kalonji-tools/purba/blob/fbb241cc/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md) changes in four lines, and links the new record.**
   - [L59](https://github.com/kalonji-tools/purba/blob/fbb241cc/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md?plain=1#L59) says that purba forwards the interrupt to one process. It says instead that the first process that the interrupt reaches signals each other one.
   - [L60](https://github.com/kalonji-tools/purba/blob/fbb241cc/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md?plain=1#L60) and [L82](https://github.com/kalonji-tools/purba/blob/fbb241cc/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md?plain=1#L82) name purba as the sender of the second copy. They name that first process instead.
   - [L61](https://github.com/kalonji-tools/purba/blob/fbb241cc/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md?plain=1#L61) says that a second interrupt ends the zygote and the test's process or the replay. It says each process of the run instead.
3. **[The record of an interrupted run, L40](https://github.com/kalonji-tools/purba/blob/fbb241cc/docs/decisions/an-interrupted-run-prints-its-count-and-dies-by-the-signal.md?plain=1#L40) gives `interrupted` to the test that the interrupt lands in.** It says each test that the interrupt lands in, and links the new record.
4. **Two records link this issue, and link the new record in its place:** [the cases of a module side by side, L54](https://github.com/kalonji-tools/purba/blob/fbb241cc/docs/decisions/purba-can-run-the-cases-of-a-module-side-by-side-from-the-modules-zygote-and-runs-the-modules-in-turn.md?plain=1#L54), and [a refused write, L44](https://github.com/kalonji-tools/purba/blob/fbb241cc/docs/decisions/purba-interrupts-each-case-that-still-runs-at-a-refused-write.md?plain=1#L44).

**Disclosed:**

- **Today's code does not follow the changed lines of the record of an interrupt until the build lands.** [A first interrupt does not stop the next fork that reads one expectation alone, and a second one leaves that fork alive](https://github.com/kalonji-tools/purba/issues/1882) is one such fault, and the prototype does not have it.
- **The record's pull request waits for [the one of what a case wrote](https://github.com/kalonji-tools/purba/pull/1889).** Both change the two records of an interrupt.
- **`CONTEXT.md` does not change.** [Interrupt](https://github.com/kalonji-tools/purba/blob/fbb241cc/CONTEXT.md?plain=1#L157) and [unreached test](https://github.com/kalonji-tools/purba/blob/fbb241cc/CONTEXT.md?plain=1#L423) already say enough (a judgement).

> [Post pass 1 of #1892](https://github.com/kalonji-tools/purba/pull/1892#issuecomment-8138943720) found three breaches in this spec, after it posted. The new record holds the fix of two. The pass links the code that the third one left out.
