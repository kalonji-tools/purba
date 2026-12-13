All six versions caught every seed and exited non-zero. What separates them is how close the report gets you to the line you have to change. The original pytest and PORT_M point to that line, or to both ends of the call chain, on all three seeds. PORT_W names only the frame that raised. That frame is the exact line in seeds (a) and (c), but in (b) it is a line inside loguru. PORT_K names only the top-of-file line that was running, so you have to take one more step to find the raise. PORT_T (oxitest) names the fixture for (a) and (b), but prints neither the exception type nor a line number. PORT_Q prints the exception and nothing else.

How I placed the seeds:
- **No docstring in the original freezegun file:** `import seeded` went in at line 1.
- **Docstring in PORT_T's `reset_logger`:** the seed went right after it, as the first statement.
- **PORT_T seed (c):** with `seeded.py` beside the test file, the run raised `ModuleNotFoundError: No module named 'seeded'`. I moved `seeded.py` to the root of the copy, and 8c scores that second run, where it raised `RuntimeError`.
- **Every other version found `seeded.py` beside the test file.**

## 1. Scores

| Version | 8a (`raise` in reset_logger) | 8b (`remove(12345)`, ValueError inside loguru) | 8c (`import seeded` raises) |
|---|---|---|---|
| ORIGINAL_pytest | **5** — `> raise RuntimeError("seeded")` / `tests/loguru/conftest.py:9: RuntimeError`, under "ERROR at setup of …" | **4** — `> loguru.logger.remove(12345)` at `tests/loguru/conftest.py:9`, then `E ValueError: There is no existing handler with id 12345`. All of it is there, but buried in 970 lines | **5** — `tests/freezegun/test_configure.py:1: in <module> import seeded` → `tests/freezegun/seeded.py:1: in <module> raise RuntimeError("seeded")` |
| PORT_K | **4** — `project error: RuntimeError: seeded` / `at tests/loguru/test_add_option_format.py:19`, which is the `reset_logger()` call, not the raise at :11 | **3** — `ValueError: There is no existing handler with id 12345` / `at …:19`. Neither line 11 nor the loguru frame is named | **4** — `RuntimeError: seeded` / `at tests/freezegun/test_configure.py:3`, the `import seeded` line. seeded.py is not named |
| PORT_M | **5** — `at …:19` plus `raised in reset_logger() at tests/loguru/test_add_option_format.py:11` | **4** — `at …:19` plus `raised in remove() at /tmp/…/site-packages/loguru/_logger.py:1109`. Both ends of the chain, but line 11 is never named | **5** — `at tests/freezegun/test_configure.py:3` plus `raised in <module>() at tests/freezegun/seeded.py:1` |
| PORT_Q | **2** — `tests/loguru/test_add_option_format.py project error: RuntimeError: seeded`, with no line or function | **2** — `project error: ValueError: There is no existing handler with id 12345`, with no location | **2** — `tests/freezegun/test_configure.py project error: RuntimeError: seeded`, with no line and no seeded.py |
| PORT_T | **3** — `Error in fixture 'reset_logger': seeded` + "Hint: … the error is in setup (before yield)". No type, file or line | **3** — `Error in fixture 'reset_logger': There is no existing handler with id 12345`. No ValueError and no line | **4** (after moving seeded.py to root) — traceback `test_configure.py", line 8 … import seeded` → `seeded.py", line 1 … raise RuntimeError("seeded")`. It carries a runner-internal `_loader.py` frame, and the whole run says only `collected 0 items` |
| PORT_W | **5** — `raised in reset_logger() at tests/loguru/test_add_option_format.py:11` | **3** — only `raised in remove() at /tmp/…/loguru/_logger.py:1109`, which points into the library, not the tester's file | **4** — `raised in <module>() at tests/freezegun/seeded.py:1`. The import at test_configure.py:3 is left for you to infer |

No version ran a seed and reported nothing wrong, so no score is n/a.

## 2. Per version

**ORIGINAL_pytest**
- Strong: each error block shows the source text of the failing line (`> loguru.logger.remove(12345)`) with `file:line`, and "ERROR at setup of" says the tests never ran. For (c) it gives the whole import chain.
- Weak: the same block repeats for all 20 items. In (b) each block also prints loguru's full `remove()` source and docstring, which makes 970 lines in total. In the summary the type is cut off, as in `- Va...`.

**PORT_K**
- Strong: one error block per file, with the type, the message and the line of the test file that was running (`at …:19`, `at …:3`).
- Weak: that line is the caller, never the raise. In (a) and (b) it points to `reset_logger()` at :19, and you still have to open the function. It never names seeded.py.

**PORT_M**
- Strong: it gives two lines, where the load was and where the raise was. That pinpoints (a) as `reset_logger() … :11` and (c) as `<module>() at …/seeded.py:1`.
- Weak: in (b) the innermost frame outside the standard library is loguru's `_logger.py:1109`, so line 11, the `remove(12345)` call to change, is never named.

**PORT_Q**
- Strong: the type and message are exact, the file is named, and every test is listed as blocked.
- Weak: there is no location at all. The line is the same shape for all three seeds, so you cannot tell a reset bug from an import failure.

**PORT_T**
- Strong: it names the fixture and the phase ("the error is in setup (before yield)"), and shows each case's inputs. For (c) it gives a real traceback.
- Weak: for fixture errors it prints no exception type and no file or line. The Hint says "the exception above", but nothing is above it. Even `--tb detail --show-locals` printed the same two lines.

**PORT_W**
- Strong: one line names the function and line of the raise. That is exact for (a) and for (c).
- Weak: in (b) the frame it chose is inside loguru (`remove() at …/site-packages/loguru/_logger.py:1109`), so nothing points to the tester's own file. In (c) it does not name the `import seeded` line.

