## Findings

All three runners share one spine: an entry point, a discovery step, a per-test run protocol, a result model and a reporter. They differ in where they put the boundary of a test. pytest runs every test in one Python process and builds almost every feature as a plugin over 52 hooks. Five of those plugins cannot be switched off, so pytest's real core is larger than its docs suggest. cargo-nextest runs every test in its own process and has no in-process plugin system. Its process-per-test decision is not one part; it runs through the list, command, executor, platform and output modules. `unittest` is the smallest: a loader, a suite, a case, a result and a text runner, with `mock` beside them. For purba this means a small set of parts is common to every runner. Fixtures by injection, hooks, process isolation, retries and cross-run state each appear in only one or two runners. Those are choices, not requirements.

Tiers: **[A]** read or run this session, with the file and tag shown. **[B]** relayed, not re-verified. **[C]** could not be established.

### Sources and liveness

| Runner | Tag read | Tag commit and date | Default branch, last commit | Latest release | Tier |
|---|---|---|---|---|---|
| pytest | `9.1.1` | `cf470ec0`, 2026-06-19 | `main`, `4fa645fe`, 2026-10-10 | 9.1.1, 2026-06-19 (`gh release list`) | [A] |
| cargo-nextest | `cargo-nextest-0.9.148` | `cd1d6d54`, 2026-10-07 (UTC-7) | `main`, `82aff616`, 2026-10-10 | cargo-nextest 0.9.148, 2026-10-08; nextest-runner 0.126.0 the same day | [A] |
| CPython `unittest` | `v3.15.0` | `d220409a`, 2026-10-09 | `main`, `55647905`, 2026-10-10 | No GitHub releases exist; the newest tag is `v3.15.0` | [A] |

- The CPython release date on python.org was not checked. Only the tag commit date is shown. **[C]** for the official date.
- nextest's design docs were read from `site/src/docs/design/` at the tag. The live pages at nexte.st were not compared. **[C]** for whether the live site matches the tag.
- All three projects had a commit on their default branch on 2026-10-10. **[A]**

---

### 1. pytest: parts by module and hook group

#### 1a. The quote from #462 holds, with one correction

The quote is real. `doc/en/how-to/writing_plugins.rst:14-15` at `9.1.1` says: "``pytest`` implements all aspects of configuration, collection, running and reporting by calling :ref:`well specified hooks <hook-reference>` of the following plugins". **[A]**

The same page, at lines 36-38, says "even builtin plugins can be blocked this way" with `-p no:name`. The code refuses this for five plugins. `config/__init__.py:841-842` raises `UsageError(f"plugin {name} cannot be disabled")` for any name in `essential_plugins`. **[A]**

I ran pytest `9.1.1` from the tag on Python 3.13.15 against a one-test file. A stub `_version.py` replaced the file that setuptools-scm normally generates. **[A]**

| Command | Output |
|---|---|
| `pytest -p no:runner -q` | `ERROR: plugin runner cannot be disabled` |
| `pytest -p no:python -q` | `no tests ran in 0.00s` |
| `pytest -q -p no:cacheprovider` | `1 passed in 0.00s` |

So the docs overstate how far the plugin model goes. The runner, the main loop, fixtures, marks and `helpconfig` are fixed core. Python test collection itself is a removable plugin: with `-p no:python`, pytest found no tests.

#### 1b. Four rings of code

`config/__init__.py:306-348` at `9.1.1` defines three tuples. `get_config` imports every member of `default_plugins` at lines 370-371. **[A]**

