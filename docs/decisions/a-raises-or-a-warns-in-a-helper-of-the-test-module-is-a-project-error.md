# A raises or a warns in a helper of the test module is a project error

## Context and Problem Statement

[A test expects a raise by raises and a warning by warns](a-test-expects-a-raise-by-raises-and-a-warning-by-warns.md#decision-outcome) decides the checks of a piece in the test's body.
[A test returns nothing, and the first part that sees a breach refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome) refuses an assert in a helper of the test module.
No record decides a piece that a helper enters.

| fact | source |
|---|---|
| on `main`, a type-alone `raises` in a helper passes beside an assert, and alone in its test gives `[no-expectation]`; a piece in a helper that a reading runs passes; an assert, and a piece, in a fixture's build pass | [issuecomment-7884948444.md L105, L110-L114](../evidence/a-raises-or-a-warns-in-a-helper-of-the-test-module-is-a-project-error/type-alone-raises-spec/issuecomment-7884948444.md) |
| in click at `328622d` and loguru at `03de324`, no `pytest.raises` or `pytest.warns` sits in a helper, and 172 sit in a test | [issue-1641.md L39](../evidence/a-raises-or-a-warns-in-a-helper-of-the-test-module-is-a-project-error/helper-raises-rating-question/issue-1641.md) |
| criterion 9, the verdict meant, 5 best: on seed 1, a helper's type alone that hides click's fault, "main" 1.00 and "rule" 3.00; on seed 2, a helper meant to pass, "main" 5.00 and "rule" 1.33 | [README.md L46-L47 at 5f577fe4](../evidence/a-raises-or-a-warns-in-a-helper-of-the-test-module-is-a-project-error/helper-raises-blind-rating/README.md#the-scores) |
| criterion 8, what the line tells: "rule" 2.67, 3.33 and 3.33 on seeds 1 to 3; "fix" 3.67, 3.00 and 3.00 | [README.md L48-L50 at 5f577fe4](../evidence/a-raises-or-a-warns-in-a-helper-of-the-test-module-is-a-project-error/helper-raises-blind-rating/README.md#the-scores) |
| "rule" names no change to make (3 of 3); "fix" quotes the piece without its `match=` (3 of 3) | [README.md L57-L58 at 5f577fe4](../evidence/a-raises-or-a-warns-in-a-helper-of-the-test-module-is-a-project-error/helper-raises-blind-rating/README.md#strong-and-weak-points) |
| a suppression of `piece-in-helper` makes seed 1 pass (3 of 3, measured) | [README.md L59 at 5f577fe4](../evidence/a-raises-or-a-warns-in-a-helper-of-the-test-module-is-a-project-error/helper-raises-blind-rating/README.md#strong-and-weak-points) |

## Considered Options

- **No refusal, as on `main`.** A helper whose piece expects click's raise by its type alone passes, and hides click's fault.
- **Selection follows each call of the test into a helper.** It needs a graph of calls. The piece is still no check.
- **The run refuses a piece of any module.** The kit would learn of the run. A watch of another module lost in [the record of a test's breaches](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#considered-options).
- **One tier for both stages.** A check has one tier, and an assert's two stages take two checks.
- **The name `piece-before-expectation`.** A piece in the test's body runs before the first expectation too.
- **The line "fix": `; move with warns(UserWarning) into the test, around the last statement of its act`.** It quotes the piece without its `match=`, and names no act in a reading.
- **"fix" with the piece quoted whole, and the words of "rule" in a reading.** No rating scored it.

## Decision Outcome

**Reach:** `crates/assertion/src/lib.rs` `crates/assertion/src/rewrite.rs` `crates/assertion/src/load.rs` `crates/assertion/src/hooks.rs` `crates/assertion/src/frame.rs` `crates/execution/src/lib.rs` `crates/selection/src/strict_check.rs` `crates/assertion/tests/rewrite.rs` `crates/assertion/tests/load.rs` `crates/execution/tests/run.rs` `tests/strictness.bats` `tests/strictness/test_piece_in_*.py`

**Area:** assertion, strictness

**A `raises` or a `warns` that a helper of the test module enters is a project error of its case.**
It won because only a refusal stops a helper that hides a type alone from `type-alone`.

- **The run sees each `with` of the test module outside the body of each test, at any depth.** It refuses an item that is a `raises` or a `warns`, while a frame of the test calls the helper.
- **Before the first expectation, the refusal is `[piece-in-helper]`, in the [practice tier](../../CONTEXT.md#practice-tier), as `assert-before-expectation` is.** A suppression with a reason lets the case run, and the piece then runs as it runs without the check.
- **Inside a reading, the refusal is `[piece-in-reading]`, in the outcome tier, as `assert-in-reading` is.** No suppression reaches it.
- **The run refuses no piece that the cleanup of a `with` or a fixture's build enters, as it refuses no assert there.**
- **A helper of another module stays unseen, as for an assert.**
- **The line names the line of the test that reaches the helper, the piece, its line and the helper's name.** Then it names the rule: a raises or a warns sits in the test's body.

```python
from purba import raises


class Closed(Exception):
    pass


def buy_closed():
    raise Closed("the shop is closed")


def expect_closed():
    with raises(Closed):
        buy_closed()


def test_closed():
    expect_closed()
    assert len("shop") == 4
```

```text
test_shop.py::test_closed project error: [piece-in-helper] line 18 reaches the raises at line 13 of expect_closed, and a raises or a warns sits in the test's body
```

**Downside:**

- **A helper that holds a right piece is refused, such as one with `match=`.** Its test moves the piece into its body, or suppresses the check with a reason.
- **A suppression of `piece-in-helper` lets a type alone in the helper pass, because `type-alone` reads only the test's body.**
- **The line names no change to make.**
- **In a fork or a replay, a piece in a helper ends no reading.** So a piece that only a fork or a replay reaches passes.
- **A piece that a thread or a task of the test enters passes, because no frame of the test calls its helper.**
- **The run sees a piece that a `with` enters, and not one that `ExitStack.enter_context` enters.**

## Confirmation

`mise run test:rust` checks the wrap of each `with` outside a test's body, each refusal and its words, and a suppression.
It checks that the run refuses no manager that is no piece, and no piece of a fixture's build, a cleanup or a thread.
It checks that a piece that only a reading alone enters ends no reading, and that a helper that binds `_purba_enters` fails to load.
`mise run test:wheel` checks a case of each check in `tests/strictness.bats`.

[Does a strict check of a piece judge only a piece in the test's body, as selection does today, or also a piece in a helper of the test module?](https://github.com/kalonji-tools/purba/issues/1630) decided the rule.

## Evidence

- **[helper-raises-blind-rating](../evidence/a-raises-or-a-warns-in-a-helper-of-the-test-module-is-a-project-error/helper-raises-blind-rating/).** Three raters' scores of three versions of the form, on a raises or a warns that a helper enters. Each rater, in a fresh context, scored the versions blind beside pytest and oxitest, on three seeds.
- **[type-alone-raises-spec](../evidence/a-raises-or-a-warns-in-a-helper-of-the-test-module-is-a-project-error/type-alone-raises-spec/).** The agent's spec on [A type-alone `raises` in a helper passes beside an assert](https://github.com/kalonji-tools/purba/issues/1630), as it read on 2026-12-20. Its probe runs five tests on the wheel of `main` at `73040e1a`, and four of them pass.
- **[helper-raises-rating-question](../evidence/a-raises-or-a-warns-in-a-helper-of-the-test-module-is-a-project-error/helper-raises-rating-question/).** The agent's question of [How do raters who know nothing of the design score a refusal of a `raises` or a `warns` that a helper enters, beside a run that lets it pass?](https://github.com/kalonji-tools/purba/issues/1641), as it read on 2026-12-20. It counts each `pytest.raises` and `pytest.warns` in click and loguru with Python's `ast`, and finds none in a helper.
