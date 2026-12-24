# An id spells a case by the name that binds it

## Context and Problem Statement

[A case picks a fixture, sets a fixture's parameter, and nests `use` to reach a deeper one](a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md#decision-outcome) gives a [case](../../CONTEXT.md#case) its form, `case(…)`.
No record says how an id spells a case.

| fact | source |
|---|---|
| the record of a query gives the id of a case as `<file>::<test>::<case>`, and leaves how an id spells a case to the design of fixtures | [the record of a query, L116 and L154](https://github.com/kalonji-tools/purba/blob/a28f2741/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L116-L154) |
| an id holds each character that Python takes in a name | [the record of a query, L123](https://github.com/kalonji-tools/purba/blob/a28f2741/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L123) |
| purba prints a name as Python binds it, in NFKC: `def test_ﬁx():` printed as `test_lig.py::test_fix` | [test-id-characters.md L58 at e52f9ca9](../evidence/an-id-spells-a-case-by-the-name-that-binds-it/test-id-character-survey/test-id-characters.md) |
| pytest spells a case from the text of its inputs, as `test_format[a-Message: {message}-Message: a\n]`, and spells `object()` as `format2` | [issuecomment-7669800530.md L83, L90, L94, L97](../evidence/an-id-spells-a-case-by-the-name-that-binds-it/case-binding-probe/issuecomment-7669800530.md) |
| in the 8 test files under `benchmark/*/form*/` and `examples/` of the form prototype, one name binds each of the 59 `case(…)` at the top of its module; the 23 rows of the pytest originals under `benchmark/*/pytest/` are literal lists with no `ids=` | [issuecomment-7669800530.md L10, L59-L68, L71](../evidence/an-id-spells-a-case-by-the-name-that-binds-it/case-binding-probe/issuecomment-7669800530.md) |
| the form prototype names a case by its variable, and refuses a `case(…)` that no name of its module holds, or that two names hold | [FORM.md L97-L114 at 7d7d4d03](../evidence/an-id-spells-a-case-by-the-name-that-binds-it/rules-of-the-form/FORM.md#cases) |
| selection refuses a test whose name the module binds again, and a test whose `def` sits under a statement | [the record of a test's decorators, L46 and L48](https://github.com/kalonji-tools/purba/blob/a28f2741/docs/decisions/a-test-carries-only-purbas-own-decorators.md?plain=1#L46-L48) |
| selection imports no test file | [the record of the seam, L43](https://github.com/kalonji-tools/purba/blob/e9e37e7a/docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md?plain=1#L43) |
| of the 189 test files of the 9 pinned suites, one defines the tests `test_b` and `test_u` under an `if` at the module's level, and again under its `else:`; one builds the rows of a `parametrize` under a `for` | [issuecomment-7674678351.md L28, L30, L32-L33, L407-L410](../evidence/an-id-spells-a-case-by-the-name-that-binds-it/case-refusal-rating/issuecomment-7674678351.md) |
| the rating ported dogpile.cache's `test_dbm_backend.py` at `dc9f4233`, which defines the class `DBMBackendTest` under `if has_fcntl:` | [the original, L41](https://github.com/sqlalchemy/dogpile.cache/blob/dc9f42331aeb796694c0d04b9a8cd01cbaa4e09d/tests/cache/test_dbm_backend.py#L41) |
| on what the run tells, raters scored the form prototype, which runs both shapes, 4.00 on a name bound again and 2.00 on a case under an `if`; the form that refuses both scored 5.00 on each | [issuecomment-7675360699.md L3, L11, L20-L21](../evidence/an-id-spells-a-case-by-the-name-that-binds-it/case-refusal-rating/issuecomment-7675360699.md) |
| on readability, clarity and ease of use, the form that refuses both scored 3.00, 3.67 and 3.00, and the form prototype 4.00 on each; the two ports differ in more than the rule, so these criteria do not measure the rule alone | [issuecomment-7675360699.md L23](../evidence/an-id-spells-a-case-by-the-name-that-binds-it/case-refusal-rating/issuecomment-7675360699.md) |
| the port of the form that refuses both copies the two tests of `DBMBackendTest` into tests of their own under `@skip_if`; two of three raters changed one copy while the other still passed | [issuecomment-7674678351.md L3](../evidence/an-id-spells-a-case-by-the-name-that-binds-it/case-refusal-rating/issuecomment-7674678351.md), [issuecomment-7675360699.md L23, L34, L36](../evidence/an-id-spells-a-case-by-the-name-that-binds-it/case-refusal-rating/issuecomment-7675360699.md) |
| a `case(…)` of another module makes no test one with cases | [the record of a case's module, L46](https://github.com/kalonji-tools/purba/blob/a28f2741/docs/decisions/a-case-sits-in-the-module-of-its-test.md?plain=1#L46) |
| the line of a case of a fixture has no bracket, and is a project error of its module that blocks no test | [the record of a case's module, L48-L50](https://github.com/kalonji-tools/purba/blob/a28f2741/docs/decisions/a-case-sits-in-the-module-of-its-test.md?plain=1#L48-L50) |

## Considered Options

- **An id spells a case by the text of its inputs, as pytest does.** The id that pytest gives a loguru case holds a space, `{`, `}` and `\`. [No id of purba holds these](https://github.com/kalonji-tools/purba/blob/a28f2741/crates/query/src/lib.rs#L185-L192), so purba would need an escape. The id changes when an input changes, so the rerun of `.purba/failed.q` names nothing.
- **A case gives its id in a string, as pytest's `ids=` does.** No test can then name an input by that keyword. The string may hold a character that no id holds. The case also has two names to keep.
- **Each shape of a `case(…)` with no name of its own gets the check of a test of that shape.** A suppressed one still has no id.
- **purba runs a `case(…)` with no name of its own under its line, as `…::test_join::line-2`.** The id moves when the tester adds a line above the `case(…)`, so the rerun of `.purba/failed.q` names nothing, or another case.
- **Selection takes a `case(…)` under a statement, and the last `case(…)` of a name bound again, as the form prototype does.** Where the condition of an `if` fails, the case is gone, and no line says so. A copied case that keeps its name runs its new inputs under the old name. [How do raters who know nothing of the design score the refusal of a case(…) under a statement, or of the later case(…) of a name bound again?](https://github.com/kalonji-tools/purba/issues/1501) scored it below the form that refuses both on what the run tells, and above it on readability, clarity and ease of use. The scores are in [issuecomment-7675360699.md L3, L11, L20-L21, L23](../evidence/an-id-spells-a-case-by-the-name-that-binds-it/case-refusal-rating/issuecomment-7675360699.md).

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
- **A `case(…)` has no name of its own when no name binds it, or when two names bind it.** It also has none when a comprehension builds it. Each `case(…)` of a name that the module binds again has none. The last one has none too, so a copied case cannot run new inputs under the old name.
- **A `case(…)` under a statement at the module's level has no name of its own, whether or not import runs it.** An `if`, a `for` and a `try` are such statements. Selection reads the source and imports no test file, so it cannot see whether import binds such a `case(…)`. It refuses a test whose `def` sits under a statement for the same reason, as [a test carries only purba's own decorators](a-test-carries-only-purbas-own-decorators.md#decision-outcome) says.
- **A case that runs only where a condition holds takes a test of its own under `@skip_if`.** Python runs the condition of `@purba.skip_if` when the module loads, as [a test carries a # purba: comment for what purba alone reads, and a piece for what Python runs](a-test-carries-a-purba-comment-for-what-purba-alone-reads-and-a-piece-for-what-python-runs.md#decision-outcome) says.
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
- **A condition on part of a test's cases costs a test of its own, which copies the test's body.** The two copies can drift, and the tester keeps them alike by hand.
- **Selection refuses a `case(…)` under a statement where import runs it too.** The tester moves it to the top of the module, or into a test of its own.

## Confirmation

`mise run test:wheel` checks in `tests/case.bats` that a case runs under the id that its name spells, in NFKC.
It checks that a query and `.purba/failed.q` name a case by that id.
It checks the line of each shape of a `case(…)` with no name of its own, and that the line blocks no test.
`mise run test:rust` checks the rows of `own_name` in `crates/selection/src/case.rs`.
[A case sits in the module of its test](a-case-sits-in-the-module-of-its-test.md#decision-outcome) holds the other refusals of a `case(…)` that blocks no test.

## Evidence

- **[test-id-character-survey](../evidence/an-id-spells-a-case-by-the-name-that-binds-it/test-id-character-survey/).** A survey of which characters each part of a test's id can hold, and how runners keep an id typeable. It parsed each code point under four CPython builds, and compared pytest, cargo test, nextest, go test and Jest.
- **[rules-of-the-form](../evidence/an-id-spells-a-case-by-the-name-that-binds-it/rules-of-the-form/).** The rules sheet of a throwaway prototype of the test form, which a blind porter reads alone. It began as the rules of an earlier form, with eight changes that an API strategy agreed. Later prototypes and ratings added rules to it.
- **[case-binding-probe](../evidence/an-id-spells-a-case-by-the-name-that-binds-it/case-binding-probe/).** The agent's probe on [How does an id spell a case of a test?](https://github.com/kalonji-tools/purba/issues/1483), as it read on 2026-12-13. A script of `ast` counts how the ports in `prototypes/1015-form/` at `7d7d4d03` bind each `case(…)`. Then pytest 9.0.3 collects two `parametrize` marks, and shows the id that it gives each case.
- **[case-refusal-rating](../evidence/an-id-spells-a-case-by-the-name-that-binds-it/case-refusal-rating/).** The agent's probe and resolution on [How do raters who know nothing of the design score the refusal of a case(…) under a statement, or of the later case(…) of a name bound again?](https://github.com/kalonji-tools/purba/issues/1501), as they read on 2026-12-13. The probe runs the form prototype and pytest on dogpile.cache's `test_dbm_backend.py`, and scans 9 pinned suites for both shapes. The resolution gives the scores of three raters, and the pick of the form that refuses both shapes.
