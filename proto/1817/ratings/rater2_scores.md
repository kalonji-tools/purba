# Rater 2's report

The final answer of rater 2, as it gave it. Its letters: oxitest = Q, sync = W, async = B ([`KEY.txt`](KEY.txt)).

All four versions caught seeds 1 and 2 the same way: 6 tests failed, then 1 test failed, exit 1 each time. They split on seed 3. pytest and PORT_W refuse an `async def` test outright, each with its own message. PORT_B and PORT_Q accept `async def` tests, so there the seed fails on Python's own rule that `asyncio.run()` cannot start inside a running loop. PORT_W keeps the original test bodies almost line for line. PORT_Q has the clearest checks and is the only version clean under both type checkers. PORT_B and PORT_W each carry 3 pyright errors and 3 ty diagnostics in the coroutine file, and both refuse a `sys.stdout` patch inside a test body, which FORM.md says is allowed.

## 1. Scores

| Version | 3 Ease | 1 Read | 2 Clarity | 4 Tester cx | 5 Impl cx | 6 Min test | 7 Fidelity |
|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 4 | 4 | 3 | 4 | 3 | 4 | reference |
| PORT_B | 3 | 3 | 4 | 2 | 2 | 3 | 4 |
| PORT_Q | 4 | 4 | 5 | 3 | 1 | 5 | 4 |
| PORT_W | 3 | 4 | 4 | 3 | 2 | 2 | 5 |

## 2. Evidence per version

All outputs are kept in `/tmp/eval-loguru-c7/blind/rater2/_review/out/`. Every copy I changed is under `_review/`.

### ORIGINAL_pytest

Seeds:
- **Seed 1:** `assert 'A message\nA message\n' == 'A message\n'`, "6 failed, 21 passed", exit 1. Six tests catch it; `test_async_callable_sink` uses its own writer. The list diff in the concurrent test is cut short: "...Full output truncated, use '-vv' to show".
- **Seed 2:** `assert '' == 'A message\n'`, "1 failed, 26 passed", exit 1. The test catches it, but nothing on screen points at the missing `await`. pyright and ty say nothing, because `complete()` is typed `-> AwaitableCompleter` (loguru `__init__.pyi:276`).
- **Seed 3:** "async def functions are not natively supported. You need to install a suitable plugin…", exit 1. The message is clear and tells you what to do, but the shape cannot run without a plugin.

Criteria:
- **3 Ease:** both added tests passed on the first run ("9 passed"). Each one needs a nested `worker` plus `asyncio.run`. The type checkers report 0 diagnostics in the coroutine file, but 9 errors in `conftest.py:33-49` on every project check. When I deleted `remove()` as a probe, the test failed with `assert 'A\nB\nC\n' == ''` and the source around it.
- **1 Readability:** 91 non-blank lines, all tests one sync shape. Some pieces are hidden: `capsys` is injected by name, and the reset is an autouse fixture in `conftest.py:28`. Five imports are never used: lines 2-5 (`logging`, `multiprocessing`, `re`, `threading`) and `set_event_loop_context` at line 12.
- **2 Clarity:** no assert messages. Expected values are computed and must be decoded, e.g. `sorted("=> %d" % i for i in range(10))` at :69. A failure shows the line and its source.
- **4 Tester complexity:** few concepts: a fixture injected by name, conftest autouse, `mark.skipif`, and an `asyncio.run` wrapper.
- **5 Implementation complexity:** pytest is 39,933 Python lines in the venv. It has no native async (seed 3). The port needs no workarounds.

### PORT_B

Seeds:
- **Seed 1:** `failed / expected 'A message\n' / reading 'A message\nA message\n'`, "21 passed, 6 failed", exit 1. The full 20-item list is shown, but no file:line.
- **Seed 2:** `expected 'A message\n' reading ''`, exit 1. Caught, with no hint at the cause.
- **Seed 3** (`asyncio.run(worker())` inside the async test): `raised: RuntimeError: asyncio.run() cannot be called from a running event loop`, "1 raised", exit 4. There is no traceback and no line, and "raised" is a result type FORM.md does not list.

Criteria:
- **3 Ease:** both added tests passed on the first run ("29 cases: 29 passed"). They are straight-line async code with no worker. The type checkers flag 3+3 diagnostics in the file from the start (:18, :20, the copied `reset_logger`); my tests added none.
  - A refusal probe gave `[not-one-comparison] line 181 is not one comparison…`, which names the line and the rule.
  - A `capsys` parameter with no default gave `the parameter capsys has no default, and purba cannot see which fixture builds it`, with no hint to use `use()`.
  - In the minimal test, `sys.stdout = …` in the test body was refused: `[patched-name] line 12 patches sys.stdout, and a stand-in enters a test as an argument`.
