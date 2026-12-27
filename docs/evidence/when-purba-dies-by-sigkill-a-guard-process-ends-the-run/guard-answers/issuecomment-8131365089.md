## The answers of the grilling

The person answered two rounds on 2026-12-27, with "agree" to each question. Round 1 decided D1 to D3, and asked for a prototype. [Do the candidates for a run whose purba dies by SIGKILL hold?](https://github.com/kalonji-tools/purba/issues/1874#issuecomment-8131138336) built it, and round 2 decided D4 to D7.

| | the decision | weighed and not chosen |
|---|---|---|
| D1 | The run ends when purba dies by SIGKILL. | as on `main`: the test runs on, a second run reads the stock that it changed, and a shell that reads purba's output waits for the end of the test |
| D2 | The test's process gets SIGTERM, and SIGKILL after a grace. So the undo of its stocks runs. | SIGKILL at once: the stock stays changed, and the next run fails; SIGTERM alone: a test that blocks SIGTERM lives on |
| D3 | Linux and macOS get the same promise. | Linux alone, by `PR_SET_PDEATHSIG`: on macOS, the processes outlive purba |
| D4 | A guard process sees that purba died. purba forks it before the first zygote. | the zygote polls while it waits for a test, and a thread of it polls during the load: purba then refuses a module that forks as it loads; the zygote polls alone: a load that hangs lives on |
| D5 | The grace is 10 s. | 1 s: it cuts an undo that takes longer, and the stock stays changed |
| D6 | After the SIGKILL, what a second interrupt leaves stays: a changed stock, the temporary directory, and each child of the test. | the guard removes the directory and ends the children: a second rule beside that of a second interrupt, and nobody measured it |
| D7 | purba prints no line. | one line that names SIGKILL and the test: it lands after the shell's next prompt, and it owes a blind rating |

The person also read four details beside round 2, and changed none of them:

- When the operating system refuses the guard, the run goes on without one.
- When something kills the guard, a run is as on `main` today.
- A child that the test holds ends after SIGTERM once [purba ends each child that the process of a case leaves alive, and prints the line of a process left alive](https://github.com/kalonji-tools/purba/issues/1786) is built.
- With cases side by side, the kernel does not kill a case as its zygote ends.
