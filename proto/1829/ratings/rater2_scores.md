I scored all three versions of the cashews file. ORIGINAL_pytest was the easiest place to add tests: both new tests passed on the first run. PORT_H (oxitest) also passed on the first run. Its type checkers stay clean, and they caught two seeded faults at the exact line, but each test carries extra code it must have. PORT_B (purba) gave the most helpful seed messages, but adding tests was the hardest. Two traps cost me three runs: a runner bug that breaks any test with two or more checks, and a fixture wiring that silently put the "transactional" case on a memory backend. The type checkers also report false errors on it. All my scratch work is under `/tmp/eval-cashews-a5/blind/rater2/_review/`.

**1. Scores: criteria 3, 1, 2, 4, 5, 6, 7 (5 = best; on 4 and 5, 5 = simplest)**

| Version | 3 Ease | 1 Read | 2 Clarity | 4 Tester cx | 5 Impl cx | 6 MWT | 7 Fidelity |
|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 4 | 4 | 4 | 4 | 3 | 5 | reference |
| PORT_B (purba) | 2 | 2 | 3 | 1 | 2 | 4 | 4 |
| PORT_H (oxitest) | 4 | 3 | 4 | 2 | 2 | 4 | 5 |

**2. Criterion 8 on seeds 1 to 6**

| Version | S1 | S2 | S3 | S4 | S5 | S6 |
|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 3 | 3 | 3 | 3 | no fault | no fault |
| PORT_B | 5 | 5 | 4 | 5 | 4 | 4 |
| PORT_H | 3 | 3 | 4 | 3 | no fault | 5 |

**3. Evidence**

**ORIGINAL_pytest: seeds**
- S1 (exit 1, 16 errors, 1287 lines): "tests/cashews/conftest.py:57: in cache … RuntimeError: asyncio.run() cannot be called from a running event loop". It names the line, but the frame above is pytest_asyncio, the whole docstring of asyncio.run is printed, and there is no hint to await.
- S2 (exit 1): ">  asyncio.get_event_loop().run_until_complete(…)  test_add_prefix.py:16 … RuntimeError: This event loop is already running". Right line, no fix. The "never awaited" warning is attached to an unrelated test, delete_match[transactional].
- S3 (exit 1): "AssertionError: Expected 'get' to be called once. Called 0 times." This looks like a prefix bug. A warning, "test_add_prefix.py:15: RuntimeWarning: coroutine 'CommandWrapper.get' was never awaited", gives the real cause.
- S4 (exit 1): "cache = <coroutine object cache.<locals>.build> … AttributeError: 'coroutine' object has no attribute 'add_middleware'  test_add_prefix.py:11". It blames the consumer `_add_prefix`; you infer the cause from the locals.
- S5: no fault. conftest.py:35-45 is already an async generator with try/finally.
- S6: no fault. It passed: "test_target_not_pinged[memory] PASSED … 18 passed", exit 0. pytest-asyncio runs async fixtures for a sync test.

**ORIGINAL_pytest: criteria**
- 3 Ease: both new tests are 5 + 2 plain lines and passed on the first run ("20 passed"). pyright and ty show 0 cashews diagnostics, because the fixtures are untyped (Unknown). pyright caught S3 (reportUnusedCoroutine at :15), not S4. Error output is long.
- 1 Readability: 36 + 47 non-blank lines in familiar pytest. Some indirection is hidden: `name="raw_backend"` on `_backend`, `request.param`, the tuple `(backend, name)`, and the autouse `_add_prefix`.
- 2 Clarity: one call and one `assert_called_once_with` per test. A failure shows "Expected: get(key='prefix:key'…) / Actual: get(key='prefix!key'…)" at test_add_prefix.py:16. `value=ANY` and the hidden autouse make the intent less visible.
- 4 Tester cx: about 7 names: fixture, params, request.param, name=, autouse, scope, and `asyncio_mode = auto`.
- 5 Impl cx: the port works around nothing, but it rests on pytest (39,730 Python lines in `_pytest`) plus pytest-asyncio (1,172 lines).
- 6 MWT: see section 5.

