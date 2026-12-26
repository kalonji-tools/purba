# Rater 1's report

The final answer of rater 1, as it gave it. Its letters: oxitest = T, sync = D, async = B ([`KEY.txt`](KEY.txt)).

All four versions catch seed 1 and seed 2 in the same way. PORT_D keeps the original test bodies almost line for line, in one shape: a plain `def` that calls `asyncio.run`. PORT_B and PORT_T turn four tests into `async def` tests that run on the runner's loop. PORT_T also adds a message to every assert. The versions differ most on seed 3, in the rules a tester must learn, and in what the type checkers catch. Both purba ports refused a line that their FORM.md calls allowed: setting `sys.stdout` in a test body.

1. SCORES (1–5; on 4 and 5, 5 = simplest)

| Version | 3 Ease | 1 Read | 2 Clarity | 4 Tester cx | 5 Impl cx | 6 Min test | 7 Fidelity |
|---|---|---|---|---|---|---|---|
| ORIGINAL | 5 | 5 | 4 | 5 | 3 | 5 | reference |
| PORT_B | 4 | 4 | 4 | 2 | 3 | 3 | 4 |
| PORT_D | 4 | 4 | 4 | 3 | 4 | 3 | 5 |
| PORT_T | 4 | 4 | 5 | 3 | 2 | 4 | 4 |

2. EVIDENCE

ORIGINAL (pytest)
- Seed 1: `AssertionError: assert 'A message\nA message\n' == 'A message\n'` at :37. Result: 6 failed, 21 passed, exit 1. It caught the change. Only `test_async_callable_sink` (the `AsyncWriter` class) passed, which is right.
- Seed 2: `assert '' == 'A message\n'` at :37. Result: 1 failed, exit 1. It shows that nothing printed, with no hint about the missing await.
- Seed 3: "async def functions are not natively supported. You need to install a suitable plugin … pytest-asyncio". Exit 1. It says why, but sends you to a plugin, not to `asyncio.run`.
- C3 (ease): both new tests passed on the first run (29 passed, exit 0). The checkers report 0 diagnostics in the coroutine file. The 9 errors they report all come from conftest.py's private `loguru._logger` calls. `capsys` has no annotation, so the checkers cannot catch its misuse. Mutant check: with `logger.remove()` deleted, the run fails with `assert 'A\nB\nC\n' == ''`.
- C1 (readability): 91 non-blank lines. The autouse `reset_logger` cannot be seen from the file, and the file needs `from .conftest import …`.
- C2 (clarity): no assert messages. A failure shows the source with a `>` marker and a diff.
- C4 (tester complexity): names to learn are `capsys` (injected by its name), `pytest.mark.skipif`, the conftest autouse fixture, and the `test_` prefix.
- C5 (implementation): `_pytest`, `pytest` and `pluggy` hold 42,027 lines of Python, and `pytest.__all__` has 91 names. pytest needs no async support here, and the file has no workarounds.

PORT_B (purba, async tests allowed)
- Seed 1: `assert out == "A message\n" / expected 'A message\n' / reading 'A message\nA message\n'`. Result: 6 failed, exit 1. It shows the full lists, but no file:line.
- Seed 2: `reading ''`. Result: 1 failed, exit 1. Same as the original.
- Seed 3: `raised: RuntimeError: asyncio.run() cannot be called from a running event loop`, "1 raised", exit 4. It names the real cause, but gives no line and no trace. FORM.md does not list a "raised" result.
- C3: both new tests passed on the first run as direct `async def` tests. The checkers report the same 3 diagnostics as before (:18 and :20, the copied `reset_logger`) and nothing new. pyright works out from `use()` that `capsys` is a `Capsys`. The refusals I provoked are exact:
  - `[computed-expected] line 177 computes sorted(str(i) for i in range(3)), and an expected value is a literal`
  - `[second-path] line 187 reaches line 182 of worker, which went one way only`
  But in the minimum test, `sys.stdout, sys.stderr = out, err` was refused with `[patched-name] line 14 patches sys.stdout, and a stand-in enters a test as an argument`. FORM.md says "`sys.stdout` and `sys.stderr` are free".
- C1: 115 non-blank lines. Three setup blocks come before the first test. The `capsys=use(Capsys)` default-argument pattern is new to a pytest user. The file mixes 4 async tests and 3 sync tests and does not say why.
- C2: the asserts have no messages. The literal expected lists (:101–103, :120) make each expected value explicit.
- C4: the tester must learn the FORM.md rules: the act ends at the first check, one comparison per assert, literal expected values, one path, and patched names. One rule depends on the shape: a one-way `if` in an awaited worker is refused, but the same `if` under `asyncio.run` passes in PORT_D. FORM.md names `before` and `skip`, but importing them gives an `ImportError` (verified).
- C5: a native `purba.abi3.so` of 7,319,048 bytes, a 47-line `.pyi`, and 9 public names. The runner must rewrite checks, track paths, fork each case, run async tests on its own loop, and watch awaited coroutines. The port works around three things: a `Capsys` class, `reset_logger` run at import, and literal lists.
- C7 (fidelity): four tests now await on the runner's loop, so `err == ""` no longer covers the shutdown of `asyncio.run`. A pending task left behind passes silently: my probe test passed with no notice.

