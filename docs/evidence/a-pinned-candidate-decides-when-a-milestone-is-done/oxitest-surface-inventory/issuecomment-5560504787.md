# Inventory of oxitest's feature surface — Part 1 of 3

**Method, the evidence corpora, the `__all__` surface, and the CLI surface.**

Tree measured: `/home/snregales/Projects/kalonji-tools/oxitest` at `df7443ff1f0a2ece7c2bcfd7929c47dff3762401` (2026-08-19).
Command: `git log -1 --format='%H %ci %s'`

## Index

| Part | Content |
|---|---|
| **Part 1** (this comment) | Method · evidence corpora · the `__all__` surface · the CLI surface |
| **Part 2** | The subsystems — `inspect`, `doctest`, `query`, `parallel`, async backends, JUnit, timing cache, `strict.rs`, the assert rewriter |
| **Part 3** | The config surface · the red-team log · what I could not answer |

## Read this first — the one number that shapes everything

There is exactly **one** third-party suite that runs on oxitest: the **loguru** fork. It exercises **6** module attributes and **6** imported names out of the 45 public entries. It runs **one** CLI command line. The **click** fork was never migrated: the only oxitest commit there changes 3 files, and **no** Python file in it imports oxitest.

So the surface divides into three groups. A large group has third-party use. A larger group has documentation and self-tests but no third-party use. A small group has neither.

## Method

Every number below comes from a command. The command is printed next to the number.

### Evidence sources

| Mark | Source | Extent | Command |
|---|---|---|---|
| `L` | loguru fork — a real migration | 49 of 153 Python files under `loguru/tests/` import oxitest | `grep -rlE '^(import oxitest\|from oxitest)' loguru/tests --include='*.py' \| wc -l` |
| `C` | click fork — **not** a migration | 3 files changed; 0 Python files import oxitest | `cd click && git show --stat --format='' 328622d \| grep -c '\|'` and `grep -rlE '^(import oxitest\|from oxitest)' click --include='*.py' \| grep -v '.venv' \| wc -l` |
| `D` | user documentation | 50 Markdown files under `docs/user/` | `find docs/user -name '*.md' \| wc -l` |
| `T` | oxitest's own Python suite |  593 `.py` files plus 86 `.toml`, 679 total, under `python/tests/` | `find python/tests \( -name '*.py' -o -name '*.toml' \) -not -path '*__pycache__*' \| wc -l` |
| `I` | issue history | 1317 issues, all states | `gh issue list --repo kalonji-tools/oxitest --state all --limit 2300 --json number,title,body,labels,state` |

### Mark meanings

| Mark | Meaning |
|---|---|
| ✓ | A third party used the item. The loguru fork imports or calls it. |
| ⚠ | Documented and self-tested, but **no third party used it**. |
| ✗ | **No evidence of use found in any source.** |

### A contamination the red team caught

The first evidence run reported click hits for `Fixture`, `TempDir` and 20 other names. Those hits were false. The scan had walked into `click/.venv/lib/python3.14/site-packages/oxitest/`, which is oxitest's own installed wheel. The scan now excludes `.venv`, `site-packages`, `.git`, `node_modules` and `__pycache__`. After the exclusion, click reports **0** for all 45 entries except `parametrize`, whose 3 hits are prose in `click/EVAL_NOTES.md`.

**Lesson for the successor: an installed copy of the product inside a corpus is indistinguishable from use of the product by the corpus, unless the scan excludes it.**

## The `__all__` surface

### The count is 45, not 44

```
$ python -c "import ast; ... print(len(names))"
45
```

The ticket says 44. The measured value is **45**. I did not find a commit that changed the count near the freeze; the number 44 appears to be a carried figure.

Two more names are re-exported from `__init__.py` but are **not** in `__all__`: `ApproxBase` and `run`. A second public module, `oxitest.plugin`, declares its own `__all__` of **8** names, of which `TestResult` is also in the top-level `__all__`.

**Total distinct public Python names: 45 + 8 − 1 = 52.**

### The table

Line costs are the defining Python module, from `wc -l python/oxitest/_bridge/*.py`.
`L hits` is `grep -rhoE 'oxitest\.<name>' loguru/tests | wc -l`, plus the import count for imported names.

