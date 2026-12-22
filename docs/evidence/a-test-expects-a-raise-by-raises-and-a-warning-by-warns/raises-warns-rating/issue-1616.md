## Question

**How do raters who know nothing of the design score `raises` and `warns`, beside a `try` of one path and `catch_warnings`?**

The grilling of [What form do `raises` and `warns` take when they join the kit?](https://github.com/kalonji-tools/purba/issues/1600) agreed on the candidates in [its state comment](https://github.com/kalonji-tools/purba/issues/1600#issuecomment-7836309708), and the person decides them after this rating. In short:

- **`with raises(Closed, match="closed") as caught:` and `with warns(DeprecationWarning, match="old") as caught:`.** Each takes one type and `match=` by keyword alone, sits in a `with` of its own around one statement, and ends the act. `caught.value` holds the exception, or the first warning that matched.
- **Inside `warns`, every category of warning shows.**
- **A `warns` may hold a `raises`. A `raises` that holds a `warns` is refused.**
- **Each failure line takes the words of a `try` of one path.**

[A form that a tester meets is rated blind before it is decided](https://github.com/kalonji-tools/purba/blob/479c8f5d/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L28-L38). Each candidate picks a form that a tester writes, or a line of the report of a run.

The two versions:

```text
"pieces"                                       "main", as main has it

  with raises(Closed, match="closed"):           got = None
      lend(shelf, "Dune")                        try:
                                                     lend(shelf, "Dune")
                                                 except Closed as e:
                                                     got = str(e)
                                                 assert got == "the library is closed"

  with warns(UserWarning, match="loud"):         with warnings.catch_warnings(record=True) as seen:
      shout()                                        shout()
                                                 assert str(seen[0].message) == "loud"

  a statement that does not raise:               a statement that does not raise:
    the raises at line 3 expects Closed,           the try at line 4 expects Closed,
    and the statement did not raise it             and the statement did not raise it
```

The lines of "pieces" are a sketch.

## Facts

- **The 1015 form expects a raise and a warning by `with raises(…)` and `with warns(…)`** ([FORM.md L83-L93](https://github.com/kalonji-tools/purba/blob/107b09a6/prototypes/1015-form/FORM.md?plain=1#L83-L93)). [Must a test that expects a raise name its message as well as its type?](https://github.com/kalonji-tools/purba/issues/1021#issuecomment-6919967513) decided what each checks: a `match=`, or a check of `caught.value`.
- **The kit of `main` holds neither piece** ([`crates/kit/src/lib.rs` L22-L29](https://github.com/kalonji-tools/purba/blob/479c8f5d/crates/kit/src/lib.rs#L22-L29)). A test expects a raise by a `try` of one path ([the record that a test returns nothing, L111-L112](https://github.com/kalonji-tools/purba/blob/479c8f5d/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L111-L112)).
- **On `main`, a test can expect a `UserWarning` by `catch_warnings(record=True)`, and cannot expect a `DeprecationWarning`** ([the probe in the state comment](https://github.com/kalonji-tools/purba/issues/1600#issuecomment-7836309708)). The default filters drop a `DeprecationWarning`, and execution refuses a filter of the test's own ([L132](https://github.com/kalonji-tools/purba/blob/479c8f5d/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L132)).
- **The 1015 runner already holds `raises` and `warns`** ([`cases.py` L173-L228](https://github.com/kalonji-tools/purba/blob/b7ef9322/prototypes/1015-form/rating-1575/forms/main/cases.py#L173-L228)). Its `warns` sets the filter `always` inside its block, and its guard lets it. For a statement that did not raise, its line holds `expected Closed matching 'closed'; the statement did not raise`.
- **loguru's `test_add_option_format.py` expects three raises** ([L61](https://github.com/Delgan/loguru/blob/28349be3cd740867bc947eef741c69370ca45735/tests/test_add_option_format.py#L61), [L67](https://github.com/Delgan/loguru/blob/28349be3cd740867bc947eef741c69370ca45735/tests/test_add_option_format.py#L67), [L86](https://github.com/Delgan/loguru/blob/28349be3cd740867bc947eef741c69370ca45735/tests/test_add_option_format.py#L86)). The first expects `TypeError` by its type alone, so each port names its message too.

## Criteria

[The seven criteria apply where the ported test files differ, L44](https://github.com/kalonji-tools/purba/blob/479c8f5d/docs/decisions/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md?plain=1#L44). The ports of the two versions differ at each raise and each warning, so the seven apply.

The rating also takes the criterion of [the rating of a line with the suggestion, L37](https://github.com/kalonji-tools/purba/blob/3557256e/prototypes/1015-form/rating-1561/ratings/RATER_PROMPT.md?plain=1#L37):

| criterion | what the rater judges |
|---|---|
| **8. what the line tells (first)** | for each seed: from the printed lines alone, what went wrong, and what to change |
| 1 to 7 | as [the table of the seven criteria](https://github.com/kalonji-tools/purba/blob/479c8f5d/docs/decisions/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md?plain=1#L50-L58) says |

[Each version must be able to reach 5 on criterion 8, L46](https://github.com/kalonji-tools/purba/blob/479c8f5d/docs/decisions/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md?plain=1#L46). The person checks that before the raters run.

The case of criterion 3, and the behaviour of criterion 6, in loguru's port:

- **Criterion 3:** a `format` of `None` raises `TypeError` that names `NoneType` ([`_logger.py` L1027-L1030](https://github.com/Delgan/loguru/blob/28349be3cd740867bc947eef741c69370ca45735/loguru/_logger.py#L1027-L1030)).
- **Criterion 6:** the built-in `filter()` as a `filter` raises `ValueError` that says "most likely a mistake" ([L982-L987](https://github.com/Delgan/loguru/blob/28349be3cd740867bc947eef741c69370ca45735/loguru/_logger.py#L982-L987)).

The real test of a warning names its own case and behaviour when the person picks it.

The raters score pytest and oxitest on each criterion, as [L48](https://github.com/kalonji-tools/purba/blob/479c8f5d/docs/decisions/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md?plain=1#L48) asks.

## Scope

Follow [the steps of a rating](https://github.com/kalonji-tools/purba/blob/479c8f5d/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L40-L48):

1. The runner is the version "main" that the person picked in [How do raters who know nothing of the design score the line of a stock's undo that raised, with Python's suggestion and the notes of its exception?](https://github.com/kalonji-tools/purba/issues/1575) ([`rating-1575/forms/main`](https://github.com/kalonji-tools/purba/tree/b7ef9322/prototypes/1015-form/rating-1575/forms/main)). A `rules/derive.py` writes each version and its written rules. The prototype is built on a branch from `proto/1575-undo-suggestion` at `b7ef9322`. It never merges.
   - **"pieces":** `raises` and `warns` as the state comment holds them. Each failure line takes the words of a `try` of one path. The runner refuses a line of the act after a piece, a second statement in a piece, a piece that shares its `with`, and a `raises` that holds a `warns`.
   - **"main":** no `raises` and no `warns`. A test expects a raise by a `try` of one path, and a warning by `warnings.catch_warnings(record=True)` with no filter of its own. The runner refuses a change of the filters, as `main` does, and shows no `DeprecationWarning` by default.
2. The ports are loguru's [`test_add_option_format.py`](https://github.com/Delgan/loguru/blob/28349be3cd740867bc947eef741c69370ca45735/tests/test_add_option_format.py), and one more real test that expects a warning. Its warning is of a category that the default filters show, such as `UserWarning`, so that "main" can port it. This issue finds candidates, and the person picks one before the raters run.
3. Three raters rate, each in a fresh context. They do not see this issue, the design history or an earlier score.
4. The two versions and oxitest carry shuffled letters. pytest is the original.
5. Each rater runs every version, and seeds each of these alone. Each note says: the tester meant a failure.
   1. In loguru's port, `logger.add` accepts the built-in `format()`: the statement does not raise.
   2. In loguru's port, the error of a markup says another message: the raise does not match.
   3. In the real test, the warning stops.
   4. In the real test, the warning says another message.

   In pytest and oxitest, the rater seeds the same. The rater also adds the case of criterion 3, and writes the smallest test that passes, as criterion 6 asks.
6. The venv is that of [the rating of a line with the suggestion](https://github.com/kalonji-tools/purba/blob/3557256e/prototypes/1015-form/rating-1561/README.md?plain=1#L93).

## What the answer reports

What [the record of what a blind rating shows](https://github.com/kalonji-tools/purba/blob/479c8f5d/docs/decisions/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md#decision-outcome) asks: the mean of the three raters on each criterion with each rater's score beside it, the strong and the weak points of each version, and the sentence "A round compares only with itself." It links each rater's scores, the exact prompt and the folder of the ports, at a commit.

## Done when

- A blind rating has scored the two versions.
- The person decides on [What form do `raises` and `warns` take when they join the kit?](https://github.com/kalonji-tools/purba/issues/1600), which this issue blocks.
