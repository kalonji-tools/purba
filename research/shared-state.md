# How test runners keep a test from changing a database, a file or a server that other tests share, and what their users complain about

This file answers [#1436](https://github.com/kalonji-tools/purba/issues/1436).
It is never merged.
It gives evidence. It does not choose purba's form.

Tiers: **[A]** a probe in this file ran it, or a line of code or documentation at the cited version says it. **[B]** a primary source says it, but no probe ran it. **[C]** not established.
A claim marked "judgment" is my reading, not a measurement.
Probe keys (D1, R1, MB1, G1, J1, TC, B1, N1, P1, C1) point to the tool's section and to Appendix A.
Every probe ran on 2026-12-04, outside the repository, in `/tmp/purba-research-1436/`.

The four questions, in the words of the issue:

- **state of its own**: how a test gets a state of its own: a fresh copy, a rollback, or a new container.
- **the undo and its check**: who undoes a change, and whether the tool checks that the undo worked.
- **an undeclared change**: whether the tool sees a change outside the process that nothing declared: a write to a file, a table or a socket.
- **the test it names**: when a change leaks, which test the tool names: the one that wrote the state, or the one that read it.

## Answer

No surveyed tool checks that an undo restored the content of a shared state.
Two tools check that the undo ran. Go and JUnit fail the test that owned a temporary directory when they cannot delete it (G2, J5).
Rails notices that its test transaction was already closed. It then resets the connection in silence, and the test does not fail ([connection_pool.rb L393-L399](https://github.com/rails/rails/blob/v8.1.4.1/activerecord/lib/active_record/connection_adapters/abstract/connection_pool.rb#L393-L399)) [A].

A rollback restores the state that the test started from, not a clean state.
In R1, a Rails class without transactions left a row. The next transactional test saw that row, and its own rollback kept it.
In D3, Django's flush deleted every row but kept the auto-increment counter, so the next test's first row got id 2.

Only Bazel stops an undeclared write to a file. It makes the whole file system read-only, so the write fails inside the test with `Read-only file system` (B1).
Bazel does not report the write. The test in B1 ignored the error and passed. A read by absolute path of an undeclared file succeeded (B1).
The other checks are narrow. Each sees one kind of resource:

- Django refuses a query to a database that the test did not list in `databases` (D2).
- pytest-socket refuses a socket that the test process opens, but not one that a child process opens (P4).
- CPython's regrtest sees a new file in the working directory and a change to `os.environ`, but not a file written by an absolute path (C1).
- nextest sees a child process that still holds the test's output, and nothing else (N2).

By default, every runner names the test that read the leaked state, not the one that wrote it (D1, R1, G3, J4, N1, P1).
A tool names the writer only for a resource that it watches. Examples are an undeclared database (D2), a temporary directory that cannot be deleted (G2, J5), a leaked child process (N2) and the process environment (C1).

The pollution hunters name the writer only when the pollution dies with the process.
detect-test-pollution and minitest-bisect re-run subsets of the suite, each in a new process. In-process pollution then resets on each run, and both named the writer (P2, MB1).
A file that a test leaves behind survives those runs. Both tools then named an innocent test (P1, MB2). minitest-bisect warned "Tests fail by themselves". detect-test-pollution gave no warning.

The complaints fall into the three groups that the issue names.
Order: Go's request for `-shuffle` had 48 reactions before it shipped ([golang/go#28592](https://github.com/golang/go/issues/28592)), and Django's issue on migration data that a flush erases is open since 2015 ([#25251](https://code.djangoproject.com/ticket/25251)).
Slow resets: Django documents that `serialized_rollback` slows a suite "by approximately 3x". Bazel's "Sandbox slowness on OSX" has 113 comments ([bazel#8230](https://github.com/bazelbuild/bazel/issues/8230)).
Leftovers: JUnit's "@TempDir directory cannot be deleted on Windows" is open since 2022 ([junit#2811](https://github.com/junit-team/junit-framework/issues/2811)). In P5, pytest kept the `tmp_path` directories of the last 3 runs.
Every reaction count here is small, at 59 or fewer. A count of reactions or downloads is a measure, not a ranking of pain.

### The four questions, across the tools

| tool (version run) | state of its own | the undo and its check | an undeclared change | the test it names |
|---|---|---|---|---|
| Django `TestCase` 6.1.4 | **a rollback**: one transaction per class and one per test (D1) | Django rolls back. Before the rollback it checks deferred constraints, not the content ([testcases.py L1492-L1500](https://github.com/django/django/blob/6.1.4/django/test/testcases.py#L1492-L1500)) | **refuses** a query to a database not in `databases`, and names the test (D2). A file write: not seen (D1) | the **reader** (D1). For an undeclared database: the test that queried (D2) |
| Django `TransactionTestCase` 6.1.4 | **none during the test**: it sees what the last flush left | Django flushes every table **after** the test. No check. The auto-increment counter survives (D3). Data from migrations is lost unless `serialized_rollback` [A, docs] | the same `databases` check [A, source]. A file write: not seen | the **reader**. Django runs every `TestCase` first, so that a flush cannot reach them (D1 to D3) |
| Rails transactional tests (Active Record 8.1.4.1) | **a rollback**: one transaction per test, on a pinned connection (R1) | Rails rolls back. If the transaction is already closed, Rails resets the connection and reloads fixtures next time. The test does not fail [A, source] | **none** (R1) | the **reader** (R1). A class with `use_transactional_tests = false` leaks rows to the next class (R1) |
| Go `testing` 1.26.10 | **a fresh copy**: `t.TempDir()` makes a new directory per call (G1) | Go removes it after the test. **A failed removal fails the test that made it** (G2). `t.Setenv` and `t.Chdir` restore, and refuse `t.Parallel` [A, source] | **none** for a write (G3). The test cache records files read **inside the module** and environment variables, and no write (G4) | the **reader** (G3). For a failed removal: the **owner** (G2) |
| JUnit Jupiter 6.1.3 `@TempDir` | **a fresh copy**: a new directory per parameter or field (J1) | JUnit deletes it. It resets permissions and retries (J2). **A failed deletion fails the test that owned it** (J5). `ON_SUCCESS` and `NEVER` keep it (J3) | **none** (J4). `@ResourceLock` declares a shared resource, for scheduling only [A, source] | the **reader** (J4). For a failed deletion: the **owner** (J5) |
| Testcontainers for Java 2.0.5 (docs only) | **a new container** per test (instance field) or per class (static field) [B] | Testcontainers stops it. Ryuk removes labelled leftovers 10 s after the test process disconnects [B]. A container shared by a class is not reset between methods [B] | **none** found [B] | **none** found [B] |
| Bazel 7.6.0 `linux-sandbox` | **a fresh copy**: an empty private `$TEST_TMPDIR` per test target (B1) | Bazel discards the sandbox. Nothing to check | **blocks** a write outside the sandbox: `Read-only file system` (B1). Does not report it; the test passed. A read by absolute path works (B1). Network: blocked only with `--nosandbox_default_allow_network` (B2) | the **writer** gets the error, if it checks it. Bazel's unit is a test target, not a test function [A, docs] |
| cargo-nextest 0.9.136 | **a fresh process** per test (N1) | none for files | **a leaked child process** that holds stdout or stderr: `LEAK` (N2). A file write: not seen (N1) | `LEAK` names the **writer** (N2). A leaked file: the **reader** (N1) |
| pytest 9.2.0 `tmp_path` | **a fresh copy** per test (P5) | pytest keeps the directories of the last 3 runs and deletes older ones (P5). No check | none | the **reader** (P1) |
| pytest-socket 0.8.1 | n/a | n/a | **refuses** a socket that the test process opens (P4). A child process connects (P4) | the test that opened the socket (P4) |
| CPython regrtest 3.13.13 | n/a | regrtest saves about 30 process resources before each test file and restores a changed one [A, source] | **sees** a new file in the working directory and a change to `os.environ` (C1). A write by absolute path: not seen (C1) | the **writer**, by test file (C1) |
| detect-test-pollution 1.2.0 | a hunter: re-runs subsets in new processes | n/a | n/a | the **writer**, if the pollution is in the process (P2). **An innocent test**, if it is a file left behind (P1) |
| minitest-bisect 1.8.0 | a hunter: re-runs subsets in new processes | n/a | n/a | the **writer** (MB1). **An innocent test** for a file left behind, with a warning (MB2) |
| pytest-randomly 5.1.0 | reorders tests and prints the seed (P3) | resets `random.seed()` before each test [A, docs] | none | **neither**. The seed reproduces the order (P3) |

### Where this evidence meets #692

[#692](https://github.com/kalonji-tools/purba/issues/692) asks three questions. This list sorts the evidence under each. It does not answer them.

1. **What a stock's fixture owes, and which of it purba checks.** No surveyed tool compares a state after its undo with the state before. The checks found are that the undo ran (G2, J5), that a transaction was still open ([connection_pool.rb L393-L399](https://github.com/rails/rails/blob/v8.1.4.1/activerecord/lib/active_record/connection_adapters/abstract/connection_pool.rb#L393-L399)), and that deferred constraints hold ([testcases.py L1492-L1500](https://github.com/django/django/blob/6.1.4/django/test/testcases.py#L1492-L1500)). CPython's regrtest compares a resource's value before and after a test, for process resources only (C1).
2. **Which case's line names a leak.** The reader by default, everywhere (D1, R1, G3, J4, N1, P1). The writer only where the tool watches the resource (D2, G2, J5, N2, C1, P4).
3. **A fixture that changes an outside state and declares no stock.** Bazel blocks the write (B1). Django refuses an undeclared database (D2). pytest-socket refuses an in-process socket (P4). The rest let it through in silence.

One more fact bears on purba's process per case (judgment). Like nextest and the two bisectors, a fresh process resets in-process state. It does not reset a file or a server, and P1 and MB2 show what a tool then concludes.

## 1. Django 6.1.4

CPython 3.13.13, Django 6.1.4, SQLite. Source: tag `6.1.4`, commit `839abf0081a919cce3b73c11830df1a3482f2443`.

### 1a. State of its own, and the undo

- `TestCase` "encloses the test code in a database transaction that is rolled back at the end of the test" ([tools.txt L906-L909](https://github.com/django/django/blob/6.1.4/docs/topics/testing/tools.txt?plain=1#L906-L909)) [A].
- `TransactionTestCase` "resets the database after the test runs by truncating all tables" ([tools.txt L902-L904](https://github.com/django/django/blob/6.1.4/docs/topics/testing/tools.txt?plain=1#L902-L904)) [A]. The code calls `flush` in `_fixture_teardown` ([testcases.py L1265-L1286](https://github.com/django/django/blob/6.1.4/django/test/testcases.py#L1265-L1286)) [A].
- The flush runs after the test, not before it. [Trac #18271](https://code.djangoproject.com/ticket/18271) moved it there so that "test order does not matter" [A].
- In D1, the second test saw no row from the first, and its own row got id 1 again. SQLite rolled back the counter too [A].
- In D3, the flush emptied the table, but the counter kept going: `rows before my insert=0, my id=2` [A].
- Data that a migration loads is "only available in `TestCase` tests and not in `TransactionTestCase` tests". `serialized_rollback = True` reloads it, at about 3x the time ([overview.txt L259-L270](https://github.com/django/django/blob/6.1.4/docs/topics/testing/overview.txt?plain=1#L259-L269)) [A].

### 1b. The check

- `TestCase` checks deferred constraints, then rolls back ([testcases.py L1492-L1500](https://github.com/django/django/blob/6.1.4/django/test/testcases.py#L1492-L1500)) [A]. It does not compare the database with its state before the test (judgment, from reading the method).
- Django reorders tests so that every `TestCase` runs before any `TransactionTestCase` ([overview.txt L224-L235](https://github.com/django/django/blob/6.1.4/docs/topics/testing/overview.txt?plain=1#L224-L235); `reorder_by` at [runner.py L706](https://github.com/django/django/blob/6.1.4/django/test/runner.py#L706)) [A]. In D1 to D3, `D3Flush` was written first and ran last [A].

### 1c. An undeclared change

- A query to a database alias that the class did not list in `databases` fails (D2) [A]:
  `DatabaseOperationForbidden: Database queries to 'other' are not allowed in this test. Add 'other' to app.tests.D2Undeclared.databases to ensure proper test isolation and silence this failure.`
  The message is at [testcases.py L1119-L1123](https://github.com/django/django/blob/6.1.4/django/test/testcases.py#L1119-L1123) [A].
- A file is not seen. In D1, the first test wrote a file, and Django said nothing. The file was still there after the run [A].

### 1d. The test it names

- The reader. In D1, `test_2_reads` failed with `a file is left behind: written by D1Rollback.test_1` [A]. The message names the writer only because the test wrote it into the file.
- With `--reverse`, the same two tests passed (D1r) [A]. The failure depends on order.
- `manage.py test` has `--shuffle` and `--reverse` ([django-admin.txt L1514-L1535](https://github.com/django/django/blob/6.1.4/docs/ref/django-admin.txt?plain=1#L1514-L1535)) [A]. `--bisect` and `--pair` exist only in Django's own `tests/runtests.py`, for Django's own suite ([runtests.py L569-L577](https://github.com/django/django/blob/6.1.4/tests/runtests.py#L569-L577)) [A].

## 2. Rails transactional tests (Active Record 8.1.4.1) and minitest-bisect 1.8.0

Ruby 3.4.12, `activerecord` 8.1.4.1, `sqlite3` 2.10.2, minitest 6.1.0. Source: Rails tag `v8.1.4.1`, commit `3f290b759c8e2ffe7c257951b1255740751355e4`.

### 2a. State of its own, and the undo

- "By default, Rails automatically wraps tests in a database transaction that is rolled back once completed" ([testing.md L802-L804](https://github.com/rails/rails/blob/v8.1.4.1/guides/source/testing.md?plain=1#L802-L804)) [A].
- Rails pins one connection per pool and opens the transaction on it. Rails also begins a transaction on a pool that connects later in the test ([test_fixtures.rb L191-L225](https://github.com/rails/rails/blob/v8.1.4.1/activerecord/lib/active_record/test_fixtures.rb#L192-L225)) [A].
- A class can opt out with `self.use_transactional_tests = false`. Then "you have to clean up any data tests create" ([testing.md L2736-L2737](https://github.com/rails/rails/blob/v8.1.4.1/guides/source/testing.md?plain=1#L2736-L2737)) [A].

### 2b. The check

- At teardown, `unpin_connection!` rolls back if the transaction is open. If it is not, Rails resets the connection and returns `false` ([connection_pool.rb L384-L409](https://github.com/rails/rails/blob/v8.1.4.1/activerecord/lib/active_record/connection_adapters/abstract/connection_pool.rb#L384-L409)) [A].
- On `false`, Rails only clears its fixture cache: "We can no longer trust the database is in a clean state" ([test_fixtures.rb L227-L236](https://github.com/rails/rails/blob/v8.1.4.1/activerecord/lib/active_record/test_fixtures.rb#L227-L236)) [A]. No probe ran this path [B for the run-time effect].

### 2c. An undeclared change, and the test it names

- In R1, the random order (seed 1) ran the class without transactions first. It left a row [A].
- The transactional class then saw that row: `rows before my insert=1, my id=2` [A]. Its rollback restored the row, because the row was there when the test began.
- A file that `test_a` wrote made `test_b_reads` fail. Rails named the reader [A].
- `ActiveSupport::TestCase.test_order` defaults to `:random` ([test_case.rb L57-L62](https://github.com/rails/rails/blob/v8.1.4.1/activesupport/lib/active_support/test_case.rb#L57-L62)) [A].
- Rails has no bisect of its own. `grep -rl bisect` over `railties/lib/rails/test_unit` and `guides/source/testing.md` found nothing [A]. The issue's "Rails `bisect`" is taken here as minitest-bisect, minitest's own tool (judgment).

### 2d. minitest-bisect 1.8.0

- It runs the suite with a fixed seed, then runs subsets in new processes, and reports the minimal set of "culprit methods" ([bisect.rb L163-L216](https://github.com/minitest/minitest-bisect/blob/v1.8.0/lib/minitest/bisect.rb#L163-L216)) [A].
- MB1, pollution in the process (`ENV`): `Culprit methods: ["MemTest#test_b_writes", "MemTest#test_e_reads"]`. It named the writer [A].
- MB2, pollution in a file: the reproduction run left the file. The next run then failed with the victim alone. The tool warned `Tests fail by themselves. This may not be an ordering issue.` It reported `["DiskTest#test_c", "DiskTest#test_e_reads"]`. `test_c` writes nothing [A].

## 3. Go `testing` 1.26.10

Go 1.26.10. Source: tag `go1.26.10`, commit `4e8c85f5319d999bfd7617fdc191631e5634e3c5`.

### 3a. State of its own, and the undo

- `t.TempDir()` returns a new directory, "automatically removed when the test and all its subtests complete" ([testing.go L1415-L1421](https://github.com/golang/go/blob/go1.26.10/src/testing/testing.go#L1415-L1421)) [A].
- `t.Cleanup` functions run "in last added, first called order" ([testing.go L1293-L1296](https://github.com/golang/go/blob/go1.26.10/src/testing/testing.go#L1293-L1296)) [A]. G1 showed cleanup 2 before cleanup 1, with the directory still present. The next test found it gone [A].
- `t.Setenv` and `t.Chdir` restore the old value with `Cleanup`. "Because Setenv affects the whole process, it cannot be used in parallel tests" ([testing.go L1517-L1523](https://github.com/golang/go/blob/go1.26.10/src/testing/testing.go#L1517-L1523)) [A]. This is a declaration that the runner enforces, for process state only.

### 3b. The check

- If the removal fails, Go calls `c.Errorf("TempDir RemoveAll cleanup: %v", err)` ([testing.go L1461-L1466](https://github.com/golang/go/blob/go1.26.10/src/testing/testing.go#L1461-L1466)) [A].
- In G2, a test made a read-only subdirectory. Go failed that test: `TempDir RemoveAll cleanup: unlinkat …/locked/users.db: permission denied` [A]. The directory stayed on disk.

### 3c. An undeclared change

- None for a write. In G3, a file written outside `t.TempDir` made the next test fail, and Go named the reader. `-shuffle=1` passed, and `-shuffle=2` failed [A].
- The test cache sees some reads. "Tests that open files within the package's module or that consult environment variables only match future runs in which the files and environment variables are unchanged" ([test.go L135-L138](https://github.com/golang/go/blob/go1.26.10/src/cmd/go/internal/test/test.go#L135-L138)) [A].
- A file outside the module is not rechecked: "Do not recheck files outside the module, GOPATH, or GOROOT root" ([test.go L2046-L2052](https://github.com/golang/go/blob/go1.26.10/src/cmd/go/internal/test/test.go#L2046-L2052)) [A].
- G4 measured both. A changed input outside the module still gave `(cached)`. A changed input inside the module re-ran the test [A].
- A write is not recorded. While the result came from the cache, the test's append to `writes.log` did not happen: 3 runs wrote `ran` for 7 invocations (G4) [A].

## 4. JUnit Jupiter 6.1.3 `@TempDir`

OpenJDK 21.0.13.1, `junit-platform-console-standalone` 6.1.3. Source: tag `r6.1.3`, commit `f59f60d2cebdf2224235d81f781b1f310cbc8138`.

### 4a. State of its own, and the undo

- Each `@TempDir` parameter got a new directory, and JUnit deleted it after the test (J1) [A].
- The `Standard` strategy resets permissions and tries again: "If a file or directory cannot be deleted, its permissions are reset and deletion is attempted again" ([TempDirDeletionStrategy.java L159-L163](https://github.com/junit-team/junit-framework/blob/r6.1.3/junit-jupiter-api/src/main/java/org/junit/jupiter/api/io/TempDirDeletionStrategy.java#L159-L163)) [A]. In J2, a read-only subdirectory was deleted [A].
- `cleanup = CleanupMode.ON_SUCCESS` kept the directory of a failing test and logged `Skipping cleanup of temp dir … due to CleanupMode.ON_SUCCESS` (J3) [A]. The code is at [TempDirectory.java L339-L356](https://github.com/junit-team/junit-framework/blob/r6.1.3/junit-jupiter-engine/src/main/java/org/junit/jupiter/engine/extension/TempDirectory.java#L339-L356) [A].

### 4b. The check

- A failed deletion fails the test that owned the directory. J5 used a deletion strategy that reports one path as undeleted, a simulation. JUnit failed `a_undo_fails` with `Failed to close extension context`, caused by `DeletionException: Failed to delete temp directory …` [A].
- Version 6.1 adds `TempDirDeletionStrategy.IgnoreFailures`, which logs a warning instead ([TempDirDeletionStrategy.java L93-L128](https://github.com/junit-team/junit-framework/blob/r6.1.3/junit-jupiter-api/src/main/java/org/junit/jupiter/api/io/TempDirDeletionStrategy.java#L93-L128)) [A]. It answers [junit#4567](https://github.com/junit-team/junit-framework/issues/4567) (judgment, from the issue's title and close date).

### 4c. An undeclared change, and the test it names

- None. In J4, a file written outside `@TempDir` made the next test fail, and JUnit named the reader [A].
- `@ResourceLock` declares "access to a shared resource identified by a key". JUnit uses it to keep tests from running at the same time ([ResourceLock.java L27-L38](https://github.com/junit-team/junit-framework/blob/r6.1.3/junit-jupiter-api/src/main/java/org/junit/jupiter/api/parallel/ResourceLock.java#L27-L38)) [A]. It does not check what a test touches (judgment).

## 5. Testcontainers for Java 2.0.5 (docs only)

No container runtime was available on this machine, so no probe ran (TC). Source: tag `2.0.5`, commit `5c448202ac69d073f746433d3e79f6a2bf0ec585`; moby-ryuk tag `0.14.0`, commit `b3726afd6cc2c36628abcc08e9cabac43f587384`.

- State of its own: "Containers declared as static fields will be shared between test methods … Containers declared as instance fields will be started and stopped for every test method" ([junit_5.md L17-L19](https://github.com/testcontainers/testcontainers-java/blob/2.0.5/docs/test_framework_integration/junit_5.md?plain=1#L17-L19)) [B].
- The extension "has only been tested with sequential test execution" ([junit_5.md L21-L22](https://github.com/testcontainers/testcontainers-java/blob/2.0.5/docs/test_framework_integration/junit_5.md?plain=1#L21-L22)) [B].
- The undo: "At the end of the test suite the Ryuk container … will take care of stopping the singleton container" ([manual_lifecycle_control.md L48-L49](https://github.com/testcontainers/testcontainers-java/blob/2.0.5/docs/test_framework_integration/manual_lifecycle_control.md?plain=1#L48-L49)) [B].
- Ryuk removes resources 10 s "after the last connection closes" (`RYUK_RECONNECTION_TIMEOUT`), and retries a removal 10 times ([README.md L75-L77](https://github.com/testcontainers/moby-ryuk/blob/0.14.0/README.md?plain=1#L75-L77)) [B].
- Ryuk can be turned off with `TESTCONTAINERS_RYUK_DISABLED=true` ([configuration.md L82-L86](https://github.com/testcontainers/testcontainers-java/blob/2.0.5/docs/features/configuration.md?plain=1#L82-L86)) [B].
- Reusable containers "won't stop after all tests are finished", and are "not suited for CI usage" ([reuse.md L3-L15](https://github.com/testcontainers/testcontainers-java/blob/2.0.5/docs/features/reuse.md?plain=1#L3-L15)) [B].
- No surveyed page describes a reset of a shared container between tests, a check of state, or a report of which test changed it [C].

## 6. Bazel 7.6.0 sandbox

Bazel 7.6.0 (nixpkgs build), `--spawn_strategy=linux-sandbox`. Source: tag `7.6.0`, commit `080d7d9bb5f45baf83ddd97eb8161bcaf8223284`.

### 6a. State of its own, and the undo

- `linux-sandbox` "makes the entire filesystem read-only except for the sandbox directory, so the action cannot accidentally modify anything on the host filesystem" ([sandboxing.md L73-L82](https://github.com/bazelbuild/bazel/blob/7.6.0/site/en/docs/sandboxing.md?plain=1#L73-L82)) [A].
- "Tests should create files only within the directories specified by `$TEST_TMPDIR` and `$TEST_UNDECLARED_OUTPUTS_DIR` … These directories will be initially empty" ([test-encyclopedia.md L646-L649](https://github.com/bazelbuild/bazel/blob/7.6.0/site/en/reference/test-encyclopedia.md?plain=1#L646-L649)) [A].
- In B1, `$TEST_TMPDIR` lay inside the sandbox directory, and the write to it succeeded [A].
- The unit is a test target: one test binary, with all its test functions. Bazel isolates targets, not the functions inside one (judgment, from the encyclopedia's use of "test").

### 6b. An undeclared change

- In B1, three writes outside the sandbox failed with `Read-only file system`. Nothing appeared on the host afterwards [A].
- Bazel did not report the writes. The script ignored the errors, exited 0, and Bazel printed `PASSED` [A].
- A read of an undeclared file by absolute path succeeded (`ok (secret)`). The same file by its runfiles path was not found (B1) [A]. The sandbox hides undeclared inputs from the runfiles tree, not from the file system.
- The docs allow `/tmp` for a test that needs it, and say: "Bazel will be unable to track such files; the test itself must … clean up the files it creates in `/tmp`" ([test-encyclopedia.md L660-L672](https://github.com/bazelbuild/bazel/blob/7.6.0/site/en/reference/test-encyclopedia.md?plain=1#L660-L672)) [A]. That passage names Go's `TempDir` and JUnit 4's `TemporaryFolder` as frameworks that clean up for themselves.
- Network (B2): with the default `--sandbox_default_allow_network`, a test connected to a server that the host had started on `127.0.0.1`. With `--nosandbox_default_allow_network`, the connection was refused [A].

### 6c. The test it names

- No leak reached a later test, so there was no reader to name. The writer got the error, and only the writer could act on it (B1) [A].

## 7. cargo-nextest 0.9.136

cargo-nextest 0.9.136, rustc 1.99.0. Source: tag `cargo-nextest-0.9.136`, commit `1d5bf1ec99c918517d2c0f0cad2c1075c48d4b20`.

- State of its own: each test runs in a process of its own. "Test authors and libraries don't need to coordinate global state usage" ([why-process-per-test.md L38](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.136/site/src/docs/design/why-process-per-test.md?plain=1#L38)) [A].
- In N1, a file that `a_writes` left made `b_reads` fail. nextest named the reader [A]. A new process per test did not reset the file.
- In N2, a test spawned `sleep 2` and returned. nextest printed `LEAK [0.208s] … c_spawns_child` and counted the test as passed: `3 passed (1 leaky)` [A].
- The check is narrow: nextest "is limited to detecting subprocesses that inherit standard output or standard error from the test" ([leaky-tests.md L20](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.136/site/src/docs/features/leaky-tests.md?plain=1#L20)) [A].
- `leak-timeout = { period = "500ms", result = "fail" }` makes a leak a failure, since 0.9.95 ([leaky-tests.md L79-L90](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.136/site/src/docs/features/leaky-tests.md?plain=1#L79-L90)) [B, not run].
- Test groups give mutual exclusion for tests that "run against a global system resource" ([test-groups.md L26](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.136/site/src/docs/configuration/test-groups.md?plain=1#L26)) [A]. A group is matched by a filter on test names, and nextest does not check what a test touches (judgment).

## 8. pytest 9.2.0 and its plugins

CPython 3.13.13, one venv: pytest 9.2.0, detect-test-pollution 1.2.0, pytest-randomly 5.1.0, pytest-socket 0.8.1. Source: pytest tag `9.2.0`, commit `ae1d0ff57b8bd4252da9ade7353523ac0ac73281`.

### 8a. pytest's `tmp_path` (P5)

- The default layout is `{temproot}/pytest-of-{user}/pytest-{num}/{testname}/`, and "by default, the last 3 temporary directories are kept" ([tmp_path.rst L141-L161](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/how-to/tmp_path.rst?plain=1#L141-L161)) [A].
- In P5, after 5 runs, `pytest-2`, `pytest-3` and `pytest-4` still held `users.db` [A]. The leftover is by design.
- `tmp_path_retention_policy = "none"` removed every directory (P5). The options are `all`, `failed` and `none`, and the default is `all` ([reference.rst L2667-L2676](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/reference/reference.rst?plain=1#L2667-L2676)) [A].

### 8b. detect-test-pollution 1.2.0 (P1, P2)

- It checks that the victim passes alone and fails with the group, then halves the list until one test is left ([detect_test_pollution.py L198-L246](https://github.com/asottile/detect-test-pollution/blob/v1.2.0/detect_test_pollution.py#L198-L246)) [A].
- Each step is a new pytest process, with `-p no:randomly` ([L20-L26](https://github.com/asottile/detect-test-pollution/blob/v1.2.0/detect_test_pollution.py#L20-L26), [L76-L82](https://github.com/asottile/detect-test-pollution/blob/v1.2.0/detect_test_pollution.py#L76-L82)) [A].
- P2, pollution in `os.environ`: `-> the polluting test is: test_mem.py::test_b_writes`. Correct [A].
- P1, pollution in a file: the "fails with test group" run left the file, and every later step failed. The tool reported `-> the polluting test is: test_shared.py::test_a_reads_nothing`, a test that writes nothing [A].
- A second run with the file still present stopped early: `ensuring test passes by itself... -> test failed!` (P1) [A].
- It names one test. The search ends when one test is left ([L230](https://github.com/asottile/detect-test-pollution/blob/v1.2.0/detect_test_pollution.py#L224)) [A]. A leak that needs two writers was not probed [C].

### 8c. pytest-randomly 5.1.0 (P3)

- It "randomly shuffles the order of test items", prints the base seed, and resets `random.seed()` "before each test setup, run, and teardown" ([README.rst L35-L44](https://github.com/pytest-dev/pytest-randomly/blob/5.1.0/README.rst?plain=1#L35-L44)) [A].
- In P3, seeds 3 and 5 put the writer before the reader, and the reader failed. Seeds 1, 2 and 4 passed [A]. The plugin names no test. It gives a seed that reproduces the order.

### 8d. pytest-socket 0.8.1 (P4)

- With `--disable-socket`, "tests should fail on any access to `socket`" ([README.md L50-L51](https://github.com/miketheman/pytest-socket/blob/0.8.1/README.md?plain=1#L50-L51)) [A].
- In P4, the test that opened a socket failed: `SocketBlockedError: A test tried to use socket.getaddrinfo.` [A].
- A child process was not blocked. Its connection reached the network and got `ConnectionRefusedError`, and the test passed [A].

## 9. CPython regrtest 3.13.13 (C1)

CPython 3.13.13. Source: tag `v3.13.13`, commit `01104ce1beb3135c2e0c01ec835b994c1f55a1c0`. regrtest is CPython's own runner, for CPython's own suite.

- Before each test file, regrtest saves a list of resources: `os.environ`, `sys.path`, `cwd`, the files in the working directory, threads, processes and about 20 more ([save_env.py L62-L75](https://github.com/python/cpython/blob/v3.13.13/Lib/test/libregrtest/save_env.py#L62-L75)) [A].
- After the file, it compares each value. On a change it restores the value and prints `{name} was modified by {test_name}` ([save_env.py L346-L357](https://github.com/python/cpython/blob/v3.13.13/Lib/test/libregrtest/save_env.py#L346-L357)) [A]. This is the only surveyed check that compares a state after a test with the state before it.
- `--fail-env-changed` makes that a failure ([cmdline.py L357-L359](https://github.com/python/cpython/blob/v3.13.13/Lib/test/libregrtest/cmdline.py#L357-L359)) [A].
- The file check lists only the working directory: `os.listdir()` ([save_env.py L269-L273](https://github.com/python/cpython/blob/v3.13.13/Lib/test/libregrtest/save_env.py#L269-L273)) [A].
- In C1, regrtest named `test_probe_cwd` (a new `users.db` in the working directory) and `test_probe_env` (`os.environ`). It passed `test_probe_abs`, which wrote a file by absolute path [A].
- It names the writer, by test file. Each run gets a fresh temporary working directory (`--tempdir`) [A, C1].

## 10. Complaints

All numbers were read on 2026-12-04 with `gh api repos/<owner>/<repo>/issues/<n>`, the pypistats API and the RubyGems API (Appendix A).
Django's tracker is Trac, which has no reactions. Its issues carry no count here.
A count of reactions or downloads is a measure, not a ranking of pain.

| tool | complaint | source | state | reactions (total / +1) | what it says |
|---|---|---|---|---|---|
| Go | order | [#28592](https://github.com/golang/go/issues/28592) "testing: add -shuffle and -shuffleseed to shuffle tests" | closed 2021-04-28; 36 comments | 48 / 48 | the motivation is a package-level `regexp` cache that one test fills and another depends on |
| Go | order | [#61256](https://github.com/golang/go/issues/61256) "testing: shuffle seed should be different when -shuffle=on and -count flag is set" | open since 2023-07-10 | 23 / 23 | "debugging tests that were rarely failing due to cross-dependency between test functions" |
| Go | leftovers (path) | [#62614](https://github.com/golang/go/issues/62614) "testing: TB.TempDir paths can be too long for Unix socket paths" | open since 2023-09-13 | 8 / 8 | a socket in `t.TempDir()` failed after a test was renamed: "(len 114) is too long, must be < 104" |
| JUnit | leftovers | [#2811](https://github.com/junit-team/junit-framework/issues/2811) "@TempDir directory cannot be deleted on Windows with Java 11" | open since 2022-01-16; 29 comments | 7 / 7 | a test fails on Windows with Java 11, not on Java 17 |
| JUnit | leftovers | [#4567](https://github.com/junit-team/junit-framework/issues/4567) "Support ignoring errors during `@TempDir` cleanup" | closed 2026-04-07; 30 comments | 6 / 6 | "Some of these errors may indicate open or leaking file handles … Others may occur only occasionally on slow filesystems" |
| JUnit | leftovers | [#1814](https://github.com/junit-team/junit-framework/issues/1814) "Introduce cleanup mode in @TempDir" | closed 2021-07-03 | 9 / 9 | a request to keep the directory; it became `CleanupMode` |
| Django | order | [#25251](https://code.djangoproject.com/ticket/25251) "Inconsistent availability of data from migrations in TestCases when using --keepdb" | open (assigned), since 2015-08-09, version 1.8 | n/a | a `TransactionTestCase` that counts a row made by a data migration fails on the second run with `--keepdb` |
| Django | slow reset | [#36429](https://code.djangoproject.com/ticket/36429) "IntegrityError on contentype creation when using transactional test with AND without serialized_rollback" | open (assigned), since 2025-06-02 | n/a | mixing `serialized_rollback=True` and `False` in one suite gives a duplicate key |
| Django | slow reset | [overview.txt L266-L268](https://github.com/django/django/blob/6.1.4/docs/topics/testing/overview.txt?plain=1#L266-L268) | the docs | n/a | `serialized_rollback` "will slow down that test suite by approximately 3x" |
| pytest-django | slow reset | [#883](https://github.com/pytest-dev/pytest-django/issues/883) "Detect invalid migration state when using --reuse-db" | open since 2020-10-12 | 7 / 7 | "Our migrations take about 30 seconds to run" |
| pytest-django | order | [#595](https://github.com/pytest-dev/pytest-django/issues/595) "django_db_setup runs inside transactional_db transaction" | open since 2018-05-11; 16 comments | 8 / 8 | the title |
| Rails | rollback hides behaviour | [rails#18458](https://github.com/rails/rails/pull/18458) "Support after_commit callbacks in transactional fixtures" | closed 2015-01-20 (a pull request) | 9 / 0 | the test transaction never commits, so `after_commit` callbacks did not run |
| Rails | threads | [rails#28466](https://github.com/rails/rails/issues/28466) "Rails 5.1 breaks transactional tests that use AR and Threads" | closed 2017-04-26 | 1 / 1 | the title |
| Testcontainers | slow reset | [#781](https://github.com/testcontainers/testcontainers-java/issues/781) "Optional possibility to reuse existing containers" | closed 2019-10-28 by reusable containers; 40 comments | 37 / 37 | "it will greatly boost test startup time to seconds" |
| Testcontainers | leftovers (reaper) | [#3166](https://github.com/testcontainers/testcontainers-java/issues/3166) "\"Can not connect to Ryuk\" on macOS with Docker for Mac 2.4.0.0" | closed 2020-11-06; 39 comments | 59 / 59 | the reaper that removes leftovers could not start |
| Bazel | slow reset | [#8230](https://github.com/bazelbuild/bazel/issues/8230) "Sandbox slowness on OSX" | open since 2019-05-03; 113 comments | 5 / 3 | "bazel build :all takes ~60s … `--strategy=SassCompiler=local` … takes ~4s" |
| Bazel | slow reset | [#16711](https://github.com/bazelbuild/bazel/issues/16711) "Symlinked sandbox is slow" | open since 2022-11-09 | 4 / 4 | the title |
| pytest | leftovers | [#8141](https://github.com/pytest-dev/pytest/issues/8141) "Keep temporary directory for failing tests only" | closed 2022-11-15 by `tmp_path_retention_policy` | 4 / 2 | "This would save significant disk space" |
| pytest | leftovers | [#7491](https://github.com/pytest-dev/pytest/issues/7491) "Cleaning up temporary directories occasionally raises PermissionError" | closed 2020-07-15 | 1 / 1 | the title |
| detect-test-pollution | order | [#70](https://github.com/asottile/detect-test-pollution/issues/70) "\"opposite\" mode" | open since 2023-09-12 | 3 / 3 | "sometimes a test is only _passing_ due to pollution and fails on its own" |
| nextest | leftovers (process) | [#15](https://github.com/nextest-rs/nextest/issues/15) "Fail tests that leak pipes" | closed 2022-07-18 | 1 / 1 | "Currently, the test runner hangs on encountering such a test" |

Downloads in the last month (pypistats, read 2026-12-04): pytest-randomly 13,633,825; pytest-socket 11,871,675; detect-test-pollution 576,998 [A].
minitest-bisect has 3,743,495 downloads in total (RubyGems, read 2026-12-04) [A].
pytest-randomly is installed for reasons beyond pollution, such as its seed reset, so its count is not all order-dependence demand (judgment).

What the complaints show, in short:

- **Order.** Users ask for a random order to expose dependence (Go #28592), then for more orders per run (Go #61256). The hunters' users ask for the reverse case: a test that passes only because of pollution (detect-test-pollution #70).
- **Slow resets.** The reset costs are a flush or a serialized reload (Django docs), a migration replay (pytest-django #883), a container start (Testcontainers #781) and a sandbox build (Bazel #8230). Each fix trades isolation for speed: `--keepdb`, `--reuse-db` and reusable containers keep state between runs.
- **Leftovers.** A cleanup that fails (JUnit #2811, #4567; pytest #7491), a cleanup that keeps files on purpose (pytest #8141), and a reaper that itself fails (Testcontainers #3166).

## 11. What I could not establish, and what rests on judgment

- **Testcontainers.** No Docker or Podman on this machine. Every Testcontainers claim is [B]. Whether any of its modules resets a shared container between tests is [C].
- **A real failed deletion in JUnit.** J5 simulated the failure with a custom strategy. A real undeletable file on Linux was not found: JUnit's permission reset deleted the read-only directory in J2.
- **Rails' closed-transaction path.** The code says Rails resets the connection and does not fail (Section 2b). No probe committed the test transaction to see it run.
- **PostgreSQL and MySQL.** Every database probe used SQLite. Django resets sequences only with `reset_sequences` on a `TransactionTestCase`, and refuses it on a `TestCase` ([testcases.py L1479-L1480](https://github.com/django/django/blob/6.1.4/django/test/testcases.py#L1479-L1480)) [A]. Whether a PostgreSQL sequence survives a `TestCase` rollback was not measured [C].
- **Bazel's private `/tmp`.** Bazel 7.6.0 defaults `--incompatible_sandbox_hermetic_tmp` to true (B1, `bazel help test`). My whole probe area was under `/tmp`, and probes may write only there, so a write to another `/tmp` path was not tried [C]. In B1, writes under `/tmp/purba-research-1436/` got `Read-only file system`.
- **Bazel's darwin and Windows sandboxes, and remote execution.** Not run [C].
- **nextest `result = "fail"`.** Docs only [B].
- **Two polluters.** No hunter was probed with a leak that needs two writers [C].
- **RSpec `--bisect`.** Not surveyed. It is the bisect that Rails users on RSpec use (judgment).
- **Complaint search.** The issues came from `gh api search/issues` sorted by reactions, with keyword queries per tracker, and from Django's Trac query for the "Testing framework" component. An issue with an unusual title may be missing. No Discussions or forums were searched.
- **Judgment.** That Bazel isolates targets, not test functions. That `@ResourceLock` and nextest test groups check nothing about what a test touches. That "Rails `bisect`" means minitest-bisect.

## Appendix A. Commands and outputs

`$R` is `/tmp/purba-research-1436`. `$P` is `$R/venvs/py/bin/python`, a venv made with `uv venv --python 3.13 $R/venvs/py` and `uv pip install django pytest detect-test-pollution pytest-randomly pytest-socket`.
Each source was cloned with `git clone --depth 1 --branch <tag>` into `$R/src/`, or read with `gh api repos/<owner>/<repo>/contents/<path>?ref=<tag>`.
Go, the JDK, Ruby, Bazel and cargo-nextest came from `nix-shell -p go jdk ruby bazel_7 cargo-nextest`.

### D1 to D3: Django

`$R/django/app/tests.py`, with a `Book` model and two SQLite databases, `default` and `other`:

```python
SHARED = Path("/tmp/purba-research-1436/django/shared/marker")

class D3Flush(TransactionTestCase):          # written first; Django runs it after the TestCase classes
    def test_1_insert(self):
        b = Book.objects.create(title="Dune")
        print(f"\n  D3 test_1_insert: id={b.id}")
    def test_2_count(self):
        b = Book.objects.create(title="Emma")
        print(f"\n  D3 test_2_count: rows before my insert={Book.objects.count() - 1}, my id={b.id}")
        self.assertEqual(Book.objects.count(), 1, "the flush after test_1 must leave no row")

class D1Rollback(TestCase):
    def test_1_insert_and_write_file(self):
        b = Book.objects.create(title="Dune")
        SHARED.write_text("written by D1Rollback.test_1")
        print(f"\n  D1 test_1: id={b.id}, wrote {SHARED}")
    def test_2_reads(self):
        b = Book.objects.create(title="Emma")
        print(f"\n  D1 test_2: rows before my insert={Book.objects.count() - 1}, my id={b.id}, file exists={SHARED.exists()}")
        self.assertFalse(SHARED.exists(), f"a file is left behind: {SHARED.read_text() if SHARED.exists() else ''}")

class D2Undeclared(TestCase):                # databases defaults to {"default"}
    def test_reads_other(self):
        Book.objects.using("other").count()
```

```text
$ $P -I -m django test --pythonpath $R/django --settings settings -v 2 app
test_1_insert_and_write_file (app.tests.D1Rollback.test_1_insert_and_write_file) ... ok
test_2_reads (app.tests.D1Rollback.test_2_reads) ... FAIL
test_reads_other (app.tests.D2Undeclared.test_reads_other) ... FAIL
test_1_insert (app.tests.D3Flush.test_1_insert) ... ok
test_2_count (app.tests.D3Flush.test_2_count) ... ok
AssertionError: True is not false : a file is left behind: written by D1Rollback.test_1
django.test.testcases.DatabaseOperationForbidden: Database queries to 'other' are not allowed in this test. Add 'other' to app.tests.D2Undeclared.databases to ensure proper test isolation and silence this failure.
Ran 5 tests in 0.065s
FAILED (failures=2)
  D1 test_1: id=1, wrote /tmp/purba-research-1436/django/shared/marker
  D1 test_2: rows before my insert=0, my id=1, file exists=True
  D3 test_1_insert: id=1
  D3 test_2_count: rows before my insert=0, my id=2
```

D1r, the same class in reverse, then with a seed (the marker removed before each run):

```text
$ $P -I -m django test --pythonpath $R/django --settings settings -v 2 --reverse app.tests.D1Rollback
test_2_reads (app.tests.D1Rollback.test_2_reads) ... ok
test_1_insert_and_write_file (app.tests.D1Rollback.test_1_insert_and_write_file) ... ok
OK
$ ls $R/django/shared
marker
$ $P -I -m django test --pythonpath $R/django --settings settings -v 2 --shuffle 7 app.tests.D1Rollback
test_2_reads (app.tests.D1Rollback.test_2_reads) ... ok
test_1_insert_and_write_file (app.tests.D1Rollback.test_1_insert_and_write_file) ... ok
OK
Used shuffle seed: 7 (given)
```

### R1: Rails transactional tests

`$R/ruby/probe/r1_test.rb`, with `GEM_HOME=$R/ruby/gems` (`gem install activerecord sqlite3 minitest minitest-bisect`):

```ruby
gem "minitest", "6.1.0"
require "minitest/autorun"
require "active_record"
require "active_support/test_case"
require "active_record/fixtures"

ActiveRecord::Base.establish_connection(adapter: "sqlite3", database: "/tmp/purba-research-1436/ruby/probe/test.sqlite3")
ActiveRecord::Schema.define { create_table(:books, force: true) { |t| t.string :title } }
class Book < ActiveRecord::Base; end
SHARED = "/tmp/purba-research-1436/ruby/shared.marker"

class R1Test < ActiveSupport::TestCase
  include ActiveRecord::TestFixtures
  self.use_transactional_tests = true
  self.test_order = :sorted
  def test_a_insert_and_write_file
    b = Book.create!(title: "Dune")
    File.write(SHARED, "written by test_a")
    puts "\n  R1 test_a: id=#{b.id}"
  end
  def test_b_reads
    b = Book.create!(title: "Emma")
    puts "\n  R1 test_b: rows before my insert=#{Book.count - 1}, my id=#{b.id}, file exists=#{File.exist?(SHARED)}"
    refute File.exist?(SHARED), "#{SHARED} is left behind"
  end
end

class R2NoTransaction < ActiveSupport::TestCase
  include ActiveRecord::TestFixtures
  self.use_transactional_tests = false
  self.test_order = :sorted
  def test_a_insert; Book.create!(title: "Dune"); end
  def test_b_count
    puts "\n  R2 test_b: rows=#{Book.count}"
    assert_equal 0, Book.count, "a row is left behind"
  end
end
```

```text
$ ruby -W0 r1_test.rb --seed 1 -v
R2NoTransaction#test_a_insert = 0.01 s = .
R2NoTransaction#test_b_count =
  R2 test_b: rows=1
0.00 s = F
R1Test#test_a_insert_and_write_file =
  R1 test_a: id=2
0.00 s = .
R1Test#test_b_reads =
  R1 test_b: rows before my insert=1, my id=2, file exists=true
0.00 s = F
R2NoTransaction#test_b_count [r1_test.rb:39]:
a row is left behind.
Expected: 0
  Actual: 1
R1Test#test_b_reads [r1_test.rb:27]:
/tmp/purba-research-1436/ruby/shared.marker is left behind
4 runs, 2 assertions, 2 failures, 0 errors, 0 skips
```

### MB1, MB2: minitest-bisect

A separate `GEM_HOME=$R/ruby/gems-bisect` with only `minitest` 5.27.0 and `minitest-bisect` 1.8.0. With minitest 6.1.0 also installed, the child run refused `--server`.

```ruby
# mem_test.rb (MB1)
class MemTest < Minitest::Test
  def test_a; assert true; end
  def test_b_writes; ENV["PROBE_DB"] = "row"; end           # the polluter, inside the process
  def test_c; assert true; end
  def test_d; assert true; end
  def test_e_reads; refute ENV["PROBE_DB"], "PROBE_DB is left behind"; end  # the victim
  def test_f; assert true; end
end
# file_test.rb (MB2): the same, with
#   test_b_writes: File.write(SHARED, "row")   and   test_e_reads: refute File.exist?(SHARED)
#   SHARED = "/tmp/purba-research-1436/ruby/bisect/shared.db"; the class is DiskTest
```

```text
$ minitest_bisect mem_test.rb --seed 1
reproducing... in 0.13 sec
verifying... in 0.13 sec
# of culprit methods: 2 in 0.14 sec
# of culprit methods: 1 in 0.13 sec
# of culprit methods: 1 in 0.13 sec
Minimal methods found in 3 steps:
Culprit methods: ["MemTest#test_b_writes", "MemTest#test_e_reads"]

$ rm -f shared.db; minitest_bisect file_test.rb --seed 1
reproducing... in 0.13 sec
verifying...Tests fail by themselves. This may not be an ordering issue.
 in 0.13 sec
# of culprit methods: 1 in 0.13 sec
Minimal methods found in 1 steps:
Culprit methods: ["DiskTest#test_c", "DiskTest#test_e_reads"]
Final reproduction:
DiskTest#test_e_reads [file_test.rb:9]:
/tmp/purba-research-1436/ruby/bisect/shared.db is left behind
```

### G1 to G4: Go

`GOCACHE`, `GOPATH` and (from G4 on) `TMPDIR` were set under `$R/go`. G1 to G3 ran with `GOFLAGS=-count=1`.

```go
// g1_test.go
func TestG1TempDir(t *testing.T) {
    dir := t.TempDir()
    lastTempDir = dir
    os.WriteFile(filepath.Join(dir, "users.db"), []byte("row"), 0o644)
    t.Cleanup(func() { t.Logf("cleanup 1 (registered first), dir exists=%v", exists(dir)) })
    t.Cleanup(func() { t.Logf("cleanup 2 (registered second)") })
    t.Logf("dir=%s", dir)
}
func TestG1After(t *testing.T) { t.Logf("the previous TempDir exists=%v", exists(lastTempDir)) }

// g2_test.go: the undo fails. A read-only subdirectory cannot be emptied.
func TestG2UndoFails(t *testing.T) {
    sub := filepath.Join(t.TempDir(), "locked")
    os.Mkdir(sub, 0o755)
    os.WriteFile(filepath.Join(sub, "users.db"), []byte("row"), 0o644)
    os.Chmod(sub, 0o555)
}

// g3_test.go
const shared = "/tmp/purba-research-1436/go/shared.db"
func TestG3Writes(t *testing.T) { os.WriteFile(shared, []byte("row"), 0o644) } // the polluter
func TestG3Reads(t *testing.T) {                                                   // the victim
    if exists(shared) { t.Fatalf("%s is left behind", shared) }
}
```

```text
$ go test -v -run TestG1 .
=== RUN   TestG1TempDir
    g1_test.go:17: dir=/tmp/nix-shell-2796824-164874260/TestG1TempDir3160789830/001
    g1_test.go:16: cleanup 2 (registered second)
    g1_test.go:15: cleanup 1 (registered first), dir exists=true
--- PASS: TestG1TempDir (0.00s)
=== RUN   TestG1After
    g1_test.go:21: the previous TempDir exists=false
--- PASS: TestG1After (0.00s)
$ go test -v -run TestG2 .
=== RUN   TestG2UndoFails
    testing.go:1464: TempDir RemoveAll cleanup: unlinkat /tmp/nix-shell-2796824-164874260/TestG2UndoFails330536314/001/locked/users.db: permission denied
--- FAIL: TestG2UndoFails (0.00s)
$ go test -v -run TestG3 .
=== RUN   TestG3Writes
--- PASS: TestG3Writes (0.00s)
=== RUN   TestG3Reads
    g3_test.go:14: /tmp/purba-research-1436/go/shared.db is left behind
--- FAIL: TestG3Reads (0.00s)
$ go test -v -shuffle=N -run TestG3 .     # shared.db removed before each
-test.shuffle 1 --- PASS: TestG3Reads (0.00s) --- PASS: TestG3Writes (0.00s)
-test.shuffle 2 --- PASS: TestG3Writes (0.00s) --- FAIL: TestG3Reads (0.00s)
-test.shuffle 3 --- PASS: TestG3Reads (0.00s) --- PASS: TestG3Writes (0.00s)
```

In G1 and G2, `nix-shell` set `TMPDIR` to `/tmp/nix-shell-2796824-164874260`. G2 left its directory there, and `nix-shell` could not remove it. I removed that exact path after a `chmod -R u+w`. Later probes set `TMPDIR` under `$R`.

```go
// G4, g4_test.go in module cacheprobe (no GOFLAGS, so the cache is on)
func TestG4(t *testing.T) {
    in, _ := os.ReadFile("/tmp/purba-research-1436/go/input.txt")   // runs 1-4; "input.txt" inside the module for runs 5-7
    f, _ := os.OpenFile("/tmp/purba-research-1436/go/writes.log", os.O_APPEND|os.O_CREATE|os.O_WRONLY, 0o644)
    defer f.Close()
    f.WriteString("ran\n")
    t.Logf("input=%q", in)
}
```

```text
run 1                                   ok  cacheprobe  0.004s
run 2                                   ok  cacheprobe  (cached)
append "hand" to writes.log; run 3      ok  cacheprobe  (cached)
change input.txt outside; run 4         ok  cacheprobe  (cached)
move input.txt into the module; run 5   ok  cacheprobe  0.003s
run 6                                   ok  cacheprobe  (cached)
change input.txt inside; run 7          ok  cacheprobe  0.004s
$ cat writes.log
ran
hand
ran
ran
```

### J1 to J5: JUnit

`curl` of `junit-platform-console-standalone-6.1.3.jar` and its `.sha1` from Maven Central (both `bb65bef57072d36433e8a863016163858c926113`). `run.sh`: `javac -cp console.jar -d classes src/probe/*.java`, then `java -Djava.io.tmpdir=$R/junit/tmp -jar console.jar execute -cp classes --disable-banner --disable-ansi-colors --details=tree --select-class probe.<Class>`.

```java
@TestMethodOrder(MethodOrderer.MethodName.class)
class J1TempDirTest {
    static Path last;
    @Test void a_writes(@TempDir Path dir) throws Exception { last = dir; Files.writeString(dir.resolve("users.db"), "row"); ... }
    @Test void b_after() { System.out.println("J1 b_after: previous dir exists=" + Files.exists(last)); }
    // J2
    @Test void c_readonly_subdir(@TempDir Path dir) throws Exception {
        Path sub = Files.createDirectory(dir.resolve("locked"));
        Files.writeString(sub.resolve("users.db"), "row");
        sub.toFile().setWritable(false);
        last = dir;
    }
    @Test void d_after_readonly() { ... Files.exists(last) ... }
    // J3
    @Test void e_fails_keeps(@TempDir(cleanup = CleanupMode.ON_SUCCESS) Path dir) throws Exception {
        last = dir; Files.writeString(dir.resolve("users.db"), "row"); fail("J3 fails on purpose");
    }
    @Test void f_after_fail() { ... Files.exists(last) ... }
}

class J4LeakTest {   // MethodName order
    static final Path SHARED = Path.of("/tmp/purba-research-1436/junit/shared.db");
    @Test void a_writes() throws Exception { Files.writeString(SHARED, "row"); }              // the polluter
    @Test void b_reads() { assertFalse(Files.exists(SHARED), SHARED + " is left behind"); }  // the victim
}

class J5UndoFailsTest {
    // a strategy that deletes nothing and reports one path it could not delete: a simulated failed undo
    public static class Fails implements TempDirDeletionStrategy {
        @Override public DeletionResult delete(Path dir, AnnotatedElementContext e, ExtensionContext c) {
            return DeletionResult.builder(dir).addFailure(dir.resolve("users.db"), new IOException("simulated")).build();
        }
    }
    @Test void a_undo_fails(@TempDir(deletionStrategy = Fails.class) Path dir) throws Exception { Files.writeString(dir.resolve("users.db"), "row"); }
    @Test void b_next() {}
}
```

```text
$ bash run.sh J1TempDirTest
J1 a_writes: dir=/tmp/purba-research-1436/junit/tmp/junit-3765361888593131070
J1 b_after: previous dir exists=false
J2 d_after_readonly: previous dir exists=false
INFO: Skipping cleanup of temp dir /tmp/purba-research-1436/junit/tmp/junit-14724843401776159693 for parameter 'arg0' in method e_fails_keeps(Path) due to CleanupMode.ON_SUCCESS.
J3 f_after_fail: previous dir exists=true /tmp/purba-research-1436/junit/tmp/junit-14724843401776159693
│     ├─ e_fails_keeps(Path) ✘ J3 fails on purpose
$ find $R/junit/tmp
/tmp/purba-research-1436/junit/tmp/junit-14724843401776159693/users.db

$ bash run.sh J4LeakTest
│     ├─ a_writes() ✔
│     └─ b_reads() ✘ /tmp/purba-research-1436/junit/shared.db is left behind ==> expected: <false> but was: <true>

$ bash run.sh J5UndoFailsTest
│     ├─ a_undo_fails(Path) ✘ Failed to close extension context
│     └─ b_next() ✔
    => org.junit.platform.commons.JUnitException: Failed to close extension context
     Caused by: org.junit.jupiter.api.io.TempDirDeletionStrategy$DeletionException: Failed to delete temp directory /tmp/purba-research-1436/junit/tmp/junit-502814565333292750. The following paths could not be deleted (see suppressed exceptions for details): users.db
```

### TC: Testcontainers

`command -v docker podman` found neither. Docs read with `gh api repos/testcontainers/testcontainers-java/contents/<path>?ref=2.0.5` and `gh api repos/testcontainers/moby-ryuk/contents/README.md?ref=0.14.0`.

### B1, B2: Bazel

In `$R/bazel/ws`: `MODULE.bazel` with `module(name = "probe")`, a file `undeclared.txt` that holds `secret`, and `BUILD.bazel` with `sh_test(name = "b1_writes", srcs = ["b1_writes.sh"])` and `sh_test(name = "b2_socket", srcs = ["b2_socket.sh"])`. Each run: `HOME=$R/bazel/home bazel --output_user_root=$R/bazel/root --nohome_rc --nosystem_rc test //:<name> --spawn_strategy=linux-sandbox --test_output=all`. NixOS has `/bin/sh` but no `/bin/bash`, so the scripts use `/bin/sh` and shell builtins.

```sh
#!/bin/sh
ws=/tmp/purba-research-1436/bazel/ws
echo "TEST_TMPDIR=$TEST_TMPDIR"
echo "row" > "$TEST_TMPDIR/users.db" && echo "1 write to TEST_TMPDIR: ok"
echo "row" > /tmp/purba-research-1436/bazel/shared.db && echo "2 write to /tmp/purba-research-1436/bazel/shared.db: ok"
echo "row" > /tmp/purba-research-1436/bazel/home/shared.db && echo "3 write under the home stand-in: ok"
echo "row" > $ws/leak.txt && echo "4 write to the source workspace: ok"
read line < $ws/undeclared.txt && echo "5 read of an undeclared source file by absolute path: ok ($line)"
read line < undeclared.txt 2>/dev/null && echo "6 read of an undeclared file by runfiles path: ok" || echo "6 read of an undeclared file by runfiles path: not found"
exit 0
```

```text
TEST_TMPDIR=/tmp/purba-research-1436/bazel/root/8241e05de3b9b007aac9ef5776a45298/sandbox/linux-sandbox/3/execroot/_main/_tmp/ffa29c61b07dfd95958d1ce36b114e95
1 write to TEST_TMPDIR: ok
…/b1_writes: line 6: /tmp/purba-research-1436/bazel/shared.db: Read-only file system
…/b1_writes: line 7: /tmp/purba-research-1436/bazel/home/shared.db: Read-only file system
…/b1_writes: line 8: /tmp/purba-research-1436/bazel/ws/leak.txt: Read-only file system
5 read of an undeclared source file by absolute path: ok (secret)
…/b1_writes: line 10: undeclared.txt: No such file or directory
6 read of an undeclared file by runfiles path: not found
//:b1_writes                                                             PASSED in 0.1s
$ ls $R/bazel/shared.db $R/bazel/home/shared.db $R/bazel/ws/leak.txt
No such file or directory (all three)
$ bazel … help test | grep -A1 hermetic_tmp
  --[no]incompatible_sandbox_hermetic_tmp (a boolean; default: "true")
```

B2: the host ran a Python listener on `127.0.0.1:18436`. The test ran `(exec 3<>/dev/tcp/127.0.0.1/18436)`.

```text
== --sandbox_default_allow_network
B2 connect to the host's 127.0.0.1:18436: ok
== --nosandbox_default_allow_network
B2 connect to the host's 127.0.0.1:18436: refused
```

### N1, N2: cargo-nextest

`cargo new --lib probe`; `tests/leak.rs`; `CARGO_TARGET_DIR=$R/nextest/target cargo nextest run --test-threads 1 --no-fail-fast --color never`.

```rust
const SHARED: &str = "/tmp/purba-research-1436/nextest/shared.db";
#[test] fn a_writes() { std::fs::write(SHARED, "row").unwrap(); }                                   // the polluter
#[test] fn b_reads() { assert!(!Path::new(SHARED).exists(), "{SHARED} is left behind"); }           // the victim
#[test] fn c_spawns_child() { Command::new("sleep").arg("2").spawn().unwrap(); }                    // N2
```

```text
        PASS [   0.007s] (2/4) probe::leak a_writes
        FAIL [   0.007s] (3/4) probe::leak b_reads
    /tmp/purba-research-1436/nextest/shared.db is left behind
        LEAK [   0.208s] (4/4) probe::leak c_spawns_child
     Summary [   0.239s] 4 tests run: 3 passed (1 leaky), 1 failed, 0 skipped
```

### P1 to P5: pytest and its plugins

```python
# $R/pytest/pollution/test_shared.py (P1, P3)
SHARED = Path("/tmp/purba-research-1436/pytest/shared.db")
def test_a_reads_nothing(): assert True
def test_b_writes():               # the polluter: writes a file outside the process and undoes nothing
    SHARED.write_text("row")
def test_c_unrelated(): assert 1 + 1 == 2
def test_d_unrelated(): assert "x"
def test_e_reads():                # the victim
    assert not SHARED.exists(), f"{SHARED} is left behind"
def test_f_unrelated(): assert True
# $R/pytest/pollution_mem/test_mem.py (P2): the same, with os.environ["PROBE_DB"] = "row" and assert "PROBE_DB" not in os.environ
```

```text
$ rm -f ../shared.db; $R/venvs/py/bin/detect-test-pollution --failing-test test_shared.py::test_e_reads --tests test_shared.py
discovering all tests...
-> discovered 6 tests!
ensuring test passes by itself...
-> OK!
ensuring test fails with test group...
-> OK!
running step 1:
- 5 tests remaining (about 3 steps)
running step 2:
- 2 tests remaining (about 1 steps)
double checking we found it...
-> the polluting test is: test_shared.py::test_a_reads_nothing
$ $R/venvs/py/bin/detect-test-pollution --failing-test test_shared.py::test_e_reads --tests test_shared.py   # file still present
ensuring test passes by itself...
-> test failed! (output printed above)

$ $R/venvs/py/bin/detect-test-pollution --failing-test test_mem.py::test_e_reads --tests test_mem.py      # P2
double checking we found it...
-> the polluting test is: test_mem.py::test_b_writes

$ $P -I -m pytest -p no:cacheprovider --randomly-seed=$s -v test_shared.py     # P3; shared.db removed before each
seed 1: e_reads=ok b_writes=ok c_unrelated=ok d_unrelated=ok a_reads_nothing=ok f_unrelated=ok
seed 2: c_unrelated=ok a_reads_nothing=ok d_unrelated=ok f_unrelated=ok e_reads=ok b_writes=ok
seed 3: b_writes=ok a_reads_nothing=ok e_reads=FAIL f_unrelated=ok c_unrelated=ok d_unrelated=ok
seed 4: e_reads=ok a_reads_nothing=ok f_unrelated=ok c_unrelated=ok d_unrelated=ok b_writes=ok
seed 5: b_writes=ok c_unrelated=ok d_unrelated=ok a_reads_nothing=ok e_reads=FAIL f_unrelated=ok
```

```python
# $R/pytest/socket/test_sock.py (P4)
def test_in_process():
    socket.create_connection(("127.0.0.1", 9), timeout=1)
def test_in_child_process():
    r = subprocess.run([sys.executable, "-I", "-c",
        "import socket; socket.create_connection(('127.0.0.1', 9), timeout=1)"], capture_output=True, text=True)
    print("child stderr last line:", r.stderr.strip().splitlines()[-1])
```

```text
$ $P -I -m pytest -p no:cacheprovider -p no:randomly --disable-socket -q -rA -s test_sock.py
child stderr last line: ConnectionRefusedError: [Errno 111] Connection refused
E       pytest_socket.SocketBlockedError: A test tried to use socket.getaddrinfo.
PASSED test_sock.py::test_in_child_process
FAILED test_sock.py::test_in_process - pytest_socket.SocketBlockedError: A te...
1 failed, 1 passed, 1 warning in 0.12s
```

```text
# P5: test_tmp.py is  def test_writes(tmp_path): (tmp_path / "users.db").write_text("row")
$ for i in 1 2 3 4 5; do TMPDIR=$R/tmp $P -I -m pytest -p no:cacheprovider -p no:randomly -q test_tmp.py; done
$ find $R/tmp -name users.db
/tmp/purba-research-1436/tmp/pytest-of-snregales/pytest-2/test_writes0/users.db
/tmp/purba-research-1436/tmp/pytest-of-snregales/pytest-3/test_writes0/users.db
/tmp/purba-research-1436/tmp/pytest-of-snregales/pytest-4/test_writes0/users.db
$ TMPDIR=$R/tmp $P -I -m pytest -p no:cacheprovider -p no:randomly -q -o tmp_path_retention_policy=none test_tmp.py
1 passed in 0.01s
$ find $R/tmp
/tmp/purba-research-1436/tmp
/tmp/purba-research-1436/tmp/pytest-of-snregales
```

### C1: CPython regrtest

The uv build of CPython 3.13.13 ships no `test` package. A sparse clone of `Lib/test/libregrtest` and `Lib/test/support` at `v3.13.13` went on `PYTHONPATH`. The environment was cut to `PATH`, `LANG` and `PYTHONPATH` with `env -i`, so that the `os.environ` warning would not print the shell's variables.

```python
# $R/cpy/tests/test_probe_cwd.py
def test_writes_cwd(self):
    with open("users.db", "w") as f: f.write("row")
# test_probe_abs.py
def test_writes_abs(self):
    with open("/tmp/purba-research-1436/cpy/shared.db", "w") as f: f.write("row")
# test_probe_env.py
def test_sets_env(self):
    os.environ["PROBE_DB"] = "row"
```

```text
$ env -i PATH=… LANG=C.UTF-8 PYTHONPATH=$R/src/cpython/Lib python3.13 -m test --testdir $R/cpy/tests --tempdir $R/cpy/work --fail-env-changed --single-process -r --randseed 1 test_probe_cwd test_probe_abs test_probe_env
0:00:00 load avg: 1.74 [1/3] test_probe_abs
0:00:00 load avg: 1.74 [1/3] test_probe_abs passed
0:00:00 load avg: 1.74 [2/3] test_probe_env
Warning -- os.environ was modified by test_probe_env
0:00:00 load avg: 1.74 [2/3/1] test_probe_env failed (env changed)
0:00:00 load avg: 1.74 [3/3/1] test_probe_cwd
Warning -- files was modified by test_probe_cwd
Warning --   Before: []
Warning --   After:  ['users.db']
0:00:00 load avg: 1.74 [3/3/2] test_probe_cwd failed (env changed)
== Tests result: ENV CHANGED ==
2 tests altered the execution environment (env changed):
    test_probe_cwd test_probe_env
1 test OK.
Result: ENV CHANGED
$ ls $R/cpy
shared.db  tests  work
```

### Complaints

- GitHub: `gh api -X GET search/issues -f q='repo:<owner>/<repo> <keywords> in:title' -f sort=reactions -f order=desc`; then each issue with `gh api repos/<owner>/<repo>/issues/<n> --jq '[.state, .state_reason, .created_at, .closed_at, .reactions.total_count, .reactions["+1"], .comments, .title]'`; quotes from `.body`.
- Django Trac: `curl "https://code.djangoproject.com/query?component=Testing+framework&summary=~<word>&format=csv&col=id&col=summary&col=status&col=resolution&col=time"`; each issue with `curl "https://code.djangoproject.com/ticket/<n>?format=csv"`.
- Downloads: `curl https://pypistats.org/api/packages/<name>/recent`; `curl https://rubygems.org/api/v1/gems/minitest-bisect.json`.

## Appendix B. Versions

| tool | source read | version run |
|---|---|---|
| Django | tag `6.1.4`, commit `839abf0081a919cce3b73c11830df1a3482f2443` | 6.1.4; CPython 3.13.13; SQLite |
| Rails / Active Record | tag `v8.1.4.1`, commit `3f290b759c8e2ffe7c257951b1255740751355e4` | activerecord 8.1.4.1; minitest 6.1.0; sqlite3 2.10.2; Ruby 3.4.12 |
| minitest-bisect | tag `v1.8.0`, commit `10c9d5ab74e689067146a2b33b505209e71be9df` | 1.8.0 with minitest 5.27.0 (whose `Minitest::VERSION` reads `5.26.2`) |
| Go | tag `go1.26.10`, commit `4e8c85f5319d999bfd7617fdc191631e5634e3c5` | go1.26.10 linux/amd64 |
| JUnit | tag `r6.1.3`, commit `f59f60d2cebdf2224235d81f781b1f310cbc8138` | console standalone 6.1.3; OpenJDK 21.0.13.1 |
| Testcontainers for Java | tag `2.0.5`, commit `5c448202ac69d073f746433d3e79f6a2bf0ec585` | not run |
| moby-ryuk | tag `0.14.0`, commit `b3726afd6cc2c36628abcc08e9cabac43f587384` | not run |
| Bazel | tag `7.6.0`, commit `080d7d9bb5f45baf83ddd97eb8161bcaf8223284` | 7.6.0 (nixpkgs); OpenJDK 21.0.13.1 |
| cargo-nextest | tag `cargo-nextest-0.9.136`, commit `1d5bf1ec99c918517d2c0f0cad2c1075c48d4b20` | 0.9.136; rustc and cargo 1.99.0 |
| pytest | tag `9.2.0`, commit `ae1d0ff57b8bd4252da9ade7353523ac0ac73281` | 9.2.0; CPython 3.13.13 |
| detect-test-pollution | tag `v1.2.0`, commit `de890cd995fe26ccd2204bc0ddca999da28cbec4` | 1.2.0 |
| pytest-randomly | tag `5.1.0`, commit `40a2b2b5f7424b544236f5ae08d70bb2c6ae7cc4` | 5.1.0 |
| pytest-socket | tag `0.8.1`, commit `816436086d868d59cd9f79522fc0b1b623d5c43e` | 0.8.1 |
| CPython regrtest | tag `v3.13.13`, commit `01104ce1beb3135c2e0c01ec835b994c1f55a1c0` | CPython 3.13.13 (uv build) |

## Appendix C. Liveness

Measured on 2026-12-04 with `gh api repos/<owner>/<repo>`.

| project | latest release | state |
|---|---|---|
| asottile/detect-test-pollution | v1.2.0 | not archived; last push 2026-11-04 |
| pytest-dev/pytest-randomly | 5.1.0 | not archived; last push 2026-11-08 |
| miketheman/pytest-socket | 0.8.1 | not archived; last push 2026-12-01 |
| minitest/minitest-bisect | v1.8.0 | not archived; last push 2026-11-04 |
| testcontainers/testcontainers-java | 2.0.5, 2026-04-20 | not archived; last push 2026-11-30 |
| nextest-rs/nextest | cargo-nextest-0.9.136 | not archived; last push 2026-12-04 |