| # | Entry | What it does | Defining module (lines) | L | D | T | I | Mark |
|---|---|---|---|---|---|---|---|---|
| 1 | `parametrize` | Named test cases; frozen-dataclass mode or dict mode | `parametrize.py` (633) | **274** | 6 f | 61 f | 26 b | ✓ |
| 2 | `Fixture[T]` | Injection annotation for test and fixture parameters | `_fixture_type.py` (261) | **249+52 uses, 30 imports** | 5 f | 131 f | 11 b | ✓ |
| 3 | `raises` | Context manager asserting a block raises | `_raises.py` (98) | **116** | 5 f | 55 f | 22 b | ✓ |
| 4 | `partial` | Partial case for parametrize composition | `parametrize.py` (633) | **89** | 2 f | 5 f | 4 b | ✓ |
| 5 | `mark` | Decorator namespace — `mark.skip`, `mark.xfail`, `mark.timeout`, custom | `_mark_api.py` (227) | **71**, all `mark.skip` | 9 f | 44 f | 38 b | ✓ |
| 6 | `TempDir` | Injected unique temp directory, deleted after the test | `_builtins/_tempdir.py` (214) | **19 imports** | 10 f | 145 f | 30 b | ✓ |
| 7 | `StdCapture` | Capture `sys.stdout` / `sys.stderr` | `_builtins/_capture.py` (323) | **20 imports** | 4 f | 8 f | 19 b | ✓ |
| 8 | `skip` | Imperative skip | `_mark_api.py` (227) | **6** | 5 f | 8 f | 22 b | ✓ |
| 9 | `warns` | Context manager asserting a warning | `_warns.py` (54) | **3** | 3 f | 5 f | 9 b | ✓ |
| 10 | `Fixtures` | The `fx:` injection annotation and namespace accessor | `_fixtures.py` (208) | **1 import**, 7 `fx.fixture` uses | 8 f | 74 f | 27 b | ✓ |
| 11 | `LogCapture` | Capture `logging` records | `_builtins/_logcapture.py` (227) | **1 import** | 4 f | 2 f | 19 b | ✓ |
| 12 | `Yields[T]` | Return type for yield fixtures | `_fixture_type.py` (261) | **1 import** | 1 f | 16 f | 3 b | ✓ |
| 13 | `fixture` | The fixture decorator; `lifetime` is required | `_fixture_decorator.py` (121) | 0 direct; reached as `fx.fixture` | 13 f | 156 f | 47 b | ✓ (indirect) |
| 14 | `Patcher` | Temporary overrides — `setattr`, `setenv`, `delenv`, `chdir` | `_builtins/_patch.py` (184) | **0** — named once in a conftest comment | 5 f | 12 f | 20 b | ⚠ |
| 15 | `arrange` | The arrangement decorator | `_arrange_api.py` (136) | **0** | 7 f | 33 f | 12 b | ⚠ |
| 16 | `TestContext` | The running test's identity and imperative cleanup | `_builtins/*` | **0** | 6 f | 21 f | 23 b | ⚠ |
| 17 | `current_test` | `oxi.current_test()` → the running `TestContext` | `_builtins/*` | **0** | 4 f | 4 f | 4 b | ⚠ |
| 18 | `TestIdentity` | The identity of the test a `function` fixture is built for | `_test_identity.py` | **0** | 1 f | 6 f | 4 b | ⚠ |
| 19 | `TempDirFactory` | Session-scoped factory; `mktemp("label")` → `TempDir` | `_builtins/_tempdir.py` (214) | **0** | 4 f | 9 f | 11 b | ⚠ |
| 20 | `FdCapture` | Capture at file-descriptor level, for C extensions | `_builtins/_capture.py` (323) | **0** | 3 f | 2 f | 14 b | ⚠ |
| 21 | `WarnCapture` | Capture `warnings.warn()` calls | `_builtins/_capture.py` (323) | **0** | 4 f | 2 f | 15 b | ⚠ |
| 22 | `CaptureResult` | `out` / `err` strings from `readouterr()` | `_builtins/_capture.py` (323) | **0** | 0 f | 0 f | 4 b | ⚠ |
| 23 | `FdCaptureResult` | `CaptureResult` plus undecoded `out_bytes` / `err_bytes` | `_builtins/_capture.py` (323) | **0** | 1 f | 0 f | 1 b | ⚠ |
| 24 | `approx` | Approximate float comparison; scalars, sequences, mappings | `_approx.py` (193) | **0** | 1 f | 2 f | 5 b | ⚠ |
| 25 | `importorskip` | Skip the test if a module is absent | `_importorskip.py` (45) | **0** | 2 f | 3 f | 7 b | ⚠ |
| 26 | `injectable` | Mark a type as injectable without `Fixture[T]` | `_fixture_type.py` (261) | **0** | 1 f | 2 f | 2 b | ⚠ |
| 27 | `FixtureRef` | A reference to a fixture | `_fixture_type.py` (261) | **0** | 1 f | 13 f | 5 b | ⚠ |
| 28 | `fixtures` | The `_FixturesProxy` module-level singleton | `_read_fixtures.py` (59) | **0** | 1 f | 3 f | 8 b | ⚠ |
| 29 | `Plugin` | The plugin protocol | `plugin.py` (422) | **0** | 5 f | 22 f | 19 b | ⚠ |
| 30 | `CoverageProvider` | Plugin protocol for a coverage backend | `plugin.py` (422) | **0** | 4 f | 2 f | 7 b | ⚠ |
| 31 | `CollectedItem` | An item a plugin's `collect()` returns | `result.py` (545) | **0** | 1 f | 6 f | 17 b | ⚠ |
| 32 | `TestResult` | The result a plugin reports | `result.py` (545) | **0** | 1 f | 5 f | 24 b | ⚠ |
| 33 | `AsyncBackend` | Plugin protocol for an async backend | `_async_backend.py` (265) | **0** | 4 f | 1 f | 19 b | ⚠ |
| 34 | `AsyncSession` | The session an `AsyncBackend` opens | `_async_backend.py` (265) | **0** | 2 f | 3 f | 6 b | ⚠ |
| 35 | `DebuggerBackend` | Plugin protocol for a debugger | `_debugger.py` (101) | **0** | 2 f | 2 f | 10 b | ⚠ |
| 36 | `Cli` | Plugin config source — the CLI | `_plugin_config.py` (265) | **0** | 2 f | 5 f | 5 b | ⚠ |
| 37 | `Conf` | Plugin config source — `pyproject.toml` | `_plugin_config.py` (265) | **0** | 2 f | 4 f | 4 b | ⚠ |
| 38 | `Both` | Plugin config source — CLI and file | `_plugin_config.py` (265) | **0** | 2 f | 4 f | 4 b | ⚠ |
| 39 | `CliExtension` | A plugin's CLI flag declaration | `_plugin_config.py` (265) | **0** | 2 f | 5 f | 6 b | ⚠ |
| 40 | `CovReportFormat` | The `--cov-report` value enum | `_coverage.py` (142) | **0** | 1 f | 1 f | 6 b | ⚠ |
| 41 | `ExitCode` | The process exit-code enum | `_exit_code.py` (44) | **0** | 1 f | 11 f (unqualified) | 16 b | ⚠ |
| 42 | `ArrangeError` | Raised on an invalid arrangement | `_errors.py` (721) | **0** | 1 f | 2 f (unqualified) | 4 b | ⚠ |
| 43 | `BoundaryError` | Raised on a fixture-boundary violation | `_errors.py` (721) | **0** | 5 f | 9 f | 9 b | ⚠ |
| 44 | `SharedFixtureMutationError` | Raised when a shared fixture value is mutated | `_errors.py` (721) | **0** | 3 f | 4 f | 10 b | ⚠ |
| 45 | `TestContextUnavailableError` | Raised when `current_test()` is called outside a test | `_errors.py` (721) | **0** | 2 f | 3 f | 1 b | ⚠ |

