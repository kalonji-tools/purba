## Question

**How does a test module import a module that sits beside it, or the package it belongs to?**

The state on `main` at `770ebb6`, 2026-10-25:

- `purba` starts as a console script, so `sys.path[0]` is the directory of the script, not of the test.
- [Assertion's load](https://github.com/kalonji-tools/purba/blob/770ebb67f1c12a5e59a96e64721e52b8f31e89ba/crates/assertion/src/lib.rs#L170-L195) names a module after its file alone, so a module in a package has no parent.
- No record mentions `sys.path`.

Four layouts, run with pytest 9.1.1 and with the wheel built from `main` at `770ebb6`:

| layout | `pytest` | `python -m pytest` | `purba` |
|---|---|---|---|
| `tests/helper.py` beside `tests/test_a.py` | passes | passes | `ModuleNotFoundError: No module named 'helper'` |
| the code under test at the project root, not installed | collection error | passes | `ModuleNotFoundError` |
| `tests/` is a package, and the test runs `from . import helper` | passes | passes | `ImportError: attempted relative import with no known parent package` |
| a `src/` layout, not installed | collection error | collection error | `ModuleNotFoundError` |

pytest's rule has a cost.
Two directories that each hold `helper.py` give one test the other's `helper`, and the outcome depends on which test ran first.
[Add the risk that a test imports another directory's module of the same name](https://github.com/kalonji-tools/purba/issues/636) records it.

The question waits for the design in depth of execution, tenth in the landscape's order of design.
It also meets how an identity starts, which the design in depth of selection decides, sixth.
[Should parsing's module carry the path it was read from?](https://github.com/kalonji-tools/purba/issues/623) waits there too.

## Decide

1. What purba puts on `sys.path` for a test module, if anything.
2. What name a module in a package gets, so that a relative import works.
3. Whether a test names what it imports from beside it, as the quality "explicit" asks.

## Out of scope

- A change to the walking skeleton before that design. Today an import that fails gives an `error`, which is honest.
- `conftest.py`. [purba runs inside the tester's interpreter](https://github.com/kalonji-tools/purba/blob/770ebb67f1c12a5e59a96e64721e52b8f31e89ba/docs/decisions/purba-runs-inside-the-testers-interpreter.md#decision-outcome) keeps it off the diagram.

Assisted-by: Claude:claude-opus-5-5
