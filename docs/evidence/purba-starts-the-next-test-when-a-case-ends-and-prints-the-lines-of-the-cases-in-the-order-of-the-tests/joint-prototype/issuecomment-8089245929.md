## Findings of the joint prototype

The branch is [`proto/1812-joint` at `e169c440`](https://github.com/kalonji-tools/purba/tree/e169c440/proto/1812). Its [README](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/README.md) lists each commit and how to run each probe.

The person asked for the workers, an async test and a time limit together: "for all of them correctness is the only constraint". The prototype builds on [the side-by-side prototype](https://github.com/kalonji-tools/purba/issues/1802#issuecomment-8066871512) at `4f21b41d`, in two timeboxes of one hour. Each probe ran on a wheel built from a named commit, with CPython 3.13.13, on Linux with 22 cores. It adds 689 lines to the crates of `main` and removes 51. It picks no shape of execution. Each grilling below decides.

### [How many cases of a module does purba run at once by default, and what raises the count?](https://github.com/kalonji-tools/purba/issues/1804)

- 960 trivial tests took 2,175 ms at N=1, 830 ms at N=4 and 668 ms at N=16 ([final-t2.txt L39-L41](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/final-t2.txt#L39-L41)).
- 200 tests of 20 ms, of which 20 take a stock, took 4,871 ms, 1,954 ms and 1,075 ms ([L43-L45](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/final-t2.txt#L43-L45)).
- At N=1 the prototype is faster than `main` (2,175 ms against 13,586 ms, [L37](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/final-t2.txt#L37)). The walk of the stocks imports `inspect` in the zygote. That gain belongs to [The zygote holds the standard modules that purba's code imports in a case, so that no test's process imports them after its fork](https://github.com/kalonji-tools/purba/issues/1799), not to the workers.

### [Which cases may run beside a case that takes a stock?](https://github.com/kalonji-tools/purba/issues/1805)

- The candidate holds. After its load, the zygote reads the signature of each test and follows each `use(…)` default. It calls no fixture. It names each test that reaches the class of a stock. purba asks such a test only when no case runs, and asks no other test until it ends.
- So purba knows before the fork which tests take a stock. The candidate called this a judgement; the prototype builds it.
- 20 runs of `tests/stock` gave one summary at N=1, N=4 and N=16. The side-by-side prototype gave two summaries at N=4 ([final-t2.txt L22-L25](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/final-t2.txt#L22-L25)).
- With 1 test in 10 that takes a stock, N=4 still saves 60% of the run ([L43-L44](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/final-t2.txt#L43-L44)).

### [Which case does the walk of the tree charge with a file that changed while cases ran side by side?](https://github.com/kalonji-tools/purba/issues/1806)

- `main` has no walk. The prototype uses a crude walk: the size and the mtime of each file under the folder where the run starts.
- One test of 8 appends a row to a file. The walk charged that test at N=1 and at N=4 ([walk.txt L1-L18](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/walk.txt#L1-L18)).
- **The candidate changes the state that a run leaves.** At N=4, purba saw the change only after all 8 cases ran, so it ran all 8 again. The second run of the writer appended its row again. The file held 2 rows at N=4 and 1 row at N=1 (same lines).
- On a folder of 5 files, the walk cost nothing that the probe can measure: 572 ms against 579 ms ([L19-L20](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/walk.txt#L19-L20)). The cost on a real tree is unmeasured.

### [Which cases does an interrupt reach while cases run side by side?](https://github.com/kalonji-tools/purba/issues/1807)

- Each case runs in a process group of its own. The zygote sends the first interrupt to the group of each case, and then reads no more asks. A case dies with the zygote (`PR_SET_PDEATHSIG`, Linux only). So a second interrupt, which kills the zygote, ends each case.
- SIGTERM to purba's process alone interrupted 4 of 4 cases and left no process. The side-by-side prototype reached 1 of 4 ([interrupt/proto1812-once.out](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/interrupt/proto1812-once.out), [proto1802-once.out](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/interrupt/proto1802-once.out)).
- A second interrupt, with tests that block both signals, left no process. The side-by-side prototype left 3 ([final-t2.txt L30-L35](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/final-t2.txt#L30-L35)).
- Open: a second interrupt leaves the output files of the cases that it killed.

### [What does the tester see of what tests write while cases run side by side?](https://github.com/kalonji-tools/purba/issues/1808)

- The candidate holds. With N > 1, the stdout and the stderr of each case go to files, and purba writes them out before the line of the case.
- The screen at N=4 is the screen at N=1. On the side-by-side prototype, the lines mix ([final-t2.txt L26-L28](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/final-t2.txt#L26-L28)).

### [Which test starts when a case ends, and in which order do the lines of the cases print?](https://github.com/kalonji-tools/purba/issues/1809)

- The candidate holds. Each ask takes the first free place. The zygote writes that place to a pipe of places, and purba reads each case from its place in the order of the tests. purba asks up to 64 tests ahead.
- A first test of 1 s and 39 tests of 50 ms took 1,531 ms on fixed places at N=4, and 1,044 ms on the first free place. At N=1 they took 3,168 ms ([places.txt L1-L5](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/places.txt#L1-L5)).
- Found on the way: with 64 asks in the pipe, the zygote forked the waiting asks after an interrupt. The zygote now reads no ask after one.

### A pipe for the replay

- Each replay runs in a pipe of its own, outside the N places. At N=4, the output of a folder with a replay equals its output at N=1. Fixed places refused it with an internal error ([places.txt L6-L23](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/places.txt#L6-L23)).

### For [On which loop and in which task does purba run an async test and an async fixture?](https://github.com/kalonji-tools/purba/issues/1781) and [How long may a test run, who sets the limit, and what does purba print and undo when it stops a test?](https://github.com/kalonji-tools/purba/issues/1822)

- The zygote holds the clock of each case. At the limit, it sends SIGUSR1. The case raises `TimeLimit`, a `BaseException`, and its undo runs. After a grace, the zygote kills the group of the case. A sync hang, an async hang, an `except Exception`, a blocked SIGUSR1 and the child of a hung test each stopped. No child was left ([final-t2.txt L4-L20](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/final-t2.txt#L4-L20)). This is the shape of cargo-nextest ([research.md §1d](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/research.md#L44-L49)).
- An async test runs in a loop of its own case, and the outputs at N=1, N=4 and N=16 are the same ([L2-L3](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/final-t2.txt#L2-L3)). The loop costs about 1.3 ms for each case ([L46-L47](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/final-t2.txt#L46-L47)).
- **An async test needs assertion too.** The rewrite skips each `async def` test ([`rewrite.rs` L313](https://github.com/kalonji-tools/purba/blob/0c51e615/crates/assertion/src/rewrite.rs#L313)), so each assert of the test runs "in the act".
- **To stop an async test, a cancel of its task gives the same outcome in each run; a raise does not** (5 runs each, [soft.txt](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/soft.txt)):

  | the test | raise from the handler | cancel of the task |
  |---|---|---|
  | awaits | 5 stopped, undo ran | 5 stopped, undo ran |
  | awaits in a loop | 3 stopped, 2 killed | 5 stopped, undo ran |
  | spins with no await | 1 stopped, 4 killed | 5 killed |
  | swallows the cancel | 5 killed | 5 killed |

  The prototype now cancels an async test and raises in a sync test. No runner in the survey raises from a handler inside the loop ([research.md §1g, §2](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/research.md#L66-L81)).
- The handler of the stop survives each fork. Installed in each case, it imported `asyncio` there, and 960 trivial tests took about 8 s at N=4. Installed once in the zygote, they take 830 ms.

### What the prototype does not show

- macOS. `pidfd_open` and `PR_SET_PDEATHSIG` exist only on Linux. The README names a portable form of each, unbuilt.
- An async fixture, and the cost of the walk on a real tree.
- A child of a test outlived purba for a moment once at `f33d7e71` ([final.txt L20](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/final.txt#L20)), and once in a run that no file keeps. 30 runs at `30120cd8` left none ([linger.txt](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/linger.txt)). The cause is unknown.