`f` = files containing a match. `b` = issue bodies containing a match.

### The shape

| Group | Count | Command |
|---|---|---|
| Used by the loguru fork (directly or as `fx.fixture`) | **13** | rows marked ✓ |
| Documented and self-tested, but no third-party use | **32** | rows marked ⚠ |
| No evidence anywhere | **0** | — |

**No `__all__` entry is a total orphan.** Every one of the 45 appears in the user documentation, in `python/tests/`, or in an issue body. The split is not "used / dead". It is **"used by an outsider / used only by us"**, and it falls **13 to 32**.

Two entries are the weakest: `CaptureResult` has **0** matches in the user documentation and **0** in `python/tests/` under a qualified pattern; `FdCaptureResult` has **1** and **0**. Both are return types, so they are exercised through `readouterr()` rather than by name. Neither is an orphan, but neither is named by anybody.

### A removed entry that broke the corpus

`Helpers` and the `helpers` proxy were public and are now gone. The loguru fork used them. The evidence is verbatim in the corpus's own log:

> `loguru/EVAL_NOTES.md:368`: `oxitest 4.0.0` no longer exports `Helpers` or the `helpers` proxy.

and in the product's own troubleshooting page:

> `docs/user/how-to/troubleshooting.md:235`: `AttributeError: module 'oxitest' has no attribute 'Helpers'`

