## Answer

On this machine, many workers saved at most about half of a suite's time (51%), and only on the longest suite. Two of six suites ran slower at every worker count. Under xdist, each suite ran fastest at 2 or 4 workers. Each ran slower at 22 workers than at 4, and each but networkx ran slower at 16 than at 4. purba's own cost of a trivial case on `main` is 13.4 ms to 14.9 ms. 84% of it is the imports that each test's process makes after its fork. When the zygote holds those modules, a case costs 2.0 ms to 2.4 ms. purba's own process takes 0.5% to 1.4% of the CPU of a case. The rest runs in the zygote and the test's process, and a worker can run it beside another case.

### The machine

- A laptop with an Intel Core Ultra 9 185H: 16 cores (6 performance cores with 2 threads each, 8 efficient cores, 2 low-power cores), so 22 threads. 62 GB of memory. Linux 7.3.9, power profile `balanced`, on mains.
- CPython 3.13.13 with the GIL, through uv. pytest 9.2.0, pytest-xdist 3.9.0, hyperfine 2.0.0.
- Each suite ran offline, inside `unshare -cn`. The runs took place on 2026-12-25, from 08:53Z to 09:34Z, one at a time.

### Real suites

Median wall time of 3 runs after 1 warmup, and the saving against plain pytest. A negative saving is a loss.