| Ring | What it holds | Can the user disable it? | Evidence |
|---|---|---|---|
| Library code, not plugins | `config/`, `hookspec.py`, `nodes.py`, `outcomes.py`, `_code/`, `_io/`, `pathlib.py`, `scope.py`, `stash.py`, `timing.py`, `compat.py`, `warning_types.py`, `deprecated.py`, `python_api.py`, `raises.py`, `freeze_support.py`, `_argcomplete.py`, `_py/` | No: they have no plugin name | Absent from all three tuples **[A]** |
| Essential plugins (5) | `mark`, `main`, `runner`, `fixtures`, `helpconfig` | No: `UsageError` | `config/__init__.py:306-312`, `:841-842`; probe above **[A]** |
| Default plugins (25 more) | `python`, `terminal`, `debugging`, `unittest`, `capture`, `skipping`, `legacypath`, `tmpdir`, `monkeypatch`, `recwarn`, `pastebin`, `assertion`, `junitxml`, `doctest`, `cacheprovider`, `setuponly`, `setupplan`, `stepwise`, `unraisableexception`, `threadexception`, `warnings`, `logging`, `reports`, `faulthandler`, `subtests` | Yes, with `-p no:<name>` | `config/__init__.py:314-341` **[A]** |
| Built-in but not loaded by default (3) | `pytester`, `pytester_assertions`, `terminalprogress` | Loaded only on request | `config/__init__.py:343-348`; `terminal.py:302-305` loads `terminalprogress` on Windows only **[A]** |

The hook machinery itself is external. `PytestPluginManager` subclasses pluggy's `PluginManager` at `config/__init__.py:460`. `pyproject.toml` pins `pluggy>=1.5,<2`. **[A]**

#### 1c. Hook groups in `hookspec.py`

`hookspec.py` at `9.1.1` defines 52 hook functions under 11 comment headings. The counts below come from the line ranges between headings. **[A]**

| Heading in `hookspec.py` (lines) | Hooks | Part it serves |
|---|---|---|
| Initialization hooks called for every plugin (48-154) | 4: `addhooks`, `plugin_registered`, `addoption`, `configure` | Plugin system, configuration |
| Bootstrapping hooks (155-220) | 3: `cmdline_parse`, `load_initial_conftests`, `cmdline_main` | Entry point, configuration |
| collection hooks (221-475) | 11: `collection`, `collection_modifyitems`, `collection_finish`, `ignore_collect`, `collect_directory`, `collect_file`, `collectstart`, `itemcollected`, `collectreport`, `deselected`, `make_collect_report` | Collection, selection |
| Python test function related hooks (476-587) | 5: `pycollect_makemodule`, `pycollect_makeitem`, `pyfunc_call`, `generate_tests`, `make_parametrize_id` | Python collection, parametrisation, invocation |
| runtest related hooks (588-827) | 11: `runtestloop`, `runtest_protocol`, `runtest_logstart`, `runtest_logfinish`, `runtest_setup`, `runtest_call`, `runtest_teardown`, `runtest_makereport`, `runtest_logreport`, `report_to_serializable`, `report_from_serializable` | Run loop, run protocol, result model |
| Fixture related hooks (828-882) | 2: `fixture_setup`, `fixture_post_finalizer` | Fixtures |
| test session related hooks (883-928) | 3: `sessionstart`, `sessionfinish`, `unconfigure` | Session lifecycle |
| hooks for customizing the assert methods (929-999) | 2: `assertrepr_compare`, `assertion_pass` | Assertion introspection |
| Hooks for influencing reporting (1000-1160) | 5: `report_header`, `report_collectionfinish`, `report_teststatus`, `terminal_summary`, `warning_recorded` | Reporting |
| Hooks for influencing skipping (1161-1189) | 1: `markeval_namespace` | Skip and xfail |
| error handling and internal debugging hooks (1190-end) | 5: `internalerror`, `keyboard_interrupt`, `exception_interact`, `enter_pdb`, `leave_pdb` | Errors, interrupt, debugger |

All hook names carry the `pytest_` prefix; the table drops it.

`report_to_serializable` turns a report into data "suitable for sending over the wire" (`hookspec.py:791-797`). No module in `src/_pytest/` calls either serialisation hook; `reports.py` and `subtests.py` only implement them. **[A]** That the hook exists for out-of-process plugins such as pytest-xdist is **[B]**: I did not read pytest-xdist.

#### 1d. Modules grouped into parts

The last column lists each module's `def pytest_*` functions, found by grep at `9.1.1`. **[A]**

