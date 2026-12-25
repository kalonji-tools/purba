## Answer

On this laptop, 4 cases side by side cut a run of 960 tests by 53% to 75%, and 16 cases by 71% to 92%. Modules side by side, split by the shell, saved about as much at the same count, but only up to one process for each module, so a run of one module gains nothing from them. Neither shape grows with the cores: at 16, a case that uses the CPU took 2.1 to 3.5 times the CPU that it took alone, and the split by the shell rose the same way, so the machine limits both shapes, not purba's code. The grid ran under load for 70 minutes. One cell, re-checked after the grid, ran 3 times faster, so each figure at 8 or 16 depends on the state of the machine. With 4 cases side by side, the Rust code of execution breaks in six places: a stock blocks no case that runs beside it, so an outcome changes from run to run; an interrupt to purba stops one case; a second interrupt leaves test processes alive; what tests write mixes; a replay needs a pipe of its own; and a slow case holds back the cases after it.

### The machine

- The laptop of [How much of a suite's time can many workers save, and what does purba spend on each case?](https://github.com/kalonji-tools/purba/issues/1778): an Intel Core Ultra 9 185H, 16 cores, 22 threads, 62 GB of memory. Linux 7.3.9, power profile `balanced`, on mains. The battery charged from 74% to 100% during the grid, which ran on 2026-12-25 from 11:10Z to 12:20Z ([`machine.txt`](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/raw/grid/machine.txt)).
- CPython 3.13.13 with the GIL, through uv. hyperfine 2.0.0: 1 warmup and 3 runs a cell, one cell after another. Each run of each cell exited 0: hyperfine stops at any other exit.
- **`main`** is the release wheel of `c1792f58` that the measure before this one built. **The prototype** is a release wheel of [4f21b41d](https://github.com/kalonji-tools/purba/commit/4f21b41d1b970dcfabcd4c0c721537b6bb419339), `maturin build --release`. It runs N cases of a module at once when `PURBA_PROTO_CASES` is N.

### The grid

Each folder holds 960 tests, split evenly over 1, 4 or 16 modules. Each test reads one expectation that holds, so no case replays.

- **trivial:** the test does nothing else.
- **cpu:** `sum(range(500_000))`, 4.99 ms of CPU on this machine ([`cpu-body.txt`](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/raw/cpu-body.txt)). A loop in Python would branch before the expectation, which purba refuses with `[second-path]`.
- **sleep:** `time.sleep(0.005)`.
- **main imports:** the module imports `time`. **held imports:** it also imports `inspect`, `typing` and `weakref`, so the zygote holds the modules that each test's process imports after its fork on `main`. This stands in for [The zygote holds the standard modules that purba's code imports in a case, so that no test's process imports them after its fork](https://github.com/kalonji-tools/purba/issues/1799).
- **Modules side by side** runs one purba process for each module, at most N at a time ([`split.sh`](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/scripts/split.sh)). purba takes one query, so one process cannot take a group of modules. A count above the modules adds nothing, so the grid skips it.

#### cases side by side, the prototype: median wall time in s, and the saving against `main`

| folder | `main` | N=1 | N=2 | N=4 | N=8 | N=16 |
|---|---:|---:|---:|---:|---:|---:|
| trivial-main-m1 | 14.27 | 14.24, 0% | 7.87, 45% | 4.95, 65% | 4.23, 70% | 3.48, 76% |
| trivial-main-m4 | 13.81 | 13.79, 0% | 7.92, 43% | 6.52, 53% | 5.03, 64% | 3.90, 72% |
| trivial-main-m16 | 13.67 | 13.61, 0% | 7.70, 44% | 4.94, 64% | 3.96, 71% | 3.50, 74% |
| trivial-held-m1 | 2.11 | 2.11, 0% | 1.02, 52% | 0.69, 67% | 0.62, 70% | 0.53, 75% |
| trivial-held-m4 | 2.18 | 2.11, 3% | 1.20, 45% | 0.74, 66% | 0.61, 72% | 0.52, 76% |
| trivial-held-m16 | 2.80 † | 2.96, -6% | 2.88, -3% † | 1.54, 45% | 0.85, 70% | 0.84, 70% |
| cpu-main-m1 | 19.09 | 19.09, 0% | 10.58, 45% | 7.17, 62% | 5.71, 70% | 4.97, 74% |
| cpu-main-m4 | 19.21 | 19.25, -0% | 11.57, 40% | 7.20, 63% | 6.19, 68% | 6.84, 64% † |
| cpu-main-m16 | 18.73 | 18.76, -0% | 10.50, 44% | 7.19, 62% | 6.10, 67% | 5.37, 71% |
| cpu-held-m1 | 9.52 | 9.40, 1% | 4.95, 48% | 3.20, 66% | 2.49, 74% | 2.03, 79% |
| cpu-held-m4 | 9.11 | 9.14, -0% | 5.02, 45% | 3.16, 65% | 2.46, 73% | 2.07, 77% |
| cpu-held-m16 | 9.33 | 9.30, 0% | 5.24, 44% | 3.35, 64% | 2.62, 72% | 2.20, 76% |
| sleep-main-m1 | 18.88 | 18.81, 0% | 10.09, 47% | 6.03, 68% | 4.45, 76% | 3.76, 80% |
| sleep-main-m4 | 24.18 † | 18.84, 22% | 11.28, 53% | 6.05, 75% | 4.22, 83% | 3.78, 84% |
| sleep-main-m16 | 18.18 | 18.26, -0% | 9.97, 45% | 6.21, 66% | 4.50, 75% | 3.89, 79% |
| sleep-held-m1 | 8.05 | 8.14, -1% | 4.67, 42% † | 2.06, 74% | 1.26, 84% | 0.94, 88% |
| sleep-held-m4 | 7.58 | 7.61, -0% | 3.69, 51% | 1.90, 75% | 1.00, 87% | 0.57, 92% |
| sleep-held-m16 | 8.33 | 7.92, 5% | 3.95, 53% | 2.47, 70% | 1.55, 81% | 1.10, 87% |

#### modules side by side, the split by the shell: median wall time in s, and the saving against `main`

| folder | `main` | N=1 | N=2 | N=4 | N=8 | N=16 |
|---|---:|---:|---:|---:|---:|---:|
| trivial-main-m4 | 13.81 | 13.98, -1% | 7.73, 44% | 5.28, 62% |  |  |
| trivial-main-m16 | 13.67 | 13.63, 0% | 7.53, 45% | 5.13, 62% | 3.89, 72% | 3.53, 74% |
| trivial-held-m4 | 2.18 | 2.13, 2% | 1.17, 46% | 0.74, 66% |  |  |
| trivial-held-m16 | 2.80 † | 2.45, 13% | 2.35, 16% † | 0.97, 65% | 0.66, 77% | 0.42, 85% |
| cpu-main-m4 | 19.21 | 18.88, 2% | 10.85, 44% | 7.90, 59% |  |  |
| cpu-main-m16 | 18.73 | 18.90, -1% | 11.20, 40% | 7.36, 61% | 5.73, 69% | 4.91, 74% |
| cpu-held-m4 | 9.11 | 9.20, -1% | 4.91, 46% | 3.14, 66% |  |  |
| cpu-held-m16 | 9.33 | 9.54, -2% | 5.13, 45% | 3.32, 64% | 2.45, 74% | 2.07, 78% |
| sleep-main-m4 | 24.18 † | 18.48, 24% | 9.74, 60% | 5.83, 76% |  |  |
| sleep-main-m16 | 18.18 | 18.33, -1% | 9.61, 47% | 5.72, 69% | 4.34, 76% | 4.46, 75% |
| sleep-held-m4 | 7.58 | 7.66, -1% | 3.69, 51% | 1.86, 75% |  |  |
| sleep-held-m16 | 8.33 | 8.07, 3% | 5.55, 33% † | 2.23, 73% | 1.23, 85% | 0.67, 92% |

#### † the re-checks: median wall time of 3 runs, timed and re-checked

- main-sleep-main-m4: 24.18 s timed, 18.50 s re-checked (18.41 to 18.58)
- main-trivial-held-m16: 2.80 s timed, 2.26 s re-checked (2.23 to 2.28)
- proto-cpu-main-m4-n16: 6.84 s timed, 2.13 s re-checked (2.06 to 3.89)
- proto-sleep-held-m1-n2: 4.67 s timed, 3.80 s re-checked (3.75 to 3.82)
- proto-trivial-held-m16-n2: 2.88 s timed, 1.23 s re-checked (1.21 to 1.25)
- split-sleep-held-m16-n2: 5.55 s timed, 3.82 s re-checked (3.81 to 3.83)
- split-trivial-held-m16-n2: 2.35 s timed, 1.20 s re-checked (1.20 to 1.20)


- **The ranges in the answer leave out each † cell, and each row whose `main` has a †.** A † cell ran slower than its siblings and took more CPU for the same work; its re-check is in the list above.
- **The prototype costs nothing at N=1.** On each folder without a re-check, it is at most 1% slower than `main`.
- **One purba process for each module costs nothing either.** On each folder without a re-check, the split at N=1 is within 3% of one process for the folder.
- **The CPU of the same work grows with the count** ([the CPU table](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/raw/grid-summary.md)). trivial with main imports in 1 module: 14.2 s at N=1, 44.9 s at N=16. cpu with held imports in 16 modules: 9.3 s, 19.6 s. The split by the shell, with no Rust change, rises the same way: 13.6 s to 53.0 s for trivial in 16 modules. A judgement: the six performance cores share two threads each, and the other ten cores run slower.
- **With 16 modules and held imports, the split by the shell is faster:** 0.42 s against 0.84 s for trivial, 0.67 s against 1.10 s for sleep. A judgement: the prototype still loads and runs the modules in turn, so the cases of each module start and drain one module at a time.
- **For trivial tests, the held imports save more than the count.** One case at a time with held imports, 2.1 s, beats 16 cases side by side with the imports of `main`, 3.5 s.

### What breaks when one zygote runs cases side by side

The prototype changes 4 files: 177 lines in, 37 out ([the diff](https://github.com/kalonji-tools/purba/commit/4f21b41d1b970dcfabcd4c0c721537b6bb419339)). It gives each case that runs a pipe of its own. The zygote polls the pipe of tests and a pidfd of each child ([`forked.rs` L101](https://github.com/kalonji-tools/purba/blob/4f21b41d1b970dcfabcd4c0c721537b6bb419339/crates/execution/src/forked.rs?plain=1#L101)), and purba asks up to N tests ahead, then reads each case in the order of the tests ([`hand.rs` L188](https://github.com/kalonji-tools/purba/blob/4f21b41d1b970dcfabcd4c0c721537b6bb419339/crates/execution/src/hand.rs?plain=1#L188)). Each probe ran on `main` and on the prototype with 4 cases side by side ([`breaks.sh`](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/scripts/breaks.sh)).

| part | `main` | 4 cases side by side | probe |
|---|---|---|---|
| **a stock left changed** | it blocks `test_later` and `test_via`, the later tests of its module. 20 runs give one summary | the two run beside the case that changes the stock, and read its writes or not. 20 runs give six summaries. The tests of the next module stay blocked | [main](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/raw/breaks/stock-repeat-main.txt), [4 side by side](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/raw/breaks/stock-repeat-proto4.txt) |
| **SIGINT to purba's process alone** | `test_0` interrupted, 7 unreached, in 15 ms | `test_0` interrupted; `test_1` to `test_3` ran 2 s more and passed. purba forwards an interrupt to one test's process ([`interrupt.rs` L89](https://github.com/kalonji-tools/purba/blob/4f21b41d1b970dcfabcd4c0c721537b6bb419339/crates/execution/src/interrupt.rs?plain=1#L89), [L304-L315](https://github.com/kalonji-tools/purba/blob/4f21b41d1b970dcfabcd4c0c721537b6bb419339/crates/execution/src/interrupt.rs?plain=1#L304-L315)) | [main](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/raw/breaks/interrupt-pid-main.out), [4 side by side](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/raw/breaks/interrupt-pid-proto4.out) |
| **a second SIGINT, 100 ms later** | the first already ended the run; no process is left | 2 test processes outlive purba, under `systemd --user`. The second interrupt kills one test's process and the zygote ([`interrupt.rs` L318-L326](https://github.com/kalonji-tools/purba/blob/4f21b41d1b970dcfabcd4c0c721537b6bb419339/crates/execution/src/interrupt.rs?plain=1#L318-L326)) | [main](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/raw/breaks/interrupt-twice-main.after), [4 side by side](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/raw/breaks/interrupt-twice-proto4.after) |
| **SIGINT to the process group**, as a terminal sends it | `test_0` interrupted, 7 unreached | 4 interrupted, 4 unreached: each test's process gets the signal itself | [4 side by side](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/raw/breaks/interrupt-group-proto4.out) |
| **what a test writes** | the lines of a test, then its line | the lines of 4 tests mix, and come before the 4 lines of their outcomes | [main](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/raw/breaks/output-main.out), [4 side by side](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/raw/breaks/output-proto4.out) |
| **a replay** | runs | the prototype refuses it: a replay takes a pipe that purba does not count ([`zygote.rs` L578](https://github.com/kalonji-tools/purba/blob/4f21b41d1b970dcfabcd4c0c721537b6bb419339/crates/execution/src/zygote.rs?plain=1#L578)) | [4 side by side](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/raw/breaks/replay-proto4.err) |
| **the order of the outcomes** | the order of the tests | kept. A slow case holds back the cases after it: a first test of 1 s and 39 of 50 ms take 1.65 s, against 3.64 s on `main` | [`order-proto4.meta`](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/raw/breaks/order-proto4.meta) |

- **A judgement: a reader that takes any case that ended would cut the slow-case example to about 1.1 s.** The 39 short cases would spread over 3 pipes while the slow one runs. The line of each case would then come out of order, or wait in a buffer. The prototype does not build it.
- **A judgement: modules side by side break the stock too.** A stock that a case leaves changed blocks each later test that takes it, "in its module and in each later one" ([the record of a run, L41](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/execution-runs-the-modules-of-a-run.md?plain=1#L41)). A later module that runs beside it may start before the stock's outcome. No probe here runs it.
- **A judgement: the pidfd is Linux's alone.** CI runs purba on macOS ([`ci.yml` L278](https://github.com/kalonji-tools/purba/blob/c1792f58/.github/workflows/ci.yml?plain=1#L278)), which needs another way to wait for any of the children.
- **Unmeasured: a child that fills the pipe of another case while purba reads one.** purba reads one pipe at a time, so a case that writes more than a pipe holds waits until purba reaches its pipe ([`zygote.rs` L345](https://github.com/kalonji-tools/purba/blob/4f21b41d1b970dcfabcd4c0c721537b6bb419339/crates/execution/src/zygote.rs?plain=1#L345)).

### Scripts and raw output

On the branch `proto/1802-side-by-side` at [3f655e47](https://github.com/kalonji-tools/purba/tree/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802), under `proto/1802/`. The branch is never merged, and it is deleted when the map closes.

- [`gen-grid.sh`](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/scripts/gen-grid.sh) writes the grid, [`time-grid.sh`](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/scripts/time-grid.sh) times it, [`recheck.sh`](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/scripts/recheck.sh) holds the re-checks, which ran by hand, and [`summarize.py`](https://github.com/kalonji-tools/purba/blob/3f655e47601b40cc0aa27ef55cd1fab724dfc19e/proto/1802/scripts/summarize.py) made the tables.