| project | commit | tests | plain | `-n 1` | `-n 2` | `-n 4` | `-n 16` | `-n 22` |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| click 8.5.1 | [cf19179e](https://github.com/pallets/click/commit/cf19179e8e2fd54c601378cec9e0d21bb12b6fb1) | 2,459 | 3.23 s | 4.04 s, −25% | 3.32 s, −3% | 3.62 s, −12% | 8.18 s, −153% | 10.38 s, −221% |
| jinja2 3.1.6 | [15206881](https://github.com/pallets/jinja/commit/15206881c006c79667fe5154fe80c01c65410679) | 909 | 1.32 s | 1.66 s, −26% | 1.39 s, −5% | 1.33 s, −1% | 2.56 s, −94% | 3.18 s, −141% |
| attrs 26.1.0 | [7bfc49e9](https://github.com/python-attrs/attrs/commit/7bfc49e9b22d5ba25b6e429524c3d49fee27cb36) | 1,386 | 5.03 s | 5.58 s, −11% | 3.80 s, 24% | 3.63 s, 28% | 4.51 s, 10% | 5.16 s, −3% |
| rich 15.0.0 | [6ac483cb](https://github.com/Textualize/rich/commit/6ac483cbea39cab124dfd3483bba70ffafb71050) | 981 | 3.76 s | 4.08 s, −8% | 2.85 s, 24% | 2.85 s, 24% | 3.32 s, 12% | 4.36 s, −16% |
| pydantic 2.14.4 | [1642a816](https://github.com/pydantic/pydantic/commit/1642a816171707dd8c58da6fff8061a59348402c) | 11,993 | 23.41 s | 27.09 s, −16% | 17.90 s, 24% | 16.42 s, 30% | 17.26 s, 26% | 20.98 s, 10% |
| networkx 3.7 | [49ca2290](https://github.com/networkx/networkx/commit/49ca2290b80c1389eb4d8d8e49dcba73f8fec016) | 10,890 | 77.27 s | 79.96 s, −3% | 49.67 s, 36% | 37.66 s, 51% | 37.92 s, 51% | 40.78 s, 47% |

- **The tests column** counts passed, skipped and expected failures in the plain run. Each configuration of a project passed the same count of tests.
- **A plain run spends 1.3 ms (click) to 7.1 ms (networkx) on each test**, with the start and the collection included.
- **One xdist worker costs 3% to 26% more than plain pytest.** That is xdist's own cost.
- **The spread grows with the workers.** networkx at 16 workers took 37.3 s to 38.4 s in the timed runs, and 33.2 s to 37.8 s in a re-check of 3 runs. One more run, with `--durations=5`, took 24.7 s. A laptop may lower its clock under a long load on many cores, and a CI runner may behave otherwise.
- **networkx's floor of about 36 s comes from neither one test nor collection.** Its slowest test takes 8.3 s, and its collection 2.2 s.
- **What each suite left out.** No suite uses `-k` or `--deselect`. pydantic ignores `tests/pydantic_core`: the ids of those tests hold memory addresses, so xdist's workers collect different ids and refuse the run. pydantic runs with `PYTHONHASHSEED=0` in each configuration, since the ids of `tests/test_migration.py` follow the order of a set. rich pins pygments 2.19.2, the version of its own lock file. networkx runs without its optional extras, so 4 modules skip.

### purba's cost of a case

The wheel is a release build of `main` at `c1792f58` (`maturin build --release`). `mise run build` makes a debug build, which no measure here uses. Each module holds tests that do nothing but read one expectation that holds, unless the row says otherwise.

| part of a case | cost | how |
|---|---:|---|
| a trivial case | 13.4 ms (10 to 100 tests), 14.9 ms (100 to 1,000) | slope of the median wall time of 5 runs |
| the same case, when the module imports `inspect`, `typing` and `weakref`, so that the zygote holds them | 2.0 ms, 2.4 ms | the same slope |
| so, the imports after the fork | 12.5 ms, 84% of a case | the difference, at 100 to 1,000 tests |
| the fork: `clone` in the zygote | 0.24 ms median, 0.39 ms p90 | `strace -T` with `clone` alone traced, 1,000 clones |
| the rest of the test's process: the call, the reading, the watch of descriptors and mappings, the frames and the exit | about 2.1 ms | the case with the modules held, less the fork |
| each fork that reads an expectation alone | 1.16 ms | 3 expectations against 1, 100 tests |
| each replay | 14.7 ms | 3 expectations and a thread alive against 1 expectation and a thread, 100 tests: 2 replays a case |
| a thread that the test starts | 0.97 ms | a thread and 1 expectation against 1 expectation |
| purba's own process | 0.07 ms of CPU, 0.03 ms when the zygote holds the modules | CPU of purba's process against its children, 3 runs; ticks of 10 ms |

- **Each test's process on `main` opens 24 `.pyc` files after its fork**: `inspect`, `ast`, `dis`, `tokenize`, `typing` and what they import. When the module imports `inspect`, `typing` and `weakref`, it opens none. Fixtures imports `inspect` inside the case ([`lib.rs` L247](https://github.com/kalonji-tools/purba/blob/c1792f58/crates/fixtures/src/lib.rs?plain=1#L247)), so each forked process imports it again.
- **A replay imports the same modules again**, because the zygote forks it. A fork that reads an expectation alone forks from the test's process, which already holds them.
- **The cost of a case grows with the size of its module**: from 13.4 ms to 14.9 ms, and from 2.0 ms to 2.4 ms. No measure here shows why.
- **The bare call of a trivial body takes microseconds.** No measure here splits the 2.1 ms further without strace, and strace inflates each system call.

### The costs that records decided and `main` does not build yet

| cost | a case | source |
|---|---:|---|
| the walk of the tree, twice for each case | the six suites here, shallow clones of 191 to 1,591 files: 0.3 ms to 2.8 ms a walk, so 0.6 ms to 5.6 ms | this run |
| | a purba checkout with its build: 190 ms a walk of 66,961 files on this machine; 269 ms to 387 ms a walk of 60,848 files in the record; so 380 ms to 774 ms | this run; [the record of a stock's undo, L19](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L19) |
| one more walk after the last replay | one walk | [the same record, L181](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L181) |
| a temporary directory of its own, made and removed, empty | 0.016 ms | this run. No probe measured the copy after each fork that reads an expectation alone ([its record, L64](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone.md?plain=1#L64)) |
| the list of each child left alive, by a subreaper | 0.369 ms | [the record of a child left alive, L15](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md?plain=1#L15) |

A shallow clone holds a small `.git`. A working checkout, with its whole history and often a virtual environment in the tree, holds more files, and its walk costs more.

### The share

| where the time of a case goes | `main`, trivial case | the zygote holds the modules |
|---|---:|---:|
| purba's process: it reads the frames, [the order decides the outcome](https://github.com/kalonji-tools/purba/blob/c1792f58/crates/execution/src/order.rs?plain=1#L1-L5), and it prints the line | 0.07 ms, 0.5% | 0.03 ms, 1.4% |
| the zygote and the test's process: the fork, the imports, the call, the watch, the exit, each fork that reads alone, each replay | 14.9 ms, 99.5% | 2.1 ms, 98.6% |

- **The run keeps one core busy, and nothing waits.** In the CPU runs, 1,000 trivial cases take 15.0 s of wall time and 14.9 s of CPU.
- **A judgement: purba's process does not limit the workers.** With 1.4% of a case in one process, that process limits a run at about 70 times the speed of one worker. The cores limit a run first, and so does the load of each module in each worker's zygote.
- **A judgement: the walk can move the share.** The record does not name the process that walks. If purba's process walks a suite of 1,591 files twice, each case adds 5.6 ms in that process, more than a whole case costs when the zygote holds the modules.
- **The record already accepts that a walk charges a case with each file that another process writes while the case runs** ([L182](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L182)). With many workers, a case on another worker is such a process.

### Scripts and raw output

On the branch `proto/1778-worker-value` at [3bcf7a25](https://github.com/kalonji-tools/purba/tree/3bcf7a2560fe5f6a6bb4aa90bffa131cc8a5d97c/proto/1778), under `proto/1778/`. The branch is never merged, and it is deleted when the map closes.

- [`scripts/time-suites.sh`](https://github.com/kalonji-tools/purba/blob/3bcf7a2560fe5f6a6bb4aa90bffa131cc8a5d97c/proto/1778/scripts/time-suites.sh), [`scripts/summarize.sh`](https://github.com/kalonji-tools/purba/blob/3bcf7a2560fe5f6a6bb4aa90bffa131cc8a5d97c/proto/1778/scripts/summarize.sh), and [`scripts/check.sh`](https://github.com/kalonji-tools/purba/blob/3bcf7a2560fe5f6a6bb4aa90bffa131cc8a5d97c/proto/1778/scripts/check.sh), which ran the check runs of the setup.
- [`scripts/time-purba.sh`](https://github.com/kalonji-tools/purba/blob/3bcf7a2560fe5f6a6bb4aa90bffa131cc8a5d97c/proto/1778/scripts/time-purba.sh), [`scripts/gen-modules.sh`](https://github.com/kalonji-tools/purba/blob/3bcf7a2560fe5f6a6bb4aa90bffa131cc8a5d97c/proto/1778/scripts/gen-modules.sh), [`scripts/cpu-split.py`](https://github.com/kalonji-tools/purba/blob/3bcf7a2560fe5f6a6bb4aa90bffa131cc8a5d97c/proto/1778/scripts/cpu-split.py), [`scripts/summarize-purba.py`](https://github.com/kalonji-tools/purba/blob/3bcf7a2560fe5f6a6bb4aa90bffa131cc8a5d97c/proto/1778/scripts/summarize-purba.py) and [`scripts/walk-tree.py`](https://github.com/kalonji-tools/purba/blob/3bcf7a2560fe5f6a6bb4aa90bffa131cc8a5d97c/proto/1778/scripts/walk-tree.py).
- [`raw/machine.txt`](https://github.com/kalonji-tools/purba/blob/3bcf7a2560fe5f6a6bb4aa90bffa131cc8a5d97c/proto/1778/raw/machine.txt) names each project's tag, commit, Python, pytest and command. [`raw/suites-summary.txt`](https://github.com/kalonji-tools/purba/blob/3bcf7a2560fe5f6a6bb4aa90bffa131cc8a5d97c/proto/1778/raw/suites-summary.txt) is the table above. Each `raw/<project>-<config>.json` is hyperfine's output, and each `.log` holds the counts of a run.
- [`raw/purba/`](https://github.com/kalonji-tools/purba/tree/3bcf7a2560fe5f6a6bb4aa90bffa131cc8a5d97c/proto/1778/raw/purba) holds the wall times, the CPU split, the `strace` output and [`summary.txt`](https://github.com/kalonji-tools/purba/blob/3bcf7a2560fe5f6a6bb4aa90bffa131cc8a5d97c/proto/1778/raw/purba/summary.txt).
- [`raw/walks.txt`](https://github.com/kalonji-tools/purba/blob/3bcf7a2560fe5f6a6bb4aa90bffa131cc8a5d97c/proto/1778/raw/walks.txt), [`raw/recheck-networkx-n16.json`](https://github.com/kalonji-tools/purba/blob/3bcf7a2560fe5f6a6bb4aa90bffa131cc8a5d97c/proto/1778/raw/recheck-networkx-n16.json) and [`raw/networkx-n16-durations.log`](https://github.com/kalonji-tools/purba/blob/3bcf7a2560fe5f6a6bb4aa90bffa131cc8a5d97c/proto/1778/raw/networkx-n16-durations.log).