| Part | Modules | Ring | Hooks implemented (sample) |
|---|---|---|---|
| Entry point and option parsing | `config/__init__.py` (`main`, `Config`), `config/argparsing.py` (`Parser`), `helpconfig.py` (`-p`, `--help`, `--version`) | Library + essential | `helpconfig`: `cmdline_parse`, `cmdline_main`, `report_header` |
| Configuration files | `config/findpaths.py` | Library | Searches `pytest.toml`, `.pytest.toml`, `pytest.ini`, `.pytest.ini`, `pyproject.toml`, `tox.ini`, `setup.cfg` (lines 166-174) |
| Plugin system | `hookspec.py`, `PytestPluginManager` in `config/__init__.py` | Library | n/a |
| Session and main loop | `main.py` (`Session`, `wrap_session`, `_main`, `pytest_runtestloop`) | Essential | `cmdline_main`, `collection`, `runtestloop`, `ignore_collect` |
| Collection tree | `nodes.py` (`Node`, `Collector`, `FSCollector`, `File`, `Directory`, `Item`) | Library | n/a |
| Python collection and invocation | `python.py` (`Module`, `Package`, `Class`, `Function`) | Default | `collect_file`, `pycollect_makeitem`, `pyfunc_call`, `generate_tests` |
| Other collectors | `doctest.py`, `unittest.py` | Default | `doctest`: `collect_file`; `unittest`: `pycollect_makeitem`, `runtest_protocol` |
| Selection and marks | `mark/` (`expression.py` parses `-k` and `-m`), `skipping.py` | Essential + default | `mark`: `collection_modifyitems`; `skipping`: `runtest_setup`, `runtest_makereport` |
| Fixtures | `fixtures.py`, `scope.py` | Essential + library | `fixture_setup`, `generate_tests`, `collection_modifyitems` |
| Fixture providers | `tmpdir.py`, `monkeypatch.py`, `recwarn.py`, `legacypath.py` | Default | `monkeypatch` and `recwarn` implement **no hooks**; each only defines a `@fixture` (`monkeypatch.py:35-36`, `recwarn.py:36-37`) |
| Run protocol | `runner.py` (`runtestprotocol`, `CallInfo`, `SetupState`), `outcomes.py` | Essential + library | `runtest_protocol`, `runtest_setup`, `runtest_call`, `runtest_teardown`, `runtest_makereport` |
| Result model | `reports.py` (`TestReport`, `CollectReport`) | Default | `report_to_serializable`, `report_from_serializable` |
| Human reporter | `terminal.py` (`TerminalReporter`), `terminalprogress.py` | Default + opt-in | 19 hooks in `terminal.py`, the most of any module |
| Machine reporters | `junitxml.py` (`LogXML`), `pastebin.py` | Default | `runtest_logreport`, `sessionfinish` |
| Assertion introspection | `assertion/` (`rewrite.py` `AssertionRewritingHook`), `_code/`, `_io/`, `python_api.py` (`approx`), `raises.py` | Default + library | `assertrepr_compare`; `assertion/__init__.py:133` inserts the hook into `sys.meta_path` |
| Output capture | `capture.py`, `logging.py` | Default | `capture`: `runtest_setup/call/teardown`, `keyboard_interrupt` |
| Debugging | `debugging.py` (`--pdb`), `faulthandler.py` | Default | `exception_interact`, `pyfunc_call` |
| Warnings and stray errors | `warnings.py`, `unraisableexception.py`, `threadexception.py` | Default | `runtest_setup/call/teardown` |
| State across runs | `cacheprovider.py` (`--lf`, `--ff`), `stepwise.py` | Default | `collection_modifyitems`, `sessionfinish` |
| Fixture introspection | `setuponly.py`, `setupplan.py` | Default | `fixture_setup`, `cmdline_main` |
| Subtests | `subtests.py` | Default | `report_teststatus`, `report_to_serializable` |
| Testing plugins | `pytester.py`, `pytester_assertions.py` | Opt-in | `configure`, `runtest_protocol` |

Three facts about absence, each found by grep of `src/_pytest/` at `9.1.1`. **[A]**

