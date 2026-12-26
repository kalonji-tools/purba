# Rater 3's report

The final answer of rater 3, as it gave it. Its letters: oxitest = F, sync = R, async = W ([`KEY.txt`](KEY.txt)).

All four versions catch seed 1 (6 failed, exit 1). All four fail seed 2 with an empty reading, and none points at the missing `await`. All four reject seed 3, each in its own way. The main differences:
- PORT_R and PORT_W keep the original's code almost line for line, but their runner does not match their own FORM.md in three places. FORM says `sys.stdout` is free to patch, but the runner refuses it. FORM names `before` and `skip`, but neither exists. FORM names only exit code 0, but the runner exits 1 and 4.
- PORT_F has the most tester rules. Its type-check output is the cleanest (0 diagnostics), and its failures carry `file:line` and a message.
- The case I was asked to add is weak in every version. It still passes with both `logger.remove()` and `await logger.complete()` deleted.

**1. Scores**

| Version | 3 Ease | 1 Read | 2 Clarity | 4 Tester cx | 5 Impl cx | 6 Min test | 7 Fidelity |
|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 4 | 4 | 3 | 4 | 3 | 5 | reference |
| PORT_F (oxitest) | 3 | 4 | 4 | 2 | 2 | 5 | 4 |
| PORT_R (purba, sync only) | 4 | 5 | 4 | 3 | 3 | 3 | 5 |
| PORT_W (purba, async allowed) | 4 | 5 | 4 | 3 | 3 | 4 | 4 |

**2. Evidence per version**

In every version, `test_async_callable_sink` passes seed 1, because it uses the `AsyncWriter` class and not the seeded function. That is correct.

**ORIGINAL_pytest**
- Seed 1: `AssertionError: assert 'A message\nA message\n' == 'A message\n'`; "6 failed, 21 passed", exit 1. Caught. The list diffs are cut short ("...Full output truncated, use '-vv' to show").
- Seed 2: `assert '' == 'A message\n'`; 1 failed, exit 1. It does fail, but nothing names the `await`.
- Seed 3 (`async def` + `await worker()`): "async def functions are not natively supported. You need to install a suitable plugin…"; exit 1. The cause is clear, but the remedy is a plugin you cannot install here.
- C3: both new tests passed on the first try. On the coroutine file, pyright and ty report 0 (conftest.py has 9 of each).
- C1: 91 non-blank lines. `logging`, `multiprocessing`, `re`, `threading` (lines 2-6) and `set_event_loop_context` (line 12) are imported and never used. `capsys` and the autouse `reset_logger` come from outside the file.
- C2: no messages. `sorted("=> %d" % i for i in range(10))` (line 69) is an expected value you must work out in your head. pytest shows the line and the code around it.
- C4: the names to learn are `capsys` (injected by name), `readouterr()` (gives a tuple), `pytest.mark.skipif`, and the conftest import. Rule: no `async def` test without a plugin.
- C5: `_pytest` is 39,730 lines of Python, and `pytest.__all__` has 91 names. It has no async support of its own (`async_fail`). The file needs no workaround.

**PORT_F (oxitest)**
- Seed 1: "6 failed · 21 passed", exit 1. The output gives `file:line`, the assert, a left/right diff with a caret, and the message. But the message shown under the doubled output is "complete() awaits the coroutine sink's write", which names the wrong cause.
- Seed 2: `- left: ''` and the message, then "async session │ leaked 1 task(s) (cancelled)"; exit 1. The leak note is the only hint of the missing await in any version.
- Seed 3 (`asyncio.run(worker())` inside an async test): `ERROR … test_coroutine_sink.py:39 asyncio.run(worker()) … RuntimeError: asyncio.run() cannot be called from a running event loop`; "1 error", exit 1. Clear, with the line.
- C3: the first run was refused: "STRICT VIOLATIONS … bare-assert lines 160, 161 … module-level-def failing_writer line 164 … aborting (exit 3)". Clear, but it cost a round. After adding messages and renaming to `_failing_writer`, 9 passed. pyright and ty report 0/0.
  - Probes: `out, err = capsys.readouterr()` gives "TypeError: cannot unpack non-iterable CaptureResult object", reported as ERROR.
  - An unannotated `capsys` gives "missing 1 required positional argument: 'capsys'", pointing at `oxitest/_bridge/_runners.py:253`. That points into oxitest itself, not the test, and strict mode did not catch it before the run.
