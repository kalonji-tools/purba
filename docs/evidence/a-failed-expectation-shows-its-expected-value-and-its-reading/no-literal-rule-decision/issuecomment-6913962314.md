## Resolved

**A check with no literal value keeps the rules that [Which rules of the experiment shape that refuse ordinary Python does purba keep, and which does it relax?](https://github.com/kalonji-tools/purba/issues/1015#issuecomment-6913308708) decides, and a check of an iterable gets issues of its own.**
A round trip compares to a literal, and to an input once `case()` joins. A relation between two calls stays refused, and a tester departs from it with a suppression. A comparison to `True` stays a check, and a failed expectation shows its reading.

```text
 A CHECK WITH NO LITERAL                            DECIDED
 assert loads(dumps({"a": 1})) == {"a": 1}          ✓ a check, today
 def test_rt(o={"a": 1}): … loads(dumps(o)) == o    ✓ once case() joins
 o = {"a": 1}  …  loads(dumps(o)) == o              ! computed, as today
 assert hash(a) == hash(b)                          ! computed; suppress[computed-expected] <reason>
 assert x is True                                   ✓ a check of the exact value, as today
 a failed expectation                               shows  expected  []  /  reading  [-3]
 each item, a lazy product, an emptied iterator     → two issues of this map
 @given(…)                                          out of scope
```

### Decide

1. **A round trip compares to a literal, or to an input that takes a literal in every case.** `assert loads(dumps({"a": 1})) == {"a": 1}` passes the rules of `main` today. An input takes the literal's place once `case()` joins the public surface. A value bound in the test stays computed, because it can hide a computation of the code under test.
2. **A relation between two calls stays refused as a computed expected value.** `assert hash(a) == hash(b)` has no literal that a tester can write. The tester departs with `# purba: suppress[computed-expected] <reason>` above the test, as [What is the syntax of a departure, and what is the name of each strict check?](https://github.com/kalonji-tools/purba/issues/1014#issuecomment-6910701712) names it. The test stays the same, so it is no weaker.
3. **A comparison to `True` stays a check.** `assert x is True` fails when `x` is `"yes"`, where a bare `assert x` holds, so it is stronger than a bare assert, and 79 asserts of the corpus write it. `assert all(…) is True` loses the item that breaks it, as any `bool` reading does, and the issue for an iterable takes that.
4. **A failed expectation shows its reading beside the expected value.** On `main` a failed case quotes only the assert, so the item that broke a check is lost. [A failed expectation shows its reading](https://github.com/kalonji-tools/purba/issues/1024) builds it.
5. **A check of an iterable goes to two issues of this map.** The person asked for a utility for iterables, and not only a list of the items that break a rule. [Which checks of an iterable do test tools offer, and what does each show when it fails?](https://github.com/kalonji-tools/purba/issues/1023) surveys other tools. [How does a test check an iterable: a property of each item, a product that is lazy, and an iterator that a check empties?](https://github.com/kalonji-tools/purba/issues/1025) then builds a form and rates it blind.
6. **An input that a library generates, such as Hypothesis's `@given`, is out of scope.** `main` has no generator of inputs, and `@given` is a `foreign-decorator` that a tester may suppress.

### Measured

[The probes](https://github.com/kalonji-tools/purba/tree/3087cb0807e7ca2fbf215b08de2d8daafa3c2c97/prototypes/1016-no-literal) ran 22 test modules under the wheel of `main` at f0c787f, and counted each shape over the 4,404 tests of the 9 pinned suites of [the cost of the rules](https://github.com/kalonji-tools/purba/tree/8e712dbffa95985777551b4d9d5c743083c8ba29/prototypes/1015-rules-cost).

| shape | in 4,404 tests | `main` today |
|---|---|---|
| a round trip in one statement | 14 asserts, 6 of them a decode of an encode | passes with a literal; refused with a value bound in the test |
| a round trip across statements | 61 asserts; 32 of 35 deep ones start from a value bound in the test | refused as computed |
| a relation between two calls or attributes | 212 asserts in 140 tests | refused as computed |
| `assert all(…)` or `any(…)` | 16 asserts in 13 tests | refused as not one comparison |
| an assert in a loop | 159 asserts in 93 tests | refused as an assert before the first expectation |
| a comparison to `True` | 79 asserts in the test files, each `is True`; none `== True` | passes |
| a test under `@given` | 65 tests, 59 of them in attrs | refused as a foreign decorator |

For an iterable, one comparison reaches the items in order, the items in any order, a member, a count, a subset and the first items of an endless one. Items that can be neither hashed nor sorted need a stand-in, such as `sorted(map(repr, it))`.

### Considered

| question | weighed | chosen | from |
|---|---|---|---|
| a relation between two calls | admitted as a relation, and refused (`main`) | refused, with a suppression as the departure | the question of this issue, and the code of `main` |
| a check of each item | a list of the items that break the rule, and a utility for iterables | a utility, in issues of its own | this issue's question, and the person's answer |
| a comparison to `True` | passes (`main`), refused, and refused for `== True` alone | passes: `is True` checks the exact value | the code of `main`, and the person's answer to a correction |
| a failed line | the assert alone (`main`), and the assert with its reading | the reading | the code of `main`, and this issue's question |

### What it leaves

- **A suppression has its syntax and its names, and no issue of this map builds it.** Until one does, a test that relates two calls has no way out on `main`. 140 of the 4,404 tests write one such check.
- **A round trip from an input waits for `case()`.** Until then, the expected value of a round trip is a literal written twice.
- **The gaps for an iterable stay open** until the prototype issue closes: a property of each item, a lazy product whose code runs inside the check, and an iterator that one check empties.

Assisted-by: Claude:claude-opus-5-5
