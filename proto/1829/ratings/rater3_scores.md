RATER 3: cashews `test_add_prefix.py`, three versions

The original pytest version was the easiest to extend: both new tests passed on the first run and both checkers were clean. Its failure lines are long tracebacks, though. For seed 1 it printed 1,318 lines, and some "never awaited" warnings were filed under unrelated tests. PORT_M stays close to the original and runs the same checks. It costs two decorators, a required parameter the test never uses, and `Fixture[...]` annotations that need a checker-only alias. Its fixture errors carry no line number. PORT_R gave the best seed lines: each names the file:line, the fixture or test, and the fix. Writing tests in it was the hardest. My first transactional case was wired wrong and ran silently on the memory backend. Any test with two or more checks hits a runner bug, which forced me to fold the checks into one tuple. Both checkers report 35 or more errors on the unchanged file. All runs are under `/tmp/eval-cashews-a5/blind/rater3/_review/` (seed copies `O_s*`, `M_s*`, `R_s*`; `*_ease`; `*_min`; `*_fail`; `*_probe*`). Each run's output and exit code are in its `out.txt`.

## 1. Criteria 3, 1, 2, 4, 5, 6, 7

| Version | 3 Ease | 1 Read | 2 Clarity | 4 Tester cx | 5 Impl cx | 6 Min test | 7 Fidelity |
|---|---|---|---|---|---|---|---|
| ORIGINAL | 5 | 4 | 4 | 4 | 3 | 5 | reference |
| PORT_M | 3 | 3 | 4 | 2 | 2 | 3 | 5 |
| PORT_R | 2 | 2 | 3 | 1 | 2 | 4 | 4 |

## 2. Criterion 8, seeds 1 to 6

| Version | S1 | S2 | S3 | S4 | S5 | S6 |
|---|---|---|---|---|---|---|
| ORIGINAL | 4 | 4 | 3 | 3 | no fault | no fault |
| PORT_M | 3 | 4 | 4 | 3 | no fault | 4 |
| PORT_R | 5 | 5 | 5 | 5 | 4 | 5 |

## 3. Evidence

### ORIGINAL (pytest + pytest-asyncio, auto mode)

**Seeds:**
- **S1** (exit 1, 16 errors): `conftest.py:57: in cache  asyncio.run(target.clear())` and then `E RuntimeError: asyncio.run() cannot be called from a running event loop`. It names the right line and the cause, but takes 1,318 lines, mostly pytest-asyncio frames. The `coroutine 'Memory.clear' was never awaited` warnings are listed under `test_invalid_markups[<red>]`, a loguru test.
- **S2** (exit 1, 2 failed): `>  asyncio.get_event_loop().run_until_complete(...)`, `test_add_prefix.py:16`, `E RuntimeError: This event loop is already running`. It shows where, but not what to change.
- **S3** (exit 1, 2 failed): `E AssertionError: Expected 'get' to be called once. Called 0 times.` This is the symptom. The real cause is only in the warnings summary: `test_add_prefix.py:15: RuntimeWarning: coroutine 'CommandWrapper.get' was never awaited`.
- **S4** (exit 1, 16 errors): `test_add_prefix.py:11: E AttributeError: 'coroutine' object has no attribute 'add_middleware'`. It points at the consumer `_add_prefix`, not at the fixture to fix. The clue is the local `cache = <coroutine object _make_cache>`. The never-awaited warning is filed under `test_add_prefix_delete_match[memory]`, at pathlib.py:678.
- **S5**: no fault. `raw_backend` is already an async generator with try/finally (`conftest.py:35-45`).
- **S6** (exit 0): `test_target_not_pinged[memory] PASSED`. pytest-asyncio runs a sync test over the async chain, so there is no fault.

**Criteria:**
- **C3**: I added the set/get/`exists` test and an `incr` test (`O_ease`, 6 and 5 lines). Both passed on the first run (40 passed), with pyright and ty clean on `tests/cashews`.
- **C1**: 83 non-blank lines in two files, idiomatic pytest. Three things slow a reader: the autouse fixture at `test_add_prefix.py:9-11` hides the prefix setup, `name="raw_backend"` renames `_backend`, and `params=` pairs with `request.param`.
- **C2**: each test is one call and one `assert_called_once_with(key="prefix!key", …)`. A wrong key prints `Expected: get(key='prefix:key'…) Actual: get(key='prefix!key'…)`. Two weak spots: `value=ANY` hides the value, and the bare `assert` in my test failed as just `assert False`.
- **C4**: fixtures, `params`/`request.param`, a yield fixture, autouse, and asyncio auto mode.
- **C5**: pytest (39,933 Python lines) plus pytest-asyncio (1,172 lines). The tests need no workaround.

### PORT_M (oxitest, strict = "abort")

