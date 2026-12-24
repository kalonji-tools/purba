# An input may sit inside the expected list, tuple, set or dict

## Context and Problem Statement

[A test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome) takes an input of the test as an expected value only alone.
So selection refuses `assert members == [name]`, though each case gives `name` a literal.
The form of the prototype takes an input inside a list, a tuple, a set or a dict too.

| fact | source |
|---|---|
| the form of the prototype lets an input, or a list, a tuple, a set or a dict of inputs, be the expected value | [FORM.md L29 at 107b09a6](../evidence/an-input-may-sit-inside-the-expected-list-tuple-set-or-dict/rules-of-the-form/FORM.md#the-checks) |
| on the code before this record, purba refuses `[name]`, `(name,)`, `{name}` and `{name: rank}` with the project error `[computed-expected]` in a test with cases | [issuecomment-7849010922.md L3, L114, L117-L120](../evidence/an-input-may-sit-inside-the-expected-list-tuple-set-or-dict/containers-red-probe/issuecomment-7849010922.md) |
| on criterion 3, ease of use, with 5 as best: an input inside a list 4.33, an input alone 3.67, pytest 4.00, oxitest 3.67 | [README.md L40 at 9826be00](../evidence/an-input-may-sit-inside-the-expected-list-tuple-set-or-dict/containers-blind-rating/README.md#the-scores) |
| on criterion 4, complexity for the tester, with 5 as simplest: an input inside a list 3.00, an input alone 2.00 | [README.md L45 at 9826be00](../evidence/an-input-may-sit-inside-the-expected-list-tuple-set-or-dict/containers-blind-rating/README.md#the-scores) |
| on criterion 7, fidelity, with 5 as best: an input inside a list 5.00, an input alone 4.00 | [README.md L48 at 9826be00](../evidence/an-input-may-sit-inside-the-expected-list-tuple-set-or-dict/containers-blind-rating/README.md#the-scores) |
| a port that takes an input alone splits the one dict check of click into three checks, which hide that the dict is equal (3 of 3 raters) | [README.md L52 at 9826be00](../evidence/an-input-may-sit-inside-the-expected-list-tuple-set-or-dict/containers-blind-rating/README.md#strong-and-weak-points) |
| the rules of the version of an input alone kept an example that its own runner refuses | [README.md L68 at 9826be00](../evidence/an-input-may-sit-inside-the-expected-list-tuple-set-or-dict/containers-blind-rating/README.md#rough-edges-of-this-build) |
| the rated runner takes an input as a key of a dict and after `**`, and refuses it after `*` | [issuecomment-7848478911.md L5, L55-L66](../evidence/an-input-may-sit-inside-the-expected-list-tuple-set-or-dict/input-reach-probes/issuecomment-7848478911.md) |

## Considered Options

- **An input alone, as before this record.** A list, a tuple, a set or a dict that holds an input computes its expected value. So a port splits the one dict check of click into three checks.
- **An operator on an input too, such as `name + "!"`.** The expected value repeats the code under test.
- **A test with no case compares to an input that a fixture gives.** The fixture computes that value, so code checks code.

## Decision Outcome

**Reach:** `crates/parsing/src/literal.rs` `crates/selection/src/rules.rs` `crates/selection/src/reason.rs` `crates/selection/src/with_cases.rs` `crates/assertion/src/rewrite.rs` `crates/parsing/tests/parse.rs` `crates/selection/tests/select.rs` `crates/assertion/tests/load.rs` `tests/case.bats` `tests/case_refused.bats`

**Area:** selection, assertion

**An input of the test may sit inside the list, the tuple, the set or the dict of an expected value, at any depth.**
It won because the rated form keeps the one dict check of click whole.
The input stands as an item, as a key or a value of a dict, or after `**` in a dict.
Each case gives it a literal, as for an input alone.

| expected value | in a test with cases | in a test with no case |
|---|---|---|
| `[name]`, `(name,)`, `{name}` | an expected value | `compares to the input name` |
| `{"range": expect}` | an expected value | `compares to the input expect` |
| `{name: 1}`, `{**base}` | an expected value | `compares to the input name`, `compares to the input base` |
| `[*names]` | `computes [*names]` | `computes [*names]` |
| `[name + "!"]` | `computes [name + "!"]` | `computes [name + "!"]` |

- **A list, a tuple, a set or a dict that holds an input is the expected value, on the left side too.**
- **A case that gives such an input a value that is no literal gets the line of an input alone:** `[computed-expected] upper gives name the value "ann".upper() (line 9), and an expected value is a literal`.
- **`{**{"a": 1}}` is a literal.**

```text
def test_twice(name: str) -> None:
    library = Library()
    library.join(name)
    library.join(name)
    assert library.rows == {name: 1}


twice = case(test_twice, name="ann")

test_inside.py::test_twice::twice failed
    assert library.rows == {name: 1}
      expected  {'ann': 1}
      reading   {'ann': 2}
```

**Downside:**

- **A test with no case gets the words of an input alone, such as `line 7 compares to the input name`, where the line holds `[name]`.**
- **An expected value that holds two inputs, in a test with no case, gives one refused line that names each input.**
- **`{**base}` is an expected value, and `[*names]` is not, as in the rated form.**

## Confirmation

`mise run test:rust` checks each row of the table, and a list on the left.
`mise run test:wheel` checks the figure and the lines of a case.

[May the expected value of a comparison hold an input inside a list, tuple, set or dict?](https://github.com/kalonji-tools/purba/issues/1602) decided the rule.

## Evidence

- **[rules-of-the-form](../evidence/an-input-may-sit-inside-the-expected-list-tuple-set-or-dict/rules-of-the-form/).** The rules sheet of a throwaway prototype of the test form, which a blind porter reads alone. It began as the rules of an earlier form, with eight changes that an API strategy agreed.
- **[containers-blind-rating](../evidence/an-input-may-sit-inside-the-expected-list-tuple-set-or-dict/containers-blind-rating/).** Three raters' scores of two versions of the form that differ in where an input may sit in a check. Each rater, in a fresh context, scored both versions blind beside pytest and oxitest. Each rater seeded two changes of the code under test, each alone.
- **[containers-red-probe](../evidence/an-input-may-sit-inside-the-expected-list-tuple-set-or-dict/containers-red-probe/).** The agent's probe on the pull request [feat: an input sits inside the expected list, tuple, set or dict](https://github.com/kalonji-tools/purba/pull/1629), as it read on 2026-12-18. It runs the new tests on the code before the change, and gives the reason that each fails.
- **[input-reach-probes](../evidence/an-input-may-sit-inside-the-expected-list-tuple-set-or-dict/input-reach-probes/).** The agent's two probes on [May the expected value of a comparison hold an input inside a list, tuple, set or dict?](https://github.com/kalonji-tools/purba/issues/1602), as they read on 2026-12-18. The first runs the rated runner on an input after `*`, after `**` and as a key of a dict. The item also keeps the agent's resolution of [How do raters who know nothing of the design score an input inside the expected list, tuple, set or dict, beside a bare input alone?](https://github.com/kalonji-tools/purba/issues/1627), as it read on 2026-12-18. It names the branch of the runner that the probe ran.
