## Resolved

**Yes. Execution refuses a fixture whose function yields, before fixtures builds the first input of the case. The refusal has no name, and its line says what to write instead.** The person decided this on 2026-12-13, in two rounds on this issue.

1. **Execution sees it, by the function.** Before fixtures builds the first input of a case, execution checks each fixture that the case reaches, as it does for [an async fixture, L46](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md?plain=1#L46). It refuses the case when one is a generator function. A `yield` in a branch that never runs makes a generator function too. So fixtures builds no input, and no stock, for such a case.
2. **Selection does not see it.** Selection imports no test file, so it cannot learn which fixture a `use(…)` names ([the record of a test that returns nothing, L113](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L113)). The fixture can sit in another module.
3. **Execution does not check the value.** A value that is a generator is an iterator, which a test can read in a parameter ([L82](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L82)).
4. **The refusal has no name.** The case is a [project error](https://github.com/kalonji-tools/purba/blob/74bd5cb6/CONTEXT.md#project-error), as the case of an async fixture is ([L48](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md?plain=1#L48)). A suppression would give the test the generator, and purba would still run nothing after the `yield`.
5. **The line names the fixture, its input, and the two ways out:**

   ```text
   tests/test_db.py::test_insert project error: temp_db, the fixture of db, yields, and purba runs nothing after a yield: return the value, or make temp_db the fixture of a stock
   ```

   A deeper fixture names the fixture that uses it: `temp_db, the fixture of db through app, yields, …`. A case that reaches two such fixtures names each, on its one line.
6. **A fixture under `@contextmanager` passes the check.** Its function is no generator function, so the test gets a context manager, which the test can enter by `with`.
7. **One new record holds this.** [Write the record that execution refuses a fixture whose function yields](https://github.com/kalonji-tools/purba/issues/1507) writes it.

| fact that the person weighed | source |
|---|---|
| a `yield` in the body of a function makes it a generator function; a call of it returns a generator, and runs none of the body | [Python's reference](https://docs.python.org/3/reference/expressions.html#yield-expressions) |
| the fixture of an input that is not a stock has no step after its case; the record rejects "any fixture may `yield`, and fixtures runs the rest after its case" | [the record of a fixture's undo, L44](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md?plain=1#L44), [L23](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md?plain=1#L23) |
| execution checks each fixture that a case reaches before fixtures builds the first input, and refuses an async fixture with no name | [the record of an async fixture, L46-L48](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md?plain=1#L46-L48) |
| selection refuses a test with a `yield` in its own body | [the record of a test that returns nothing, L76](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L76) |
| the 1015 runner calls a fixture that yields, and takes the generator as the input; the rest after the `yield`, and a `finally` around it, ran in none of the 5 cases that reach such a fixture | [`run.py` L2207 at `a112c624`](https://github.com/kalonji-tools/purba/blob/a112c624/prototypes/1015-form/run.py#L2207), the probe below |
| the 1015 runner fails a case when the value does not fit the type that the test declares, and passes an input with no type; no record on `main` checks the type of an input | [`run.py` L2482-L2500 at `a112c624`](https://github.com/kalonji-tools/purba/blob/a112c624/prototypes/1015-form/run.py#L2482-L2500), the probe below |
| pyright 1.1.414 in strict mode flags `db: Path = use(temp_db)`, since `use(f)` gives what `f` returns, `Iterator[Path]`; it flags an input with no type only because it has no type | [`cases.py` L303 at `a112c624`](https://github.com/kalonji-tools/purba/blob/a112c624/prototypes/1015-form/cases.py#L303), the probe below |
| `inspect.isgeneratorfunction` gives `False` for a function under `@contextmanager`, and `True` after `inspect.unwrap` | the probe below |

The options that the person rejected:

- **Execution checks the value after the call.** It catches a fixture that returns the generator of another. Fixtures builds each input of the fixture first, and execution refuses a fixture that returns `(x for x in …)`.
- **No refusal.** The test gets the generator. A test whose input has no type passed in the 1015 runner, and the rest after the `yield` never ran.
- **Selection refuses it.** Selection imports no test file, so it cannot learn which fixture a `use(…)` names.
- **A strict check with a name, `fixture-yields`, in the practice tier.** A suppression would give the test the generator, and purba would still run nothing after the `yield`.
- **The line names the breach alone:** `temp_db, the fixture of db, yields`. The tester then guesses what to write.
- **Execution unwraps a decorated fixture, and refuses a generator function under it.** It refuses a context manager that the test enters by `with`, and it needs the decorator to set `__wrapped__`.

The costs that the person accepted, for the record's Downside:

- **A fixture that yields values for the test to read is refused.** The tester returns `iter([…])` or a generator expression.
- **A fixture that returns the generator of another fixture passes the check.** The test gets the generator, and the rest after the `yield` never runs.
- **A fixture under `@contextmanager` passes the check.** Where the test does not enter it, the rest after the `yield` never runs. Only a type checker flags it, and only where the test declares the type of the input.
- **Execution finds such a fixture in the process of a case, and not before the run.** purba prints the refusal for each case of the test, as it does for an async fixture.
- **No record says what purba does with a stock whose method yields.** [Wayfinder: fixtures, the part that builds each input a test names](https://github.com/kalonji-tools/purba/issues/1435) carries the bases of a stock, and asks it there.

Not checked:

- How many fixtures of the 9 pinned suites yield. This issue cites flaskr and loguru alone.
- A fixture under a decorator other than `@contextmanager`.
- A CPython other than 3.12.15.

<details>
<summary>The probe</summary>

CPython 3.12.15, the 1015 runner and `cases.py` at `a112c624`, pyright 1.1.414 through `uvx`.

```text
$ python --version
Python 3.12.15

$ run.py test_yield.py   (1015 runner, a112c624)
── test_yield.py
 test_uses_the_path  (test_yield.py:8)
   ✗ test_uses_the_path › inputs   test_yield.py:8
       what      the fixture of db gives a generator, and the test declares Path
   ⊘ test_uses_the_path › db.read_text() == 'x'   blocked: an input was not built
       random was seeded for this case; python run.py --seed 457385 test_yield.py repeats it
 test_passes_it_along  (test_yield.py:13)
   ✗ test_passes_it_along › inputs   test_yield.py:13
       what      the fixture of db gives a generator, and the test declares Path
   ⊘ test_passes_it_along › len(config) == 1   blocked: an input was not built
       random was seeded for this case; python run.py --seed 457385 test_yield.py repeats it
 test_finally  (test_yield.py:18)
   ✗ test_finally › inputs   test_yield.py:18
       what      the fixture of db gives a generator, and the test declares Path
   ⊘ test_finally › len(config) == 1   blocked: an input was not built
       random was seeded for this case; python run.py --seed 457385 test_yield.py repeats it
 test_iterator  (test_yield.py:23)
   ✓ test_iterator › list(ls) == ['a', 'b']   ['a', 'b']
 test_managed  (test_yield.py:27)
   ✗ test_managed › inputs   test_yield.py:27
       what      the fixture of db gives a _GeneratorContextManager, and the test declares Path
   ⊘ test_managed › db.read_text() == 'x'   blocked: an input was not built
       random was seeded for this case; python run.py --seed 457385 test_yield.py repeats it
 test_untyped  (test_yield.py:32)
   ✓ test_untyped › len(config) == 1   1
══ 6 cases: 2 passed · 4 failed · 0 refused · 0 blocked   (2 checks held) · seed 457385 · slowest test_iterator (test_yield.py:23) 0.01 s

$ cat rest.log   (each line = the rest of a fixture ran)
(end of rest.log)

$ pyright 1.1.414 (strict) test_yield.py library.py
probe/library.py
  probe/library.py:34:2 - error: The function "contextmanager" is deprecated
    Annotating the return type as `-> Iterator[Foo]` with `@contextmanager` is deprecated. Use `-> Generator[Foo]` instead. (reportDeprecated)
probe/test_yield.py
  probe/test_yield.py:8:35 - error: Expression of type "Iterator[Path]" cannot be assigned to parameter of type "Path"
    "Iterator[Path]" is not assignable to "Path" (reportArgumentType)
  probe/test_yield.py:13:37 - error: Expression of type "Iterator[Path]" cannot be assigned to parameter of type "Path"
    "Iterator[Path]" is not assignable to "Path" (reportArgumentType)
  probe/test_yield.py:18:29 - error: Expression of type "Iterator[Path]" cannot be assigned to parameter of type "Path"
    "Iterator[Path]" is not assignable to "Path" (reportArgumentType)
  probe/test_yield.py:27:29 - error: Expression of type "_GeneratorContextManager[Path, None, None]" cannot be assigned to parameter of type "Path"
    "_GeneratorContextManager[Path, None, None]" is not assignable to "Path" (reportArgumentType)
  probe/test_yield.py:32:18 - error: Type annotation is missing for parameter "db" (reportMissingParameterType)
6 errors, 0 warnings, 0 informations
```

```text
$ python -I -c '…'   (the fixtures of library.py, below)
isgeneratorfunction(temp_db)    True
isgeneratorfunction(lines)      True
isgeneratorfunction(managed_db) False
isgeneratorfunction(unwrap(managed_db)) True
isgeneratorfunction(yield in a dead branch) True
```

`probe.sh`:

```bash
#!/usr/bin/env bash
# #1499 probe: what a fixture that yields gives a test, under the 1015 runner (a112c624) and pyright.
set -u
here="$(cd "$(dirname "$0")" && pwd)"
py="$(uv python find 3.12.15)"
export PROBE_LOG="${here}/rest.log"
: >"${PROBE_LOG}"

echo "\$ python --version"; "${py}" --version
echo
echo "\$ run.py test_yield.py   (1015 runner, a112c624)"
(cd "${here}/probe" && PYTHONPATH="${here}" "${py}" "${here}/run.py" test_yield.py 2>&1) | sed "s#${here}/##g"
echo
echo "\$ cat rest.log   (each line = the rest of a fixture ran)"
cat "${PROBE_LOG}"
echo "(end of rest.log)"
echo
cat >"${here}/probe/pyrightconfig.json" <<EOF
{"include": ["test_yield.py", "library.py"], "extraPaths": ["${here}"], "pythonVersion": "3.12",
 "typeCheckingMode": "strict", "reportUnusedExpression": false, "reportUnusedCallResult": false}
EOF
echo "\$ pyright $(cd "${here}" && uvx pyright@1.1.414 --version | tail -n 1 | cut -d' ' -f2) (strict) test_yield.py library.py"
(cd "${here}" && uvx pyright@1.1.414 -p "${here}/probe" 2>&1) | sed "s#${here}/##g"
```

`probe/library.py`:

```python
"""Fixtures for the #1499 probe. Each one that yields logs whether its rest ran."""

import os
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path


def log(word: str) -> None:
    with open(os.environ["PROBE_LOG"], "a") as f:
        f.write(f"{word}\n")


def temp_db() -> Iterator[Path]:  # the pytest form: yield, then the rest
    path = Path(os.environ.get("TMPDIR", "/tmp")) / "db.sqlite"
    path.write_text("")
    yield path
    log("temp_db: rest ran")


def temp_db_finally() -> Iterator[Path]:  # the rest in a finally
    path = Path(os.environ.get("TMPDIR", "/tmp")) / "db2.sqlite"
    try:
        yield path
    finally:
        log("temp_db_finally: finally ran")


def lines() -> Iterator[str]:  # an iterator of values: no rest
    yield "a"
    yield "b"


@contextmanager
def managed_db() -> Iterator[Path]:  # a generator under contextmanager
    path = Path(os.environ.get("TMPDIR", "/tmp")) / "db3.sqlite"
    yield path
    log("managed_db: rest ran")
```

`probe/test_yield.py`:

```python
from collections.abc import Iterator
from pathlib import Path

from cases import use
from library import lines, managed_db, temp_db, temp_db_finally


def test_uses_the_path(db: Path = use(temp_db)) -> None:  # A: reads the input as a Path
    db.write_text("x")
    assert db.read_text() == "x"


def test_passes_it_along(db: Path = use(temp_db)) -> None:  # B: hands the input on
    config = {"DATABASE": db}
    assert len(config) == 1


def test_finally(db: Path = use(temp_db_finally)) -> None:  # C: a finally around the yield
    config = {"DATABASE": db}
    assert len(config) == 1


def test_iterator(ls: Iterator[str] = use(lines)) -> None:  # D: an iterator of values
    assert list(ls) == ["a", "b"]


def test_managed(db: Path = use(managed_db)) -> None:  # E: a contextmanager fixture
    db.write_text("x")
    assert db.read_text() == "x"


def test_untyped(db=use(temp_db)) -> None:  # F: the input has no type
    config = {"DATABASE": db}
    assert len(config) == 1
```

</details>

Assisted-by: Claude:claude-opus-5-5