- No module imports `multiprocessing` or `concurrent.futures`. Only `legacypath.py` and `pytester.py` import `subprocess`. The run loop at `main.py:406-412` calls `pytest_runtest_protocol` for each item in turn.
- No module retries a test. `runner.py:128-129` names "pytest-rerunfailures" as the outside code that re-runs items.
- `async def` tests fail by design. `python.py:147-157` says "async def functions are not natively supported" and names five plugins.

---

### 2. cargo-nextest: parts, and where process-per-test sits

#### 2a. Crates

The root `Cargo.toml` at `cargo-nextest-0.9.148` lists nine workspace members. Four ship runner code; the rest are test support or build tooling. **[A]**

| Crate | Own description (`Cargo.toml`) | Depends on (workspace crates) |
|---|---|---|
| `cargo-nextest` | "A next-generation test runner for Rust." | `nextest-runner`, `nextest-filtering`, `nextest-metadata` |
| `nextest-runner` | "Core runner logic for cargo nextest." | `nextest-filtering`, `nextest-metadata` |
| `nextest-filtering` | "Filtering DSL for cargo-nextest" | `nextest-metadata` |
| `nextest-metadata` | "Structured access to nextest machine-readable output." | none |
| `workspace-hack` (package `nextest-workspace-hack`) | "workspace-hack package, managed by hakari" | none; every crate above depends on it |
| `fixture-data`, `integration-tests`, `internal-test`, `internal-tools/zstd-dict` | Test fixtures and tooling | n/a |

The arrows run one way: CLI → runner → filtering → metadata. `nextest-metadata` sits at the bottom. It is the machine-readable contract that both the runner and outside tools read. **[A]**

#### 2b. Parts inside `nextest-runner`

Quoted descriptions come from each module's `//!` doc comment at the tag. **[A]**

| Part | Modules | Own description |
|---|---|---|
| CLI and command dispatch | `cargo-nextest/src/cargo_cli.rs`, `dispatch/core/{run,list,archive,replay,filter}.rs` | Separate crate |
| Configuration | `config/` (`core/`, `elements/`, `overrides/`, `scripts/`), `user_config/`, `cargo_config/` | "Configuration support for nextest." |
| Listing (discovery) | `list/` (`test_list.rs`, `binary_list.rs`) | "Support for building and querying lists of test instances and test binaries." |
| Selection | `test_filter.rs`, crate `nextest-filtering`, `partition.rs` | "Filtering tests based on user-specified parameters."; partition: "Support for partitioning test runs across several machines." |
| Process launch | `test_command.rs`, `test_command/{imp,unix,windows}.rs`, `double_spawn.rs`, `target_runner.rs` | `double_spawn`: "Support for double-spawning test processes." |
| Runner loop | `runner/` (`dispatcher.rs`, `executor.rs`, `unix.rs`, `windows.rs`) | Dispatcher and executor actors, see 2c |
| Output capture | `test_output.rs` | "Utilities for capture output from tests run in a child process" |
| Signals and input | `signal.rs`, `input.rs` | "Support for handling signals in nextest."; input: "read by the runner and used to control non-signal-related aspects of the test run" |
| Reporting | `reporter/` (`displayer/`, `aggregator/junit.rs`, `structured/libtest.rs`, `events.rs`) | "Report the results of a test run in human and machine-readable formats." |
| Recording and replay | `record/` | "Recording infrastructure for nextest runs." |
| Build reuse | `reuse_build/` | "Reuse builds performed earlier." |
| Errors | `errors.rs` | One module for the crate's error types |

#### 2c. The runner loop

`site/src/docs/design/architecture/runner-loop.md` at the tag says the loop has "two main components, the _dispatcher_ and the _executor_". They "do not share state directly—instead, they use the actor model." **[A]**

