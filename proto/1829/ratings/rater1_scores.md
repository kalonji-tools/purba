I scored all three versions on the cashews file. I ran all six seeds in each version, added the two criterion-3 tests, and wrote and ran a minimum test in each. Scratch copies and outputs are in `/tmp/eval-cashews-a5/blind/rater1/_review/` (`out_s<N>_<ORIG|M|T>.txt`, `min_*.py`, `c3_*`, `probe_*`).

Here is the short version. The original is the shortest and simplest to extend, and its type checkers are clean. Its error output is long, and two seeds point at the wrong line.
- **PORT_M** keeps every original check unchanged, and its checkers are clean only because a checker-only alias stands in for `Fixture[T]`. It needs an unused `backend` parameter and two decorators on every test, and some errors are misleading.
- **PORT_T** gives the best lines on every seed: one line each, with the file:line and the fix. Writing in it is the hardest part. An async stock `discard` breaks any test with two or more checks, overriding the backend in one input mixes two backends, and the checkers report 35 pyright and 19 ty errors on the unchanged port.

**1. Criteria 3, 1, 2, 4, 5, 6, 7**

| | C3 Ease | C1 Read | C2 Clarity | C4 Tester | C5 Impl | C6 MWT | C7 Fidelity |
|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 4 | 4 | 4 | 4 | 3 | 5 | reference |
| PORT_M | 3 | 3 | 4 | 2 | 2 | 3 | 5 |
| PORT_T | 2 | 2 | 3 | 2 | 2 | 4 | 4 |

**2. Criterion 8, per seed**

| | S1 | S2 | S3 | S4 | S5 | S6 |
|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 4 | 4 | 3 | 3 | no fault | no fault |
| PORT_M | 3 | 4 | 4 | 3 | no fault | 4 |
| PORT_T | 5 | 5 | 5 | 5 | 4 | 5 |

**3. Evidence**

*ORIGINAL_pytest, seeds*
- S1: `conftest.py:57: in cache` … `RuntimeError: asyncio.run() cannot be called from a running event loop`, 16 errors, exit 1. It names the fixture and the line. But it prints 1,287 lines for one fault.
- S2: `test_add_prefix.py:16` … `RuntimeError: This event loop is already running`, 2 failed, exit 1. Clear. The "never awaited" warning is credited to `test_add_prefix_delete_match[transactional]`, the wrong test.
- S3: `AssertionError: Expected 'get' to be called once. Called 0 times.`, exit 1. The cause is only in the warnings summary: `test_add_prefix.py:15: RuntimeWarning: coroutine 'CommandWrapper.get' was never awaited`.
- S4: `AttributeError: 'coroutine' object has no attribute 'add_middleware'` at `test_add_prefix.py:11`, 16 errors, exit 1. That line is in the autouse fixture, not the culprit. The local `cache = <coroutine object _make_cache>` is the only hint.
- S5: `raw_backend` is already an async generator with `try`/`finally` (conftest.py:35-45). No fault. The unchanged run gives 16 passed, exit 0.
- S6: `test_target_not_pinged[memory] PASSED`, 18 passed, exit 0. pytest-asyncio runs the async fixture under a sync test. No fault.

*ORIGINAL_pytest, criteria*
- C3: both new tests passed on the first run (20 passed). Pyright and ty report 0 errors in the cashews files (all 9 errors are in loguru).
- C1: 36 + 47 non-blank lines. Each test is 2-3 lines. The params and the autouse setup are hidden in the conftest.
- C2: the failure output is `Expected: get(key='prefix!key', default=None)` / `Actual: get(key='pfx!key', …)`.
- C4: a tester must learn `pytest.fixture` (`name=`, `params=`, `autouse`), `request.param`, yield teardown, and `asyncio_mode = auto`.
- C5: `_pytest` is 39,933 lines and `pytest_asyncio` is 1,172 lines. The original needs no workarounds.