**PORT_B (purba): seeds**
- S1 (exit 4, "16 blocked; 16 project errors"): "cache raised RuntimeError: asyncio.run at test_add_prefix.py:57 opens a loop inside the loop of the case: await the coroutine instead". It gives the line, the call and the fix.
- S2 (exit 4, "14 passed, 2 raised"): "loop.run_until_complete at test_add_prefix.py:70 runs a loop inside the loop of the case: await the coroutine instead".
- S3 (exit 4): "cache at …:55, the fixture of cache, is async, and test_add_prefix_get is not: make test_add_prefix_get async". The fix is right; the dropped await at :69 is not named.
- S4 (exit 4): "cache at …:55, the fixture of cache, gave a coroutine: make cache async, and await the coroutine".
- S5 (exit 4): I wrote `raw_backend` as an async generator and `use(raw_backend, param=…)`. The memory cases print "raw_backend, the fixture of cache through cache → target, yields at …:30, and purba runs nothing after a yield: return the value, or make raw_backend a class of Samples and Fingerprints". The transactional cases print a different refusal instead: "sets the parameters of raw_backend twice, at …:63 and …:64". The pytest pattern is refused by design, and the fix is a rewrite.
- S6 (exit 4): "RawBackend.sample at …:29 gave a coroutine, and test_target_not_pinged is not async: make test_target_not_pinged async". The fix is clear; it points at the stock, not at `target`.

**PORT_B: criteria**
- 3 Ease, run 1: the case passed and also gave "project error: RawBackend.discard raised RuntimeError: purba cannot await RawBackend.discard at the end of a replay … raised in in_task() at task.py:109". In the same run, `round_trip_transactional` failed with "reading False". That case had silently used a Memory backend.
- 3 Ease, runs 2 and 3: run 2 nested `cache=use(cache, target=use(target, raw_backend=use(TransactionalRawBackend)), raw_backend=…)` and still exited 4 with "2 project errors". Run 3 passed ("40 cases: 40 passed") only once I packed the checks into one tuple check, `(value, has_prefixed, has_bare) == ("value", True, False)`.
- 3 Ease, checkers: pyright went from 44 to 52 errors and ty from 28 to 32. All the new ones are false positives, because the stub's `case` takes `Callable[P, None]`.
- 1 Readability: 145 non-blank lines. The 8 tests are 2-4 lines each, but 16 `case(...)` blocks with 36 `use(` calls dominate the file. The stock class adds a `fingerprint` that nothing in the tests needs.
- 2 Clarity: `_add_prefix` as an explicit input shows the setup. The check `call_args_list == [((), {...})]` shows exactly one call but is noisy. A failure prints "expected [((), {'key': 'prefix:key'…})] / reading [call(key='prefix!key'…)]" with no file:line.
- 4 Tester cx: about 13 concepts. They include `use`, `case`, `Samples`, `Fingerprints`, `sample`, `discard`, `fingerprint`, a subclass per param, nested `use`, "each case names each input", and the act/check split. Also one comparison per assert, a literal expected side, and the single-check limit for async stocks. FORM.md is 235 lines.
- 5 Impl cx: a 7.5 MB native module with a 50-line stub that exports 10 names. It forks per case, rewrites asserts and replays checks. The port works around six things: yield, params, autouse, ANY, case wiring and the replay bug.
- 7 Fidelity: 16 cases, and a probe confirmed `probe_transactional` wraps a TransactionBackend. `call_args_list == [...]` matches called-once-with. `value=ANY` became `"value"`, which is stricter. If `init` raises, `close` no longer runs.

**PORT_H (oxitest): seeds**
- S1 (exit 1): "Error in fixture '_add_prefix': Error in fixture 'cache': asyncio.run() cannot be called from a running event loop". It names the fixture chain but no line. The generic "Hint: check the fixture function body…" prints twice, and internal "FixtureInstantiator._build_async was never awaited" warnings appear.
- S2 (exit 1): the trace shows "test_add_prefix.py:45 in test_add_prefix_get … RuntimeError: This event loop is already running", but the header points at stdlib base_events.py:626. No fix.
- S3 (exit 1): "cannot arrange async fixture(s) on a sync test … Arranged at: test_add_prefix.py:41 … '_add_prefix' defined at :36 … Three ways forward: 1. Make the test async". Ways 2 and 3 do not fit here.
- S4 (exit 4): "sync fixture 'cache' cannot depend on async fixture 'target'". This masks the forgotten await and gives no line, because the port had to make `target` async. pyright did flag `__fixtures__.py:64 CoroutineType… not assignable to return type "Cache"`.
- S5: no fault. `__fixtures__.py:27-44` is already an async generator with try/finally.
- S6 (exit 4): "async fixture 'target' cannot be used by sync test 'test_target_not_pinged' — make the test async def".

