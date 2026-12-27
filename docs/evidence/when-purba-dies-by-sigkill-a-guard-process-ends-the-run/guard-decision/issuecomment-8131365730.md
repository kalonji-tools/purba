## Spec

**When purba dies by SIGKILL, a guard process ends the run.** The person decided it in [the answers of the grilling](https://github.com/kalonji-tools/purba/issues/1821#issuecomment-8131365089). Each purba line below is at `70e222b2`, unless its link names another commit. No line of `crates/` changes.

1. **One new record holds the decision, as [a new question gets a new record, L46](https://github.com/kalonji-tools/purba/blob/70e222b2/docs/decisions/a-new-question-gets-a-new-record.md?plain=1#L46) asks.** No title on `main` says what ends a run whose purba died (a judgement). `git ls-tree --name-only 70e222b2 docs/decisions/ | grep -E 'sigkill|guard|dies|outliv|orphan'` prints two titles, on a commit message and on an interrupted run. The draft title is the sentence in bold above.
   - **Decision Outcome.** Reach: `crates/**` `tests/**`. Area: execution, interrupt handling. The bold sentence, then D1 to D7 of the answers as a list, each with why it won. A figure shows the guard beside purba, the zygote and the test's process. No build lands on today's execution.
   - **What the guard does**, as the prototype did it, but for the last line:
     - purba forks it before the first zygote. It runs no Python, and blocks each signal that it can, so a Ctrl-C does not end it.
     - It reads a pipe whose write end only purba holds. The end of that pipe means that purba ended. purba closes the pipe of the tests as each module ends, so that pipe cannot tell.
     - It holds the pid of the zygote, of each test's process, of each replay and of each fork that reads one expectation alone. When purba ended and none of them is alive, it ends at once.
     - It sends each of them SIGTERM, which each takes as a first interrupt. After 10 s, it sends SIGKILL to each one still alive.
     - Once it saw a process end, it sends that pid no signal again. The prototype did not do this, and the person did not weigh it.
   - **Considered Options.** The column "weighed and not chosen" of D1 to D7, each with why it lost.
   - **Downside.**
     - Each run has one process more, which holds up to 204 kB of its own.
     - A test that hangs in C code, or that blocks SIGTERM, lives up to 10 s more, and then its stock stays changed. The next run can fail on it.
     - After the SIGKILL, each child of the test lives on, and the temporary directory stays.
     - A run whose guard was refused or killed leaves its processes, as on `main`. No line says so.
     - Between the end of a process and the guard's next look at its pid, the operating system can give that pid to another process, which the guard then signals (a judgement).
   - **Confirmation.** No command checks it yet. [What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides which part holds the guard. [Do the zygote and the test's process end when purba dies by SIGKILL?](https://github.com/kalonji-tools/purba/issues/1821) decided this record.
   - **Evidence.** A copy of the answers and of this spec. A copy of the findings and the answer of the prototype, with its `README.md` and `raw/` at `9a95e4ba`, and `side-by-side-linux.txt` at `dcf1124d`.
2. **[The record of the time limit](https://github.com/kalonji-tools/purba/blob/70e222b2/docs/decisions/purba-stops-a-test-that-runs-past-a-time-limit.md) changes in two lines**, as [a record is rewritten, not amended, L92](https://github.com/kalonji-tools/purba/blob/70e222b2/docs/decisions/a-record-is-rewritten-not-amended.md?plain=1#L92) asks when an issue that a record waits on closes. [L46](https://github.com/kalonji-tools/purba/blob/70e222b2/docs/decisions/purba-stops-a-test-that-runs-past-a-time-limit.md?plain=1#L46) links this issue, and links the new record in its place. [L39](https://github.com/kalonji-tools/purba/blob/70e222b2/docs/decisions/purba-stops-a-test-that-runs-past-a-time-limit.md?plain=1#L39) says that the zygote and the test's process outlive purba. It says instead that the guard ends them, and that the limit does not.
3. **[The record of an interrupt](https://github.com/kalonji-tools/purba/blob/70e222b2/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md) gains one line that links the new record**, since [the new record and the older one link each other](https://github.com/kalonji-tools/purba/blob/70e222b2/docs/decisions/a-new-question-gets-a-new-record.md?plain=1#L47).
4. **`CONTEXT.md` gains one term, Guard**: "The process that purba forks before the first [zygote](#zygote) of a [run](#run), and that ends the other processes of the run when purba dies." [A term qualifies when it is specific to purba](https://github.com/kalonji-tools/purba/blob/70e222b2/docs/decisions/a-term-belongs-to-the-glossary.md?plain=1#L67), and `git show 70e222b2:CONTEXT.md | grep -i guard` prints nothing.

| fact that the person weighed | source |
|---|---|
| after SIGKILL to purba, `out=$(timeout -s KILL 2 …)` goes on after 12.0 s, the time of the test, and after 2.0 s with pytest | [`main-today.txt` L1-L3 at `9a95e4ba`](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/main-today.txt#L1-L3) |
| a second run beside the orphan fails on the row that the orphan's stock holds | [L4-L13](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/main-today.txt#L4-L13) |
| SIGKILL to each process leaves the row, and the next run fails; SIGTERM to the test's process undoes it, and the next run passes | [L14-L27](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/main-today.txt#L14-L27) |
| the guard ends the run in each of 12 scenarios, on Linux and on macOS; the poll alone leaves a load that hangs | [`scenarios-linux.txt`](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/scenarios-linux.txt), [`scenarios-macos.txt`](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/scenarios-macos.txt) |
| after a kill at a random moment, 71 of 80 runs left a process as on `main`, 8 with the poll, and 0 with the guard; on macOS, 54, 6 and 0 of 60 | [`stress-linux.txt`](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/stress-linux.txt), [`scenarios-macos.txt` L74-L78](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/scenarios-macos.txt#L74-L78) |
| with a thread that polls during the load, purba refuses a module that forks as it loads | [`scenarios-linux.txt` L81-L84](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/scenarios-linux.txt#L81-L84) |
| purba's own suite passes with the guard: 557 of 557 on macOS; on Linux 556, and `fork.bats` passes once purba runs on without a refused guard | [`suite-macos.txt`](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/suite-macos.txt), [`suite-linux.txt`](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/suite-linux.txt) |
| at N=4, only the guard gives each case its grace and leaves no process, once the kernel does not kill a case as its zygote ends | [`side-by-side-linux.txt` L14-L25 at `dcf1124d`](https://github.com/kalonji-tools/purba/blob/dcf1124d/proto/1874/side-by-side-linux.txt#L14-L25) |
| cargo-nextest, Buildkite and `docker stop` wait 10 s before SIGKILL | [the survey of runners, L40](https://github.com/kalonji-tools/purba/blob/70e222b2/docs/evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/runner-interrupt-survey/interrupt-runners.md?plain=1#L40), [L173-L174](https://github.com/kalonji-tools/purba/blob/70e222b2/docs/evidence/an-interrupt-stops-the-run-and-a-second-one-exits-at-once/runner-interrupt-survey/interrupt-runners.md?plain=1#L173-L174) |
| a second interrupt skips the check for children, so each child that the case left outlives the run | [the record of a process left alive, L89](https://github.com/kalonji-tools/purba/blob/70e222b2/docs/decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md?plain=1#L89) |

**Disclosed:**

- **The guard acts on each death of purba, and not on SIGKILL alone.** The pipe ends at a crash too. The prototype sent only SIGKILL.
- **No run used a grace of 10 s.** The prototype used 700 ms and 300 ms.
- **SIGKILL to purba's whole process group ends the guard too.** It also ends each process of the run that stays in that group (a judgement).
- **On `main`, SIGTERM undoes the stocks, and no more.** No case has a temporary directory of its own until [Each case gets a temporary directory of its own, and each fork that reads an expectation alone puts it back](https://github.com/kalonji-tools/purba/issues/1788) is built, and no check ends a child until [purba ends each child that the process of a case leaves alive, and prints the line of a process left alive](https://github.com/kalonji-tools/purba/issues/1786) is built.
- **The prototype did not run on Apple silicon, nor at N=4 on macOS.** The job on `macos-latest` got no runner.
- **A cost of a few percent would not have shown.** Other work shared the machine of [`cost-linux.txt`](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/cost-linux.txt).


> [Post pass 1 of #1879](https://github.com/kalonji-tools/purba/pull/1879#issuecomment-8131865799) found seven breaches in this spec, after it posted. The new record or the body of the pull request holds the fix of each.