*PORT_M, seeds*
- S1: `Error in fixture '_add_prefix': Error in fixture 'cache': asyncio.run() cannot be called from a running event loop`, exit 1. There is no line number, and the generic "Hint: check the fixture function body…" is printed twice. It also shows internal warnings (`_middleware.py:284: coroutine 'Memory.clear' was never awaited`).
- S2: `test_add_prefix.py:45 in test_add_prefix_get` … `RuntimeError: This event loop is already running`, 2 errors, exit 1. Good.
- S3: `cannot arrange async fixture(s) on a sync test … Arranged at: test_add_prefix.py:41 … 1. Make the test async`, exit 1. Useful. But its option 2, "Widen the fixture lifetime", cannot work here, and the internal warning `FixtureInstantiator._build_async was never awaited` adds noise.
- S4: `sync fixture 'cache' cannot depend on async fixture 'target'`, 16 errors, exit 4. It names the right fixture but not the coroutine it returned, and gives no line. Pyright did catch it: `__fixtures__.py:65 CoroutineType … not assignable to return type "Cache"`.
- S5: `raw_backend` is already an async generator with `try`/`finally` (`__fixtures__.py:27-44`). No fault. The unchanged run gives 36 passed, exit 0.
- S6: `async fixture 'target' cannot be used by sync test 'test_target_not_pinged' — make the test async def`, exit 4. The test is refused because the port made `target` async. The nearest variant, with `@_backends` and `backend: str`, gives the same message on both items.

*PORT_M, criteria*
- C3: it took 3 runs to add the tests.
  - Run 1: `bare-assert lines 109, 110, 111` (strict mode refuses asserts without a message).
  - Run 2: I had not imported `Backend`, which the annotation uses. oxitest printed `UnannotatedFixtureParamError: parameter 'cache' … is not injected. To request a fixture, annotate it`, although `cache` was annotated.
  - Run 3: 20 passed. Pyright and ty report 0 errors.
- I checked the checker workaround: with plain `from oxitest import Fixture`, pyright reports 22 errors and ty 21.
- C1: 73 + 51 non-blank lines. Every test carries `@_backends` and `@oxi.arrange("_add_prefix")`, plus an unused `backend: str` parameter.
- C2: the failure output keeps Expected/Actual and adds `backend = 'memory'`. I removed the `backend` parameter to test the port's notes: the result was `TypeError … unexpected keyword argument 'backend'`, with the error located inside oxitest (`_runners.py:253`).
- C4: a tester must learn `lifetime=`, `Fixture[T]` plus the alias, `__fixtures__.py`, `parametrize` with a frozen dataclass, `TestIdentity.param_id`, `arrange`, and the sync/async rules. I confirmed that an async autouse fixture is refused: `UsageError … async fixture declared autouse=True with lifetime="function"`.
- C5: the package holds 18,657 lines of Python plus a 14 MB native module. The port works around 5 things (port notes, Differences 1-5).
- C7: 16 items, the same ids, and the same `assert_called_once_with` checks, including `ANY`. My probe `test_kind` confirmed the transactional cases wrap a `TransactionBackend`.

*PORT_T, seeds*
- S1: `cache raised RuntimeError: asyncio.run at test_add_prefix.py:57 opens a loop inside the loop of the case: await the coroutine instead`, exit 4. It gives the fixture, the line, and the fix. The count line says "16 blocked", an odd word for this.
- S2: `loop.run_until_complete at test_add_prefix.py:70 runs a loop inside the loop of the case: await the coroutine instead`, exit 4.
- S3: `cache at …:55, the fixture of cache, is async, and test_add_prefix_get is not: make test_add_prefix_get async`, exit 4.
- S4: `cache at …:63, the fixture of cache, gave a coroutine: make cache async, and await the coroutine`, exit 4.
- S5: `raw_backend … yields at …:30, and purba runs nothing after a yield: return the value, or make raw_backend a class of Samples and Fingerprints`, exit 4.
  - I wrote the transactional cases the natural way, setting `param` in both `cache=` and `target=`. Then half the cases show a different refusal instead: `sets the parameters of raw_backend twice, at :63 and :64`.
  - With `param` set once (copy `s5b_T`), all 16 cases show the yield message.
- S6: `RawBackend.sample at …:29 gave a coroutine, and test_target_not_pinged is not async: make test_target_not_pinged async`, exit 4.

*PORT_T, criteria*
- C3: it took 4 runs to add the tests.
  - With three checks, each case printed `passed` and then `project error: RawBackend.discard raised RuntimeError: purba cannot await RawBackend.discard at the end of a replay`, exit 4.
  - My transactional case set the backend in `raw_backend=` only. `cache` stayed on a memory backend, and the case failed with `reading False`. It needed a nested `use(cache, target=use(target, raw_backend=…), raw_backend=…)`.
  - I had to fold the checks into one: `assert (value, has_prefixed, has_bare) == ("value", True, False)`. The incr test hit the same project error.
  - The checkers report 35 pyright and 19 ty errors on the unchanged file, and +8 and +4 for my two tests. All of them come from the stub, which models no async code.