**PORT_H: criteria**
- 3 Ease: both tests passed on the first run ("40 passed"), and pyright and ty stayed clean. Each test needs `@_backends`, `@oxi.arrange("_add_prefix")`, an unused `backend: str`, `Fixture[...]` annotations and assert messages. Without a message: "bare-assert line 109 … aborting (exit 3)". Without `backend`: "TypeError: … unexpected keyword argument 'backend'" at an internal frame. Without `@_backends`: the port's own "LookupError … got None".
- 1 Readability: 73 + 51 non-blank lines. The test bodies are the original's, but two decorators, an unused parameter and a TYPE_CHECKING alias block (in both files) clutter each test.
- 2 Clarity: `arrange` makes the setup visible, and failures show file:line, `backend = 'memory'` and Expected/Actual. The unused `backend` parameter misleads.
- 4 Tester cx: about 10 names: fixture/lifetime, parametrize with a frozen dataclass, `arrange`, `TestIdentity.param_id`, the `Fixture` alias, `__fixtures__.py`, the async-propagation rules and strict messages.
- 5 Impl cx: 18,657 Python lines in 73 files plus a 14 MB native module, with 52 public names. The port works around four things: params, the `Fixture` typing, async `target` and autouse.
- 7 Fidelity: the assertion calls are verbatim, there are 16 items, and the probe confirmed the transactional wiring. Only the fixture plumbing differs.

**4. Strong and weak points**
- ORIGINAL_pytest: it is the simplest to extend, with 2-line tests that cover both backends (section 5). Its seed reports name the right file:line but give no fix and can be huge (S1: 1287 lines). The checkers are blind to the untyped fixtures (S4: 0 errors). Seed 6 is legal and passes.
- PORT_B: its seed messages are the best: line, call and fix in one sentence (S1, S2, S4). Its weak points:
  - Adding a two-check test hits the replay/`discard` bug.
  - The stock wiring passes the wrong backend silently.
  - Every test costs about 12 lines of `case` boilerplate.
  - The stub makes pyright report 35 false errors in the file.
- PORT_H: it is the most faithful (bodies verbatim), checker-clean, and its checkers catch S3 and S4 at the exact line. But it needs fixed boilerplate on each test. Its fixture errors carry no line, repeat the Hint and leak internal warnings (S1, S4).

**5. Minimum working test** (`cache.get(key="key")` is None)
- All three standalone files are 5 non-blank lines with one import (`from cashews import Cache`) and the names `Cache`, `setup("mem://")`, `get` and `async def test_…`. Files: `_review/mwt_*/tests/test_mwt.py`, each run and passing.
- ORIGINAL_pytest: needs `asyncio_mode = auto` in pytest.ini.
- PORT_B: needs a pyproject with `[tool.purba]`. Without it: "no pyproject.toml holds [tool.purba]", exit 3. The port's own pyproject with tags gave "no test carries the tag 'network'", exit 4. No purba import is needed.
- PORT_H: under the port's strict config the assert needs a message (else "bare-assert line 7", exit 3). The run printed "leaked 1 task(s) (cancelled)".
- Inside the file, with its fixtures: ORIGINAL_pytest 2 lines, both backends. PORT_B 2 lines (`cache: Cache = use(cache)`), memory only; the second backend needs two case blocks. PORT_H 3 lines, needing `@_backends`, `backend: str`, `Fixture[Cache]` and a message.

**6. Bugs and rough edges (not scored)**
- purba:
  - A case printed both "passed" and "project error" (the async `discard` replay) and cited an internal `task.py:109`.
  - Fixture errors are counted as "blocked", a word FORM.md keeps for stages.
  - `--seed 7` gives "usage: purba [<query>]", and `--help` gives "invocation error: --help names no test".
  - It writes `.purba/failed.q` into the run folder.
  - Check failures carry no file:line.
- oxitest: `-vv` prints only dots, no test names. Exit codes are mixed for similar fixture faults (S1 exit 1, S4 exit 4). The duplicated Hint line and internal never-awaited warnings show up in the output.
- pytest: the stray never-awaited warning in S2 is attached to the wrong test. Every run prints a PytestDeprecationWarning that `asyncio_default_fixture_loop_scope` is unset.

I did not check the ports' notes claims that the backend closes 16 times. I ran the type checkers only for the new tests and for seeds 3 and 4.