**Seeds:**
- **S1** (exit 1, 16 errors): `Error in fixture '_add_prefix': Error in fixture 'cache': asyncio.run() cannot be called from a running event loop`. It gives no file:line, and its generic `Hint: check the fixture function body…yield fixture…` is printed twice. There are also RuntimeWarnings from `oxitest/_bridge/_middleware.py:284`.
- **S2** (exit 1, "2 errors"): the trace shows `test_add_prefix.py:45 in test_add_prefix_get` and `RuntimeError: This event loop is already running`. The header names `asyncio/base_events.py:626`, not the test.
- **S3** (exit 1): `cannot arrange async fixture(s) on a sync test … Arranged at: test_add_prefix.py:41 … '_add_prefix' … defined at :36`, followed by `Three ways forward: 1. Make the test async`. Ways 2 and 3 (wider lifetime, a sync fixture) do not work here.
- **S4** (exit 4): `Error in fixture 'cache': sync fixture 'cache' cannot depend on async fixture 'target'`. This catches a different rule, because the port made `target` async. It names the right fixture but not the coroutine it returns, and gives no line.
- **S5**: no fault (`__fixtures__.py:39-44` already uses try/yield/finally).
- **S6** (exit 4): `async fixture 'target' cannot be used by sync test 'test_target_not_pinged' — make the test async def`. Clear fix, but no line.

**Criteria:**
- **C3**: my first try aborted the whole run: `bare-assert lines 110, 111, 112 … strict violations found — aborting (exit 3)`. After I added messages, 40 passed and the checkers were clean. The boilerplate is `@_backends`, `@oxi.arrange("_add_prefix")`, an unused `backend: str` parameter, and `Fixture[...]` annotations. Because the case parameter is named `backend`, I had to name my local `store`. Leaving out `backend: str` gives `TypeError: … unexpected keyword argument 'backend'`, located in `oxitest/_bridge/_runners.py:253`.
- **C1**: 124 non-blank lines. Each test has two decorators and a long signature (`test_add_prefix.py:41-43`). A TYPE_CHECKING alias block appears in both files (`:15-19`). The test bodies match the original.
- **C2**: a failure shows the file:line, the case (`backend = 'memory'`), the code line, the value, and the message. The mock diff is the same as pytest's. `@oxi.arrange` makes the prefix setup visible on each test.
- **C4**: `oxi.fixture(lifetime=)`, `__fixtures__.py`, `Fixture[T]` plus the alias, and `oxi.parametrize` with a frozen dataclass. Also `TestIdentity.param_id` to mimic fixture params (`__fixtures__.py:30`), `arrange("name")`, the sync/async dependency rules, and the assert-message rule.
- **C5**: oxitest is 18,667 Python lines plus a 14 MB native `.so`. The port works around four things. I confirmed the NOTES claim that `Fixture[T]` breaks the checkers: with a direct import, pyright gives 17 errors (`Cannot access attribute "get" for class "Fixture"`) and ty gives 18 (`invalid-type-form`).
- **C7**: all 8 tests on both backends, with the same calls, the same `assert_called_once_with`/`ANY`, and the same fixture bodies. The autouse fixture became a per-test arrange (same effect), and `backend_factory` was dropped (trivial).

### PORT_R (purba)

**Seeds:**
- **S1** (exit 4, 16 blocked): `cache raised RuntimeError: asyncio.run at test_add_prefix.py:57 opens a loop inside the loop of the case: await the coroutine instead`. It gives what, where and the fix.
- **S2** (exit 4): `loop.run_until_complete at test_add_prefix.py:70 runs a loop inside the loop of the case: await the coroutine instead`.
- **S3** (exit 4): `cache at …:55, the fixture of cache, is async, and test_add_prefix_get is not: make test_add_prefix_get async`.
- **S4** (exit 4): `cache at …:55, the fixture of cache, gave a coroutine: make cache async, and await the coroutine`.
- **S5** (exit 4): `raw_backend, the fixture of cache through cache → target, yields at …:30, and purba runs nothing after a yield: return the value, or make raw_backend a class of Samples and Fingerprints, with the rest in discard`. It is clear, but "through cache → target" garbles the path. My first wiring also drew `sets the parameters of raw_backend twice, at …:63 and …:64; … keep one use(raw_backend, …)`, which was also clear.
- **S6** (exit 4): `RawBackend.sample at …:29 gave a coroutine, and test_target_not_pinged is not async: make test_target_not_pinged async`.