- The dispatcher "interacts with the outside world". It selects over the executor, the signal and input handlers, and reporter errors. It calls the reporter synchronously, which the doc calls "a natural way of adding backpressure". **[A]**
- The executor "is responsible for scheduling units of work and running them to completion". Each unit "is a state machine written in async Rust". **[A]**
- `nextest-runner/src/runner/AGENTS.md` at the tag says setup scripts run serially and tests run "parallel via future_queue". `runner/imp.rs:26` imports `future_queue`. **[A]**
- The doc lists five ways a unit can fail, and models each one. It ends: "The primary job of a test runner is to handle all of the ways tests can fail". **[A]**

#### 2d. Process-per-test is spread across five places

`site/src/docs/design/why-process-per-test.md` says the default "is now, and will always be, process-per-test". It names seven operations that process boundaries make easy: start, know when done, measure time, terminate on timeout, retry, cancel, and gather output. **[A]**

The decision has no module of its own. It shows up in five places at `cargo-nextest-0.9.148`. **[A]**

| Place | What it does for process-per-test | File and line |
|---|---|---|
| Listing | Runs each binary with `--list --format terse` to learn the test names | `nextest-runner/src/list/test_list.rs:1403` |
| Command building | Builds one command per test: `--exact <name> --nocapture` | `list/test_list.rs:1635`, `:1703` |
| Executor | Makes the command, sets a process group, creates a job object, spawns | `runner/executor.rs:736`, `:828`, `:833`, `:858` |
| Platform layer | Unix process groups and signals; Windows job objects | `runner/unix.rs`, `runner/windows.rs`, per `runner/AGENTS.md` |
| Output capture | Reads the child's pipes in `Split`, `Combined` or `None` mode | `test_output.rs:13-30` |

`how-it-works.md` names the cost: "a _significantly_ thicker interface to test binaries". `custom-test-harnesses.md` writes that interface as RFC 2119 rules. The first rule: "The test harness MUST support being run with `--list --format terse`." **[A]**

#### 2e. Extension without plugins

nextest has no in-process plugin API. The word "plugin" appears once in `site/src/docs/`, in `configuration/env-vars.md:262`, about rustc compiler plugins. **[A]** It extends through processes and files instead:

- Setup scripts and wrapper scripts, both marked experimental (`configuration/setup-scripts.md`, `configuration/wrapper-scripts.md`). **[A]**
- Target runners, from Cargo config (`target_runner.rs`). **[A]**
- The harness contract in 2d, and machine-readable output (`nextest-metadata`, JUnit, libtest-json). **[A]**

---

### 3. `unittest`: parts

`Doc/library/unittest.rst:20-42` at `v3.15.0` names four concepts: "test fixture", "test case", "test suite" and "test runner". **[A]** The code splits the runner concept in two. The result object records outcomes, and the runner prints them.

| Part | Module (lines) | Main type and evidence | Tier |
|---|---|---|---|
| Entry point and CLI | `main.py` (280), `__main__.py` (18) | `TestProgram`; `argparse` parsers from line 161 | [A] |
| Discovery and loading | `loader.py` (491) | `TestLoader`; `discover` at 236; the `load_tests` protocol at 113-117 | [A] |
| Composition, class and module fixtures | `suite.py` (391) | `TestSuite`; `_handleClassSetUp` at 142 and `_handleModuleFixture` at 196 | [A] |
| Test case, fixtures and assertions | `case.py` (1652) | `TestCase.run` at 656; `subTest` at 569; `assertEqual` at 944 | [A] |
| Async test case | `async_case.py` (158) | `IsolatedAsyncioTestCase(TestCase)`, imported lazily by `__init__.py:72-80` | [A] |
| Result model | `result.py` (259) | `TestResult`: `startTest`, `stopTest`, `addError`, `addFailure`, `addSubTest`, `addSuccess`, `addSkip`, `addExpectedFailure`, `addUnexpectedSuccess`, `addDuration` | [A] |
| Text runner and reporter | `runner.py` (312) | `TextTestRunner` at 180; `TextTestResult` at 31 | [A] |
| Interrupt handling | `signals.py` (71) | `installHandler`, `_InterruptHandler` | [A] |
| Log assertion support | `_log.py` (87) | `_AssertLogsContext` | [A] |
| Helpers | `util.py` (187) | `safe_repr`, list differences | [A] |
| Mocking, separate | `mock.py` (3208) | Not imported by `__init__.py`; documented on its own page, `Doc/library/unittest.mock.rst` | [A] |

