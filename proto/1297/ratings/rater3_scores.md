Q, R and S contain the same purba port, byte for byte. `diff -r` finds only one difference: the wording of the rerun line (RERUN.md:19). So they score the same on criteria 1–7 and differ only on criterion 8. T is the oxitest port. Every command below was run on copies under `_review/`.

The main finding is about re-running failures. pytest and oxitest both stop the whole run when one file fails to import. purba keeps going: it marks the two affected cases "blocked", reports the two real failures, and prints a command you can paste to re-run all four. On the other criteria, T is the port that stays closest to the original. The purba port is plain Python with no framework imports, but its rules forced odd code such as `assert a - b == 0`.

**1. Scores** (5 = best; for both complexity rows, 5 = simplest)

| Version | Read | Clarity | Ease | Cx tester | Cx impl | Min test | Fidelity | Rerun |
|---|---|---|---|---|---|---|---|---|
| ORIGINAL (pytest) | 4 | 3 | 4 | 3 | 2 | 5 | reference | 2 |
| Q (purba, bare `purba @.purba/failed.q`) | 4 | 3 | 3 | 3 | 3 | 5 | 3 | 4 |
| R (purba, `rerun 2 failed, 2 blocked: …`) | 4 | 3 | 3 | 3 | 3 | 5 | 3 | 5 |
| S (purba, `rerun the 4 failures: …`) | 4 | 3 | 3 | 3 | 3 | 5 | 3 | 4 |
| T (oxitest) | 3 | 4 | 4 | 2 | 2 | 4 | 4 | 2 |

**2. Per version**

- **ORIGINAL**
  - Strongest: the most compact. The format file is 67 non-blank lines plus a 22-line conftest, and adding a case took one line.
  - Weakest: on screen, a test's intent is hard to read. Ids such as `test_format[e-<lambda>-e]` and `test_invalid_format[format2]` say little.
  - Also: one failed import ends the run ("Interrupted: 1 error during collection"), so the two broken tests never ran.
  - Checkers already report 10 problems (ty) and 11 errors (pyright) in the conftest before any change.
- **Q, R, S (purba)**
  - Strongest: no framework imports, and each test reads straight down. Failures print clearly, e.g. `expected 'Error?\n' / reading 'Error!\n'`. Rule errors name the rule and the line, e.g. `[computed-expected] line 34 computes expected`.
  - Weakest: the rules forced odd code.
    - `assert psutil.cpu_count() - value == 0` (test_linux.py:22). When it fails it prints only the difference: `expected >= 1000 / reading 0`.
    - A small `raised(...)` helper stands in for pytest.raises. If loguru stops raising, purba reports a project error ("line 145 reaches line 39 of raised, which did not run") and exits 4, instead of reporting a failure.
  - The file is long and repetitive: 222 lines, 21 calls to `make_writer()`, and `class F` written out twice.
  - pyright reports 29 errors on the port, and each new test adds one more about `writer.read`.
- **T (oxitest)**
  - Strongest: the closest copy of the originals. Every assert carries an intent message. ty passes cleanly, and pyright reports only the 2 sysinfo errors the original also has. ty caught my typo `expectd=` in a case.
  - Weakest: ceremony.
    - A `TYPE_CHECKING`/`else` block (lines 48–56) exists only because oxitest reads type hints when it collects tests.
    - The `__fixtures__.py:22` line is 164 characters, because it carries a separate ignore comment for each checker.
    - Four dataclasses, one per parametrised test.
  - If a case field name does not match the test's parameter name, no checker notices. At run time the error points inside oxitest (`_runners.py:160`).

**3. Criterion 8, one line each**

- **ORIGINAL: 2.** Runs 1 and 2 (`pytest --lf`) both stopped with "Interrupted: 1 error during collection". The output never mentions `--lf`; I found it in `--help`. Run 3 re-ran all 23 items. Same from `tests/`.
- **Q: 4.** Ran the other 20 cases and wrote `.purba/failed.q`. Then 4 cases re-ran, then 1. The command I typed, `purba @.purba/failed.q`, was copied from the output and worked from the root and from `tests/`. The line does not say what it is for.
- **R: 5.** `rerun 2 failed, 2 blocked: purba @.purba/failed.q`, then `rerun 1 failed: …`. It matches the count line and works from `tests/`.
- **S: 4.** `rerun the 4 failures: …` calls the 2 blocked cases failures, while the count line says "2 failed, 2 blocked". Otherwise it works like R.
- **T: 2.** "collected 0 items" and exit 3: none of the 22 other tests ran. The output never mentions `--lf`; I found it in `oxitest run --help`. The first useful `--lf` run silently re-ran all 23, because the aborted runs wrote no cache. Same from `tests/`.

