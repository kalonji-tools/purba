**Agreed candidate, waiting for a blind rating.**

The person agreed on 2026-12-18, in the session. The person decides after [How do raters who know nothing of the design score a refusal of a warning that the test does not expect, beside a run that lets the warning pass?](https://github.com/kalonji-tools/purba/issues/1631), which blocks this issue.

- **A warning that the test does not expect makes its case a project error, `[unexpected-warning]`.** The check sits in the practice tier, so a suppression with a reason lets the case run. Each warning then shows under the case's line as a suppressed verdict.
- **The warning counts wherever the case's process gives it:** as a fixture builds, in the act, in a reading, and inside a `warns` that it does not match. A warning as the module loads is a project error of the module, and blocks each test of the module.
- **Every category counts, also a category that CPython's default filters drop.** purba records each warning itself, so `PYTHONWARNINGS` no longer changes a case.
- **The refusal ranks beside `swallowed-raise`, in row 5 of [the order of a case's line](https://github.com/kalonji-tools/purba/blob/d64e92bd/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L72-L83).** It hides a failed expectation, and a raise hides it.
- **The refusal names each distinct warning, joined by `; `.** Each names the line of the test that led to it, and the place that warned.

The spec decides these, and no round settled them:

- **The name of the check is `unexpected-warning`,** its breach in kebab case.
- **The glossary gets no entry.** "Warning" is Python's word, as "exception" is.
- **The line under a refusal at the load names `# purba: suppress-module[unexpected-warning] <reason>`.** Today the line names only a test's site ([L52 of its record](https://github.com/kalonji-tools/purba/blob/d64e92bd/docs/decisions/the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it.md?plain=1#L52)).
- **A reading that a fork reads again gives one warning, not two.**
- **When the place that warned is the test's own line, the line names it once.** click's `isolated_filesystem` warns with `stacklevel=2`, so its warning points at the test.
- **No probe shows yet that execution can name the test's line of a warning.**
- **A module's suppression covers every test of the module.**

**No decision after the form settled this split.** [The decision that kept and relaxed the rules of the 1015 form](https://github.com/kalonji-tools/purba/issues/1015#issuecomment-6913308708), on 2026-11-16 after the form, guarded the warning filters because "a replaced warning filter would hide a warning that fails the case". No issue built that rule. [A test returns nothing, and the first part that sees a breach refuses it, L132](https://github.com/kalonji-tools/purba/blob/d64e92bd/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L132) now gives the guard another reason: "so a test cannot hide `PYTHONWARNINGS=error`". [A test expects a raise by raises and a warning by warns, L45](https://github.com/kalonji-tools/purba/blob/d64e92bd/docs/decisions/a-test-expects-a-raise-by-raises-and-a-warning-by-warns.md?plain=1#L45) sends each warning that a `warns` does not match on to the run.

**On `main` at `d64e92bd`, a warning that the test does not expect passes.** CPython prints it on stderr, above the case's line, once in each case. A `DeprecationWarning` prints nothing. A warning in the reading of a later expectation prints twice, since a fork reads that expectation alone. Under `PYTHONWARNINGS=error`, a warning in the act or a reading gives `raised`, one in a fixture gives a project error, and one at the load blocks the module. A library that catches `Exception` around its warning then takes another path, and the case fails.

**pytest 9.2.0 passes such a test by default, and counts the warning.** It shows a `DeprecationWarning` too, in a summary after the run: `2 passed, 2 warnings`.

**4 of 9 real suites fail a test on any warning.** click, dateutil, loguru and toolz set `filterwarnings = ["error"]` in `pyproject.toml`. They hold 6 exceptions: loguru 2 lines and toolz 1 in the configuration, and click 3 marks. Each is for a `DeprecationWarning` or a `ResourceWarning`. attrs sets `once::Warning`. pyflakes, requests, schedule and six set nothing.

**Where no suite fails on a warning, few tests give one.** With `-W always`, pyflakes gives 0 warnings in 767 tests, six 1 in 199, and schedule 0 in 40, of which 41 more skip. six's one is the `DeprecationWarning` of `tkinter.tix`. attrs and requests did not run. loguru's `test_add_option_format.py` gives 0 in 20 tests, with its configuration's filters cleared.

**The rating ports click's [`test_isolated_runner` and `test_isolated_runner_custom_tempdir`](https://github.com/pallets/click/blob/e38188e9e205005d5af5f9e59df51904c984586a/tests/test_testing.py#L572-L585).** Each uses `isolated_filesystem`, which click deprecates, to test something else, and a mark ignores the warning. The person picked them over six's `test_move_items`, which runs about 80 cases, and loguru's tests of a fork, which run threads.

**Criterion 9, "the verdict meant", stays out of the rating.** click fails every warning in its own configuration, so the meaning of click's author favours the candidate.

<details><summary>The probe on a wheel of <code>main</code> at <code>d64e92bd</code></summary>

`app.py`, `test_act.py` and `test_load.py`, with `[tool.purba]` in a `pyproject.toml` beside them:

```python
import warnings


def shout():
    warnings.warn("loud", UserWarning)
    return 1


def retire():
    warnings.warn("old", DeprecationWarning, stacklevel=2)
    return 1


def future():
    warnings.warn("soon", FutureWarning)
    return 1


def both():
    warnings.warn("loud", UserWarning)
    warnings.warn("soon", FutureWarning)
    return 1


def swallow():
    # A library that catches broadly, as many do around an optional step.
    try:
        warnings.warn("hidden", UserWarning)
    except Exception:
        return 0
    return 1


def make() -> int:
    warnings.warn("fixture", UserWarning)
    return 1
```

```python
from app import both, future, make, retire, shout, swallow

from purba import case, use, warns


# A1: a UserWarning in the act
def test_act_user() -> None:
    got = shout()
    assert got == 1


# A2: a DeprecationWarning in the act, attributed to the test module
def test_act_deprecation() -> None:
    got = retire()
    assert got == 1


# A3: a FutureWarning in the act
def test_act_future() -> None:
    got = future()
    assert got == 1


# A4: the same warning twice in one act
def test_act_twice() -> None:
    shout()
    got = shout()
    assert got == 1


# A5: a warning inside a reading
def test_reading() -> None:
    got = 1
    assert shout() == 1
    assert got == 1


# A5b: a warning inside the reading of a later expectation
def test_reading_later() -> None:
    got = 1
    assert got == 1
    assert shout() == 1


# A6: the same warning in two cases of one test
def test_cases(n: int, expected: int) -> None:
    got = shout() + n
    assert got == expected


one = case(test_cases, n=1, expected=2)
two = case(test_cases, n=2, expected=3)


# A7: a warning in a fixture
def test_fixture(v: int = use(make)) -> None:
    got = v
    assert got == 1


# A8: a warning that warns sends on, beside the one it expects
def test_warns_stray() -> None:
    with warns(UserWarning, match="^loud$"):
        both()


# A9: a library that catches broadly around a warning
def test_swallow() -> None:
    got = swallow()
    assert got == 1
```

```python
from app import shout

# L1: a warning as the module loads
shout()


def test_after_load() -> None:
    got = 1
    assert got == 1
```

`run.sh`, run with a venv of Python 3.12.15 that holds the wheel:

```bash
#!/usr/bin/env bash
# Run each probe module on the wheel of main d64e92bd, under three warning settings.
# Usage: run.sh <venv> ; writes output.txt beside this script.
set -uo pipefail
venv=$1
here=$(cd "$(dirname "$0")" && pwd)
cd "$here"
{
  "$venv/bin/python" -c 'import sys; print("python", sys.version.split()[0])'
  for mode in default error always; do
    for m in test_act.py test_load.py; do
      echo "=== PYTHONWARNINGS=${mode} purba ${m}"
      rm -rf .purba
      if [ "$mode" = default ]; then
        env -u PYTHONWARNINGS PYTHONPATH="$here" "$venv/bin/purba" "$m" 2>&1
      else
        PYTHONWARNINGS=$mode PYTHONPATH="$here" "$venv/bin/purba" "$m" 2>&1
      fi
      echo "exit=$?"
    done
  done
} >output.txt
```

`output.txt`:

```text
python 3.12.15
=== PYTHONWARNINGS=default purba test_act.py
/tmp/claude-1603-68dc11/probe/app.py:5: UserWarning: loud
  warnings.warn("loud", UserWarning)
test_act.py::test_act_user passed
test_act.py::test_act_deprecation passed
/tmp/claude-1603-68dc11/probe/app.py:15: FutureWarning: soon
  warnings.warn("soon", FutureWarning)
test_act.py::test_act_future passed
/tmp/claude-1603-68dc11/probe/app.py:5: UserWarning: loud
  warnings.warn("loud", UserWarning)
test_act.py::test_act_twice passed
/tmp/claude-1603-68dc11/probe/app.py:5: UserWarning: loud
  warnings.warn("loud", UserWarning)
test_act.py::test_reading passed
/tmp/claude-1603-68dc11/probe/app.py:5: UserWarning: loud
  warnings.warn("loud", UserWarning)
/tmp/claude-1603-68dc11/probe/app.py:5: UserWarning: loud
  warnings.warn("loud", UserWarning)
test_act.py::test_reading_later passed
/tmp/claude-1603-68dc11/probe/app.py:5: UserWarning: loud
  warnings.warn("loud", UserWarning)
test_act.py::test_cases::one passed
/tmp/claude-1603-68dc11/probe/app.py:5: UserWarning: loud
  warnings.warn("loud", UserWarning)
test_act.py::test_cases::two passed
/tmp/claude-1603-68dc11/probe/app.py:35: UserWarning: fixture
  warnings.warn("fixture", UserWarning)
test_act.py::test_fixture passed
/tmp/claude-1603-68dc11/probe/app.py:21: FutureWarning: soon
  warnings.warn("soon", FutureWarning)
test_act.py::test_warns_stray passed
/tmp/claude-1603-68dc11/probe/app.py:28: UserWarning: hidden
  warnings.warn("hidden", UserWarning)
test_act.py::test_swallow passed
11 cases: 11 passed
exit=0
=== PYTHONWARNINGS=default purba test_load.py
/tmp/claude-1603-68dc11/probe/app.py:5: UserWarning: loud
  warnings.warn("loud", UserWarning)
test_load.py::test_after_load passed
1 case: 1 passed
exit=0
=== PYTHONWARNINGS=error purba test_act.py
test_act.py::test_act_user raised: UserWarning: loud
    raised in shout() at app.py:5
test_act.py::test_act_deprecation raised: DeprecationWarning: old
    raised in retire() at app.py:10
test_act.py::test_act_future raised: FutureWarning: soon
    raised in future() at app.py:15
test_act.py::test_act_twice raised: UserWarning: loud
    raised in shout() at app.py:5
test_act.py::test_reading raised: UserWarning: loud
    raised in shout() at app.py:5
test_act.py::test_reading_later raised: UserWarning: loud
    raised in shout() at app.py:5
test_act.py::test_cases::one raised: UserWarning: loud
    raised in shout() at app.py:5
test_act.py::test_cases::two raised: UserWarning: loud
    raised in shout() at app.py:5
test_act.py::test_fixture project error: make raised UserWarning: fixture
    raised in make() at app.py:35
test_act.py::test_warns_stray failed
    the cleanup of the with at line 63 raised FutureWarning: soon
test_act.py::test_swallow failed
    assert got == 1
      expected  1
      reading   0
11 cases: 2 failed, 8 raised, 1 blocked; 1 project error
rerun 2 failed, 8 raised, 1 blocked: purba @.purba/failed.q
exit=1
=== PYTHONWARNINGS=error purba test_load.py
test_load.py project error: UserWarning: loud
test_load.py::test_after_load blocked: test_load.py did not load
1 case: 1 blocked; 1 project error
rerun 1 blocked: purba @.purba/failed.q
exit=4
=== PYTHONWARNINGS=always purba test_act.py
/tmp/claude-1603-68dc11/probe/app.py:5: UserWarning: loud
  warnings.warn("loud", UserWarning)
test_act.py::test_act_user passed
/tmp/claude-1603-68dc11/probe/test_act.py:14: DeprecationWarning: old
  got = retire()
test_act.py::test_act_deprecation passed
/tmp/claude-1603-68dc11/probe/app.py:15: FutureWarning: soon
  warnings.warn("soon", FutureWarning)
test_act.py::test_act_future passed
/tmp/claude-1603-68dc11/probe/app.py:5: UserWarning: loud
  warnings.warn("loud", UserWarning)
/tmp/claude-1603-68dc11/probe/app.py:5: UserWarning: loud
  warnings.warn("loud", UserWarning)
test_act.py::test_act_twice passed
/tmp/claude-1603-68dc11/probe/app.py:5: UserWarning: loud
  warnings.warn("loud", UserWarning)
test_act.py::test_reading passed
/tmp/claude-1603-68dc11/probe/app.py:5: UserWarning: loud
  warnings.warn("loud", UserWarning)
/tmp/claude-1603-68dc11/probe/app.py:5: UserWarning: loud
  warnings.warn("loud", UserWarning)
test_act.py::test_reading_later passed
/tmp/claude-1603-68dc11/probe/app.py:5: UserWarning: loud
  warnings.warn("loud", UserWarning)
test_act.py::test_cases::one passed
/tmp/claude-1603-68dc11/probe/app.py:5: UserWarning: loud
  warnings.warn("loud", UserWarning)
test_act.py::test_cases::two passed
/tmp/claude-1603-68dc11/probe/app.py:35: UserWarning: fixture
  warnings.warn("fixture", UserWarning)
test_act.py::test_fixture passed
/tmp/claude-1603-68dc11/probe/app.py:21: FutureWarning: soon
  warnings.warn("soon", FutureWarning)
test_act.py::test_warns_stray passed
/tmp/claude-1603-68dc11/probe/app.py:28: UserWarning: hidden
  warnings.warn("hidden", UserWarning)
test_act.py::test_swallow passed
11 cases: 11 passed
exit=0
=== PYTHONWARNINGS=always purba test_load.py
/tmp/claude-1603-68dc11/probe/app.py:5: UserWarning: loud
  warnings.warn("loud", UserWarning)
test_load.py::test_after_load passed
1 case: 1 passed
exit=0
```

</details>

<details><summary>pytest 9.2.0 on the same warnings</summary>

`test_p.py`, beside the same `app.py` and a `pytest.ini` that holds only `[pytest]`:

```python
from app import shout, retire


def test_user():
    assert shout() == 1


def test_dep():
    assert retire() == 1
```

The last 14 lines of `python -m pytest -p no:cacheprovider test_p.py`:

```text

test_p.py ..                                                             [100%]

=============================== warnings summary ===============================
test_p.py::test_user
  /tmp/claude-1603-68dc11/pytest/app.py:5: UserWarning: loud
    warnings.warn("loud", UserWarning)

test_p.py::test_dep
  /tmp/claude-1603-68dc11/pytest/test_p.py:9: DeprecationWarning: old
    assert retire() == 1

-- Docs: https://docs.pytest.org/en/stable/how-to/capture-warnings.html
======================== 2 passed, 2 warnings in 0.00s =========================
```

</details>

<details><summary>The count of warnings in the suites that set no filter</summary>

The clones sit at the commits of [the cost of the rules, projects.txt](https://github.com/kalonji-tools/purba/blob/8e712dbf/prototypes/1015-rules-cost/projects.txt). `run.sh` copies each clone, installs it beside pytest 9.2.0, and runs it with `warncount.py`, a plugin that writes one row for each warning that pytest records.

```python
"""pytest plugin: tally each warning that pytest records, by phase and test.

Load with `-p warncount`; writes WARNCOUNT_OUT (one row per warning).
A warning inside pytest.warns / recwarn / deprecated_call is caught there
and never reaches this hook, so each row is a warning the test did not catch.
"""

import os

ROWS = []


def pytest_warning_recorded(warning_message, when, nodeid, location):
    ROWS.append(
        "\t".join(
            [
                when,
                nodeid or "-",
                warning_message.category.__name__,
                f"{os.path.basename(warning_message.filename)}:{warning_message.lineno}",
                str(warning_message.message).splitlines()[0][:120],
            ]
        )
    )


def pytest_unconfigure(config):
    with open(os.environ["WARNCOUNT_OUT"], "w") as out:
        out.write("\n".join(ROWS) + ("\n" if ROWS else ""))
```

```bash
#!/usr/bin/env bash
# Run the suites that set no `filterwarnings = error`, with every category shown,
# and tally the warnings no test caught. Clones are copied, never edited in place.
# Then run loguru's test_add_option_format.py the same way, with its own filters cleared.
# Usage: run.sh <dir holding the pinned clones>
set -uo pipefail
src=$1
here=$(cd "$(dirname "$0")" && pwd)
cd "$here"
for p in pyflakes six schedule loguru; do
  rm -rf "work/$p" && mkdir -p work && cp -r "$src/$p" "work/$p"
  [ -d "venv-$p" ] || uv venv -q -p 3.12 "venv-$p"
  extra=()
  [ "$p" = loguru ] && extra=(freezegun)
  uv pip install -q --python "venv-$p/bin/python" pytest==9.2.0 "${extra[@]}" "./work/$p" >"install-$p.log" 2>&1 || echo "install $p failed"
  args=()
  [ "$p" = loguru ] && args=(-o filterwarnings= tests/test_add_option_format.py)
  (cd "work/$p" && WARNCOUNT_OUT="$here/rows-$p.tsv" PYTHONPATH="$here" \
    "$here/venv-$p/bin/python" -m pytest -q -p no:cacheprovider -p warncount -W always "${args[@]}" >"$here/pytest-$p.txt" 2>&1)
  echo "$p exit=$? rows=$(wc -l <"rows-$p.tsv") $(tail -1 "pytest-$p.txt")"
done
```

Its output:

```text
pyflakes exit=0 rows=0 767 passed, 29 skipped in 0.76s
six exit=0 rows=1 199 passed, 1 skipped, 1 warning in 0.17s
schedule exit=0 rows=0 40 passed, 41 skipped in 0.18s
loguru exit=0 rows=0 20 passed in 0.05s
```

The one row, from six:

```text
runtest	test_six.py::test_move_items[tkinter_tix]	DeprecationWarning	six.py:87	The Tix Tk extension is unmaintained, and the tkinter.tix wrapper module is deprecated in favor of tkinter.ttk
```

</details>
