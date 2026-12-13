# An id spells a case by the name that binds it

## Context and Problem Statement

[A case picks a fixture, sets a fixture's parameter, and nests `use` to reach a deeper one](a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md#decision-outcome) gives a [case](../../CONTEXT.md#case) its form, `case(…)`.
No record says how an id spells a case.

| fact | source |
|---|---|
| the record of a query gives the id of a case as `<file>::<test>::<case>`, and leaves how an id spells a case to the design of fixtures | [the record of a query, L116 and L154](https://github.com/kalonji-tools/purba/blob/a28f2741/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L116-L154) |
| an id holds each character that Python takes in a name | [the record of a query, L123](https://github.com/kalonji-tools/purba/blob/a28f2741/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L123) |
| purba prints a name as Python binds it, in NFKC: `def test_ﬁx():` printed as `test_lig.py::test_fix` | [`research/test-id-characters.md` L58](https://github.com/kalonji-tools/purba/blob/e52f9ca9/research/test-id-characters.md?plain=1#L58) |
| pytest spells a case from the text of its inputs, as `test_format[a-Message: {message}-Message: a\n]`, and spells `object()` as `format2` | [the probe, 2](https://github.com/kalonji-tools/purba/issues/1483#issuecomment-7669800530) |
| in the 8 test files under `benchmark/*/form*/` and `examples/` of the 1015 form, one name binds each of the 59 `case(…)` at the top of its module; the 23 rows of the pytest originals under `benchmark/*/pytest/` are literal lists with no `ids=` | [the probe, 1](https://github.com/kalonji-tools/purba/issues/1483#issuecomment-7669800530) |
| the 1015 form names a case by its variable, and refuses a `case(…)` that no name of its module holds, or that two names hold | [`FORM.md` L97 and L114 at `7d7d4d03`](https://github.com/kalonji-tools/purba/blob/7d7d4d03/prototypes/1015-form/FORM.md?plain=1#L97-L114) |
| selection refuses a test whose name the module binds again, and a test whose `def` sits under a statement | [the record of a test's decorators, L46 and L48](https://github.com/kalonji-tools/purba/blob/a28f2741/docs/decisions/a-test-carries-only-purbas-own-decorators.md?plain=1#L46-L48) |
| a `case(…)` of another module makes no test one with cases | [the record of a case's module, L46](https://github.com/kalonji-tools/purba/blob/a28f2741/docs/decisions/a-case-sits-in-the-module-of-its-test.md?plain=1#L46) |
| the line of a case of a fixture has no bracket, and is a project error of its module that blocks no test | [the record of a case's module, L48-L50](https://github.com/kalonji-tools/purba/blob/a28f2741/docs/decisions/a-case-sits-in-the-module-of-its-test.md?plain=1#L48-L50) |

## Considered Options

- **An id spells a case by the text of its inputs, as pytest does.** The id that pytest gives a loguru case holds a space, `{`, `}` and `\`. [No id of purba holds these](https://github.com/kalonji-tools/purba/blob/a28f2741/crates/query/src/lib.rs#L185-L192), so purba would need an escape. The id changes when an input changes, so the rerun of `.purba/failed.q` names nothing.
- **A case gives its id in a string, as pytest's `ids=` does.** No test can then name an input by that keyword. The string may hold a character that no id holds. The case also has two names to keep.
- **Each shape of a `case(…)` with no name of its own gets the check of a test of that shape.** A suppressed one still has no id.
- **purba runs a `case(…)` with no name of its own under its line, as `…::test_join::line-2`.** The id moves when the tester adds a line above the `case(…)`, so the rerun of `.purba/failed.q` names nothing, or another case.

## Decision Outcome

**Reach:** `crates/**` `tests/**` `/CONTEXT.md`

**Area:** fixtures, selection

**An id spells a [case](../../CONTEXT.md#case) by the name that binds it.**
Selection refuses a `case(…)` that has no name of its own.

```python
# tests/test_members.py
ann = case(test_join, name="ann")   # tests/test_members.py::test_join::ann
case(test_join, name="cat")         # refused: no name binds it
```

- **The id holds the name as Python binds it, in NFKC, as for a test.** An id holds each character that Python takes in a name, so an id can spell each case.
- **A `case(…)` has no name of its own when no name binds it, or when two names bind it.** It also has none when a comprehension builds it, or when the module binds its name again later.
- **Two shapes wait on a blind rating.** One is a `case(…)` under a statement, such as an `if` or a `for`. The other is the last `case(…)` of a name that the module binds again.
- **A `case(…)` with no name of its own makes no test one with cases, as a `case(…)` of another module does not.** A test whose each `case(…)` has no name of its own is a test with no `case(…)`.
- **The refusal names no check and has no bracket.** A suppressed `case(…)` still has no id, so a suppression cannot help.
- **Each `case(…)` with no name of its own gets a line, which is a [project error](../../CONTEXT.md#project-error) of its module and blocks no test.** The line of a case of a fixture is one too.

**Downside:**

- **A `case(…)` that a comprehension builds does not run.** The tester binds each `case(…)` to a name of its own.
- **A `case(…)` with no name of its own prints no line under a test.** The count holds it only as one error.
- **A renamed case takes a new id.** The rerun of a `.purba/failed.q` from before the rename names nothing.
- **A case whose name starts with `test` gets `name-without-def`,** as [a test carries only purba's own decorators](a-test-carries-only-purbas-own-decorators.md#decision-outcome) says of a test name that the module binds with no `def`.
- **A name that NFKC changes prints as Python binds it.** `ﬁx = case(…)` prints as `fix`.
- **A test whose each `case(…)` has no name of its own does not run where a parameter has no default.** Selection refuses such a [parameter of a test with no `case(…)`](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome).

## Confirmation

No command checks this record yet.
[Wayfinder: fixtures, the part that builds each input a test names](https://github.com/kalonji-tools/purba/issues/1435) carries `case` and `use` as pieces of the kit.
[A case sits in the module of its test](a-case-sits-in-the-module-of-its-test.md#decision-outcome) holds the other refusals of a `case(…)` that blocks no test.
[How do raters who know nothing of the design score the refusal of a case(…) under a statement, or of the later case(…) of a name bound again?](https://github.com/kalonji-tools/purba/issues/1501) holds the two shapes that wait.
