## Resolved

**A test with cases has no default, and each case names each input of its test.** Selection refuses a default on a test with cases, under the strict check `default-with-cases`, in the practice tier. The person decided this on 2026-12-11, from [the candidates](https://github.com/kalonji-tools/purba/issues/1451#issuecomment-7624870175) and [the blind rating](https://github.com/kalonji-tools/purba/issues/1457#issuecomment-7628727058).

```python
def test_lend(member: Member, library: Library) -> None: ...  # a test with cases has no default

few = case(test_lend, member=use(cat), library=use(stocked, books=("Dune",)))
```

1. **A test with cases has no default, and a default that is a value is refused too.** A test with no case keeps its defaults, as [a test names the fixture of each input](https://github.com/kalonji-tools/purba/blob/06210fe5/docs/decisions/a-test-names-the-fixture-of-each-input.md#decision-outcome) decides.
2. **Selection refuses a test with cases that keeps a default.** It is the first part that sees one. It parses the module, and it already refuses a parameter with no default.
3. **The check is `default-with-cases`, in the practice tier.** purba can call such a test, so its line prints a name in brackets, as [the record of a suppression, L46](https://github.com/kalonji-tools/purba/blob/06210fe5/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L46) says. A suppression with a reason keeps the default, and the test runs, as [L51](https://github.com/kalonji-tools/purba/blob/06210fe5/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L51) says of the practice tier. The person weighed the tier that is never suppressed, and a line with no name. No reason of [L52-L53](https://github.com/kalonji-tools/purba/blob/06210fe5/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L52-L53) fits a default, and the row with no name holds only a test that purba cannot call.
4. **The person picked this form below the top mean on clarity.** oxitest holds the top mean, 5.00. The form in which defaults stay scores 4.33, and this form 4.00. The form in which defaults stay scores at or above this form on each criterion. The person picked this form for two reasons:
   - In the form in which defaults stay, a case that leaves out an input that a fixture fills passes in silence, and neither type checker flags it ([the seeds, L1-L15](https://github.com/kalonji-tools/purba/blob/1b614296/prototypes/1015-form/rating-1457/ratings/redteam.txt?plain=1#L1-L15)). In this form, the runner, pyright and ty each refuse that case.
   - The person's criterion is that a form is explicit and clear, and that explicit wins where the two pull apart.

   Only rater 1 scored the two forms apart on clarity. It named the untyped `writer` that the porter of this form wrote.
5. **The line of `default-with-cases` is rated blind before a record holds it.** A line is text that a tester reads in the report, so it is a [form](https://github.com/kalonji-tools/purba/blob/06210fe5/CONTEXT.md#form). The rating blocks the record, and not this issue.

The cost is in [the candidates](https://github.com/kalonji-tools/purba/issues/1451#issuecomment-7624870175): the lines of `case(…)` grow from 28 to 42 in loguru and from 7 to 15 in flaskr.

Not checked: whether a case of a test can sit in a module other than the test's. Selection then would not see the case in the test's module.

## What comes next

- [How do raters who know nothing of the design score the line that refuses a default on a test with cases?](https://github.com/kalonji-tools/purba/issues/1464) rates the line.
- [Write the record that a test with cases keeps no default](https://github.com/kalonji-tools/purba/issues/1465) writes this answer into the records. The rating blocks it.
- [Does purba refuse two cases of one test that give the same inputs?](https://github.com/kalonji-tools/purba/issues/1458) is no longer blocked.

Assisted-by: Claude:claude-opus-5-5