- **1 Readability:** 115 lines and self-contained (`reset_logger` :15-23, `Capsys` :35-44). Four tests are `async def` (:58-120) and three are `def` (:124-168), and nothing in the file says why.
- **2 Clarity:** expected values are literal lists (:101-103, :120). A failure prints the check's text, the expected value and the full reading. There are no line numbers and no messages.
- **4 Tester complexity:** FORM.md is 17 KB. This file meets `use()`, `skip_if`, literal expected values (two rewrites), one comparison per assert, and the order of act then checks. It also meets an async rule I confirmed with a probe:
  - A one-way `if` in an awaited worker is refused: `[second-path] line 12 reaches line 8 of worker, which went one way only`.
  - The same worker run through `asyncio.run` passes.
  - FORM.md does not state this rule.
- **5 Implementation complexity:** the runner is a 7.3 MB `.so`. The stub has 40 lines and there are 9 public names. FORM.md requires a fork per case, path coverage, re-reading each check alone, patch detection and an async loop. The port works around three things: it writes its own `Capsys`, resets at import because `@before` is missing, and uses literal lists.
- **7 Fidelity:** tests 1-4 now run in the runner's loop, so `logger.add` runs while a loop runs. Their output is read before the loop closes, so the shutdown of `asyncio.run` is no longer covered. Tests 5-7 are unchanged.

### PORT_Q

Seeds:
- **Seed 1:** `:41 assert out == "A message\n", "complete() awaits the coroutine sink's write" / - left: 'A message\nA message\n'`, "6 failed · 21 passed", exit 1. Line and message are shown; lists are cut with "…".
- **Seed 2:** `- left: ''  + right: 'A message\n'`, then "async session leaked 1 task(s) (cancelled)", exit 1. This is the only version that hints at the cause.
- **Seed 3:** the test had no nested worker, so I added one and called `asyncio.run(worker())`. Result: `ERROR … test_coroutine_sink.py:39 in test_coroutine_function … RuntimeError: asyncio.run() cannot be called from a running event loop`, exit 1. The trace points at the line.

Criteria:
- **3 Ease:** it took three runs.
  - Run 1: "STRICT VIOLATIONS … bare-assert lines 160, 161 … module-level-def failing_writer line 164 … aborting (exit 3)". It names the lines but not the fix.
  - Run 2: `TypeError: cannot unpack non-iterable CaptureResult object` at :159. pyright (`"CaptureResult" is not iterable`) and ty (`not-iterable`) both caught this before the run.
  - Run 3: "29 passed", pyright 0 errors, ty "All checks passed!".
- **1 Readability:** 107 lines. The docstring (:1-10) and comments (:93, :112, :131) explain which tests are sync and why. The two-line `captured = capsys.readouterr()` / `out, err = captured.out, captured.err` pattern is repeated 7 times.
- **2 Clarity:** every assert states its intent, e.g. "a sink added with loop=None follows whichever loop is running" (:127). A failure shows file:line, left and right, and the message.
- **4 Tester complexity:** strict mode needs a message on every assert and `_` on helpers (`_async_writer` :21). The tester must also know:
  - injection by annotation (`capsys: StdCapture`);
  - that `CaptureResult` is not a tuple;
  - `oxi.mark.skip(when=, reason=)`;
  - an autouse fixture in `__fixtures__.py` with a required lifetime;
  - `Iterator[None]` in place of `Yields`.
- **5 Implementation complexity:** 45 public names, 18,657 Python lines in the package, plus a 146 MB native module. The port works around three oxitest problems: `get_type_hints` raising `NameError` on stub-only types, `Yields` rejected by both checkers, and ignore comments for each checker (`__fixtures__.py:22`).
- **7 Fidelity:** tests 1-4 move into the loop as in PORT_B, and the nested worker or `main()` is inlined (:32-41, :56-63). Expected values stay computed, as in the original. The reset runs before and after each test, as in the original. It adds assert messages and a leak check.

### PORT_W

Seeds:
- **Seed 1:** same text as PORT_B, "21 passed, 6 failed", exit 1.
- **Seed 2:** `reading ''`, exit 1.
- **Seed 3** (plain `def` turned into an `async def` that awaits the worker): `project error: purba cannot run an async test yet`, "1 blocked; 1 project error", exit 4. Clear, but no line, and no pointer to the nested-worker shape that FORM.md allows.