**Criteria:**
- **C3**: on my first try the transactional case did not name `target`, so the cache ran on the memory backend. It failed with only `expected is True / reading False`, and nothing said the wiring was wrong. The fix needed `cache=use(cache, target=use(target, raw_backend=use(TransactionalRawBackend)), raw_backend=…)`. Next, any test with two or more checks, even checks on locals, gave `project error: RawBackend.discard raised RuntimeError: purba cannot await RawBackend.discard at the end of a replay … raised in in_task() at task.py:109`. That confirms NOTES (a). The only way through was one tuple check, `assert (got, prefixed, bare) == ("value", True, False)`. pyright then reported 43 errors and ty 23, against a baseline of 35 and 19.
- **C1**: 145 non-blank lines in one file. Each test is followed by two `case(...)` blocks of about 10 lines; the file has 70 `use(` calls. There is a stock class with `sample`/`discard`/`fingerprint` (`:23-42`), plus a subclass for the second param (`:46-47`).
- **C2**: the expectations are explicit literals (`:70`, `:87` checks `"value"`, not `ANY`). Failures print `expected […'prefix:key'…] / reading [call(key='prefix!key'…)]`, but no file:line for the check. The case wiring is hard to verify by eye. `_add_prefix` is a parameter the test never reads, used only for its side effect.
- **C4**: `use`/`case`, naming every input in every case, nested `use`, stocks (Samples, Fingerprints), "a stock's inputs cannot be set", the act/check split, one-comparison checks with literal expected values, the branch rule, the replay rule, and the async rules. FORM.md is 235 lines.
- **C5**: the runner is a compiled 7.5 MB `.so`; the public stub is 47 lines. FORM demands a forked process per case, a replay per check, branch watching and assert rewriting. The port works around three things (stock, subclass per param, single checks).
- **C7**: all 8 tests on both backends. A probe confirmed that the transactional cases do wrap a `TransactionBackend`. `call_args_list == [((), {...})]` is equivalent to `assert_called_once_with`, and `"value"` checks more than `ANY`. Cleanup is weaker: if `init` raises, `close` no longer runs. The stock also adds a fingerprint read that the original does not have.

## 4. Strengths and weaknesses

**ORIGINAL**
- Strong: new tests take no ceremony and pass on the first run; the checkers are clean; the mock diffs are clear.
- Weak: S3 and S4 report the symptom, not the cause, and the never-awaited warnings land under unrelated tests. Tracebacks are long (1,318 lines for S1).

**PORT_M**
- Strong: highest fidelity (same bodies and checks); compact failure blocks with file:line and the case; clean checkers.
- Weak: boilerplate on every test (`:41-43`) and the checker alias. Fixture errors have no line and repeat the hint (S1). S4 reports a different rule than the real fault.

**PORT_R**
- Strong: the best seed lines (every one names the line and the fix); checks state literal expected values.
- Weak: wiring that can be silently wrong; the async-discard bug with two or more checks; 35/19 checker errors on the unchanged file; 197 lines.

## 5. Minimum working test (`cache.get(key="key")` gives `None`)

| Version | File | Non-blank lines | Imports | Names a tester must know |
|---|---|---|---|---|
| ORIGINAL | `O_min/tests/cashews/test_min.py` | 2 | 0 | fixture `cache`, async def/await; 2 passed |
| PORT_M | `M_min/tests/cashews/test_min.py` | 5 | 1 (Cache) | `Cache().setup("mem://")`, a required assert message; passed, prints "leaked 1 task(s)" |
| PORT_R | `R_min/tests/cashews/test_min.py` | 5 | 1 (Cache) | `Cache().setup("mem://")`; 1 passed |

Other routes:
- **PORT_M with the fixture**: an unannotated parameter is refused (`UnannotatedFixtureParamError`). With `Fixture[Cache]` it fails with `raw_backend needs the case id … got None`. Inside the cashews file it works in 3 lines (`@_backends`, `backend: str`, `Fixture[Cache]`).
- **PORT_R with the fixture**: works only inside the same file, in 2 lines (`cache: Cache = use(cache)`). From another file, `from test_add_prefix import cache` fails with `ModuleNotFoundError`.

## 6. Bugs and rough edges (not scored)

**purba**
- The async `discard` breaks on replays when a test has two or more checks. The same case prints both `passed` and `project error`.
- The error names the internal `task.py:109`.
- It writes `.purba/failed.q` into the run folder.
- It prints no seed, no slowest case and no `✓`, though FORM promises them.
- `--help` gives `invocation error: --help names no test`.
- The import of a sibling test module that FORM describes fails.
- The stub has no async types, which causes all 35 pyright errors.

**oxitest**
- The fixture hint is duplicated.
- RuntimeWarnings point at `_bridge` internals.
- Leaving out the case parameter gives a TypeError located inside oxitest.
- An unused `backend` parameter is required on every test.

**pytest-asyncio**
- A deprecation warning about `asyncio_default_fixture_loop_scope` appears on every run.
- The never-awaited warnings are attributed to the wrong test.

Not checked: I did not verify the M NOTES claim that the backend closes 16 times. I did not read the purba or oxitest native code, so criterion 5 for both rests on their API, FORM.md and the workarounds.