**4. Ranking**

Weights: Readability 15, Clarity 15, Ease 15, Tester complexity 10, Implementation complexity 5, Min test 5, Fidelity 20, Rerun 15. The original has no fidelity score, so its other weights were rescaled to total 100.

| Rank | Version | Weighted score |
|---|---|---|
| 1 | R | 3.55 |
| 2 (tie) | Q | 3.40 |
| 2 (tie) | S | 3.40 |
| 4 (tie) | T | 3.25 |
| 4 (tie) | ORIGINAL | 3.25 |

T wins on fidelity and clarity. The purba builds win on readability and on re-running failures.

**5. Minimum working test** (all saved under `_review/min_*/tests/test_min.py`, all passed)

| Version | Non-blank lines | Imports | What the tester must know |
|---|---|---|---|
| ORIGINAL | 5 | 1 (`logger`) | `logger`, the `writer` fixture that conftest injects by name, `.read()`, the `test_` prefix |
| Q, R, S | 6 | 1 | `logger`, `test_`; `written = []` with `written.append` as the sink; the last assert must compare with a literal, and `["a\n"]` was accepted |
| T | 6 | 1 | `logger`, `test_`; the assert needs a message — my first try aborted with "bare-assert line 8", exit 3 |

**Ease of use, as measured**

| Version | New `test_format` case | New test (`{extra[user]}`) | Runs to green |
|---|---|---|---|
| ORIGINAL | 1 line | 4 lines | 1 |
| Q, R, S | a new 5-line function | 5 lines | 1 |
| T | 1 line | 4 lines | 2 |

- purba refused a loop over a table of cases (`[assert-before-expectation]`), so every case has to be a new function.
- T's first run aborted on the missing assert message, and `--tips` added no hint.
- T's errors when cases are wrong: tuple cases give a clear message ("case values must be dicts, frozen dataclass instances…"); a field/parameter name mismatch gives a TypeError from inside oxitest.

**Fidelity details**

Q, R and S check differently:
- `cpu_online` dropped the `if` and uses `[-1]`. It now checks a 1-CPU machine, which the original skipped. On a list like "0-3,5-7" it would expect 8 CPUs, where the original raised ValueError.
- The skips for missing `/sys` files are gone, so those tests would raise instead.
- Failed subtractions hide both values.
- A "did not raise" regression becomes a project error instead of a failure.
- In `test_osx`, `sh`/`sysctl` lost the `int`→`str` fallback and the stdout+stderr in the error.

T checks differently:
- `sysctl` dropped the `LC_NUMERIC`/`LC_TIME` override and strips every trailing newline instead of one.
- An exception in the fixture's teardown only adds a warning. I confirmed it: "20 passed, 20 warnings", exit 0.

**6. Bugs and rough edges (not scored)**

- **purba**
  - Deleting a file named in `[tool.purba.platform]` makes every run fail with "tests/sysinfo/test_osx.py names no test". The message does not say the bad term comes from `pyproject.toml`.
  - purba does not capture stderr, and oxitest did not either: loguru's default log line appeared in both runners' output. pytest captured it.
- **oxitest**
  - `-vv` prints the same dots as a plain run.
  - `-E 'name(float)'` with case names gives "no tests ran" and exit 0.
- **pytest**
  - `--lf` prints "1 known failures not in selected tests", but the failure is a module it did select.
- **Notes and brief**
  - The brief says 9 tests; the original file has 8 test functions (20 items).
  - T's NOTES say "ty and pyright are clean". That holds only for the format file.
  - Q's NOTES say `test_add_option_format.py` "is unchanged", which is not true when compared with the original.

I did not read purba's or oxitest's source, because it is outside my folder; the implementation scores come from the rules sheets and from how the runners behaved. The two macOS tests cannot run on this Linux machine, so they are unverified.
