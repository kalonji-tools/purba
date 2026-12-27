## Findings of the prototype

The branch is [`proto/1874-purba-dies` at `9a95e4ba`](https://github.com/kalonji-tools/purba/tree/9a95e4ba/proto/1874). Its [README](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/README.md) names the wheel of each run. [`death.rs`](https://github.com/kalonji-tools/purba/blob/9a95e4ba/crates/execution/src/death.rs) holds the candidates. A second branch, [`proto/1874-side-by-side` at `dcf1124d`](https://github.com/kalonji-tools/purba/tree/dcf1124d/proto/1874), holds them on the prototype of cases side by side.

Each candidate sends SIGTERM to the test's process, and SIGKILL after a grace. They differ in what sees that purba died. The candidate that polls does not poll the pipe of the tests, as this issue proposed, because purba closes that pipe as each module ends. It polls a pipe of its own, whose write end only purba holds.

### What is alive after SIGKILL to purba alone

[`scenarios-linux.txt`](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/scenarios-linux.txt), with a grace of 700 ms. "Undone" means that the `finally` of the test ran, and that its stock is as before, where the scenario has one.

| scenario | `main` | the zygote polls | and the kernel signals the zygote | and a thread polls | a guard process |
|---|---|---|---|---|---|
| ① a test hangs ([L2](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/scenarios-linux.txt#L2-L7)) | alive | ends, undone | ends, undone | ends, undone | ends, undone |
| ② a test blocks SIGTERM ([L8](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/scenarios-linux.txt#L8-L13)) | alive | killed at the grace | killed at the grace | killed at the grace | killed at the grace |
| ③ a load hangs in Python ([L14](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/scenarios-linux.txt#L14-L19)) | alive | **alive** | ends | ends | ends |
| ③ a load hangs in C code ([L20](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/scenarios-linux.txt#L20-L25)) | alive | **alive** | **alive** | killed at the grace | killed at the grace |
| ③ a load forks, and purba lives ([L74](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/scenarios-linux.txt#L74-L86)) | passes | passes | passes | **the module does not load** | passes |
| ④ a fork that reads one expectation alone hangs ([L26](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/scenarios-linux.txt#L26-L31)) | alive | ends, undone | ends, undone | ends, undone | ends, undone |
| ④ a replay hangs ([L32](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/scenarios-linux.txt#L32-L37)) | alive | ends, undone | ends, undone | ends, undone | ends, undone |
| ⑤ a test holds a child ([L38](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/scenarios-linux.txt#L38-L43)) | alive | ends; its child lives on | ends; its child lives on | ends; its child lives on | ends; its child lives on |
| ⑥ each test's process loads the module, and hangs in the test or in the load ([L44](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/scenarios-linux.txt#L44-L55)) | alive | ends, undone | ends, undone | ends, undone | ends, undone |
| ⑦ a test hangs in C code ([L56](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/scenarios-linux.txt#L56-L61)) | alive | killed at the grace | killed at the grace | killed at the grace | killed at the grace |
| a thread that is no daemon hangs after the test ([L62](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/scenarios-linux.txt#L62-L67)) | alive | ends | ends | ends | ends |
| an `atexit` function of the load hangs in the zygote ([L68](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/scenarios-linux.txt#L68-L73)) | alive | **alive** | **alive** | killed at the grace | killed at the grace |

- **Only the guard holds in each scenario.** The thread holds in each but one: CPython counts it as a second thread, so a module that forks as it loads gets a `DeprecationWarning`, and purba refuses the module.
- **A process that heeds SIGTERM is gone in about 14 ms.** One that does not is gone at the grace, and its stock stays changed.
- **No candidate ends a child that the test started.** [purba ends each child that the process of a case leaves alive, and prints the line of a process left alive](https://github.com/kalonji-tools/purba/issues/1786) builds that check, which a first interrupt still runs. SIGTERM is a first interrupt for the test's process, so a judgement is that the check then ends the child too. After SIGKILL, nothing runs the check.

### A kill at a random moment

[`stress-linux.txt`](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/stress-linux.txt): SIGKILL reached purba at a random moment of a run of 48 tests, 80 times for each candidate. From the kill on, each load and each test hangs. The candidate with the kernel's signal did not run here.

| `main` | the zygote polls | and a thread polls | a guard process |
|---|---|---|---|
| 71 of 80 left a process | 8 of 80 | 0 of 80 | 0 of 80 |

### A run that purba ends

- **purba's own suite of the wheel passes under each candidate that ran it.** 557 of 557 tests pass as on `main`, with the poll and with the thread. With the guard, 556 pass. The test that refuses purba's first fork fails, because that fork is now the guard's. Once purba runs on without a guard that the system refused, each of the 8 tests of `fork.bats` passes ([`suite-linux.txt`](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/suite-linux.txt)). The suite did not run with the kernel's signal.
- **The guard outlives purba by at most 30 ms** in 20 runs that end by themselves, and holds at most 204 kB of its own ([`guard-ends-linux.txt`](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/guard-ends-linux.txt)).

### What each costs

No cost shows. 240 trivial tests took a median of 3,928 ms as on `main`, and 3,766 ms to 3,868 ms with a candidate ([`cost-linux.txt` L1-L7](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/cost-linux.txt#L1-L7)). Other work shared the machine, so a cost of a few percent would not show. This is 240 tests and not the 960 that this issue names.

### Cases side by side

[`side-by-side-linux.txt`](https://github.com/kalonji-tools/purba/blob/dcf1124d/proto/1874/side-by-side-linux.txt), at N=4, with 64 tests in one module:

- **No test that purba asked for ahead starts after purba died**, on that prototype as it was and with each candidate ([L2-L7](https://github.com/kalonji-tools/purba/blob/dcf1124d/proto/1874/side-by-side-linux.txt#L2-L7)). The zygote ends at its first write to the dead purba.
- **That early end cuts the grace of the other cases.** That prototype gives each case `PR_SET_PDEATHSIG` with SIGKILL, so the first case that ends takes the others with it. Of four cases whose undos take 0 s to 0.45 s, one finished its undo ([L20-L23](https://github.com/kalonji-tools/purba/blob/dcf1124d/proto/1874/side-by-side-linux.txt#L20-L23)).
- **Without that signal, the guard gives each case its grace, and the poll leaves processes alive.** With the guard, all four undos finish, and a case that blocks SIGTERM is killed at the grace. With the poll, the two cases that block SIGTERM live on, because the zygote that held the grace has ended ([L18-L19, L24-L25](https://github.com/kalonji-tools/purba/blob/dcf1124d/proto/1874/side-by-side-linux.txt#L14-L25)).

### macOS

The scenarios, the stress and purba's own suite ran on `macos-26-intel`, macOS 26.7.3, at `8b07946e`. A job on `macos-latest` still waited for a runner.

- **Each scenario ends as on Linux**, under the poll, the thread and the guard ([`scenarios-macos.txt` L2-L73](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/scenarios-macos.txt#L2-L73)). A process that heeds SIGTERM is gone in 60 ms to 135 ms. macOS has no `PR_SET_PDEATHSIG`, so the kernel's signal did not run.
- **A kill at a random moment gives the same order**: 54 of 60 runs left a process as on `main`, 6 with the poll, 0 with the thread and 0 with the guard ([L74-L78](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/scenarios-macos.txt#L74-L78)).
- **purba's own suite passes, 557 of 557**, with the poll and with the guard ([`suite-macos.txt`](https://github.com/kalonji-tools/purba/blob/9a95e4ba/proto/1874/raw/suite-macos.txt)).
- The cases side by side did not run on macOS. That prototype uses `pidfd_open`, which Linux alone has.

### What the prototype does not show

- The length of the grace. Each run used 700 ms or 300 ms.
- A guard that something kills. A run without its guard is a run on `main` today.
- Which part of purba holds the guard.
