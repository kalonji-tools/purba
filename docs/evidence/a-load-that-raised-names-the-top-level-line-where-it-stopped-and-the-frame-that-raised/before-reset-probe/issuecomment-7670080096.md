## Probe: where a reset of a global state runs, on `main` and in the 1015 runner

Five questions, each run on Linux 7.3.6:

1. On `main`, does a reset at the top of a test module reach each test?
2. On `main`, does it still reach each test when the load leaves a thread alive?
3. On `main`, what does a reset at the top that raises print?
4. In the 1015 runner, does loguru's port pass with one reset at the top in place of `@before` on each test, and do the cases of a test each start from the reset?
5. On `main`, what happens to pytest's `setup_module` and `setup_function`?

Each probe but loguru's port imports `registry.py`, a module whose import leaves a state, as loguru's import leaves its default handler:

```python
_names: list[str] = ["builtin"]

def register(name: str) -> None:
    _names.append(name)

def names() -> list[str]:
    return list(_names)

def reset() -> None:
    _names.clear()
```

### 1. A reset at the top of the module, on `main`

A wheel of `main` at `3088186f` (`mise run build`, the dev profile), on CPython 3.13.13 (GIL build). Each folder holds `pyproject.toml` with `[tool.purba]`. purba runs from that folder, with the folder on `PYTHONPATH`.

```python
import registry

registry.reset()  # once, at the module's top: the zygote runs it, each test forks from it


def test_ann() -> None:
    registry.register("ann")
    assert registry.names() == ["ann"]


def test_bob() -> None:
    registry.register("bob")
    assert registry.names() == ["bob"]
```

```text
test_top.py::test_ann passed
test_top.py::test_bob passed
2 cases: 2 passed
```

With no `registry.reset()`, the same two tests fail:

```text
test_none.py::test_ann failed
    assert registry.names() == ["ann"]
      expected  ['ann']
      reading   ['builtin', 'ann']
test_none.py::test_bob failed
    assert registry.names() == ["bob"]
      expected  ['bob']
      reading   ['builtin', 'bob']
2 cases: 2 failed
```

`test_bob` reads no `'ann'`. What a test changes never reaches another test, and what the load left reaches each test.

### 2. A load that leaves a thread alive, on `main`

The module of 1 also writes its process id to a file when it loads, and starts a daemon thread:

```python
with open(os.environ["LOADS"], "a") as loads:
    loads.write(f"{os.getpid()}\n")

threading.Thread(target=time.sleep, args=(60,), daemon=True).start()

registry.reset()  # once, at the module's top
```

| the load | loads | both tests |
|---|--:|---|
| no thread | 1, in 1 process | passed |
| a daemon thread alive | 3, in 3 processes | passed |

With a thread alive, each test loads the module in its own process, as [each test runs in a process of its own, L37](https://github.com/kalonji-tools/purba/blob/3088186f/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L37) says. The reset at the top then runs in each test's process.

### 3. A reset at the top that raises, on `main`

`registry.reset()` replaced by `raise RuntimeError("no registry")`:

```text
test_raises.py project error: RuntimeError: no registry
test_raises.py::test_ann blocked: test_raises.py did not load
test_raises.py::test_bob blocked: test_raises.py did not load
2 cases: 2 blocked; 1 project error
```

The run exits 4.

### 4. The 1015 runner at `7d7d4d03`

`run.py` and `cases.py` from `prototypes/1015-form/` at `7d7d4d03`, loguru 0.8.0, `PYTHONPATH=<runner>:<folder> python -W default run.py <file>`.

loguru's port, `benchmark/loguru-format/form/test_add_option_format.py`, once as it is and once with its 8 `@before(reset_logger)` lines removed and one `reset_logger()` call after the function's `def`:

| | `@before` on each test | `reset_logger()` at the top |
|---|---|---|
| CPython 3.12.15, as the port's `RUN.md` names | 20 passed, 21 checks held | 20 passed, 21 checks held |
| CPython 3.13.13 | 11 passed, 9 refused | 11 passed, 9 refused |

On each Python, the lines of the outcomes are the same in both forms, once the line numbers are taken out: 21 lines on CPython 3.12.15, and 30 on CPython 3.13.13. On CPython 3.13.13, the runner refuses 9 cases in both forms, under its rule that a branch in the act takes both ways: `the branch at test_add_option_format.py:132 went one way`. The refusal does not depend on the reset.

A test with cases, and a reset at the top:

```python
import registry

from cases import case

registry.reset()  # once, at the module's top


def test_join(name: str, expected: list[str]) -> None:
    registry.register(name)
    assert registry.names() == expected


ann = case(test_join, name="ann", expected=["ann"])
bob = case(test_join, name="bob", expected=["bob"])
```

```text
 test_join  (test_reg.py:12)
   ✓ ann › registry.names() == expected   ['ann']
   ✓ bob › registry.names() == expected   ['bob']
══ 2 cases: 2 passed · 0 failed · 0 refused · 0 blocked   (2 checks held)
```

With no reset, `ann` reads `['builtin', 'ann']` and `bob` reads `['builtin', 'bob']`, and both fail.

A reset at the top that raises, in the 1015 runner:

```text
── test_reg.py
   ! the file is refused: importing it raised RuntimeError: no registry
     so none of its tests runs
```

A `@before` that raises prints `✗ test_before_that_raises › before … @before(boom) raised RuntimeError: no registry` ([`runs/probes.txt` L304-L308](https://github.com/kalonji-tools/purba/blob/7d7d4d03/prototypes/1015-form/runs/probes.txt?plain=1#L304-L308)).

### 5. pytest's `setup_module` and `setup_function`, on `main`

```python
import registry


def setup_module() -> None:
    registry.reset()


def setup_function() -> None:
    registry.reset()


def test_ann() -> None:
    registry.register("ann")
    assert registry.names() == ["ann"]
```

```text
test_xunit.py::test_ann failed
    assert registry.names() == ["ann"]
      expected  ['ann']
      reading   ['builtin', 'ann']
1 case: 1 failed
```

purba calls neither function, and no line names them.

### What this probe does not show

- A test with cases on `main`. `main` has no `case(…)` yet, so 4 shows cases in the 1015 runner only.
- macOS. Each probe ran on Linux.

Assisted-by: Claude:claude-opus-5-5