Criteria:
- **3 Ease:** both added tests passed on the first run. Each needs a nested worker plus `asyncio.run`. The file has the same 3+3 checker diagnostics as PORT_B, the same refusal messages, and the same `[patched-name]` surprise in the minimal test.
- **1 Readability:** 114 lines. All seven tests share one shape, with bodies identical to the original, and typed signatures (`capsys: Capsys = use(Capsys)) -> None`, :57).
- **2 Clarity:** as PORT_B.
- **4 Tester complexity:** the PORT_B rule sheet without the async interplay. It adds one rule: an `async def` test is refused (FORM.md:198).
- **5 Implementation complexity:** same API and binary size as PORT_B; it does not run an async test loop. Same workarounds as PORT_B.
- **7 Fidelity:** line for line with the original. The only changes are `Capsys`, a reset once at import before each fork (:23), two literal lists (:100-102, :119), and `skip_if`.

## 3. Strong and weak points

**ORIGINAL_pytest**
- Strong: shortest file (91 lines), and the best seed-3 message.
- Weak: no native async; computed expected values; diffs cut short; hidden conftest magic; 5 unused imports.

**PORT_B**
- Strong: async tests are straight-line; failures print full readings; refusal messages name the line and the rule.
- Weak: 3+3 checker diagnostics in the file; mixed async/sync shapes with no comment; seed 3 gives a bare RuntimeError with exit 4 and no line.
- Weak: a hidden rule that awaited coroutines are watched by the one-path check; the `[patched-name]` refusal goes against FORM.md.

**PORT_Q**
- Strong: every check states its intent; clean under pyright and ty, which caught my unpacking bug; line-level traces; the leak hint on seed 2.
- Weak: strict-mode friction (2 extra runs for my tests); `CaptureResult` does not unpack like pytest's; the largest framework; `-vv` prints no test names.

**PORT_W**
- Strong: the highest fidelity, with one uniform shape matching the original.
- Weak: no async tests ("cannot run an async test yet"); the same checker noise and `[patched-name]` refusal as PORT_B; the longest minimal test; failure lines have no file:line.

## 4. Minimum working test

Each file is at `_review/<V>_min/tests/loguru/test_min.py`. All passed with exit 0, and pyright and ty are clean on each file. None of them times "returns at once" explicitly.

| Version | Non-blank lines | Imports | Names the tester must know |
|---|---|---|---|
| ORIGINAL_pytest | 10 | `asyncio`, `loguru.logger` | `capsys` and `readouterr()` (a tuple), nested worker plus `asyncio.run` |
| PORT_B | 13 | `io`, `sys`, `loguru.logger`, `purba.use` | `use()`, a fixture function that patches stdout and stderr (a patch in the test body is refused), `async def` test |
| PORT_W | 16 | `asyncio`, `io`, `sys`, `loguru.logger`, `purba.use` | `use()`, the fixture, nested worker plus `asyncio.run` |
| PORT_Q | 8 (one line is 99 characters) | `loguru.logger`, `oxitest.CaptureResult`, `oxitest.StdCapture` | `StdCapture` by annotation, `CaptureResult`, required assert message, `_` helper prefix, `async def` test |

## 5. Bugs and rough edges (not scored)

- **purba:** the `[patched-name]` refusal goes against FORM.md, which says "sys.stdout and sys.stderr are free" and that patches are reported, with the runner refusing none of them.
- **purba:** exit 4, and the result types "raised" and "blocked", are not in FORM.md. Failure lines carry no file:line, and the runner writes `.purba/failed.q` into the folder it starts in.
- **purba:** every tag in `[tool.purba.tags]` must be used by some test, or the run stops with "project error: no test carries the tag "slow"".
- **purba:** loguru's default stderr handler printed into the runner's output during passing cases, although FORM.md says output is shown only on failure. The likely cause is that the handler holds the original stderr object.
- **oxitest:** `-vv` prints only dots, with no test names. Seed 3 shows as ERROR rather than FAILED, and list diffs are cut with "…".
- **loguru:** a coroutine sink silently drops a message logged when no loop is running (`_simple_sinks.py:150-153`). In the sync shape (ORIGINAL_pytest, PORT_W), a probe that logs outside the worker therefore passes. It is an easy trap.
- **All versions:** no type checker flags seed 2's missing `await`.

I did not verify the ports' claims about teardown errors and the purba time limit. All three ports drop the check of loop-shutdown output in some way: PORT_B and PORT_Q for tests 1-4, PORT_W not at all.
