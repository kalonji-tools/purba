## Candidates

The grilling of 2026-12-11 agreed on the answers below. Each is a candidate, not a decision. [A blind rating](https://github.com/kalonji-tools/purba/blob/dacb290c/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md#decision-outcome) scores the form before the person decides.

The person's criteria: the form is explicit and clear, and a tester meets no hidden test and no duplicate test. Where explicit and clear pull apart, explicit wins, and a formatter keeps a long `case(…)` readable.

```python
def test_lend(member: Member, library: Library) -> None: ...  # a test with cases has no default

few = case(test_lend, member=use(cat), library=use(stocked, books=("Dune",)))
```

1. **A test with cases has no default.** Each case names each parameter of its test. pyright and ty flag a case that leaves one out ([the prototype, item 2](https://github.com/kalonji-tools/purba/issues/1456#issuecomment-7623056526)). A default on a test with cases either runs beside its cases, which is a hidden test, or never runs, so a case that leaves the input out gets a value that its line does not show. The 1015 runner does the second ([run.py L3132-L3136](https://github.com/kalonji-tools/purba/blob/1c7c6f3e/prototypes/1015-form/run.py#L3132-L3136)). No line on `main` says which: [`CONTEXT.md` L55](https://github.com/kalonji-tools/purba/blob/dacb290c/CONTEXT.md?plain=1#L55) names only a test with no inputs.
2. **A default that is a value is refused too.** In the prototype, `tries_left_out = case(test_retry, expected=3)` passes with `tries=3`, which its line does not show ([runs, L14 and L32](https://github.com/kalonji-tools/purba/blob/e39e6e01/prototypes/1015-form/runs/probes-1456.txt?plain=1#L14)).
3. **A test with no case keeps its defaults**, as [a test names the fixture of each input](https://github.com/kalonji-tools/purba/blob/dacb290c/docs/decisions/a-test-names-the-fixture-of-each-input.md#decision-outcome) decides.
4. **Selection refuses a test with cases that keeps a default.** It is the first part that sees one: it parses the module, and can see `name = case(test, …)` with no import ([the prototype, item 7](https://github.com/kalonji-tools/purba/issues/1456#issuecomment-7623056526)). It already refuses a parameter with no default.

In the two ports of the prototype, the lines of `case(…)` grow from 28 to 42 and from 7 to 15. One new input that every case of a test shares changes 6 to 22 lines, where a default changes 1 to 5.

Two cases with the same inputs both run, in either form. That is a question of its own.

## What comes next

- A blind rating scores this form beside the form in which defaults stay. It blocks this issue.
- A grilling asks whether purba refuses two cases with the same inputs. This issue blocks it.

Assisted-by: Claude:claude-opus-5-5
