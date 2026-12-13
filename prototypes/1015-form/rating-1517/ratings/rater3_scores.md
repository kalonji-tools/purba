RATER 3: criterion 8, what the line tells (all 18 seeded copies run, whole version and file alone)

The four form ports K, M, Q and W have identical test files and `cases.py`. They differ in one paragraph of FORM.md, which sets what goes under a "project error":
- **M** prints no location.
- **W** prints the top-level line of the test file that was running.
- **K** prints the innermost frame outside the standard library.
- **Q** prints both lines.

The runs match those rules. In pytest and T (oxitest), `reset_logger` is a fixture, so seeds (a) and (b) show up as 20 setup errors, one per test. Pytest shows the exact source line. T names only the fixture and the message, and drops the exception type and every location. For seed (c), T raised `ModuleNotFoundError` while `seeded.py` sat beside the test file. I moved `seeded.py` to the root of the version's folder (`_review/PORT_T_c2`) and scored that run, which raised `RuntimeError`.

Where I put the seeds: the (a) and (b) line went first in `reset_logger`'s body. In PORT_T it went after the fixture's docstring, which is its first executed line. In ORIGINAL it went before the inner `def reset()`. `import seeded` landed at line 1 in ORIGINAL (the file has no docstring), at line 2 in K, M, Q and W, and at line 7 in T.

**1. Scores**

| Version | 8a | 8b | 8c |
|---|---|---|---|
| ORIGINAL_pytest | **5**: `>  raise RuntimeError("seeded")` / `tests/loguru/conftest.py:9: RuntimeError` | **4**: `>  loguru.logger.remove(12345)` / `tests/loguru/conftest.py:9:` then `E  ValueError: There is no existing handler with id 12345`. Complete, but each of the 20 blocks dumps about 40 lines of loguru's `remove()` source and docstring (975 lines in all) | **5**: `tests/freezegun/test_configure.py:1: in <module> import seeded` / `tests/freezegun/seeded.py:1: in <module> raise RuntimeError("seeded")` |
| PORT_K | **5**: `raised in reset_logger() at tests/loguru/test_add_option_format.py:11` (the exact raise line) | **3**: `raised in remove() at /tmp/…/site-packages/loguru/_logger.py:1109`. No line of the tester's file; it points into a library | **4**: `raised in <module>() at tests/freezegun/seeded.py:1`. The import line (2) is not named |
| PORT_M | **2**: `project error: RuntimeError: seeded`. File and type only, no location | **2**: `project error: ValueError: There is no existing handler with id 12345`. No location | **2**: `project error: RuntimeError: seeded`. Nothing names `seeded` or a line |
| PORT_Q | **5**: `at tests/loguru/test_add_option_format.py:19` + `raised in reset_logger() at …:11` | **4**: `at …:19` + `raised in remove() at …/loguru/_logger.py:1109`. The tester's calling line 11 is skipped | **5**: `at tests/freezegun/test_configure.py:2` + `raised in <module>() at tests/freezegun/seeded.py:1` |
| PORT_T | **3**: `Error in fixture 'reset_logger': seeded`. Names the fixture; no type, file or line | **3**: `Error in fixture 'reset_logger': There is no existing handler with id 12345`. No `ValueError`, no `remove()`, no line | **4** (seeded.py at root): a traceback runs `test_configure.py", line 7 … import seeded` → `seeded.py", line 1 … RuntimeError: seeded`, plus an oxitest `_loader.py` exec frame and `collected 0 items` |
| PORT_W | **4**: `at tests/loguru/test_add_option_format.py:19` (the `reset_logger()` call). Raise line 11 is not named | **4**: the same `at …:19`. That is the tester's own line, and `id 12345` picks out the call | **4**: `at tests/freezegun/test_configure.py:2` (`import seeded`). `seeded.py` is not named |

**2. Per version**

- **ORIGINAL_pytest.** Strong: it shows the source line with a `>` marker and `file:line` for every seed, and `seeded.py:1` for (c). Weak: the same block prints 20 times, and in (b) loguru's own docstring buries the one line to change (975 lines). In (c) the whole session stops (`Interrupted: 1 error during collection`, exit 2).
- **PORT_K.** Strong: where the raise is in the tester's code, it names the exact frame (`reset_logger() at …:11`, `seeded.py:1`). Weak: when a library raises, "innermost outside stdlib" lands in site-packages (`_logger.py:1109`), and nothing names the tester's file line.
- **PORT_M.** Strong: one line per file, with the exception type and message, and every test listed as blocked. Weak: no location at all. `RuntimeError: seeded` leaves the tester to search the file and everything it imports.
- **PORT_Q.** Strong: two lines, the tester's top-level line plus the raise site (`:19` + `:11`; `:2` + `seeded.py:1`). Weak: in (b) the middle frame, the tester's own `remove(12345)` call at line 11, is not named.
- **PORT_T.** Strong: it names the fixture (`'reset_logger'`) and says the error came in setup, before `yield`. In (c) the traceback is complete. Weak: it drops the exception type and every file and line, and its `Hint: check the fixture function body for the exception above` points to an exception that is never printed. In (c) the trace carries an oxitest internal frame.
- **PORT_W.** Strong: it always names a line in the tester's file (`:19`, `:2`), even when a library raised. Weak: it never names the raise site, so a raise deeper in the tester's own code or in an imported helper needs a search.