- C1: 107 non-blank lines. A docstring and comments explain the sync/async split. `captured = capsys.readouterr()` and `out, err = captured.out, captured.err` repeat in all 7 tests (lines 38-39 and the like). The autouse reset sits in `__fixtures__.py`.
- C2: each assert has an intent message. Four tests read top-down with no nested worker. Two expected values are still computed (lines 68, 88).
- C4: the tester must learn `StdCapture` (injected by its type), `.out`/`.err`, `oxi.mark.skip(when=, reason=)`, `@oxi.fixture(lifetime=, autouse=)` with `Iterator[None]` (not `Yields`), and that the `__fixtures__.py` file is picked up by its name. Strict rules: every assert needs a message, and every helper must start with `_`. Also: no `asyncio.run` inside an async test.
- C5: 18,667 lines of Python bridge plus a 146 MB extension; async handling alone is 618 lines (`_async_backend.py` and `_async_orchestrator.py`); 45 exports. Workarounds in this file: the capture lines repeated in every test, the forced `_` rename, `Iterator[None]`.
- C7: the four async tests call `logger.add` inside a running loop. They read the output before any loop closes, so they no longer cover what the original's `err == ""` covered while `asyncio.run` shut down. The worker bodies are inlined. The values are the same.

**PORT_R (purba, sync only)**
- Seed 1: `expected 'A message\n' / reading 'A message\nA message\n'`; "21 passed, 6 failed", exit 1. Full readings with no cutting, but no `file:line`.
- Seed 2: `reading ''`; exit 1. No hint of the await.
- Seed 3 (`async def` test): "project error: purba cannot run an async test yet"; "1 blocked; 1 project error", exit 4. Clear refusal, but it does not name the allowed route (a nested coroutine run by `asyncio.run`).
- C3: both new tests passed on the first try. pyright and ty each report 3 errors on the file, all from the copied `reset_logger` (lines 18, 20), not from my tests.
  - Refusals are precise: "[computed-expected] line 179 computes sorted(["A"])" and "[assert-before-expectation] line 189 reaches line 186 of worker…".
  - The minimum test's first try was refused: "[patched-name] line 17 patches sys.stdout, and a stand-in enters a test as an argument". FORM says "`sys.stdout` and `sys.stderr` are free".
- C1: 114 non-blank lines. Every name except `use` and `skip_if` is defined in the file (`Capsys` at lines 35-43, the reset at 15-23). `capsys: Capsys = use(Capsys)` shows where it comes from.
- C2: the expected values are literal lists (lines 100-102, 119), and failures print expected/reading in full. No messages.
- C4: the tester must learn `use()` as a default, `skip_if`, and the FORM rules (a literal expected value, checks at the end, one path, no `async def`). There is no `before`, so the reset runs once when the file loads. Patching stdout must go through a fixture. FORM is 211 lines and about 2,970 words.
- C5: the runner is a compiled `.so` (7.3 MB) and its code cannot be read. Its API is a 47-line `.pyi` with 9 names. Workarounds: a hand-written 9-line `Capsys`, the reset when the file loads, literal lists.
- C7: all 7 bodies match the original's. Isolation by forking each case equals the original's reset before and after each test. Nothing is checked less.