This is the only recorded instance of the public API breaking the only real third-party user.

## The CLI surface

### Subcommands

There are **7**. `Run` is the default when no subcommand is given. Two are hidden with `#[command(hide = true)]`.

Source: `src/config/cli/mod.rs`, `pub enum Command`.

| Subcommand | What it does | Hidden | L | D | T | I | Mark |
|---|---|---|---|---|---|---|---|
| `run` | Run tests. The implicit default. | no | ✓ (`oxitest -v --serial --cov --cov-report none`) | 3 f | 4 f | 29 b | ✓ |
| `query` | Query tests, fixtures, marks or plugins | no | 0 | 4 f, 19 hits | 5 f | 18 b | ⚠ |
| `inspect` | Interactive TUI for suite introspection | no | 0 | 3 f, 23 hits | 1 f | 30 b | ⚠ |
| `debug` | Interactive debugger session | no | 0 | 4 f, 15 hits | 1 f | 2 b | ⚠ |
| `env` | Print version, Python, rustc, OS | no | 0 | 3 f | 1 f | 3 b | ⚠ |
| `fixtures` | List fixtures. **Marked deprecated in its own help text** — "use `oxitest query fixtures`" | **yes** | 0 | 2 f | 1 f | 2 b | ⚠ |
| `completions` | Generate shell completions | **yes** | 0 | **0 f** | 1 f | 1 b | ⚠ |

`completions` has **zero** matches in `docs/user/`. It is the only subcommand with no user documentation. That is consistent with `#[command(hide = true)]`.

### Flags

There are **39** distinct flag spellings. 38 come from the parser extraction; `--ff` is the 39th and my extractor missed it, because its attribute contains a `]` inside `conflicts_with_all = ["failed", "lf"]`. I verified it verbatim:

```
src/config/cli/shared.rs:34:    #[arg(long, conflicts_with_all = ["failed", "lf"], help_heading = "Filtering")]
src/config/cli/shared.rs:35-    pub ff: bool,
```

`src/config/cli/` is **1711** lines raw (`wc -l src/config/cli/*.rs`), of which **820** are production and **891** are inline `#[cfg(test)]` — more than half is test code.