Three facts about absence in `Lib/unittest/` at `v3.15.0`, each found by grep. **[A]**

- No module reads a configuration file or an environment variable. A grep for `configparser`, `tomllib`, `os.environ` and `getenv`, outside `mock.py`, finds nothing.
- No module runs tests in parallel. Only `mock.py` imports `threading`, for its thread-aware mock.
- No module writes a machine-readable report. The only reporter is the text runner.

---

### 4. Concerns that cut across the parts

#### 4a. Matrix of concerns

| Concern | pytest `9.1.1` | cargo-nextest `0.9.148` | unittest `v3.15.0` |
|---|---|---|---|
| Configuration | CLI options, plus seven file names in `config/findpaths.py:166-174`. Every plugin adds options through `pytest_addoption`. **[A]** | A documented order: CLI, then environment, then per-test overrides, then repository profile, then tool config (`site/src/docs/configuration/index.md`). Per-user config in `user_config/`. **[A]** | CLI flags in `main.py` and constructor arguments. No file. **[A]** |
| Extension | 52 pluggy hooks. Plugins come from `_pytest`, entry points, `PYTEST_PLUGINS` and `conftest.py` (`writing_plugins.rst:32-60`). **[A]** | No in-process API. Scripts, target runners, the harness contract and machine-readable output (2e). **[A]** | Subclassing, `load_tests` (`loader.py:113-117`), and the `resultclass` and `testRunner` arguments (`runner.py:186-207`, `main.py:247-257`). **[A]** |
| Output capture | Four modes, `fd`, `sys`, `no`, `tee-sys` (`capture.py:46-56`). Logging capture in `logging.py`. **[A]** | Child pipes in `Split`, `Combined` or `None` mode (`test_output.rs:13-30`). Leak detection when pipes stay open after exit (`runner/AGENTS.md`). **[A]** | Off by default. `-b` swaps `sys.stdout` and `sys.stderr` for `StringIO` (`result.py:65-71`). **[A]** |
| Interrupt and signals | An exception. `wrap_session` catches `KeyboardInterrupt` and calls `pytest_keyboard_interrupt` (`main.py:336-344`). The runner re-raises it unless `--pdb` is on (`runner.py:262-267`). **[A]** | An event. A signal multiplexer feeds the dispatcher, which broadcasts to every unit (`architecture/signal-handling.md`). Escalation runs once, twice, then panic (`runner/AGENTS.md`). **[A]** | A flag. Opt-in `-c` installs a SIGINT handler that calls `result.stop()` (`signals.py:28-39`, `main.py:245-246`). The suite checks `shouldStop` between tests (`suite.py:108`). A second Ctrl-C goes to the default handler. **[A]** |
| Timeouts | No kill. `faulthandler_timeout` dumps tracebacks; `faulthandler_exit_on_timeout` exits the whole process (`faulthandler.py:18-30`, `:96`). **[A]** | Slow timeout, then SIGTERM, then SIGKILL after a grace period, per unit. A global timeout for the run (`runner/AGENTS.md`). **[A]** | None. **[A]** |
| Report output | Terminal reporter, JUnit XML, pastebin. Reports cross a boundary through the serialisation hooks. **[A]** | Human display, JUnit aggregator, libtest-json, recordings. One event type, `TestEventKind` (`reporter/events.rs:89`). **[A]** | Text only. The `TestResult` method protocol is the seam (`result.py`). **[A]** |
| Error modelling | Outcome exceptions in `outcomes.py`: `Skipped`, `Failed`, `Exit`, `XFailed`. `ExitCode.INTERNAL_ERROR` at the session (`main.py:347`). **[A]** | "The full space of errors is modeled out in the event types—no 'shortcuts' are taken." (`runner-loop.md`). The error types sit in `errors.rs`. **[A]** | `SkipTest` plus private `_ShouldStop` and `_UnexpectedSuccess` (`case.py:26`, `:34`, `:39`). Errors and failures go to separate `TestResult` methods. **[A]** |
| Warnings and stray errors | `warnings.py`, `unraisableexception.py`, `threadexception.py` wrap each phase. **[A]** | No such module; Rust tests have no warnings system to capture. **[A]** for the absence | `warnings.catch_warnings()` around the whole run (`runner.py:247`). **[A]** |
| Debugger | `--pdb` (`debugging.py`) and the hooks `enter_pdb` and `leave_pdb`. **[A]** | An `Interceptor` of kind `Debugger` or `Tracer` disables timeouts and leak detection (`runner/AGENTS.md`). **[A]** | `debug()` runs a test without a result (`case.py:749`, `suite.py:86`). **[A]** |
| State across runs | `cacheprovider.py` (`--lf`, `--ff`), `stepwise.py`. **[A]** | `record/`: record, replay, rerun. **[A]** | None. **[A]** |
| Observability | `--debug` and `--traceconfig` route `config.trace` output (`terminal.py:294-300`). **[A]** | USDT probes for run, unit and stress events (`usdt.rs`, `runner/AGENTS.md`). **[A]** | None. **[A]** |

