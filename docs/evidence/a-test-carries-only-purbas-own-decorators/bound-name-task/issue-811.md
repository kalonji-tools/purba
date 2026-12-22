## Task

**Make a run print a line for each `test` name that the module binds with no `def`.**
File: `crates/selection/src/lib.rs`

**Done when** purba runs `test_nodef.py` below and prints a line for `test_rebound`, `test_alias` and `test_join`, as well as for `test_real`.

## The claim that is false

`docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md:34` says:

> A tester runs `purba <path>` on one module, and reads one line for each test and a count.

`CONTEXT.md:245` defines a test as:

> A function, as import binds it in a test module, …

## What it actually does

Against `main` at `78232b7`, on the wheel that `mise run test:wheel` builds.

`test_nodef.py`:

```python
def keep(f):
    return f

def helper():
    assert False

test_rebound = keep(lambda: "x")
test_alias = helper
from os.path import join as test_join

def test_real():
    assert True
```

```
$ purba test_nodef.py
test_nodef.py::test_real passed
1 test: 1 passed
exit 0
```

Import binds four functions whose names start with `test`. Three of them print no line, and the count names one test.
Selection collects only the names that a `def` binds (`crates/selection/src/lib.rs:174-205`). It refuses a name bound again only when a `def` binds it first.
#707 weighed `test_rebound = keep(lambda: "x")` after a `def test_rebound`, and never the same line with no `def`.

## Where it came from

The `/improve` of 2026-11-06 found it, and reproduced it on `78232b7`.

Assisted-by: Claude:claude-opus-5-5