**PORT_W (purba, async allowed)**
- Seed 1: same as R, "21 passed, 6 failed", exit 1.
- Seed 2: `reading ''`, exit 1. A probe with a pending task passed with no note.
- Seed 3 (`asyncio.run` inside an async test): "raised: RuntimeError: asyncio.run() cannot be called from a running event loop"; exit 4. No line number.
- C3: both new tests passed on the first try. The type checkers report the same 3 inherited errors as R. "[second-path] line 179 reaches line 173 of worker, which went one way only" is precise. I hit the same `[patched-name]` refusal as R.
- C1: 115 non-blank lines. Same as R, but four tests use `await worker()`. Nothing is annotated.
- C2: same as R.
- C4: same as R, but `async def` is allowed. There is one subtle extra rule: a coroutine you `await` is held to the one-path rule, and one run under `asyncio.run` is not (my probe confirmed this).
- C5: same as R; the async runner is inside the `.so`.
- C7: same change as F for the four async tests, but the original's nested `worker` is kept.

**3. Strong and weak points**
- **ORIGINAL:** short (91 lines) and familiar, and the seed-3 message is clear. But there are 5 unused imports, `capsys` and the reset are invisible from this file, list diffs are cut short, and `async def` needs a plugin.
- **PORT_F:** clean type checkers (0/0), and failures give `file:line` plus an intent message. It is the only version that reported a leaked task. But it has the most rules (strict refused my first try), pytest habits give poor errors (unpacking, a missing annotation), the capture lines repeat in every test, and one message names the wrong cause.
- **PORT_R:** the bodies match the original's, the file is self-contained, failures show full readings, and refusals name lines. But FORM and the runner disagree (`sys.stdout`, `before`/`skip`, exit codes 1 and 4), failures carry no `file:line`, and `async def` is refused with no hint of the route that works.
- **PORT_W:** same strengths as R, and both test shapes work. But the seed-3 RuntimeError has no line, pending tasks are dropped silently, and whether a coroutine is checked by the one-path rule depends on how it is run (`await` or `asyncio.run`).

**4. Minimum working tests** (in `_review/<V>.min/tests/loguru/test_min.py`; all pass, and each fails when a `logger.info("x")` is added)

| Version | Non-blank lines | Imports | Names the tester must know |
|---|---|---|---|
| ORIGINAL | 10 | `asyncio`, `loguru.logger` | `capsys`, `readouterr()` compared to a tuple, a nested worker run by `asyncio.run` |
| PORT_F | 9 | `loguru.logger`, `oxitest.StdCapture` | `StdCapture` by type, `.out`/`.err`, an assert message, a `_` helper name, an async test |
| PORT_R | 16 | `asyncio`, `io`, `sys`, `loguru.logger`, `purba.use` | `use`, a hand-written capture fixture (patching stdout in the test itself is refused), a nested worker run by `asyncio.run` |
| PORT_W | 13 | `io`, `sys`, `loguru.logger`, `purba.use` | `use`, a hand-written capture fixture, an async test |

**5. Bugs and rough edges (not scored)**
- **The case I was asked to add is weak.** It still passes in all four versions with both `logger.remove()` and `await logger.complete()` deleted. With `asyncio.run`, the run itself cancels the pending tasks when it shuts down (original, R). With an async test, the read comes before the sink's 0.01 s sleep ends (F, W). Only oxitest hinted at it: "leaked 3 task(s) (cancelled)".
- **purba runner versus FORM.md:**
  - Patching `sys.stdout` is refused although FORM says it is free.
  - `before` and `skip` are missing from `purba.__all__`.
  - Exit codes 1 and 4 are not in FORM.
  - The runner writes `.purba/failed.q` into the folder it watches.
- **oxitest:** `-vv` prints only dots. An unannotated fixture fails inside oxitest's own code instead of being refused before the run.
- **Seed 2:** no runner and no type checker flags the missing `await`. pyright and ty report nothing new on the seed copies.
- **PORT_F's NOTES** place the fixtures in `tests/__fixtures__.py`; the file is `tests/loguru/__fixtures__.py`.

I did not check the porters' other probe claims (for example "6 of 7 fail with the reset emptied"). I also did not read the purba runner's code, which ships only as a compiled `.so`.