#### 4b. Three ways to handle Ctrl-C

The runners split most sharply on interrupt handling. Each approach follows from where tests run.

**Interrupt unwinds as an exception to the session** (pytest). Tests share the runner's process, so Python's own `KeyboardInterrupt` reaches the outermost frame:

```python
# src/_pytest/main.py:336-344, tag 9.1.1
except (KeyboardInterrupt, exit.Exception):
    excinfo = _pytest._code.ExceptionInfo.from_current()
    exitstatus: int | ExitCode = ExitCode.INTERRUPTED
    ...
    config.hook.pytest_keyboard_interrupt(excinfo=excinfo)
```

**Interrupt sets a flag the loop checks between tests** (unittest, opt-in with `-c`). The current test finishes; no new test starts:

```python
# Lib/unittest/signals.py:35-39, tag v3.15.0
if self.called:
    self.default_handler(signum, frame)
self.called = True
for result in _results.keys():
    result.stop()
```

**Interrupt is an event the dispatcher forwards to child processes** (nextest). Each test has its own process group, so the terminal's SIGINT reaches only nextest. nextest then decides what each child receives (`signal-handling.md`):

```
First signal  → ShutdownRequest::Once(event) → Send signal to children
Second signal → ShutdownRequest::Twice       → SIGKILL / TerminateJobObject
Third signal  → Panic (immediate exit)
```

(`nextest-runner/src/runner/AGENTS.md`, tag `cargo-nextest-0.9.148`.) **[A]** for all three.

---

### 5. Parts across the three runners

`✓` means the part exists in the tree at the tag. `—` means a grep or read found no such part. `~` marks a partial match, explained in the cell. Every cell is **[A]**.