- C1: 145 non-blank lines in one file, with 16 `case(` blocks and 17 mentions of `TransactionalRawBackend`.
- C2: the cases make the wiring visible. But the failure output compares `expected [((), {'key': 'prefix!key', …})]` with `reading [call(key='pfx!key', …)]` (two different notations), and gives no line number.
- C4: a tester must learn `use`, `case`, nested `use`, shared values per case, stocks with 3 methods, a subclass to set a param, and the check rules (no `ANY`, `call_args_list` shape).
- C5: a 7.5 MB native module and a 46-line stub. The rules sheet describes per-case fork, check rewriting, branch tracing, and stock fingerprints. I cannot read the runner code.
- C7: the same calls on 16 cases, and my probe confirmed the transactional wiring. What changed:
  - `value=ANY` became `"value"` (stricter), and `pairs` is now checked as `{"prefix!key": "value"}` instead of `{"prefix!key": ANY}`.
  - `call_args_list == [...]` checks the same thing as `assert_called_once_with`.
  - Teardown changed: `close` no longer runs if `init` raises (the port's own note).

**4. Strong and weak points**

*ORIGINAL_pytest*
- Strong: adding tests worked on the first try, and the checkers report 0 errors in the cashews files.
- Strong: the smallest test is 2 lines and runs on both backends.
- Weak: the setup is hidden (autouse, conftest params).
- Weak: S4 blames `test_add_prefix.py:11`, and S1 prints 1,287 lines for one fault.

*PORT_M*
- Strong: test bodies and checks are identical to the original, and the checkers are clean (with the alias).
- Strong: S2 and S3 give a file:line and a fix.
- Weak: every test needs the unused `backend` parameter and two decorators.
- Weak: misleading errors: "not injected" for a missing import, and a `TypeError` located inside oxitest.
- Weak: S1 and S4 give no line, and the async-without-await probe failed with "Called 0 times" without mentioning the coroutine.

*PORT_T*
- Strong: every seed gives one line with the file:line and the fix. It also caught the missing `await` after S3: `[unexpected-warning] line 69 … never awaited`.
- Weak: the async-`discard` bug forces one check per test.
- Weak: overriding the backend in one input silently mixes two backends.
- Weak: 35 pyright and 19 ty errors that are noise, and the file is 4 times the original's test-file length (145 lines against 36).

**5. Minimum working test** (`cache.get(key="key")` is `None`)

| Version | Non-blank lines | Imports | Names a tester must know | Runs |
|---|---|---|---|---|
| ORIGINAL_pytest (`min_ORIG.py`) | 2 | 0 | `async def`, the `cache` fixture | 2 items |
| PORT_M (`min_M_infile.py`) | 3 | 0 new | `@_backends`, `backend: str`, `Fixture[Cache]`, assert message | 2 items |
| PORT_M standalone | 5 | 1 | `Cache`, `setup`, assert message | 1 item, plus a `leaked 1 task(s)` report |
| PORT_T (`min_T_infile.py`) | 2 | 0 new | `use(cache)` as a default | memory only |
| ORIGINAL_pytest and PORT_T standalone | 5 | 1 | `Cache`, `setup` | 1 item |

PORT_M's strict mode does not require `-> None`; I probed it.

**6. Bugs and rough edges (not scored)**
- **purba:**
  - An async `discard` fails after any test with 2+ checks, and the case prints both `passed` and `project error`.
  - The error names the internal `task.py:109`.
  - It writes `.purba/failed.q` into the run folder.
  - The unexpected-warning line suggests `warns`, not `await`.
- **oxitest:**
  - Internal "never awaited" warnings are printed on refusals.
  - The hint is duplicated in S1.
  - A missing await in an async test hides the coroutine warning.
- **pytest-asyncio:** a deprecation warning about `asyncio_default_fixture_loop_scope` on every run.
- **cashews `add_prefix`:** it lowercases a positional key instead of prefixing it (`key = args[0].lower()`, helpers.py). I read this, I did not run it.

Not checked: I ran ty only on the criterion-3 copies and the alias probe, not on the seeds (pyright ran on 10 seed copies). Criterion 5 for purba rests on the rules sheet, because its runner is compiled.
