# A test compares a float that the code computed by an `approx` on that float, with the tolerance that the test names

## Context and Problem Statement

[An expectation](../../CONTEXT.md#expectation) compares its reading with a literal, and `0.1 + 0.2 == 0.3` is false.
No title on `main` says how a test compares a float that the code under test computed.

| fact | source |
|---|---|
| `0.1 + 0.2 == 0.3` is false | [issuecomment-8129415839.md L96](../evidence/a-test-compares-a-computed-float-by-an-approx/approx-decision/issuecomment-8129415839.md) |
| no title on `main` at `1c78b2ab` names a float, a tolerance or a rounding | [issuecomment-8129415839.md L81](../evidence/a-test-compares-a-computed-float-by-an-approx/approx-decision/issuecomment-8129415839.md) |
| test runners and assertion libraries compare such a float by a function, a method, an object on the expected side, or a tolerance for a whole structure | [issuecomment-8128421431.md L3-L7](../evidence/a-test-compares-a-computed-float-by-an-approx/float-compare-research/issuecomment-8128421431.md) |
| no default is common to them, and three kinds of default each drew complaints | [issuecomment-8128421431.md L9-L12](../evidence/a-test-compares-a-computed-float-by-an-approx/float-compare-research/issuecomment-8128421431.md) |
| only the object on the expected side and the tolerance for a whole structure reach a float inside a dict | [issuecomment-8128421431.md L15](../evidence/a-test-compares-a-computed-float-by-an-approx/float-compare-research/issuecomment-8128421431.md) |
| with 5 as best, an `approx` on each float scored 4.33 on clarity, the first criterion of the rating, and one around the whole value scored 3.33 | [README.md L11-L15 at e844b41a](../evidence/a-test-compares-a-computed-float-by-an-approx/approx-rating/README.md) |
| an `approx` around the whole value lets `1000001` pass for `1000000`, and one on each float fails it | [probe-int.txt L14-L17, L40 at e844b41a](../evidence/a-test-compares-a-computed-float-by-an-approx/approx-rating/probe-int.txt) |
| three raters found that a wrong name beside a float gets no `why` | [README.md L35 at e844b41a](../evidence/a-test-compares-a-computed-float-by-an-approx/approx-rating/README.md) |
| on the wheel of the prototype, `1.0 == approx(1e400, rel=1e-9)` passes | [rows-each.txt L22-L24, L54 at e844b41a](../evidence/a-test-compares-a-computed-float-by-an-approx/approx-lines/rows-each.txt) |
| on that wheel, a tolerance below 0 and a tolerance that is a text each end the case as `raised` | [rows-each.txt L53, L57 at e844b41a](../evidence/a-test-compares-a-computed-float-by-an-approx/approx-lines/rows-each.txt) |
| on that wheel, a `Decimal` of 3.0 holds beside `approx(3, abs=1e-9)`, and fails beside `approx(3.0, abs=1e-9)` | [limits.txt L1-L2, L24-L29 at 27655cfb](../evidence/a-test-compares-a-computed-float-by-an-approx/approx-lines/limits.txt) |
| on that wheel, the item lines of an `all()` and of an `any()` show no `why` | [limits.txt L3-L4, L30-L37 at 27655cfb](../evidence/a-test-compares-a-computed-float-by-an-approx/approx-lines/limits.txt) |
| on that wheel, `10**400` holds beside `approx(10**400, abs=1)`, and raises beside a float or under `rel=` | [limits.txt L5-L7, L38-L40 at 27655cfb](../evidence/a-test-compares-a-computed-float-by-an-approx/approx-lines/limits.txt) |
| on that wheel, an `approx` that a case gives raises in a set, as a key, or beside a bare `!=` or `<`; in a list, `in` and `!=` run | [limits.txt L13-L18, L45-L50 at 27655cfb](../evidence/a-test-compares-a-computed-float-by-an-approx/approx-lines/limits.txt) |
| on that wheel, `immutable-input` refuses an expectation that reads two inputs, and passes it where the case gives one an `approx` | [limits.txt L19-L20, L51-L52 at 27655cfb](../evidence/a-test-compares-a-computed-float-by-an-approx/approx-lines/limits.txt) |
| on that wheel, `tolerance-by-hand` reads neither `round(got, -2)`, nor `ndigits=1`, nor a gap to an input of a case | [limits.txt L8-L12, L23, L41-L44 at 27655cfb](../evidence/a-test-compares-a-computed-float-by-an-approx/approx-lines/limits.txt) |

## Considered Options

- **The test compares by `abs(…) < t` or by `round(…)`.** The report then shows a gap or a rounded number, and hides the reading.
- **An `approx` reaches one number alone, as `math.isclose` does.** A float inside a dict then needs an expectation of its own.
- **A default tolerance.** The test does not show it, and no default is common to the tools.
- **One `approx` around the whole expected value.** It scored lower on clarity, and it loosens each int beside a float.
- **Both `abs=` and `rel=` at once.** The reader then works out which of the two holds.
- **The reading is a float alone.** An int and a `Fraction` then fail, though Python subtracts a float from each.
- **An `approx` takes an array of a library.** [Can a library's own check, such as numpy.testing.assert_allclose, be the expectation of a test?](https://github.com/kalonji-tools/purba/issues/1868) holds that question, because it reaches each check of a library.
- **A case gives a literal alone.** A test with cases could then compare no computed float.
- **A failure shows the two values alone.** The tester then works out the gap.
- **A gap or a rounding by hand stays legal.** Its report hides the reading.
- **`!=` takes an `approx` too.** "Not close" says little of the reading.
- **A new name, such as `near`.** A tester who knows pytest knows `approx`, and learns one name less.
- **`why` names the first item of any type that differs, beside an `approx` alone.** [Does a failed == name the first item that differs?](https://github.com/kalonji-tools/purba/issues/1871) asks it for every `==`.

## Decision Outcome

**Reach:** `/CONTEXT.md` `/purba.pyi` `crates/kit/**` `crates/parsing/src/facts.rs` `crates/parsing/src/literal.rs` `crates/parsing/src/lookup.rs` `crates/parsing/src/shape.rs` `crates/selection/**` `crates/assertion/src/hooks.rs` `crates/assertion/src/judge.rs` `tests/approx.bats` `tests/approx/**` `tests/strictness.bats` `tests/strictness/**`

**Area:** assertion, parsing, selection, strictness

**A test compares a float that the code computed by an `approx` on that float, with the tolerance that the test names.**
It won on clarity: each float carries its own tolerance, and each value beside it stays exact.

```python
from purba import approx

def test_report():
    rows = report()
    assert rows == [("work", approx(0.3, abs=1e-9)), ("idle", approx(0.7, rel=1e-6))]
```

```text
      expected  [('work', 0.3 ± 1.0e-09), ('idle', 0.7 ± 7.0e-07)]
      reading   [('work', 0.4), ('idle', 0.7)]
      why       [0][1]: 0.1 apart
```

- **An `approx` takes one number, and exactly one of `abs=` and `rel=`.** The number and the tolerance are both literals, so selection refuses `approx(want, abs=1e-9)` as `computed-expected`. A `rel=` is a share of the expected number, so a 0 takes `abs=`.
- **It sits at any depth of a list, a tuple or a dict on the expected side.** It is no item of a set and no key of a dict, because each finds an item by its exact value.
- **An `approx` of a literal counts as a literal.** So a case may give one to an input that the test compares to, as in `case(test_sum, expect=approx(0.3, abs=1e-9))`.
- **The reading is whatever Python subtracts the number from: a float, an int, a `Fraction` or a complex number.** A bool and `nan` fail. A `Decimal` fails beside a float and holds beside an int, because Python subtracts an int from a `Decimal` and refuses a float.
- **An infinity equals only itself.** A share of an infinity is an infinity, so each number would otherwise pass.
- **Only `==` takes an `approx`.**
- **A failure shows a `why` line with the place of the first float that is too far, and the gap.** The item lines of an `all()` or an `any()` show none. For a reading that does not subtract, the line reads `a Decimal and a float do not subtract`. The `why` line is an exception to [a bool equals only a bool in an expectation](a-bool-equals-only-a-bool-in-an-expectation.md#decision-outcome).
- **Selection refuses a gap or a rounding by hand, as `tolerance-by-hand`.** The check reads `abs(x - m) < t` and `round(x, n) == m`, where `m` and `t` are literals. It reads `math.fabs`, `<=` and either order too, and an `n` of 0 or more, by position. `abs(drift) < 0.5` and the gap of two readings stay legal.
- **Outside a run, an `approx` is a plain object.** `0.1 + 0.2 == approx(0.3, abs=1e-9)` is `True`, and `approx(0.3)` raises a `TypeError`.

| check | tier | where it sees it | when |
|---|---|---|---|
| `piece-arguments` | cannot help | selection | an `approx` with no tolerance, two tolerances, `rel=` for a 0, a tolerance that is no number, is below 0 or is unpacked, another keyword, two values by position, or a value that is no number; an `approx` in a set, as a key, or beside an operator other than `==` |
| `tolerance-by-hand` | practice | selection | a test checks a gap or a rounding by hand |

| the test writes | the line |
|---|---|
| `approx(0.3)` | `[piece-arguments] the approx at line 7 takes no tolerance, and an approx takes one, abs= or rel=` |
| `approx(0.3, abs=1e-9, rel=1e-6)` | `[piece-arguments] the approx at line 7 takes two tolerances, and an approx takes one, abs= or rel=` |
| `approx(0, rel=1e-6)` | `[piece-arguments] the approx at line 7 takes rel= for a 0, and only 0 is within a share of 0: give it abs=` |
| `approx(0.3, abs="x")` | `[piece-arguments] the approx at line 7 takes a str as abs=, and a tolerance is an int or a float` |
| `approx(0.3, abs=-1.0)` | `[piece-arguments] the approx at line 7 takes abs=-1.0, and a tolerance is 0 or more` |
| `approx(0.3, places=3)` | `[piece-arguments] the approx at line 7 takes places=, and an approx takes one tolerance, abs= or rel=` |
| `approx(0.3, **{"abs": 1e-9})` | `[piece-arguments] the approx at line 7 unpacks its tolerance, and an approx names it, abs= or rel=` |
| `approx(0.3, 1e-9, abs=1)` | `[piece-arguments] the approx at line 7 takes 2 values by position, and an approx takes one` |
| `approx([0.3], abs=1e-9)` | `[piece-arguments] the approx at line 7 takes a list, and an approx takes one number` |
| `got != approx(0.3, abs=1e-9)` | `[piece-arguments] line 7 compares to an approx by !=, and only == takes an approx` |
| `got == {approx(0.3, abs=1e-9)}` | `[piece-arguments] the approx at line 7 sits in a set, and a set finds an item by its exact value` |
| `got == {approx(0.3, abs=1e-9): 1}` | `[piece-arguments] the approx at line 7 is a key of a dict, and a dict finds a key by its exact value` |
| `abs(got - 0.3) < 1e-9` | `[tolerance-by-hand] line 7 checks a gap and hides the reading: write got == approx(0.3, abs=1e-9)` |
| `round(got, 9) == 0.3` | `[tolerance-by-hand] line 7 rounds its reading: write got == approx(0.3, abs=5e-10)` |

**Downside:**

- **The tolerance stands on every float.**
- **A wrong name beside a float gets no `why`.** When a name and a float are both wrong, `why` names the float alone.
- **A set of floats, and a dict with float keys, take no tolerance.**
- **Beside a float, an int too large for a float ends the case as `raised: OverflowError`.** An expected int that large does so under `rel=`, unless the reading equals it.
- **An `approx` in the argument of `startswith` raises a `TypeError` in the run.** Selection does not refuse it.
- **Selection does not see where a test puts an `approx` that a case gives.** In a set, as a key, or beside a bare `!=` or `<`, it raises a `TypeError` in the run. In a list, `got in [want]` and `[got] != [want]` run.
- **An `approx` that raises in a `case(…)` blocks each test of its module.** Python builds the values of each case as the module loads.
- **Selection computes no tolerance.** `approx(0.3, abs=1 - 2)` ends the case as `raised: ValueError`.
- **An `approx` under another name is refused.** After `from purba import approx as near`, `got == near(0.3, abs=1e-9)` is `computed-expected`.
- **A suppression does not let `got in [approx(0.3, abs=1e-9)]` run, though Python can run it.** `piece-arguments` sits in the tier that no suppression helps.
- **`round(got, -2) == 1200`, `round(got, ndigits=1) == 0.3` and `round(got, 2) == approx(0.3, abs=1e-9)` stay legal.** So does a gap or a rounding by hand against an input of a case.
- **No line names `approx` when a test compares a computed float by a plain `==`.** `0.1 + 0.2 == 0.3` fails, and shows the two values.

## Confirmation

`mise run test:rust` checks each line of the table, what stays legal, and what an `approx` equals outside a run.
`mise run test:wheel` checks the figure, the `why` line, the stub, and a case of each check on the installed purba.

[How does a test compare a float that the code under test computed?](https://github.com/kalonji-tools/purba/issues/1865) decided this record.
[A bool equals only a bool in an expectation](a-bool-equals-only-a-bool-in-an-expectation.md#decision-outcome) decides the `why` line of each other `==`.
[A failed expectation shows its expected value and its reading](a-failed-expectation-shows-its-expected-value-and-its-reading.md#decision-outcome) decides which side is the expected value.
[A suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) holds the tier of each check.

## Evidence

- **[approx-decision](../evidence/a-test-compares-a-computed-float-by-an-approx/approx-decision/).** The agent's answers and spec on [How does a test compare a float that the code under test computed?](https://github.com/kalonji-tools/purba/issues/1865), as they read on 2026-12-27.
- **[approx-lines](../evidence/a-test-compares-a-computed-float-by-an-approx/approx-lines/).** `cases.py` writes one test for each line and each legal use, and `each.txt` holds what purba printed for them. `rows-each.txt` holds a probe of odd values. `limits.sh` writes one test for each limit, and `limits.txt` holds what purba printed for them. Each ran on CPython 3.12.15, on a wheel of `49f98f5e` of the branch `proto/1869-approx-rating`.
- **[approx-rating](../evidence/a-test-compares-a-computed-float-by-an-approx/approx-rating/).** The findings on [How do raters who know nothing of the design score approx on each float, beside approx around the whole expected value?](https://github.com/kalonji-tools/purba/issues/1869), as they read on 2026-12-27. It holds the report, the prompt and the scores of three raters, each in a fresh context. `probe-int.txt` holds what each form printed for an int beside a float.
- **[float-compare-research](../evidence/a-test-compares-a-computed-float-by-an-approx/float-compare-research/).** The agent's findings on [How do test runners and assertion libraries compare a float that the code under test computed, and what has each default tolerance cost?](https://github.com/kalonji-tools/purba/issues/1867), as they read on 2026-12-27. It reads the source of each tool, and runs a grid of pairs on some of them.
