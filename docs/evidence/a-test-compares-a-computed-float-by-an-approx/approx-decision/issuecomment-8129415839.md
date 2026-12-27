## The answers of the grilling, and the spec

**A test compares a float that the code computed by an `approx` on that float, with the tolerance that the test names.**
The person decided it on 2026-12-27, in four rounds, the last after [a blind rating](https://github.com/kalonji-tools/purba/issues/1869#issuecomment-8129330732). Each purba line below is at `1c78b2ab`, unless its link names another commit.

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

| | the decision | weighed and not chosen |
|---|---|---|
| D1 | purba gives a test a way of its own to compare a computed float | the test compares by `abs(…) < t` or `round(…)` |
| D2 | it reaches a float at any depth of a list, a tuple or a dict | one number alone, as `math.isclose` does |
| D3 | a tolerance that the test does not name is refused | a default, as pytest and oxitest have |
| D4 | an `approx` goes on each float | one `approx` around the whole expected value: it scored 3.33 on clarity, beside 4.33, and it lets `1000001` pass for `1000000` |
| D5 | exactly one of `abs=` and `rel=`, and a 0 takes `abs=` | both at once |
| D6 | the reading is whatever Python subtracts the number from: a float, an int, a `Fraction`, a complex number. A `Decimal`, a bool and `nan` fail | floats alone |
| D7 | a failure shows the tolerance, and a `why` line with the place and the gap | the two values alone |
| D8 | the name is `approx` | a new name |
| D9 | the check of a library such as numpy is the question of [Can a library's own check, such as `numpy.testing.assert_allclose`, be the expectation of a test?](https://github.com/kalonji-tools/purba/issues/1868) | `approx` takes an array |
| D10 | a case may give an `approx` to an input that the test compares to | a literal alone |
| D11 | selection refuses a gap or a rounding by hand, and a suppression lets it run | both stay legal |
| D12 | only `==` takes an `approx` | `!=` too |
| D13 | `why` names the first float that is too far. [Does a failed == name the first item that differs?](https://github.com/kalonji-tools/purba/issues/1871) holds the rest | `why` names the first item of any type, beside an `approx` alone |

## The lines

| the test writes | the line |
|---|---|
| `approx(0.3)` | `[piece-arguments] the approx at line 7 takes no tolerance, and an approx takes one, abs= or rel=` |
| `approx(0.3, abs=1e-9, rel=1e-6)` | `[piece-arguments] the approx at line 7 takes two tolerances, and an approx takes one, abs= or rel=` |
| `approx(0, rel=1e-6)` | `[piece-arguments] the approx at line 7 takes rel= for a 0, and only 0 is within a share of 0: give it abs=` |
| `approx([0.3], abs=1e-9)` | `[piece-arguments] the approx at line 7 takes a list, and an approx takes one number` |
| `got != approx(0.3, abs=1e-9)` | `[piece-arguments] line 7 compares to an approx by !=, and only == takes an approx` |
| `got == {approx(0.3, abs=1e-9)}` | `[piece-arguments] the approx at line 7 sits in a set, and a set finds an item by its exact value` |
| `abs(got - 0.3) < 1e-9` | `[tolerance-by-hand] line 7 checks a gap and hides the reading: write got == approx(0.3, abs=1e-9)` |
| `round(got, 9) == 0.3` | `[tolerance-by-hand] line 7 rounds its reading: write got == approx(0.3, abs=5e-10)` |

`tolerance-by-hand` is a new check of the practice tier. `abs(drift) < 0.5` stays legal, and so does the gap of two readings.
A wheel of `49f98f5e` printed each line ([what it ran](https://github.com/kalonji-tools/purba/blob/e844b41a2eeeb7ee24528b75a29559a1352b865a/proto/1869/lines/cases.py), [what it printed](https://github.com/kalonji-tools/purba/blob/e844b41a2eeeb7ee24528b75a29559a1352b865a/proto/1869/lines/each.txt)).

## Two rules that the prototype breaks

The person agreed to both with this spec. [A probe](https://github.com/kalonji-tools/purba/blob/e844b41a2eeeb7ee24528b75a29559a1352b865a/proto/1869/lines/rows-each.txt) shows both.

- **An infinity equals only itself.** On the wheel of `49f98f5e`, `1.0 == approx(1e400, rel=1e-9)` passes, because a share of an infinity is an infinity.
- **Selection refuses a tolerance that is no number, or is below 0,** as `piece-arguments`. On that wheel, `abs=-1.0` ends the case as `raised: ValueError`, and `abs="x"` as `raised: TypeError`. Both are literals, so selection can read them.

## The checklist of the kit

[The kit's record](https://github.com/kalonji-tools/purba/blob/1c78b2ab/docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md#decision-outcome) asks each row of a new piece. Rows 3, 5 and 7 to 11 are judgements, and no probe ran them.

1. **Slot:** the body, on the expected side of an expectation, and the value that a `case(…)` gives an input.
2. **What selection reads:** the number and the tolerance, both literals. `approx(want, abs=1e-9)` is refused as `computed-expected`.
3. **Fit:** it fits each other piece. It gives no verdict of its own.
4. **Checks of its misuse:** `piece-arguments`. `computed-expected` refuses one inside an operator or inside another `approx`.
5. **Pairs that do not fit:** none.
6. **Data:** the words of `why`, as text, to reporting. The object stays in the process of its case.
7. **Outcome:** none new. The case is `failed`.
8. **A name that the tester invents:** none.
9. **A term of a query:** none.
10. **An interrupt:** nothing to undo.
11. **A dial:** none.
12. **Type stub:** two overloads, one with `abs=` and one with `rel=`. pyright and ty then report a missing tolerance, as [a rater ran them](https://github.com/kalonji-tools/purba/blob/52bb9e5714319be12a9b4ed5a8378a3e67c150ea/proto/1869/ratings/rater2_scores.md).
13. **Each Python:** the prototype ran on CPython 3.12.15 alone. 3.13, 3.14 and the free-threaded build are unmeasured.
14. **Outside a run:** it is a plain object. `0.1 + 0.2 == approx(0.3, abs=1e-9)` is `True`, and `approx(0.3)` raises a `TypeError` ([the probe](https://github.com/kalonji-tools/purba/blob/e844b41a2eeeb7ee24528b75a29559a1352b865a/proto/1869/lines/rows-each.txt)).
15. **The report:** `expected  0.3 ± 1.0e-09`, and the `why` line.

## What lands

1. **One new record holds the decision.** No title on `main` names a float, a tolerance or a rounding (`git ls-tree --name-only 1c78b2ab docs/decisions/ | grep -i 'float\|toleran\|approx\|number\|round'` prints nothing). Its title is the sentence in bold above.
2. **Three records and the glossary change where the answer reaches them:**
   - [the record of a bool, L50](https://github.com/kalonji-tools/purba/blob/1c78b2ab/docs/decisions/a-bool-equals-only-a-bool-in-an-expectation.md?plain=1#L50): "shows no `why` line" gains the exception of an `approx`;
   - [the record of a failed expectation, L32](https://github.com/kalonji-tools/purba/blob/1c78b2ab/docs/decisions/a-failed-expectation-shows-its-expected-value-and-its-reading.md?plain=1#L32): the side that holds an `approx` is the expected value;
   - [the record of a suppression, L56](https://github.com/kalonji-tools/purba/blob/1c78b2ab/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L56): the practice tier gains `tolerance-by-hand`;
   - [`CONTEXT.md` L119, Expectation](https://github.com/kalonji-tools/purba/blob/1c78b2ab/CONTEXT.md?plain=1#L119): an expected value may hold an `approx`.
3. **The code gets an issue of its own, filed when the records merge.** No line of `crates/` changes here.

## Downside

- **The tolerance stands on every float.** The rated port writes `rel=1e-6` 17 times.
- **A wrong name beside a float gets no `why`,** and scored 2 of 5. When a name and a float are both wrong, `why` names the float alone.
- **A set of floats and a dict with float keys have no way to a tolerance.**
- **An int too large for a float ends the case as `raised: OverflowError`.**
- **An `approx` in the argument of `startswith` raises a `TypeError` in the run,** and selection does not refuse it.
- **An exact `==` on a computed float is not refused.** `0.1 + 0.2 == 0.3` fails, and no line names `approx`.
