## Question

**How do raters who know nothing of the design score a refusal of a `raises` or a `warns` that a helper enters, beside a run that lets it pass?**

The grilling of [A type-alone `raises` in a helper passes beside an assert](https://github.com/kalonji-tools/purba/issues/1630) agreed on a candidate, and the person decides it after this rating:

- **The run refuses a `raises` or a `warns` that a helper of the test module enters.** A helper of another module stays unseen, as for an assert.
- **In the act, the refusal is `[piece-in-helper]`, in the practice tier.** A suppression with a reason turns it into a warning.
- **In a reading, the refusal is `[piece-in-reading]`, in the outcome tier.** A suppression does not count.
- **These are the tiers of an assert in a helper:** `assert-before-expectation` in the act, and `assert-in-reading` in a reading ([load.rs L516-L543](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/assertion/src/load.rs#L516-L543)).

[A form of the report of a run owes a rating, L34](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L34). The candidate refuses a test that passes on `main`, and it adds a line to the report of a run.

The three versions, on seed A, a helper in the act, and seed B, a helper in a reading:

```text
"main", as main has it
  A  test_scope.py::test_type_alone_in_a_helper_beside_an_assert passed
  B  test_scope.py::test_reading passed

"rule"
  A  test_scope.py::test_type_alone_in_a_helper_beside_an_assert project error: [piece-in-helper] line 22 reaches the raises at line 13 of expect_closed, and a raises or a warns sits in the test's body
  B  test_scope.py::test_reading project error: [piece-in-reading] line 31 reaches the raises at line 26 of closes inside a reading, and a raises or a warns sits in the test's body

"fix"
  A  test_scope.py::test_type_alone_in_a_helper_beside_an_assert project error: [piece-in-helper] line 22 reaches the raises at line 13 of expect_closed; move with raises(Closed) into the test, around the last statement of its act
  B  test_scope.py::test_reading project error: [piece-in-reading] line 31 reaches the raises at line 26 of closes inside a reading; move with raises(Closed) into the test, around the last statement of its act
```

Seed A is the module of [post pass 7 of #1619](https://github.com/kalonji-tools/purba/pull/1619#issuecomment-7848259288). Seed B is a sketch, and no run on `main` printed its line. Each refused line is a sketch.

## Facts

- **On `main`, the test of seed A passes.** [A type-alone `raises` in a helper passes beside an assert](https://github.com/kalonji-tools/purba/issues/1630) holds its run.
- **Selection judges each piece in `own.statements` alone** ([selection `expect.rs` L92](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/selection/src/expect.rs#L92)). That list leaves out the body of each `def` and `class` ([`facts.rs` L75-L76](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/parsing/src/facts.rs#L75-L76)).
- **The run sees a piece only in a `with` of the test's body.** The rewrite wraps each item of such a `with` ([`rewrite.rs` L644-L663](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/assertion/src/rewrite.rs#L644-L663)), and the wrap reads `__purba_piece__` ([`load.rs` L1061-L1070](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/assertion/src/load.rs#L1061-L1070)).
- **The refused line of an assert in a helper names the test's line, the helper's line and the helper's name** ([the record of a breach, L129-L130](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L129-L130)). The run watches only the test module's code ([L127](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L127)).
- **The lines of a piece on `main` name the piece, its line and the rule**, such as `the raises at line 3 holds 2 statements, and a raises or a warns holds one statement, the one that raises or warns` ([selection `expect.rs` L46-L74](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/selection/src/expect.rs#L46-L74)).
- **In click at `328622d` and loguru at `03de324`, no `pytest.raises` or `pytest.warns` sits in a helper.** 172 sit in a function whose name starts with `test`. The count reads each function of each file under `tests/` with Python's `ast`, and leaves out each fixture. So a port of either holds no piece in a helper, and the versions differ only where a seed adds one ([the seven criteria apply only where the ported test files differ, L44](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md?plain=1#L44)).

## Done when

- A blind rating has scored the three versions.
- The person decides on [A type-alone `raises` in a helper passes beside an assert](https://github.com/kalonji-tools/purba/issues/1630), which this issue blocks.

Assisted-by: Claude:claude-opus-5-5
