# A bool equals only a bool in an expectation

## Context and Problem Statement

[A failed expectation shows its expected value and its reading](a-failed-expectation-shows-its-expected-value-and-its-reading.md#decision-outcome) has Python's own operator compare the two sides of an expectation.
Python holds `True == 1`, so a count that comes back as `True` passes `assert count == 1`.
The form of the prototype compares the type of each side before its value.

| fact | source |
|---|---|
| on the code before this record, `test_count` of `tests/kinds.bats` passes: Python's own `==` holds `True == 1` | [issuecomment-7801955308.md L3, L8](../evidence/a-bool-equals-only-a-bool-in-an-expectation/bool-rule-probes/issuecomment-7801955308.md) |
| the form of the prototype compares by type, then by value: `True` is never `1`, and `1.0` is never `1` | [FORM.md L42 at 107b09a6](../evidence/a-bool-equals-only-a-bool-in-an-expectation/rules-of-the-form/FORM.md#the-checks) |
| the form of the prototype holds `!=` where its `==` fails | [run.py L1823-L1824 at 107b09a6](../evidence/a-bool-equals-only-a-bool-in-an-expectation/prototype-runner/run.py#L1823-L1824) |
| a comparison by type for `==` and `!=` fails assert lines of four suites that pass in Python: 1 of loguru, 16 of freezegun, 3 of click | [issuecomment-7803130498.md L1, L5](../evidence/a-bool-equals-only-a-bool-in-an-expectation/bool-rule-rating/issuecomment-7803130498.md) |
| no such `==` compares a bool; each such line that names a bool is a `!=` of click's `Sentinel` | [issuecomment-7803130498.md L5](../evidence/a-bool-equals-only-a-bool-in-an-expectation/bool-rule-rating/issuecomment-7803130498.md) |
| in the judgement of the report on those suites, the author of each such line meant Python's verdict, so the comparison by type caught no bug | [issuecomment-7800924047.md L25](../evidence/a-bool-equals-only-a-bool-in-an-expectation/bool-rule-rating/issuecomment-7800924047.md) |
| on criterion 9, the verdict meant, with 5 as best, for a count that comes back as `True`: the rule 5.00, Python's own `==` 1.00, pytest 1.00, oxitest 1.00 | [issuecomment-7801546704.md L3, L9](../evidence/a-bool-equals-only-a-bool-in-an-expectation/bool-rule-rating/issuecomment-7801546704.md), [RATER_PROMPT.md L36 at e8d1d888](../evidence/a-bool-equals-only-a-bool-in-an-expectation/bool-equality-blind-rating/RATER_PROMPT.md#the-prompt-each-rater-got) |
| on criterion 9, for a check `== True` of a flag that sqlite gives as `1`: the rule 1.00, Python's own `==` 5.00, pytest 5.00, oxitest 5.00 | [issuecomment-7801546704.md L3, L11](../evidence/a-bool-equals-only-a-bool-in-an-expectation/bool-rule-rating/issuecomment-7801546704.md), [seed.py L46-L53 at e8d1d888](../evidence/a-bool-equals-only-a-bool-in-an-expectation/bool-equality-blind-rating/seed.py#L46-L53) |
| on criterion 8, what the line tells, with 5 as best: the rule 4.33 on the count, and 3.33 on the flag | [issuecomment-7801546704.md L3, L10, L12](../evidence/a-bool-equals-only-a-bool-in-an-expectation/bool-rule-rating/issuecomment-7801546704.md), [RATER_PROMPT.md L36 at e8d1d888](../evidence/a-bool-equals-only-a-bool-in-an-expectation/bool-equality-blind-rating/RATER_PROMPT.md#the-prompt-each-rater-got) |
| the line of the rule does not say that the check must change, or how, and does not name where the reading came from (3 of 3); a check and its opposite fail together (2 of 3) | [issuecomment-7801546704.md L16](../evidence/a-bool-equals-only-a-bool-in-an-expectation/bool-rule-rating/issuecomment-7801546704.md) |
| the rule fails `True` against an object whose `__eq__` holds for each value; `{True} == {1}` holds, and so do `{True: "a"} == {1: "a"}` and a `MappingProxyType` that holds `True` | [issuecomment-7803136290.md L5-L7](../evidence/a-bool-equals-only-a-bool-in-an-expectation/bool-rule-probes/issuecomment-7803136290.md) |

## Considered Options

- **Python's own `==`.** `True == 1` holds, so a count that comes back as `True` passes.
- **A comparison by type, as the form of the prototype.** `1.0 == 1` fails. Its `!=` holds where its `==` fails, so `True != 1` holds.
- **A comparison by type for `==` and for `!=`.** It fails checks of the probed suites that pass in Python. In the judgement of the report on those suites, it catches no bug.
- **The class beside each value, with no `why` line.** A failed item of a list shows no reason.

## Decision Outcome

**Reach:** `crates/assertion/src/judge.rs` `crates/assertion/src/hooks.rs` `crates/errors/src/lib.rs` `crates/execution/src/frame.rs` `crates/reporting/src/lib.rs` `crates/assertion/tests/load.rs` `crates/execution/tests/hand.rs` `crates/execution/tests/run.rs` `tests/kinds.bats`

**Area:** assertion, reporting

**An `==` of an expectation fails when a bool meets a value that is not a bool, where Python's own operator holds.**
It won because it fails a count that comes back as `True`, and the probe of the suites logs no split `==` of a bool.
The rule reaches each item of a list, a tuple or a dict at the same place.
The rest compares as Python does.

| expectation | reading | verdict | `why` line |
|---|---|---|---|
| `count == 1` | `True` | fails | `a bool is not an int` |
| `rows == [1]` | `[True]` | fails | `[0]: a bool is not an int` |
| `created == True` | `1` | fails | `an int is not a bool` |
| `half == 2` | `2.0` | holds | |
| `count != 1` | `True` | fails, as in Python | none |

- **A failure that the rule decides shows a `why` line under its reading.** It won because it names where in a list the bool met another class. Inside a list, a tuple or a dict, the line starts with the place of the first item where a bool meets another class. Then it names the class of the reading at that place, and then the class of the expected value. It names an item of a dict by the key of the expected value.
- **A failure that Python's own operator decides shows no `why` line.** The one exception is an `approx`, whose line names the gap, as [a test compares a float that the code computed by an `approx` on that float, with the tolerance that the test names](a-test-compares-a-computed-float-by-an-approx.md#decision-outcome) says.
- **`!=`, `<`, `in` and each other operator compare as Python does.**
- **The check of an `all()` or an `any()` follows the rule for each item.** Its item lines show no `why`.

```text
test_blog.py::test_update failed
    assert count == 1
      expected  1
      reading   True
      why       a bool is not an int
```

**Downside:**

- **A check of a truth value that sqlite or a C library gives as 1 fails against `True`.** The tester writes `== 1`.
- **`True != 1` fails too, as in Python.** So a check and its opposite both fail on a bool.
- **The `why` line names neither the line that made the reading nor the fix.**
- **`count >= 1` holds on `True`.**
- **The rule fails a bool against an object whose `__eq__` holds for each value.** Python holds that check.
- **A set, a mapping that is not a dict, and the keys of a dict compare as Python does.** So `{True} == {1}` and `{True: 'a'} == {1: 'a'}` hold.

## Confirmation

`mise run test:rust` checks each row of the table, and a bool at depth in a list, a tuple and a dict.
It checks the first of two such items, and an `all()` and an `any()` of the rule.
It checks that `>=`, `in` and a dict in another order give Python's verdict.
It checks that the `why` crosses the fork.
It checks that reporting prints the `why` on one line.
`mise run test:wheel` checks each row of the table, and two expectations of the rule in one test, on the wheel.

[Does `==` in an expectation compare the type before the value, so that `1 == True` fails?](https://github.com/kalonji-tools/purba/issues/1598) decided the rule.

## Evidence

- **[rules-of-the-form](../evidence/a-bool-equals-only-a-bool-in-an-expectation/rules-of-the-form/).** The rules sheet of a throwaway prototype of the test form, which a blind porter reads alone. It began as the rules of an earlier form, with eight changes that an API strategy agreed.
- **[prototype-runner](../evidence/a-bool-equals-only-a-bool-in-an-expectation/prototype-runner/).** The runner of a throwaway prototype of the test form, built for blind ratings. It began as a copy of an earlier form's runner, with eight changes that an API strategy agreed.
- **[bool-equality-blind-rating](../evidence/a-bool-equals-only-a-bool-in-an-expectation/bool-equality-blind-rating/).** The prompt and the seed script of a blind rating of a rule that a bool never equals a number. Three raters, each in a fresh context, seeded two checks one at a time, and scored two versions. The script applied each seed to the form's port and ran each version.
- **[bool-rule-probes](../evidence/a-bool-equals-only-a-bool-in-an-expectation/bool-rule-probes/).** Two probes of the agent on the pull request [feat(assertion): let a bool equal only a bool in an expectation](https://github.com/kalonji-tools/purba/pull/1613), as they read on 2026-12-17. Each runs a wheel built from a named commit.
- **[bool-rule-rating](../evidence/a-bool-equals-only-a-bool-in-an-expectation/bool-rule-rating/).** The agent's report on four real suites under pytest, the probe of its commands, and the resolution of [How do raters who know nothing of the design score a rule that a bool never equals a number, beside Python's own `==`?](https://github.com/kalonji-tools/purba/issues/1611), as they read on 2026-12-17. Three raters scored the rule blind.