## 3. The seeds as run

Each version gave the same exit code for the whole run and the seeded file alone.

**ORIGINAL_pytest**
- **8a, exit 1/1:** "ERROR at setup of test_format[a-…]" … `> raise RuntimeError("seeded")` / `tests/loguru/conftest.py:9: RuntimeError` ×20. The whole run ends "5 passed, 20 errors". This told me the exact line, the type, and that the error was in setup.
- **8b, exit 1/1:** `> loguru.logger.remove(12345)` / `tests/loguru/conftest.py:9:`, then loguru's `remove()` source, `E ValueError: There is no existing handler with id 12345` / `…/loguru/_logger.py:1109: ValueError` ×20. This told me the exact line, under a lot of noise.
- **8c, exit 2/2:** `ERROR collecting tests/freezegun/test_configure.py` / `test_configure.py:1: in <module> import seeded` / `seeded.py:1: in <module> raise RuntimeError("seeded")`. The whole run shows "collected 20 items / 1 error … Interrupted: 1 error during collection". This told me the full chain, and that the run stopped.

**PORT_K**
- **8a, exit 1/1:** `project error: RuntimeError: seeded` / `at tests/loguru/test_add_option_format.py:19`, then 8× `::test_… blocked: … did not load`. This told me the call site and the type.
- **8b, exit 1/1:** `project error: ValueError: There is no existing handler with id 12345` / `at …:19`. This told me the call site and loguru's message.
- **8c, exit 1/1:** `project error: RuntimeError: seeded` / `at tests/freezegun/test_configure.py:3`, then 3× blocked. This told me the import line.

**PORT_M**
- **8a, exit 1/1:** `at …:19` / `raised in reset_logger() at tests/loguru/test_add_option_format.py:11`. This told me the call site and the raise line.
- **8b, exit 1/1:** `at …:19` / `raised in remove() at /tmp/rate.EDpvgK/venv-rater1/…/loguru/_logger.py:1109`. This told me the call site and the library frame.
- **8c, exit 1/1:** `at tests/freezegun/test_configure.py:3` / `raised in <module>() at tests/freezegun/seeded.py:1`. This told me the full chain.

**PORT_Q**
- **8a, exit 1/1:** `tests/loguru/test_add_option_format.py project error: RuntimeError: seeded`, then blocked lines. This told me the type and the file only.
- **8b, exit 1/1:** `project error: ValueError: There is no existing handler with id 12345`. This told me the type and loguru's message only.
- **8c, exit 1/1:** `tests/freezegun/test_configure.py project error: RuntimeError: seeded`. This told me the type only, with no sign it came from an import.

**PORT_T**
- **8a, exit 1/1:** `EEEEEEEEEEEEEEEEEEEE.....`, then ×20 `└ Error in fixture 'reset_logger': seeded` + Hint. The summary is "20 errors · 5 passed", or "20 errors" alone. This told me the fixture, the setup phase and the message.
- **8b, exit 1/1:** ×20 `Error in fixture 'reset_logger': There is no existing handler with id 12345`. This told me the fixture and the message.
- **8c beside the test file, exit 3/3:** `ModuleNotFoundError: No module named 'seeded'`.
- **8c at the root, exit 3/3:** `collected 0 items` / `collection error in …/test_configure.py:` / `File "…/oxitest/_bridge/_loader.py", line 277` / `test_configure.py", line 8 … import seeded` / `seeded.py", line 1 … raise RuntimeError("seeded")` / `1 collection error`. This told me the full chain.

**PORT_W**
- **8a, exit 1/1:** `project error: RuntimeError: seeded` / `raised in reset_logger() at …:11`. This told me the raise line.
- **8b, exit 1/1:** `raised in remove() at /tmp/…/loguru/_logger.py:1109`. This told me only the library frame.
- **8c, exit 1/1:** `raised in <module>() at tests/freezegun/seeded.py:1`. This told me the raise line, but not the import.

## 4. Bugs and rough edges (not scored)

- **K, M, Q, W summary contradicts the body:** the body lists 8 tests as `blocked`, but the summary says `0 blocked · 1 file refused`. The alone run says `0 cases`. The 20 lost cases are never counted.
- **K, M, Q, W summary uses the wrong word:** it says "file refused", but FORM.md says a refusal is "the test's fault" and calls this a "project error".
- **K, M, Q, W name tests, not cases:** the blocked lines name the 8 tests, never the 20 cases.
- **PORT_T cannot import beside the test file:** a module beside the test file raised `ModuleNotFoundError`, so the test's folder is not on `sys.path`.
- **PORT_T whole run hides dropped tests:** with a collection error it shows `collected 0 items`, and the 20 loguru tests never ran without being named. pytest drops them too, but it says "Interrupted".
- **PORT_T traceback leaves the rating folder:** its first frame is a runner-internal path outside the rating folder (`/home/…/oxitest/python/oxitest/_bridge/_loader.py`), which suggests an editable install.
- **PORT_T Hint points at nothing:** "check … the exception above" refers to an exception that is never printed.
- **pytest (b) is very long:** 970 lines, because loguru's `remove()` docstring is printed 20 times.

Scratch work (setup script, run script, all outputs `out.<version>_<seed>.{whole,alone}.txt`, and the seeded copies) is in `/tmp/rate.EDpvgK/blind/rater1/_review/`.

I did not check: colour output, or runs with a fixed `--seed`.
Risk: the PORT_T 8c score rests on a run with `seeded.py` moved to the folder root. Where it was told to go, beside the test file, PORT_T reports `ModuleNotFoundError` instead.