| Part | pytest | nextest | unittest |
|---|---|---|---|
| Entry point and option parsing | ✓ `config/`, `helpconfig.py` | ✓ `cargo-nextest` crate | ✓ `main.py` |
| Configuration files | ✓ `findpaths.py` | ✓ `config/`, `user_config/` | — |
| Discovery | ✓ `main.py`, `python.py` | ✓ `list/` asks each binary | ✓ `loader.py` |
| Test model | ✓ `nodes.py` tree | ✓ `TestList`: binaries × tests | ✓ `TestSuite` of `TestCase` |
| Selection and filtering | ✓ `mark/`, `-k`, `-m` | ✓ `nextest-filtering`, `test_filter.rs` | ✓ `-k` patterns (`loader.py:229-230`) |
| Per-test run protocol | ✓ `runner.py` setup, call, teardown | ✓ executor unit state machine | ✓ `TestCase.run` |
| Result model | ✓ `reports.py` | ✓ `reporter/events.rs` | ✓ `result.py` |
| Human reporter | ✓ `terminal.py` | ✓ `reporter/displayer/` | ✓ `runner.py` |
| Interrupt handling | ✓ exception | ✓ event | ✓ flag, opt-in |
| Setup and teardown fixtures | ✓ injection with scopes | ~ setup scripts only, experimental | ✓ `setUp`, `setUpClass`, `setUpModule` |
| Machine reporter | ✓ JUnit XML | ✓ JUnit, libtest-json | — |
| Debugger integration | ✓ `--pdb` | ✓ interceptor | ~ `debug()` only |
| Subtests | ✓ `subtests.py` | — | ✓ `subTest` |
| Assertion support | ✓ rewriting on import | — left to the harness | ~ `assert*` methods with diffs |
| State across runs | ✓ `cacheprovider.py` | ✓ `record/` | — |
| Async tests | — refuses natively | — no in-process tests | ✓ `IsolatedAsyncioTestCase` |
| Mocking | ~ `monkeypatch` fixture | — | ✓ `unittest.mock`, a separate module |
| In-process plugin system | ✓ pluggy, 52 hooks | — | — |
| Dependency-injected fixtures | ✓ `fixtures.py` | — | — |
| Parallel scheduling | — | ✓ executor, `future_queue`, test groups | — |
| Process per test | — | ✓ five places, see 2d | — |
| Per-test timeout with kill | — dump, or exit the whole process | ✓ | — |
| Retries | — names an outside plugin | ✓ `RetryPolicy` | — |
| Partitioning across machines | — | ✓ `partition.rs` | — |
| Build archive and reuse | — | ✓ `reuse_build/` | — |
| Setup and wrapper scripts | — | ✓ experimental | — |
| Leak detection on child pipes | — | ✓ | — |
| A written harness contract | — | ✓ `custom-test-harnesses.md` | — |

**In all three:** entry point, discovery, test model, selection, per-test run protocol, result model, human reporter and interrupt handling. Setup and teardown fixtures appear in all three, but in nextest only as experimental setup scripts.

**In only one:**

- pytest: the in-process plugin system, dependency-injected fixtures, and assertion rewriting on import.
- nextest: parallel scheduling, process per test, timeout with kill, retries, partitioning, build reuse, setup and wrapper scripts, leak detection, and a written harness contract.
- unittest: native async test cases, and a full mocking module.

What I could not establish:

- Whether pytest-xdist or pytest-rerunfailures use the hooks named above. I did not read those projects. **[C]**
- Whether `pytest -p no:python` breaks anything beyond collection. The probe showed only that no tests ran. **[C]**

---

### What this means for purba's parts

**This section is my interpretation, not a finding.**

1. **Eight parts look necessary.** Every runner has an entry point, discovery, a test model, selection, a run protocol, a result model, a human reporter and interrupt handling. A runner without one of these lacks something every comparable runner has.
2. **The result model is the seam in all three.** unittest has the `TestResult` methods. pytest has `TestReport` and `pytest_runtest_logreport`. nextest sends `TestEventKind` to its reporter. If purba's reporters, cache and machine output all read one event stream, they stay outside the run loop. nextest's dispatcher already works this way.
3. **Process per test is a property, not a part.** nextest's own source spreads it over listing, command building, the executor, the platform layer and output capture. This supports #469's guess that parallel execution may be a property of a part. In nextest, parallelism lives inside the executor.
4. **Async is a property of the run protocol.** unittest puts it in a `TestCase` subclass. pytest leaves it to plugins at `pytest_pyfunc_call`. Neither has a separate async part.
5. **pytest's real core is the five essential plugins plus the library ring.** The user can remove everything else, including Python collection. A purba that aims at pytest compatibility needs those five behaviours fixed. The other 25 are choices, one at a time.
6. **Interrupt handling follows from where tests run.** In-process tests lead to pytest's exception model or unittest's flag model. Child-process tests lead to nextest's event model and its escalation ladder. #470 cannot settle interrupt handling before #469 settles where tests run.
7. **Error modelling earns its own row in #470.** nextest's runner-loop doc calls it the runner's primary job. pytest spreads it across `outcomes.py`, `ExitCode` and the `internalerror` hook.

Assisted-by: Claude:claude-opus-5-5
