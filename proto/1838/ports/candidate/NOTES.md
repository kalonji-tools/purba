# Notes on the activesoup port

## Where the port differs

- **One server per case, not one per session.** The form has no session scope ("the runner calls each factory once in each case"), and a fixture cannot yield. So `localwebserver` is a `Samples` stock: `sample()` starts the server, `discard()` stops it. A server started at the module top gives a `[process-left-alive]` project error in each case.
- **`fingerprint()` returns `is_alive()`.** The runner refuses a `Samples` stock without `Fingerprints`. The server keeps no state that a request changes.
- **The conftest code is in the test file.** The runner's `sys.path` holds neither the test folder nor the run folder: `from helper_mod import X` and `from tests.helper_mod import X` both gave `ModuleNotFoundError`.
- **`pytest.fail` became `raise RuntimeError`.** The "terminated" check moved above the `try`, so it still escapes `except Exception`.
- **`from activesoup import driver` runs inside `warnings.catch_warnings()`.** requests and urllib3 change the warning filters as they load.
- Each input defaults to `use(localwebserver)`.

## Rules missing, wrong or unclear

- **Missing:** a module's load may not change the warning filters. The rules forbid this only in "the act". Output: `project error: [hook-replaced] the module replaced the warning filters as it loaded, and a test keeps the filters that the run began with`. Every import of requests does this.
- **Missing:** how to import "a helper module, wherever it sits". No import of one works.
- **Unclear:** a `Samples` stock "is never compared", but must have `Fingerprints`: `[stock-without-fingerprints] … add Fingerprints`.
- **Wrong:** "a parameter with a default may be left out". Output: `[default-with-cases] test_path has cases, so each case names each input: drop the default`.
- **Wrong:** a passing case's output is shown. Flask's log and `print(e)` appear above each `passed` line.
- **Wrong:** the report. Lines say `passed`, not `✓`. A 1.2 s case showed no time. The count has no seed and no slowest case. `--seed 3` gave `invocation error: usage: purba [<query>]`. A verdict `raised` exists (`1 case: 1 raised`).
- **Missing:** `pyproject.toml` must hold `[tool.purba]` (`no pyproject.toml holds [tool.purba]`). The rules do not name `[tool.purba.tags]` or `# purba: tag[…]`; I added no tags.

## Surprises

- The runner writes `.purba/failed.q` into the folder that it watches.
- Each case reports `⚠ line N reads the private name _raw_response`. The original check reads it, so I kept it.
