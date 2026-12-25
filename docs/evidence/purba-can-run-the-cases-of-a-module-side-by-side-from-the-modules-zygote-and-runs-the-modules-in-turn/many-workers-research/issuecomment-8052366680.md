## Answer

Each runner picks one of three worker units, and that choice decides who pays for isolation. A process per test (cargo-nextest, pytest-forked) stops a test with an OS signal. nextest loads the binary again for each test, while pytest-forked forks from a process that already loaded the module. A reused process (pytest-xdist, Jest, Vitest, Django, stestr, `go test`) loads code once per worker, and lets a test leave state for a later test on that worker. Threads (JUnit, pytest-run-parallel) share everything, and the tester declares locks. No runner read here orders tests across workers: "later" always means later on the same worker. In the trackers, output, crashes and the state a worker keeps draw the most title matches. In oxitest, 32 of the 46 `fix` commits of the worker protocol changed behaviour, and 11 of those fixed how a line on the pipe was read.

Each line number below is at the tag that the Sources name.

### The unit of a worker

| runner | unit | what each worker loads | source |
|---|---|---|---|
| pytest-xdist | a process (execnet `popen`) | every test module: each worker runs a full collection | [how-it-works.rst L5-L22](https://github.com/pytest-dev/pytest-xdist/blob/v3.9.0/docs/how-it-works.rst?plain=1#L5-L22) |
| cargo-nextest | one process per test | the test binary, again for each test | [how-it-works.md L73](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/site/src/docs/design/how-it-works.md?plain=1#L73) |
| `go test` | one process per package; `t.Parallel` tests are goroutines in it | the package and its `init`, once per binary | [test.go L68, L297-L311](https://github.com/golang/go/blob/go1.27.5/src/cmd/go/internal/test/test.go#L297-L311) |
| JUnit | threads in one JVM (`ForkJoinPool` by default) | each class, once per JVM | [parallel-execution.adoc L151-L156](https://github.com/junit-team/junit-framework/blob/r6.1.3/documentation/modules/ROOT/pages/writing-tests/parallel-execution.adoc?plain=1#L151-L156) |
| Vitest | a child process (`forks`, the default) or a worker thread | a fresh module graph per file, unless `isolate: false` | [parallelism.md L14-L17](https://github.com/vitest-dev/vitest/blob/v5.1.2/docs/guide/parallelism.md?plain=1#L14-L17), [improving-performance.md L28-L34](https://github.com/vitest-dev/vitest/blob/v5.1.2/docs/guide/improving-performance.md?plain=1#L28-L34) |
| Jest | a child process (default) or a worker thread | its own module registry per file | [jest-worker README L68](https://github.com/jestjs/jest/blob/v30.5.2/packages/jest-worker/README.md?plain=1#L68), [Configuration.md L1484](https://github.com/jestjs/jest/blob/v30.5.2/docs/Configuration.md?plain=1#L1484) |
| Django | a `multiprocessing.Pool` process | under fork, what the parent imported; under spawn or forkserver, `django.setup()` again | [runner.py L443-L452, L565-L578](https://github.com/django/django/blob/6.1.4/django/test/runner.py#L443-L578) |
| stestr | one runner process per partition | the modules of its partition | [MANUAL.rst L390-L395](https://github.com/mtreinish/stestr/blob/4.2.1/doc/source/MANUAL.rst?plain=1#L390-L395) |
| pytest-forked | one forked child per test, from the pytest process | nothing new: the child inherits the imported modules | [`__init__.py` L133-L139](https://github.com/pytest-dev/pytest-forked/blob/v1.7.5/src/pytest_forked/__init__.py#L133-L139) |
| pytest-run-parallel | threads that run copies of one test | shared; a stress tool, "not useful to speed up" a suite | [README.md L27-L33](https://github.com/Quansight-Labs/pytest-run-parallel/blob/v0.10.0/README.md?plain=1#L27-L33) |

For JUnit, the build tool forks the JVMs. Maven Surefire defaults to `forkCount=1` and `reuseForks=true`, one JVM per module ([fork options](https://maven.apache.org/surefire/maven-surefire-plugin/examples/fork-options-and-parallel-execution.html)).

### How tests are split

- **pytest-xdist.** `--dist load` sends about 25% of the tests round robin, then feeds each worker as it finishes ([how-it-works.rst L38](https://github.com/pytest-dev/pytest-xdist/blob/v3.9.0/docs/how-it-works.rst?plain=1#L38)). `loadscope`, `loadfile` and `loadgroup` keep a module, a file or a named group on one worker ([distribution.rst L71-L136](https://github.com/pytest-dev/pytest-xdist/blob/v3.9.0/docs/distribution.rst?plain=1#L71-L136)). All workers must collect the same tests in the same order ([known-limitations.rst L6-L9](https://github.com/pytest-dev/pytest-xdist/blob/v3.9.0/docs/known-limitations.rst?plain=1#L6-L9)).
- **cargo-nextest.** One queue holds the tests of every binary, and a free slot takes the next test ([how-it-works.md L69-L73](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/site/src/docs/design/how-it-works.md?plain=1#L69-L73)).
- **`go test`.** Packages run in parallel up to `-p`. Inside a binary, tests run in source order. A `t.Parallel` test "pauses until all non-parallel tests have finished" ([testing.go L1909-L1910](https://github.com/golang/go/blob/go1.27.5/src/testing/testing.go#L1909-L1910)).
- **JUnit.** The switch alone runs nothing at once: the default mode `SAME_THREAD` still runs each node in turn ([parallel-execution.adoc L9-L23](https://github.com/junit-team/junit-framework/blob/r6.1.3/documentation/modules/ROOT/pages/writing-tests/parallel-execution.adoc?plain=1#L9-L23)).
- **Vitest and Jest.** The unit is the file. Tests in a file run in order unless marked `concurrent` ([parallelism.md L27](https://github.com/vitest-dev/vitest/blob/v5.1.2/docs/guide/parallelism.md?plain=1#L27)). Jest runs in band when at most 20 files each ran under 1 s before ([testSchedulerHelper.ts L40-L55](https://github.com/jestjs/jest/blob/v30.5.2/packages/jest-core/src/testSchedulerHelper.ts#L40-L55)).
- **Django.** The unit is the `TestCase` class, and the process count is capped at the class count ([runner.py L1006-L1013, L1271-L1275](https://github.com/django/django/blob/6.1.4/django/test/runner.py#L1006-L1013)).
- **stestr.** It splits up front, into partitions of equal recorded time ([scheduler.py L24-L30](https://github.com/mtreinish/stestr/blob/4.2.1/stestr/scheduler.py#L24-L30)).

### Shared state

- **pytest-xdist** has no lock. A session fixture runs once per worker, and the docs offer a `FileLock` recipe ([how-to.rst L156-L166](https://github.com/pytest-dev/pytest-xdist/blob/v3.9.0/docs/how-to.rst?plain=1#L156-L166)).
- **cargo-nextest** isolates memory by process. A test group with `max-threads = 1` is a mutex ([test-groups.md L11-L17](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/site/src/docs/configuration/test-groups.md?plain=1#L11-L17)). `NEXTEST_TEST_GLOBAL_SLOT` numbers each running test, so that a test can pick a port or a database ([env-vars.md L145-L149](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/site/src/docs/configuration/env-vars.md?plain=1#L145-L149)). Its docs name the cost: shared in-memory state becomes "harder to achieve" ([why-process-per-test.md L52](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/site/src/docs/design/why-process-per-test.md?plain=1#L52)).
- **`go test`** panics when a parallel test calls `t.Setenv` or `t.Chdir`, because each "affects the whole process" ([testing.go L1986-L2022](https://github.com/golang/go/blob/go1.27.5/src/testing/testing.go#L1986-L2022)).
- **JUnit** has `@ResourceLock`, with keys for system properties, `System.out`, locale and time zone. It also has `@Isolated` ([parallel-execution.adoc L281-L310](https://github.com/junit-team/junit-framework/blob/r6.1.3/documentation/modules/ROOT/pages/writing-tests/parallel-execution.adoc?plain=1#L281-L310)). Surefire offers `${surefire.forkNumber}` for a schema per fork.
- **Vitest and Jest** isolate each file. Vitest's docs say to turn file parallelism off for a shared database ([parallelism.md L21](https://github.com/vitest-dev/vitest/blob/v5.1.2/docs/guide/parallelism.md?plain=1#L21)). `JEST_WORKER_ID` and `VITEST_POOL_ID` name the worker.
- **Django** gives each process its own database, and other resources stay the tester's job ([django-admin.txt L1564-L1566](https://github.com/django/django/blob/6.1.4/docs/ref/django-admin.txt?plain=1#L1564-L1566)). `SerializeMixin` serialises classes through a lock file ([testcases.py L1872-L1894](https://github.com/django/django/blob/6.1.4/django/test/testcases.py#L1872-L1894)).

### Interrupt, timeout and crash

| runner | interrupt | timeout | a worker crashes |
|---|---|---|---|
| pytest-xdist | a worker's `KeyboardInterrupt` stops the run ([dsession.py L216-L219](https://github.com/pytest-dev/pytest-xdist/blob/v3.9.0/src/xdist/dsession.py#L216-L219)) | none of its own; `pytest-timeout` is another plugin | the test fails as "crashed while running", and the worker restarts, up to 4 × N times ([dsession.py L455-L465, L578-L590](https://github.com/pytest-dev/pytest-xdist/blob/v3.9.0/src/xdist/dsession.py#L578-L590)) |
| cargo-nextest | each test has its own process group, and nextest forwards the same signal ([signal-handling.md L46-L74](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/site/src/docs/design/architecture/signal-handling.md?plain=1#L46-L74)) | `slow-timeout` (60 s) only marks a test slow; `terminate-after` sends SIGTERM, then SIGKILL after 10 s ([default-config.toml L63](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/nextest-runner/default-config.toml#L63), [slow-tests.md L94](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/site/src/docs/features/slow-tests.md?plain=1#L94)) | only that test fails ([why-process-per-test.md L78](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/site/src/docs/design/why-process-per-test.md?plain=1#L78) gives the contrast) |
| `go test` | the go command starts no new action ([test.go L1459-L1461](https://github.com/golang/go/blob/go1.27.5/src/cmd/go/internal/test/test.go#L1459-L1461)) | `-timeout` (10 min) panics the whole binary and lists the running tests ([testing.go L2949-L2961](https://github.com/golang/go/blob/go1.27.5/src/testing/testing.go#L2949-L2961)) | a panic ends the process, so the package's later tests never run ([testing.go L2044-L2045](https://github.com/golang/go/blob/go1.27.5/src/testing/testing.go#L2044-L2045)) |
| JUnit | not read | `@Timeout` interrupts the test's thread ([timeouts.adoc L51-L53](https://github.com/junit-team/junit-framework/blob/r6.1.3/documentation/modules/ROOT/pages/writing-tests/timeouts.adoc?plain=1#L51-L53)) | a JVM crash ends each test in that fork (judgement; not read) |
| Vitest | in watch mode, the first Ctrl-C cancels and the second exits ([stdin.ts L83-L96](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/node/stdin.ts#L83-L96), [cli-api.ts L138-L139](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/node/cli/cli-api.ts#L138-L139)) | `testTimeout` 5 s | an error names the files the worker ran ([poolRunner.ts L383-L397](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/node/pools/poolRunner.ts#L383-L397)) |
| Jest | not read | `testTimeout` 5 s | jest-worker respawns the child and retries the file up to 3 times ([jest-runner index.ts L118](https://github.com/jestjs/jest/blob/v30.5.2/packages/jest-runner/src/index.ts#L118)) |
| Django | `shouldStop` terminates the pool ([runner.py L581-L583](https://github.com/django/django/blob/6.1.4/django/test/runner.py#L581-L583)) | none | a ticket reports a hang after a segfault ([Django ticket 35010](https://code.djangoproject.com/ticket/35010), closed invalid); [Django ticket 37510](https://code.djangoproject.com/ticket/37510), which asks to report a dead worker's tests, is open |

### Default count and dial

| runner | default | dial |
|---|---|---|
| pytest-xdist | off | `-n N`, `-n auto` (physical cores), `-n logical`, `PYTEST_XDIST_AUTO_NUM_WORKERS`, `--maxprocesses` ([plugin.py L21-L28, L177-L196](https://github.com/pytest-dev/pytest-xdist/blob/v3.9.0/src/xdist/plugin.py#L177-L196)) |
| cargo-nextest | available parallelism | `-j N`, `-j -2`, `test-threads` ([running.md L118-L124](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/site/src/docs/running.md?plain=1#L118-L124)) |
| `go test` | `-p` and `-parallel` both = GOMAXPROCS | `-p`, `-parallel` ([test.go L305](https://github.com/golang/go/blob/go1.27.5/src/cmd/go/internal/test/test.go#L305), [build.go L74-L77](https://github.com/golang/go/blob/go1.27.5/src/cmd/go/internal/work/build.go#L74-L77)) |
| JUnit | off; when on, processors × 1 | `parallel.enabled`, `mode.default`, `config.strategy`, `dynamic.factor` ([L196-L198](https://github.com/junit-team/junit-framework/blob/r6.1.3/documentation/modules/ROOT/pages/writing-tests/parallel-execution.adoc?plain=1#L196-L198)) |
| Vitest | available parallelism − 1; half in watch mode | `maxWorkers` as a number or a percentage; `--no-file-parallelism` ([maxworkers.md L9-L16](https://github.com/vitest-dev/vitest/blob/v5.1.2/docs/config/maxworkers.md?plain=1#L9-L16)) |
| Jest | cores − 1; half in watch mode | `-w N`, `--maxWorkers=50%`, `-i` ([CLI.md L301-L381](https://github.com/jestjs/jest/blob/v30.5.2/docs/CLI.md?plain=1#L301-L381)) |
| Django | off | `--parallel [N]`; `auto` = `cpu_count()`; `DJANGO_TEST_PROCESSES` ([django-admin.txt L1547-L1558](https://github.com/django/django/blob/6.1.4/docs/ref/django-admin.txt?plain=1#L1547-L1558)) |
| stestr | the CPU count | `--concurrency` ([run.py L86-L91](https://github.com/mtreinish/stestr/blob/4.2.1/stestr/commands/run.py#L86-L91)) |

### The cost

**Matcher.** The counts read issue titles only, with case-insensitive ERE, open and closed, and no pull requests. They were fetched on 2026-12-25 near 01:30 UTC:

- order: `\border|shuffl|random`
- flaky or hang: `flak|intermittent|sporadic|\bhang|hangs|stuck|deadlock|freez`
- shared state: `shared|global state|isolat|race condition|\bleak|session.?scope|session fixture|only once|run once|database|\bport\b|env(ironment)? var`
- teardown: `teardown|tear down|cleanup|clean up|finali[sz]|afterall|after all`
- interrupt or timeout: `interrupt|ctrl.?c|sigint|sigterm|signal|timeout|timed out|\bkill`
- crash: `crash|segfault|segmentation|exited unexpectedly|\bdied|\boom\b|out of memory`
- output: `output|stdout|stderr|console|print|interleav|capture|\blog`

A JUnit, Vitest or Jest title must first match `worker|parallel|concurren|thread|fork|pool|in.?band|shard|maxworkers|singlefork|singlethread|fileparallelism`. The Go set is the union of two searches, `repo:golang/go is:issue in:title "testing:"` and `repo:golang/go is:issue in:title "cmd/go:" test`. It holds 1,950 issues, and each search is under the 1,000 cap. A Go title must then match `parallel|-p |-p=|concurren|interleav|goroutine|race`. The Django set is Trac's component "Testing framework" with "parallel" in the summary.

A title count counts complaints, not defects. It cannot see bodies, duplicates or false matches, and "leak" also matches a memory leak. One title can match several kinds.

| tracker (subset) | issues | order | flaky / hang | shared | teardown | interrupt / timeout | crash | output |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| pytest-xdist (all) | 713 | 15 | 38 | 20 | 6 | 8 | 40 | 51 |
| cargo-nextest (all) | 337 | 1 | 7 | 15 | 1 | 9 | 3 | 36 |
| Go (parallel) | 180 | 3 | 4 | 9 | 6 | 8 | 0 | 25 |
| JUnit (worker) | 108 | 7 | 1 | 2 | 3 | 6 | 1 | 8 |
| Vitest (worker) | 283 | 0 | 15 | 30 | 7 | 16 | 10 | 13 |
| Jest (worker) | 209 | 3 | 5 | 8 | 2 | 6 | 6 | 9 |
| Django (parallel) | 51 | 1 | 3 | 7 | 1 | 4 | 3 | 0 |

Issues read by hand:

- **pytest-xdist.** Crash recovery broke seven times in 2026. Each issue reports a hang, a `KeyError` or a dropped test after a worker crash ([pytest-dev/pytest-xdist#1323](https://github.com/pytest-dev/pytest-xdist/issues/1323), [pytest-dev/pytest-xdist#1327](https://github.com/pytest-dev/pytest-xdist/issues/1327), [pytest-dev/pytest-xdist#1378](https://github.com/pytest-dev/pytest-xdist/issues/1378), [pytest-dev/pytest-xdist#1417](https://github.com/pytest-dev/pytest-xdist/issues/1417), [pytest-dev/pytest-xdist#1425](https://github.com/pytest-dev/pytest-xdist/issues/1425), [pytest-dev/pytest-xdist#1460](https://github.com/pytest-dev/pytest-xdist/issues/1460), [pytest-dev/pytest-xdist#1461](https://github.com/pytest-dev/pytest-xdist/issues/1461)). [pytest-dev/pytest-xdist#783](https://github.com/pytest-dev/pytest-xdist/issues/783) asks for a fixture that runs once per run. `-s` does not work under xdist ([known-limitations.rst L57-L62](https://github.com/pytest-dev/pytest-xdist/blob/v3.9.0/docs/known-limitations.rst?plain=1#L57-L62)).
- **cargo-nextest.** [nextest-rs/nextest#27](https://github.com/nextest-rs/nextest/issues/27), open since 2022, asks to run tests in one process. `--no-capture` runs tests serially, so that output does not interleave ([reporting.md L63-L68](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/site/src/docs/reporting.md?plain=1#L63-L68)).
- **Go.** In [golang/go#26440](https://github.com/golang/go/issues/26440), open since 2018, parallel output comes in no fixed order. In [golang/go#38749](https://github.com/golang/go/issues/38749), one panic kills the parallel subtests. [golang/go#48157](https://github.com/golang/go/issues/48157), open since 2021, asks for per-test timeouts.
- **JUnit.** The label `theme: concurrency` holds 83 issues. Of those, 22 also carry `type: bug`, and 18 of the 22 are not backports. In [junit-team/junit-framework#1688](https://github.com/junit-team/junit-framework/issues/1688), a timeout's interrupt reaches the next test on the reused thread.
- **Vitest.** 30 titles name `isolate: false` or a reused worker (matcher `isolate: ?false|isolate=false|no-isolate|non-isolated|reused worker|reuses? (a |the )?worker`). In [vitest-dev/vitest#12080](https://github.com/vitest-dev/vitest/issues/12080), one failed restore stops the worker's remaining files. In [vitest-dev/vitest#11964](https://github.com/vitest-dev/vitest/issues/11964), a file reports `passed` when its worker crashes.
- **Jest.** In [jestjs/jest#13864](https://github.com/jestjs/jest/issues/13864), a killed worker hangs the run. In [jestjs/jest#13052](https://github.com/jestjs/jest/issues/13052), the run stalls when a worker runs out of memory.
- **Django.** In [Django ticket 30094](https://code.djangoproject.com/ticket/30094), Ctrl-C breaks later parallel runs. [Django ticket 31168](https://code.djangoproject.com/ticket/31168), "mark test as parallel unsafe", is closed wontfix.

### oxitest's own history

The record's counts reproduce at `731c2b3f`. `git log --format='%h %ad %s' --date=short -- src/worker_session.rs | grep -E '^[0-9a-f]+ [0-9-]+ fix(\(|!|:)'` gives 15 commits. The same command over `src/parallel src/parallel.rs` gives 23. Over 500 and 859 production lines, that is 30.0 and 26.8 per 1,000 ([evidence L334, L339](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/evidence/purba-divides-by-responsibility-and-not-by-language/oxitest-parts-research/issuecomment-6100239730.md?plain=1#L334-L339)). Over the seven paths of the process seam, the union is 46, as [evidence L622](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/evidence/purba-divides-by-responsibility-and-not-by-language/oxitest-parts-research/issuecomment-6100239730.md?plain=1#L622) says.

I read each subject, each body and each cited issue, and gave each commit one kind (judgement).

| kind | what broke | `worker_session` | `parallel` | all 46 | examples |
|---|---|--:|--:|--:|---|
| protocol | the reader misread, lost or mis-sized a line on the pipe | 3 | 4 | 11 | `fa306210` (a test that printed JSON took a result slot); `abc5150b` (`FdCapture` redirected the protocol's fd 1); `f95558af` (cp1252 on Windows gave "no tests ran", exit 0) |
| parity | a worker lacked what the serial path had | 2 | 4 | 7 | `991b5007` (plugin fixtures: serial 2 passed, `-n 2` 2 errors); `116dfb8d` (the wrong interpreter) |
| teardown and fixture lifetime | a shared fixture lived per task, or never tore down | 2 | 0 | 5 | `dd4f0064` (120 temp directories left); `f43b19f6`; `f552e3a6` |
| crash and exit code | a dead worker or a lost payload reported wrongly | 0 | 3 | 4 | `6dfd5f07` (exit 0 after running nothing); `43ee9052` |
| output | a worker's diagnostic never reached the tester | 2 | 2 | 3 | `91aab8fe`, `dde92a69`, `49dcf4b5` |
| stop and timeout | the watchdog, or `--maxfail` | 0 | 2 | 2 | `5194be4e` (empty lines reset the watchdog forever); `be2cf870` |
| no change of behaviour | lint, types, docs, performance, edition | 6 | 8 | 14 | `f58305e9`, `2c37be36`, `70e6eb3a` |
| total | | 15 | 23 | 46 | |

A commit that touched both modules counts once in "all 46". No fix concerns test order, and no fix concerns an interrupt. `grep -rn -i 'ctrlc\|signal_hook\|SIGINT' src` finds only a doc comment on an exit code ([`exit.rs` L14](https://github.com/kalonji-tools/oxitest/blob/731c2b3f/src/reporter/exit.rs#L14)), and no signal handler in the Rust coordinator, so its interrupt path was never built (judgement). Without the 14 commits that changed no behaviour, the rates fall. `worker_session` drops to 18.0 (9 in 500 lines), and `parallel` to 17.5 (15 in 859). The fixes did not taper: 22 of the 46 fall in August 2026, the last 19 days of the history.

### The fit with purba

purba loads a module once in its zygote and forks one process per test ([a worker loads each module once, L25-L28](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/a-worker-loads-each-module-once.md?plain=1#L25-L28)). A stock that a case left changed blocks each later test, in its module and in each later one ([L41](https://github.com/kalonji-tools/purba/blob/c1792f58/docs/decisions/execution-runs-the-modules-of-a-run.md?plain=1#L41)).

| runner | the trait closest to purba | what "later" means there |
|---|---|---|
| pytest-forked, alone or under xdist | forks each test from a process that already imported the module, like a zygote | the next test of the same pytest process; under xdist, the next test that worker receives |
| `go test` | one process loads a package once and runs its tests in source order | later in source order in the same binary; packages have no order between them |
| Django `--parallel` | one database per worker, and an order that runs last the tests that "may alter the database without restoring it" ([overview.txt L224-L235](https://github.com/django/django/blob/6.1.4/docs/topics/testing/overview.txt?plain=1#L224-L235)) | a later class on the same worker, against the same database |
| stestr | fixed partitions; `--analyze-isolation` bisects a failure against the tests that ran before it on its worker ([MANUAL.rst L554-L575](https://github.com/mtreinish/stestr/blob/4.2.1/doc/source/MANUAL.rst?plain=1#L554-L575)) | earlier in the same partition |
| Vitest with `isolate: false` | a reused worker carries state into its next files | a later file on the same worker |
| cargo-nextest | a fresh process per test; it marks a test "leaky" when the test leaves a subprocess ([leaky-tests.md](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.154/site/src/docs/features/leaky-tests.md)) | nothing: no test sees another's process, and test groups only serialise access |

Judgement: purba's rule reads "later" over one order for the whole run, but each runner above keeps an order per worker only. Under many workers, purba must pick one of two shapes:

- **A stock blocks later tests on its own worker only**, as in Django, stestr and Vitest. Then an outcome depends on the worker, which is the risk at [LANDSCAPE L167](https://github.com/kalonji-tools/purba/blob/c1792f58/LANDSCAPE.md?plain=1#L167).
- **One worker at a time holds a stock**, as with nextest's test groups, JUnit's `@ResourceLock` and Django's `SerializeMixin`. Then "later" needs an order between workers, and none of these runners keeps one.

[pytest-dev/pytest-xdist#188](https://github.com/pytest-dev/pytest-xdist/issues/188) shows the hazard of a fork with threads, and purba's second zygote already answers it.

## Sources

- Docs and source at these tags: pytest-xdist `v3.9.0` (`eae98fc0`), pytest-forked `v1.7.5` (`3e8450ba`), pytest-run-parallel `v0.10.0` (`19980341`), stestr `4.2.1` (`2802f142`), nextest `cargo-nextest-0.9.154` (`9849ad24`), Go `go1.27.5` (`f5502b77`), Django `6.1.4` (`839abf00`), JUnit `r6.1.3` (`f59f60d2`), Vitest `v5.1.2` (`a718e121`), Jest `v30.5.2` (`202dd8a1`).
- Trackers: each repo's GitHub issues (REST, all pages; Go through the search API) and Django's Trac.
- Maven Surefire, "Fork Options and Parallel Test Execution".
- oxitest at `731c2b3f`: `git log`, the commit bodies and the issues they cite.
- purba at `c1792f58`: the records above, and the evidence of the record of the parts.

## Limits

- I did not read the interrupt paths of JUnit, Jest or `vitest run`, nor Jest's worker-thread mode.
- The JUnit crash cell is a judgement. I read no Surefire or Gradle source on a dead fork.
- Title matchers miss titles that use other words, and they count duplicates and backports.
- The Go set holds only titles with "testing:", or with "cmd/go:" and "test".
- I counted no tracker for pytest-forked, pytest-run-parallel, stestr or Surefire.
- The oxitest kinds are my reading of each commit. A `fix:` prefix does not prove a defect.
- Nothing here measures speed or the load time per worker, so both are unmeasured. [How much of a suite's time can many workers save, and what does purba spend on each case?](https://github.com/kalonji-tools/purba/issues/1778) measures the value.
