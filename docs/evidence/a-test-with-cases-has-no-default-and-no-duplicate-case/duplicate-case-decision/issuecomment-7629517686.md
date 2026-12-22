## Resolved

**Selection refuses a case whose inputs have the text of an earlier case of its test, under the strict check `same-inputs`, in the practice tier.** The person decided this on 2026-12-11, in a grilling.

```python
two       = case(test_count, expected=2, library=use(stocked))
two_again = case(test_count, expected=2, library=use(stocked))  # refused: the inputs of two
```

1. **Selection refuses the later case, and the earlier one runs.** The refusal names both cases and their lines. The person's criterion is that a tester meets no duplicate test ([the candidates of defaults with cases](https://github.com/kalonji-tools/purba/issues/1451#issuecomment-7624870175)). Selection already refuses a test that its module defines twice ([a test carries only purba's own decorators, L70](https://github.com/kalonji-tools/purba/blob/06210fe5/docs/decisions/a-test-carries-only-purbas-own-decorators.md?plain=1#L70)).
2. **Two cases give the same inputs when each parameter of the test gets an expression of the same syntax tree.** The order of the inputs, spacing and comments do not count. An input given by position counts as the parameter that it fills, because `case` takes inputs by position too ([`cases.py` L74 at `7d7d4d03`](https://github.com/kalonji-tools/purba/blob/7d7d4d03/prototypes/1015-form/cases.py#L74)). Selection parses the module, so it needs no import ([the prototype, item 7](https://github.com/kalonji-tools/purba/issues/1456#issuecomment-7623056526)), refuses before any test runs, and never calls a tester's `==`.
3. **The check is `same-inputs`, in the practice tier.** purba can call each case, so its line prints a name in brackets ([the record of a suppression, L46](https://github.com/kalonji-tools/purba/blob/06210fe5/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L46)). A suppression with a reason runs both cases ([L51](https://github.com/kalonji-tools/purba/blob/06210fe5/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L51)). No reason of [L52-L53](https://github.com/kalonji-tools/purba/blob/06210fe5/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L52-L53) fits.
4. **The line of `same-inputs` is rated blind before a record holds it, beside the line of `default-with-cases`.** An issue is narrowed and never widened, so one new rating and one new record task replace the two issues that held `default-with-cases` alone.

[The probe](https://github.com/kalonji-tools/purba/blob/7d7d4d03/prototypes/1015-form/README.md?plain=1#L124-L141) compared six pairs of cases by text and by `==`. The 1015 runner ran each case, and refused none ([the run](https://github.com/kalonji-tools/purba/blob/7d7d4d03/prototypes/1015-form/runs/probes-1458.txt)).

| later ≡ earlier | the inputs | text | `==` |
|---|---|---|---|
| `two_again` ≡ `two` | `expected=2` twice | same | same |
| `two_sum` ≡ `two` | `1 + 1`, then `2` | other | same |
| `up_again` ≡ `up` | two lambdas of one text | same | other |
| `draw_again` ≡ `draw` | `top=6` twice | same | same |
| `second_n` ≡ `first_n` | `x=n`, with `n` bound again between | same | other |
| `grid_again` ≡ `grid` | `np.array([1, 2])` twice | same | raises `ValueError` |

What the text costs:

- **A case whose input has other text and the same value runs.** `two_sum` runs beside `two`. Where a tester suppresses `default-with-cases`, a case that leaves an input out runs beside a case that gives its default.
- **A case whose input has the same text and another value is refused.** `second_n` reads 4 where `first_n` reads 2. A suppression lets both run. Neither port of loguru and flaskr assigns a name twice at the level of the module, or repeats the text of a case.
- **The 1015 runner seeds `random` from the name of a case** ([`case_seed`, L2743](https://github.com/kalonji-tools/purba/blob/7d7d4d03/prototypes/1015-form/run.py#L2743)). Under seed 2, `draw` drew 6 and `draw_again` drew 2. A suppression lets both run. No record on `main` says how purba seeds `random`.

Not checked: two cases of one test in two modules. [May a case of a test sit in a module other than the module of its test?](https://github.com/kalonji-tools/purba/issues/1466) asks where a case sits.

## What comes next

- [How do raters who know nothing of the design score the lines that refuse a default on a test with cases, and a case with the inputs of an earlier case?](https://github.com/kalonji-tools/purba/issues/1467) rates both lines. It replaces [the rating of the line of `default-with-cases` alone](https://github.com/kalonji-tools/purba/issues/1464).
- [Write the records that a test with cases keeps no default, and that selection refuses a case with the inputs of an earlier case](https://github.com/kalonji-tools/purba/issues/1468) writes both answers into the records. It replaces [the record task of `default-with-cases` alone](https://github.com/kalonji-tools/purba/issues/1465). The rating blocks it.

Assisted-by: Claude:claude-opus-5-5