| Group | Flag | What it does | L | D | T | I | Mark |
|---|---|---|---|---|---|---|---|
| Global | `--no-use-gitignore` | Disable `.gitignore`-aware file filtering | 0 | **0** | 1 f | **0** | ✗ |
| Filtering | `-E EXPR` | The query-expression filter | 0 | yes | yes | yes | ⚠ |
| Filtering | `--affected[=REF]` | Run only tests affected by a git ref | 0 | 4 f, 14 hits | 3 f | 9 b | ⚠ |
| Filtering | `--failed MODE` | Run last-failed / failed-first | 0 | 7 f, 27 hits | 3 f | 10 b | ⚠ |
| Filtering | `--lf` | Alias for `--failed only` | 0 | 1 f | 2 f | 0 b | ⚠ |
| Filtering | `--ff` | Alias for `--failed first` | 0 | 1 f (doc table) | 1 f | 0 b | ⚠ |
| Execution | `-x` | Exit after the first failure | 0 | yes | yes | yes | ⚠ |
| Execution | `--maxfail NUM` | Exit after N failures | 0 | 2 f | 3 f | 6 b | ⚠ |
| Execution | `--serial` | Single process, no workers | **✓ tox.ini** | 2 f | 7 f | 12 b | ✓ |
| Execution | `-n N` / `--workers N` | Worker process count; `auto` or an integer | 0 | 3 f | 2 f | 10 b | ⚠ |
| Execution | `--schedule` | Group scheduling strategy for parallel runs | 0 | 2 f | 1 f | 4 b | ⚠ |
| Execution | `--timeout SECS` | Per-test timeout | 0 | 2 f | 3 f | 5 b | ⚠ |
| Execution | `--retries N` | Retry failed tests N times | 0 | 1 f | 1 f | 4 b | ⚠ |
| Execution | `--strict[=MODE]` | Enforce conventions; bare form is `abort` | 0 (`strict` is set in `pyproject.toml`, not on the CLI) | 5 f, 11 hits | 3 f | 12 b | ⚠ |
| Execution | `--doctest-modules` | Collect doctests from public modules | 0 | 1 f | 1 f | 2 b | ⚠ |
| Output | `-q` / `--quiet` | Minimal output | 0 | 0 f | 0 f | 4 b | ⚠ |
| Output | `-v` / `-vv` / `--verbose[=LEVEL]` | Verbosity | **✓ `-v` in tox.ini** | 2 f | 0 f | 0 b | ✓ |
| Output | `--tb STYLE` | Traceback style — `detail`, `line`, `no` | 0 | 4 f, 17 hits | 2 f | 11 b | ⚠ |
| Output | `--show-locals` | Show locals in diagnostic frames | 0 (set as `show_locals = true` in `pyproject.toml`) | 1 f | 2 f | 2 b | ⚠ |
| Output | `--show-internals` | Show oxitest internal frames | 0 | 2 f | 2 f | 2 b | ⚠ |
| Output | `--tips` | Expand the assertion-without-message tip list | 0 | 1 f | **0 f** | **0 b** | ⚠ |
| Output | `--warnings` | Expand the captured-warnings list | 0 | **0 f** | 7 f | 5 b | ⚠ |
| Output | `--color MODE` | `auto`, `always`, `never` | 0 | **0 f** | 4 f | 9 b | ⚠ |
| Output | `--durations N` | Show the N slowest tests | 0 | 1 f | 1 f | 2 b | ⚠ |
| Output | `--collection-profile` | Collection timing breakdown | 0 | 1 f | 1 f | 1 b | ⚠ |
| Output | `--keep-tmp[=MODE]` | Preserve `TempDir` contents | 0 | 1 f | 5 f | 1 b | ⚠ |
| Reports | `--json PATH` | Write CTRF JSON | 0 (named in a `pyproject.toml` comment, not run) | 1 f | 4 f | 11 b | ⚠ |
| Reports | `--junit-xml PATH` | Write JUnit XML | 0 | 1 f | 1 f | 4 b | ⚠ |
| Reports | `--cov` | Coverage via coverage.py | **✓ tox.ini** | 1 f | 1 f | 1 b | ✓ |
| Reports | `--cov-report FORMAT` | `term`, `html`, `xml`, `json`, `none` | **✓ tox.ini (`none`)** | 1 f | 1 f | 2 b | ✓ |
| `debug` only | `--always` | Break on every test, not only on failure | 0 | 1 f | 1 f | **0 b** | ⚠ |
| `query` only | `--fzf` | Interactive fuzzy finder | 0 | 1 f | **0 f** | 0 b | ⚠ |
| `query` only | `--detail ID` | Show details for one item | 0 | **0 f** | 1 f | 2 b | ⚠ |
| `query` only | `--jsonl` | JSON-lines output | 0 | **0 f** | **0 f** | 0 b | ⚠ |
| `query` only | `--count` | Print the count only | 0 | **0 f** | **0 f** | 2 b | ⚠ |
| `query` only | `--tree` | Tree output | 0 | 1 f | **0 f** | 2 b | ⚠ |

### The one flag with no evidence at all

**`--no-use-gitignore` is the only CLI item that scores zero in every source.** It has 0 matches in `docs/user/`, 0 in `README.md`, `CLAUDE.md` and `CONTEXT.md`, 0 in the corpora, and 0 in 1317 issue titles and bodies. Its single match is one file in `python/tests/`.

Red-team: I attacked this from four angles — the user docs, the repository root Markdown, the issue corpus, and the `justfile`. It **SURVIVED** all four.

### Flags absent from the CLI reference page

`docs/user/reference/cli.md` is 488 lines. Two flags in the parser are absent from it:

```
$ comm -23 flags_src.txt flags_doc.txt
--doctest-modules
--no-use-gitignore
```

Red-team of "`--doctest-modules` is undocumented": **REJECTED.** It is documented, in two other pages.

```
docs/user/how-to/use-doctests.md:8:Doctests are off by default. Enable them with the `--doctest-modules` flag:
docs/user/reference/configuration.md:87: ... CLI `--doctest-modules` maps to `scope = "public"`.
```

Re-scoped claim, now standing: **`--doctest-modules` is absent from the CLI reference page but present in the how-to and the configuration reference. `--no-use-gitignore` is absent from every user document.**

### The whole third-party CLI usage, verbatim

`loguru/tox.ini`:

```
[testenv:tests]
description = Run the tests and generate code coverage.
commands =
    coverage erase
    oxitest -v --serial --cov --cov-report none
    coverage report -m
    coverage xml
```

That is the complete record of a third party invoking oxitest. **One command line. Four flags. The implicit `run` subcommand.** The other 35 flags and 6 subcommands have no third-party invocation.

---

*Part 2 follows: the subsystems.*