**3. The seeds**

The whole run and the file run alone printed the same lines for the seeded file. Only the counts differ.

- pytest a: `ERROR at setup of test_format[…]` / `>  raise RuntimeError("seeded")` / `tests/loguru/conftest.py:9: RuntimeError`, ×20. `5 passed, 20 errors`, exit 1 (alone: 1). It tells the exact line.
- pytest b: `>  loguru.logger.remove(12345)` / `conftest.py:9:` / …loguru `remove()` source… / `E ValueError: There is no existing handler with id 12345` / `…/loguru/_logger.py:1109: ValueError`, ×20. Exit 1/1. Exact line, much noise.
- pytest c: `ERROR collecting tests/freezegun/test_configure.py` / `test_configure.py:1: in <module>` / `seeded.py:1: in <module>` / `E RuntimeError: seeded` / `Interrupted: 1 error during collection`. Exit 2/2. Exact chain; the loguru tests never ran.
- K a: `project error: RuntimeError: seeded` / `raised in reset_logger() at tests/loguru/test_add_option_format.py:11`, then 8 lines like `::test_format blocked: … did not load`. Exit 1/1. Exact line.
- K b: `project error: ValueError: There is no existing handler with id 12345` / `raised in remove() at /tmp/…/site-packages/loguru/_logger.py:1109`. Exit 1/1. A library frame only.
- K c: `project error: RuntimeError: seeded` / `raised in <module>() at tests/freezegun/seeded.py:1`, 3 blocked. Exit 1/1. The raise site; the import line is inferred.
- M a: `project error: RuntimeError: seeded`, 8 blocked. Exit 1/1. No location.
- M b: `project error: ValueError: There is no existing handler with id 12345`. Exit 1/1. No location.
- M c: `project error: RuntimeError: seeded`, 3 blocked. Exit 1/1. No location, and the module is not named.
- Q a: `project error: RuntimeError: seeded` / `at …:19` / `raised in reset_logger() at …:11`. Exit 1/1. Both ends.
- Q b: `project error: ValueError: …12345` / `at …:19` / `raised in remove() at …/loguru/_logger.py:1109`. Exit 1/1. Line 11 must be inferred.
- Q c: `project error: RuntimeError: seeded` / `at tests/freezegun/test_configure.py:2` / `raised in <module>() at tests/freezegun/seeded.py:1`. Exit 1/1. Both ends.
- T a: `message_field - test_format` / `│ message = 'a', …` / `└ Error in fixture 'reset_logger': seeded` / `Hint: …`, ×20, then `20 errors · 5 passed`. Exit 1/1. Fixture only.
- T b: the same, with `Error in fixture 'reset_logger': There is no existing handler with id 12345`. Exit 1/1. Fixture and message only.
- T c, with `seeded.py` beside the test file: `import seeded` / `ModuleNotFoundError: No module named 'seeded'`. Exit 3/3.
- T c, with `seeded.py` moved to the root: `collected 0 items` / `collection error in /tmp/…/tests/freezegun/test_configure.py:` / `…_loader.py", line 277 … exec(code, …)` / `…test_configure.py", line 7 … import seeded` / `…seeded.py", line 1 … raise RuntimeError("seeded")` / `RuntimeError: seeded` / `1 collection error`. Exit 3/3. A full chain; nothing else ran.
- W a: `project error: RuntimeError: seeded` / `at tests/loguru/test_add_option_format.py:19`. Exit 1/1. The tester's call line.
- W b: `project error: ValueError: …12345` / `at …:19`. Exit 1/1. The tester's call line.
- W c: `project error: RuntimeError: seeded` / `at tests/freezegun/test_configure.py:2`. Exit 1/1. The import line.

**4. Bugs and rough edges (not scored)**

- **The count in K, M, Q and W contradicts the lines.** The lines say `blocked`, but the summary says `0 blocked · 1 file refused`. The count also drops the lost loguru cases: seed (a) whole ends `5 cases: 5 passed`. The blocked lines list the 8 functions, not the 20 cases. "refused" also clashes with FORM.md's "A refusal is the test's fault".
- **K and Q's "innermost frame outside the standard library" rule** picks a site-packages frame, printed with its absolute path.
- **T's Hint names "the exception above", but none is printed.** `--tb detail` and `--show-internals` gave no trace either (I tried them on a copy). T never names `__fixtures__.py`, and its error headers for parametrized cases carry no path.
- **T does not import a module beside the test file** (`ModuleNotFoundError`), where pytest and K/M/Q/W do. Its trace prints an oxitest internal frame from a source checkout outside the venv (`…/oxitest/python/oxitest/_bridge/_loader.py`).
- **A collection error stops the whole run in two versions.** Pytest prints `Interrupted`, exit 2, and runs no loguru test. T prints `collected 0 items`, exit 3, and runs no loguru test. K, M, Q and W go on to run the other file.

What I did not check: I did not read `run.py`, so the scores rest on the output only. Scratch copies and outputs are in `/tmp/rate.EDpvgK/blind/rater3/_review/`, with `out_<version>_<seed>_{whole,alone}.txt` per run.
