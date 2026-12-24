# `isinstance` takes a class by its name, and `startswith` and `endswith` take an expected value

## Context and Problem Statement

[A test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome) takes `isinstance(x, T)`, `x.startswith(y)` and `x.endswith(y)` as expectations, and sets no rule for `T` or `y`.
So a test may compute the class or the ending that it expects, as the code under test computes it.
The form of the prototype takes a class by its name as `T`, and an expected value as `y`.

| fact | source |
|---|---|
| the form of the prototype takes as `T` a class's name, a dotted name, or a tuple of them, and as `y` an expected value | [FORM.md L26-L27 at 107b09a6](../evidence/isinstance-takes-a-class-by-its-name-and-startswith-and-endswith-take-an-expected-value/rules-of-the-form/FORM.md#the-checks) |
| on the code before this record, every type and every argument of the probe passes selection, and only `isinstance(x, 5)` raises; the runner of the form refuses `int \| None` and `typing.Mapping` | [issuecomment-7852162307.md L30, L287, L292-L302, L310-L318, L360, L409-L411, L425-L427](../evidence/isinstance-takes-a-class-by-its-name-and-startswith-and-endswith-take-an-expected-value/isinstance-startswith-candidates/issuecomment-7852162307.md) |
| on criterion 8, what the line tells, seed 1, with 5 as best: a class by its name 5.00, any expression 4.00, pytest 4.00, oxitest 2.00 | [README.md L42 at b45db604](../evidence/isinstance-takes-a-class-by-its-name-and-startswith-and-endswith-take-an-expected-value/isinstance-rule-blind-rating/README.md#the-scores) |
| on criterion 8, seed 2: a class by its name 5.00; any expression, pytest and oxitest pass the seed | [README.md L43 at b45db604](../evidence/isinstance-takes-a-class-by-its-name-and-startswith-and-endswith-take-an-expected-value/isinstance-rule-blind-rating/README.md#the-scores) |
| on criterion 2, clarity: a class by its name 4.67, any expression 3.33 | [README.md L45 at b45db604](../evidence/isinstance-takes-a-class-by-its-name-and-startswith-and-endswith-take-an-expected-value/isinstance-rule-blind-rating/README.md#the-scores) |
| on criterion 3, ease of use: a class by its name 3.33, any expression 3.67 | [README.md L41 at b45db604](../evidence/isinstance-takes-a-class-by-its-name-and-startswith-and-endswith-take-an-expected-value/isinstance-rule-blind-rating/README.md#the-scores) |
| on criterion 7, fidelity: a class by its name 4.00, any expression 5.00 | [README.md L49 at b45db604](../evidence/isinstance-takes-a-class-by-its-name-and-startswith-and-endswith-take-an-expected-value/isinstance-rule-blind-rating/README.md#the-scores) |
| the port of a class by its name pins the text of click in `"  0%"`, and each new case gives `cause` (3 of 3 raters) | [README.md L54 at b45db604](../evidence/isinstance-takes-a-class-by-its-name-and-startswith-and-endswith-take-an-expected-value/isinstance-rule-blind-rating/README.md#strong-and-weak-points) |

## Considered Options

- **Any expression, as before this record.** A failed `isinstance` shows the expression, such as `TypeError if colors else AttributeError`. A computed ending reads the value from the code under test, so the test passes a bar with no `%`.
- **The form's class, looked up as the module loads.** It refuses `int | None` and `typing.Mapping`, which Python takes.
- **A class by its name, with no input.** A test that picks its class by an input, as loguru's `test_not_formattable_message` does by `colors`, splits into one test for each class.
- **The words of `==` as they are.** They end with "an expected value is a literal", which asks for a literal, and selection refuses the type `5`, a literal.
- **A new check, `computed-type`.** `computed-expected` already checks the practice that this breach breaks.
- **The input's name in the `expected` line, as before this record.** The line `an instance of kind` names the input, and not the class that the case gives.

## Decision Outcome

**Reach:** `crates/parsing/src/literal.rs` `crates/selection/src/rules.rs` `crates/selection/src/reason.rs` `crates/selection/src/with_cases.rs` `crates/assertion/src/rewrite.rs` `crates/assertion/src/judge.rs` `crates/parsing/tests/parse.rs` `crates/selection/tests/select.rs` `crates/assertion/tests/load.rs` `tests/case.bats` `tests/case_refused.bats` `tests/suppress.bats`

**Area:** selection, assertion

**`startswith` and `endswith` take an expected value, and `isinstance` takes a class by its name, or an input that each case gives one.**
It won because only the rated form failed both seeded bugs, and its lines showed the class and the ending that the test expected.

- **A class by its name is a name or a dotted name whose head the test does not bind.** A tuple or a `|` of them is one too, and `None` may sit in a `|`.
- **An input of the test may stand as the type, alone or in that tuple or `|`.** Each case gives it a name or a dotted name. This excepts [a case picks a fixture, sets a fixture's parameter, and nests `use` to reach a deeper one](a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md#decision-outcome), whose cases give an input that the test compares to as a literal.
- **A failed `isinstance` whose type is a class by its name and holds an input shows the class that the case gives.** A class shows by its `__qualname__`, a tuple by its items, and a `|` by Python's text of it.
- **A refused type keeps the words of a refused expected value, and ends with "and isinstance takes a class by its name".** The check is `computed-expected`, in the practice tier.

| expectation | in a test with cases | in a test with no case |
|---|---|---|
| `isinstance(order, Order)`, `app.Order`, `(int, float)` | taken | taken |
| `isinstance(order, kind)`, `kind` an input | taken | `compares to the input kind` |
| `isinstance(order, type(other))` | `computes type(other)` | `computes type(other)` |
| `isinstance(order, kind)`, the act binds `kind` | `compares to the name kind` | `compares to the name kind` |
| `got.startswith("ann")`, `("a", "b")`, `"a" + "nn"` | taken | taken |
| `got.startswith(prefix)`, `prefix` an input | taken | `compares to the input prefix` |
| `got.startswith("ann".upper())` | `computes "ann".upper()` | `computes "ann".upper()` |

- **Each refused type ends with ", and isinstance takes a class by its name". Each refused argument ends with ", and an expected value is a literal".**
- **A case that gives the type a value that is no name and no dotted name gets the line of a case:** `[computed-expected] other gives kind the value type(checkout("bob")) (line 12), and isinstance takes a class by its name`.

```text
from purba import case

from app import Order, checkout


def test_kind(kind: type) -> None:
    order = checkout("ann")
    assert isinstance(order.total, kind)


total = case(test_kind, kind=Order)

test_kind.py::test_kind::total failed
    assert isinstance(order.total, kind)
      expected  an instance of Order
      reading   3 (int)
```

**Downside:**

- **A test that reads its expected ending from the code under test, such as `endswith(progress.format_pct())`, writes it as a literal.** The literal pins the text of that code.
- **Each case of a test whose type is an input gives that class too, so its cases grow long.**
- **A case gives one class: selection refuses a tuple or a `|` in a case.**
- **`isinstance(x, 5)` reads "computes 5", though 5 is a literal.**

## Confirmation

`mise run test:rust` checks each row of the table.
`mise run test:wheel` checks the figure, the line of a case and a suppression.

[Do the type of `isinstance` and the argument of `startswith` and `endswith` follow the rule of an expected value?](https://github.com/kalonji-tools/purba/issues/1604) decided the rule.

## Evidence

- **[rules-of-the-form](../evidence/isinstance-takes-a-class-by-its-name-and-startswith-and-endswith-take-an-expected-value/rules-of-the-form/).** The rules sheet of a throwaway prototype of the test form, which a blind porter reads alone. It began as the rules of an earlier form, with eight changes that an API strategy agreed.
- **[isinstance-rule-blind-rating](../evidence/isinstance-takes-a-class-by-its-name-and-startswith-and-endswith-take-an-expected-value/isinstance-rule-blind-rating/).** Three raters' scores of two versions of the form that differ in what isinstance, startswith and endswith may take. Each rater, in a fresh context, scored both versions blind beside pytest and oxitest, on loguru and click tests. Each rater seeded two changes of the code under test, each alone.
- **[isinstance-startswith-candidates](../evidence/isinstance-takes-a-class-by-its-name-and-startswith-and-endswith-take-an-expected-value/isinstance-startswith-candidates/).** The agent's state of the grilling on [Do the type of `isinstance` and the argument of `startswith` and `endswith` follow the rule of an expected value?](https://github.com/kalonji-tools/purba/issues/1604), as it read on 2026-12-18. Its probe runs the same test files on a wheel of `main` at `e3f99f4a` and on the runner of the form prototype at `107b09a6`.
