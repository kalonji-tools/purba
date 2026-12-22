## Task

**Add the risk that a test imports another directory's module of the same name.**
Files: `LANDSCAPE.md`, `docs/decisions/a-design-in-depth-waits-for-what-it-assumes.md`

**Done when** the landscape lists the risk, the record's table scores it, and `mise run lint:order` passes.

## Why this risk, and not "a test cannot import what is beside it"

purba cannot import a module beside a test today.
That gives an `error`, which is honest, so it breaks none of the five qualities.
[The record](https://github.com/kalonji-tools/purba/blob/770ebb67f1c12a5e59a96e64721e52b8f31e89ba/docs/decisions/a-design-in-depth-waits-for-what-it-assumes.md) scores a risk by the quality it breaks, so that gap stays out of the landscape.

The rule that closes the gap carries the risk.
pytest puts each test's directory on `sys.path`, and the first module of a name stays in `sys.modules`.
Two directories that each hold `helper.py`, with pytest 9.1.1:

```
one/helper.py         VALUE = 1
one/test_one.py       import helper; assert helper.VALUE == 1
two/helper.py         VALUE = 2
two/test_two.py       import helper; assert helper.VALUE == 2

$ pytest -q one two
FAILED two/test_two.py::test_two - assert 1 == 2
$ pytest -q two one
FAILED one/test_one.py::test_one - assert 2 == 1
$ pytest -q two
1 passed
```

The outcome of a test depends on which other test ran first.

## The lines

In `LANDSCAPE.md`, under the risks:

> - **a test imports another directory's module of the same name.** Given two test directories that each hold `helper.py`, when both run, then a test reads the other directory's `helper`, and its outcome depends on which test ran first. Lands on execution; probability medium, impact high.

In the record's table:

> | a test imports another directory's module of the same name | execution | honest outcome | high | medium | a probe: under pytest 9.1.1, a test that imports `helper` fails or passes by which other directory ran first |

With both lines added to a copy of `main` at `770ebb6`, `scripts/order-of-design.sh --check` exits 0, and the order of design does not change. Execution stays tenth.

## Open for the person

- The probability. Medium is a judgment: the risk needs two directories with a module of one name, and a rule like pytest's.

## Out of scope

- How a test imports a module beside it. [How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637) asks it.

## Where it came from

The audit of 2026-10-25, while probing how pytest and purba import what a test imports.

Assisted-by: Claude:claude-opus-5-5