PORT_D (purba, async tests refused)
- Seed 1: same output as PORT_B. 6 failed, exit 1.
- Seed 2: `reading ''`. 1 failed, exit 1.
- Seed 3: `project error: purba cannot run an async test yet`, "1 blocked; 1 project error", exit 4. The refusal is clear, but it does not suggest `asyncio.run`, though FORM.md does.
- C3: both new tests passed on the first run. They needed a nested worker plus `asyncio.run`: 3 more lines than PORT_B's direct form. The checkers report the same as PORT_B. The computed-expected refusal and the `[patched-name]` refusal were the same as in PORT_B. A one-way `if` in an `asyncio.run` worker passed.
- C1: 114 non-blank lines in one uniform shape, with annotations (`capsys: Capsys = use(Capsys)`, `-> None`).
- C2: same as PORT_B.
- C4: the same rules as PORT_B, without the async-test choice and without the second-path trap.
- C5: the `.so` is 7,304,488 bytes, 14,560 bytes smaller than PORT_B's. It has no async test support.
- C7: the diff against the original changes 69 lines, all of them in setup code. The test bodies are the same except for the `capsys` stand-in, `skip_if`, and two literal lists. All three seeds behaved exactly as in the original.

PORT_T (oxitest, strict)
- Seed 1: `test_coroutine_sink.py:41 … "complete() awaits the coroutine sink's write" - left: 'A message\nA message\n' + right: 'A message\n'`. Result: 6 failed, exit 1. List diffs are cut short: `['=> 0', '=> 0', '=> 1', '=> 1', '=> 2', '=> 2', ...]`.
- Seed 2: `- left: ''` plus the assert's message, and a footer `async session  leaked 1 task(s) (cancelled)`. Exit 1. It is the only version that hints at the task that was not awaited.
- Seed 3: this test had no nested worker, so I added one. Output: `ERROR … RuntimeError: asyncio.run() cannot be called from a running event loop`, with the trace `test_coroutine_sink.py:39 in test_coroutine_function`. Exit 1.
- C3: the first run was refused: `bare-assert lines 160, 161`, then `strict violations found — aborting (exit 3)`. After I added messages, 29 passed. pyright reports 0 errors and ty says "All checks passed!". The checkers catch the mistake of unpacking `readouterr()`: pyright says `"CaptureResult" is not iterable`, ty says `not-iterable`. At run time the same mistake is an ERROR: `TypeError: cannot unpack non-iterable CaptureResult object`.
- C1: 107 non-blank lines. A docstring and comments explain the sync tests. But the line `out, err = captured.out, captured.err` is repeated 7 times.
- C2: every assert has a message that states its intent. A failure shows file:line and the message.
- C4: names to learn are `StdCapture` (injected by its annotation), `CaptureResult` (`.out`/`.err`), `oxi.fixture(lifetime=, autouse=)` in `__fixtures__.py`, `oxi.mark.skip(when=, reason=)`, and the strict rules. A public module-level helper is refused: `module-level-def async_writer line 21` (verified).
- C5: a native `.so` of 146,013,904 bytes, plus 18,667 lines of Python and `.pyi`, and 45 public names. The port works around three things: `Iterator[None]` in place of `Yields`, the `_` prefix on the helper, and the replaced unpack.
- C7: three tests are flattened (the worker and `main` are gone), and they share PORT_B's caveat about the loop shutdown. The leak notice makes up for part of that, but it does not fail the run. The computed expected values and the before-and-after reset are kept, as in the original.

3. STRONG AND WEAK POINTS
- ORIGINAL: strong: 91 lines, no rules to learn, both new tests passed on the first run, and failures show the full source. Weak: the reset cannot be seen from the file, `capsys` has no type, and the seed-3 message points to a plugin.
- PORT_B: strong: the readings are exact and complete, and refusals name the line and the rule. Weak: the `[patched-name]` refusal contradicts FORM.md. One-path rules differ between awaited and `asyncio.run` code. Seed 3 gives no line. A leaked task passes silently.
- PORT_D: strong: the highest fidelity (seeds identical to the original), one shape, and a clear seed-3 refusal. Weak: boilerplate (a worker plus `asyncio.run` in every new test), the same `[patched-name]` contradiction, and `before`/`skip` cannot be imported.
- PORT_T: strong: messages state the intent, the checkers are clean and catch API misuse, and the leak notice and traces help. Weak: strict mode costs a round trip, `readouterr()` cannot be unpacked, list diffs are cut short, and the runtime is the heaviest.

4. MINIMUM WORKING TEST (each passed; the files are `_review/min_<version>/tests/loguru/test_min.py`)
- ORIGINAL: 8 non-blank lines. Imports: `asyncio`, `loguru.logger`. Names: `test_`, `capsys`, `readouterr() == ("", "")`, `asyncio.run`, `asyncio.wait_for`.
- PORT_B: 13 lines. Imports: `asyncio`, `contextlib`, `io`, `logger` (no purba import). Names: `async def` test, `redirect_stdout`/`redirect_stderr`, `getvalue`. My first try, which set `sys.stdout`, was refused.
- PORT_D: 13 lines. The same imports and names, with `asyncio.run(asyncio.wait_for(...))`.
- PORT_T: 11 lines. Imports: `asyncio`, `logger`, `oxitest.StdCapture`. Names: `StdCapture` as an annotation, `.out`/`.err`, the `_async_writer` prefix, and mandatory messages.
- "At once" is checked with `asyncio.wait_for(…, 0.1)` in each version. Without it, PORT_B needs 12 lines and PORT_T 10.

5. ROUGH EDGES (not scored)
- purba: refusals are counted as "blocked; project error", not "refused". Exit 4 is not in FORM.md. A failed run writes `.purba/failed.q` into the folder the runner watches. `purba --help` gives "invocation error: --help names no test".
- oxitest: the leak notice covers the whole session and is not tied to a test. `-vv` prints dots and no test names.
- The private `loguru._logger` calls give 3 checker errors in each purba coroutine file and 9 in the original's conftest. PORT_T silences them.

Not checked: I did not try to make `complete()` hang, so the 0.1 s limit in the minimum tests never fired in a run. purba's and oxitest's runner sources are compiled, so my implementation scores rest on the published APIs, the file sizes and what each port works around.
