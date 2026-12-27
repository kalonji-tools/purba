# An expectation that reads only inputs that no act can change is a project error

## Context and Problem Statement

[A test returns nothing, and the first part that sees a breach refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome) decides each breach of a test's code.
No record decides an expectation that checks no code of the test, such as one that reads only the values that a case gives.

| fact | source |
|---|---|
| on `main`, an expectation that reads only inputs holds or fails on its values; no check reads a parameter at the reading | [`rewrite.rs` L441-L444 at `59d7169b`](https://github.com/kalonji-tools/purba/blob/59d7169b/crates/assertion/src/rewrite.rs#L441-L444), [the record of a test's breaches, L162](https://github.com/kalonji-tools/purba/blob/59d7169b/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L162) |
| 5 of 3,717 asserts of five suites read only parameters that hold such values; one of them, click's `test_unnormalized_explicit_name_deprecated`, is legal in purba as it is written | [issuecomment-7880706070.md L30, L36, L40-L50](../evidence/an-expectation-that-reads-only-inputs-that-no-act-can-change-is-a-project-error/unmoved-reading-grilling/issuecomment-7880706070.md) |
| criterion 9, the verdict meant, 5 best: on seed 1 every version scores 1.00, and on seed 2 every version scores 5.00 | [README.md L41-L42 at 7aa2a8c8](../evidence/an-expectation-that-reads-only-inputs-that-no-act-can-change-is-a-project-error/immutable-input-blind-rating/README.md#the-scores) |
| criterion 8, seed 3: "immutable-input" 4.00; pytest, oxitest and "main" pass the seed | [README.md L43 at 7aa2a8c8](../evidence/an-expectation-that-reads-only-inputs-that-no-act-can-change-is-a-project-error/immutable-input-blind-rating/README.md#the-scores) |
| criterion 4, complexity for the tester, 5 simplest: "immutable-input" 2.00, "main" 2.67 | [README.md L47 at 7aa2a8c8](../evidence/an-expectation-that-reads-only-inputs-that-no-act-can-change-is-a-project-error/immutable-input-blind-rating/README.md#the-scores) |
| criterion 7, fidelity: "immutable-input" 4.33, "main" 4.67 | [README.md L50 at 7aa2a8c8](../evidence/an-expectation-that-reads-only-inputs-that-no-act-can-change-is-a-project-error/immutable-input-blind-rating/README.md#the-scores) |
| every port kept the original's last line, and the port of "immutable-input" suppressed its check | [README.md L26 at 7aa2a8c8](../evidence/an-expectation-that-reads-only-inputs-that-no-act-can-change-is-a-project-error/immutable-input-blind-rating/README.md#the-seeds) |
| "read what the act made" names no value to read; the original's own last line needs a suppression (3 of 3 raters) | [README.md L54 at 7aa2a8c8](../evidence/an-expectation-that-reads-only-inputs-that-no-act-can-change-is-a-project-error/immutable-input-blind-rating/README.md#strong-and-weak-points) |

## Considered Options

- **No such check, as on `main`.** An expectation that reads only `decl` and `expect`, which each case gives as a `str`, checks only Python's `str.lower`, and passes.
- **A fork that reads each such expectation before the act too, and refuses a reading that the act did not move.** It refuses a right test: one that expects `Overdrawn` from `account.withdraw(500)` and then checks `account.balance == 100`.
- **The form's rule and the fork, both.** It keeps the fork's refusal of a right test.
- **The form's rule as it was: the value that a case or a default gives, before the run.** An input that a fixture builds escapes it.
- **Any tuple.** A tuple that holds a list can change in the act.
- **Every builtin is no read, as the form's runner had it.** `open` reads a file that the act can change.
- **A builtin is a read, so the expectation passes.** `assert len(decl) == 7` then checks nothing of the code either.
- **The outcome tier.** No suppression would then reach a test that pins a table to Python's own code, such as click's.

## Decision Outcome

**Reach:** `crates/parsing/src/facts.rs` `crates/assertion/src/rewrite.rs` `crates/assertion/src/hooks.rs` `crates/assertion/src/judge.rs` `crates/execution/src/lib.rs` `crates/kit/src/approx.rs` `crates/selection/src/strict_check.rs` `crates/parsing/tests/facts.rs` `crates/assertion/tests/load.rs` `crates/execution/tests/run.rs` `tests/approx.bats` `tests/approx/test_inputs.py` `tests/immutable_input.bats` `tests/immutable_input/**` `tests/strictness.bats` `tests/strictness/test_immutable_input*.py`

**Area:** assertion, strictness

**An expectation that reads only inputs that no act can change is a project error of its case, `[immutable-input]`.**
It won because only its run told anything of an expectation that checks no code of the test.

- **A value that no act can change is a `str`, `bytes`, an `int`, a `float`, a `bool`, `None` or [purba's `approx`](a-test-compares-a-computed-float-by-an-approx.md#decision-outcome).** So is a tuple whose items are such values, at any depth. A subclass of these counts too.
- **purba judges the value that each input holds at the reading, in the frame of the test, as the case runs.** An input that a fixture builds counts, as an input that a case gives does.
- **A parameter with a plain default counts as an [input](../../CONTEXT.md#input) too.**
- **The expectation reads only inputs when each other name that it reads is a builtin that neither the test nor its module binds.** A name that holds purba's `approx`, or the module `purba`, counts as such a builtin. `open` is no such builtin, as it reads a file that the act can change.
- **A parameter that the body binds again is no input, so an expectation that reads one reads more than inputs.**
- **The line names the first input in source order, and the class of its value.** For an `approx`, that is the class of its number.
- **The check sits in the practice tier.** A suppression with a reason lets the case run, and purba still reads the expectation. Its verdict shows under the case as a suppressed verdict.
- **The refusal joins row 3 of the order of a case's line, beside an expectation that read an iterator.**

| expectation, where the case gives `decl="Foo_Bar"` | `immutable-input` |
|---|---|
| `assert decl.lower() == expect`, `expect="foo_bar"` | refused: reads `decl`, a `str` |
| `assert len(decl) == 7`, `assert isinstance(decl, str)` | refused: `len` and `isinstance` no read |
| `assert pair == ("a", ("b", 1))`, `pair` an input | refused: reads `pair`, a `tuple` |
| `assert value == approx(0.3, abs=1e-9)`, `value=0.3` | refused: `approx` no read |
| `assert decl == "Foo_Bar"`, `decl` built by a fixture | refused: reads `decl`, a `str` |
| `assert rows == ["a"]`, `rows=["a"]` | no: a list |
| `assert param.name == decl`, `param` from the act | no: `param` is no input |
| `assert TABLE[decl] == "foo_bar"`, `TABLE` a name of the module | no: `TABLE` is no input |
| `assert open(path).read() == "hi"` | no: `open` reads a file |
| `decl = decl.strip()` in the act, then `assert decl == "Foo_Bar"` | no: the body binds `decl` again |

```python
from purba import case

from app import Account


def test_account(name: str, expect: str) -> None:
    account = Account(name)
    assert name.lower() == expect


ann = case(test_account, name="Ann", expect="ann")
```

```text
test_account.py::test_account::ann project error: [immutable-input] line 8 reads name, a str that no act can change; read what the act made
```

**Downside:**

- **A test that pins a table to Python's own code needs a suppression, as click's `assert decl.lower() == expect` does.** That was the one hit of the scan that purba runs as written. Its porter kept it under a suppression.
- **"read what the act made" names no value to read, such as `param.name` or `caught.value`.**
- **`eval`, `globals` and `vars` read more than their arguments, and count as builtins:** purba refuses `assert eval(code) == 3`.
- **A `frozenset`, a `Decimal`, a `Fraction` or a `complex` is no such value, though no act changes it.**
- **An expectation that reads `open(path)` leaves its file to the collector, so the file gives a `ResourceWarning`, which purba refuses under `unexpected-warning`.**

## Confirmation

`mise run test:rust` checks each row of the table, the facts of a test, a suppression, and row 3.
`mise run test:wheel` checks the figure and the case of the check on the installed purba.

[Does purba refuse a check whose reading the act did not move?](https://github.com/kalonji-tools/purba/issues/1605) decided the rule.

## Evidence

- **[immutable-input-blind-rating](../evidence/an-expectation-that-reads-only-inputs-that-no-act-can-change-is-a-project-error/immutable-input-blind-rating/).** The report of a blind rating of a rule that refuses a check reading only inputs no act can change. Three raters, each in a fresh context, made three seeds one at a time, and scored two versions.
- **[unmoved-reading-grilling](../evidence/an-expectation-that-reads-only-inputs-that-no-act-can-change-is-a-project-error/unmoved-reading-grilling/).** The agent's state of the grilling on [Does purba refuse a check whose reading the act did not move?](https://github.com/kalonji-tools/purba/issues/1605), as it read on 2026-12-20. It gives the agreed candidate, and the options that it did not pick. Its scan of five suites, by a script of `ast` alone, counts the asserts that read only parameters of their test.
