# A test with cases has no default and no duplicate case

## Context and Problem Statement

[A case picks a fixture, sets a fixture's parameter, and nests `use` to reach a deeper one](a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md#decision-outcome) gives a [case](../../CONTEXT.md#case) its form, `case(…)`.
The record of a test that names the fixture of each input gave each test a typed default.
The record of a case showed tests with cases that keep theirs.
No record decided whether two cases of one test may give the same inputs.

| fact | source |
|---|---|
| each test names the fixture of each of its inputs in a typed default | [the record of a test that names the fixture of each input, L33](https://github.com/kalonji-tools/purba/blob/1c980a85/docs/decisions/a-test-names-the-fixture-of-each-input.md?plain=1#L33) |
| whether two cases of one test may give the same inputs was an open question | [Does purba refuse two cases of one test that give the same inputs?](https://github.com/kalonji-tools/purba/issues/1458) |
| the record of a case showed `test_lend` with cases and with its defaults, and its case `other` left out `member` | [the record of a case, L48-L54](https://github.com/kalonji-tools/purba/blob/1c980a85/docs/decisions/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md?plain=1#L48-L54) |
| a default on a test with cases either runs beside its cases, which is a hidden test, or never runs, so a case that leaves the input out gets a value that its line does not show | [the candidates, item 1](https://github.com/kalonji-tools/purba/issues/1451#issuecomment-7624870175) |
| where a test with cases keeps its defaults, a case that leaves out an input that a fixture fills passes in silence, and neither pyright nor ty flags it; where it has no default, the runner of the prototype, pyright and ty each refuse that case | [the answer, item 4](https://github.com/kalonji-tools/purba/issues/1451#issuecomment-7629067748), [redteam.txt L1-L15 at 1b614296](../evidence/a-test-with-cases-has-no-default-and-no-duplicate-case/no-default-rating-probes/redteam.txt#L1-L15) |
| in one blind round, which compares only with itself, with 5 as best: on clarity, oxitest scored 5.00, the form that keeps defaults 4.33, and the form with no default 4.00 | [the rating](https://github.com/kalonji-tools/purba/issues/1457#issuecomment-7628727058) |
| in the two ports of the prototype, the lines of `case(…)` grow from 28 to 42 and from 7 to 15 when each case names each input | [the candidates](https://github.com/kalonji-tools/purba/issues/1451#issuecomment-7624870175) |
| of six pairs of cases, text and `==` agree on two; `1 + 1` and `2` differ in text; two lambdas of one text, and `x=n` with `n` bound again between the cases, differ by `==`; `np.array([1, 2])` twice raises `ValueError` under `==` | [the answer, the table](https://github.com/kalonji-tools/purba/issues/1458#issuecomment-7629517686), [probes-1458.txt at 7d7d4d03](../evidence/a-test-with-cases-has-no-default-and-no-duplicate-case/duplicate-case-probes/probes-1458.txt) |
| the runner of the prototype seeds `random` from the name of a case; under the seed 2 of a run, two cases of one text drew 6 and 2 | [run.py L2743 at 7d7d4d03](../evidence/a-test-with-cases-has-no-default-and-no-duplicate-case/prototype-runner/run.py#L2743), [the answer, what the text costs](https://github.com/kalonji-tools/purba/issues/1458#issuecomment-7629517686) |
| purba can call a test that keeps a default, and no reason of the two tiers that are never suppressed fits a default | [the answer, item 3](https://github.com/kalonji-tools/purba/issues/1451#issuecomment-7629067748) |
| in one blind round, which compares only with itself, with 5 as best: on what the line tells, the lines that say the change and count each case that they stop scored 5.00 on both breaches, and the lines that do not say the change scored 4.00 | [the rating](https://github.com/kalonji-tools/purba/issues/1467#issuecomment-7650031404) |
| the line that did not say the change named no case for a default, so its fix took a second run for two of three raters | [the rating](https://github.com/kalonji-tools/purba/issues/1467#issuecomment-7650031404) |
| selection imports no test file | [the record of the seam, L43](https://github.com/kalonji-tools/purba/blob/1c980a85/docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md?plain=1#L43) |

## Considered Options

- **A test with cases keeps its defaults, and a case may leave out an input.** A case that leaves out an input that a fixture fills then passes in silence.
- **`default-with-cases` is never suppressed, or prints no name.** No reason of the two tiers that are never suppressed fits a default. purba can call a test that keeps a default, so the row with no name does not fit it either.
- **Two cases give the same inputs when their values are `==`.** Selection would import the module, and call a tester's `==`.
- **A refusal does not say the change, and the cases of a refused test leave the count.** The line of a default named no case, so its fix took a second run.

## Decision Outcome

**Reach:** `crates/**` `tests/**` `/CONTEXT.md` `/LANDSCAPE.md`

**Area:** fixtures

**A test with cases has no default, and each case names each input of its test.**
Selection refuses a default on such a test, under `default-with-cases`.
It refuses a duplicate case, one whose inputs have the text of an earlier case of its test, under `same-inputs`.
Both checks sit in the practice tier.
The person picked this form below the top mean on clarity.
In the form that keeps defaults, a case that leaves out an input that a fixture fills passes in silence.

```python
def test_lend(member: Member, library: Library) -> None: ...

few  = case(test_lend, member=use(cat), library=use(stocked, books=("Dune",)))
same = case(test_lend, library=use(stocked, books=("Dune",)), member=use(cat))  # refused: the inputs of few
```

- **A test with no `case(…)` keeps its defaults.** [A test with no `case(…)` names the fixture of each input](a-test-names-the-fixture-of-each-input.md#decision-outcome) holds them. On a test with cases, selection refuses a default that is a value too.
- **Selection refuses a case that leaves out an input with no default.** purba cannot build such a case, so its refusal has no name and no bracket.
- **Two cases give the same inputs when each parameter gets an expression of the same syntax tree.** The order of the inputs, spacing and comments do not count. An input by position counts as the parameter that it fills. Selection reads the parse of the module, so it needs no import, and never calls a tester's `==`.
- **Selection refuses the later of two such cases, and the earlier one runs.**
- **The line of `default-with-cases` names the test, and says the change.** It names each default, and each case that leaves out its input, with the line of that case. Each case of the test then prints as [blocked](../../CONTEXT.md#blocked-test), and counts in the column `blocked`. The error counts once, as [a blocked test has no outcome](a-blocked-test-has-no-outcome.md#decision-outcome) says of a module that does not load.
- **The line of the later case of `same-inputs` names the earlier case and its line, and says the change.** The later case counts as blocked, and the error counts once.

  ```
  tests/loguru/test_add_option_format.py::test_format project error: [default-with-cases] test_format has cases, so each case names each input: drop the default of writer, `= use(writer)`; give `writer=use(writer)` in format_no_field (line 43)
      a test can suppress it above its def: # purba: suppress[default-with-cases] <reason>
  tests/flaskr/test_blog.py::test_login_required::login_required_create_again project error: [same-inputs] login_required_create_again gives the inputs of login_required_create (line 93): give it inputs of its own, or remove it
      a test can suppress it above its def: # purba: suppress[same-inputs] <reason>
  tests/loguru/test_add_option_format.py::test_format::format_no_field blocked: test_format keeps a default beside its cases
  ```

  The person kept the words of the blocked line after [a blind rating](https://github.com/kalonji-tools/purba/issues/1554#issuecomment-7746954313).
  [The refusal of a check in the practice tier says where a test suppresses it](the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it.md#decision-outcome) gives the line under each such refusal.
  [Its Confirmation](the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it.md#confirmation) says what builds that line.

  The id of a case ends in the name that binds it, as [an id spells a case by the name that binds it](an-id-spells-a-case-by-the-name-that-binds-it.md#decision-outcome) decides.
- **A suppression of either check sits above the test, and covers each case of the test.** Under a suppression of `default-with-cases`, the test runs with its default. Its warning shows under the first case that leaves out an input, or under the first case when none does. Under a suppression of `same-inputs`, each case runs. One warning holds the words of each later case, and shows under the first of them.
- **Selection judges no case of a test that keeps a default.** So a suppression of a check that a case breaks stays unjudged there, unless the body of the test breaks that check.

**Downside:**

- **The lines of `case(…)` grow.** Each case names each input, even an input that every case shares.
- **A case whose input has other text and the same value runs.** `count=1 + 1` runs beside `count=2`, where the test passes `count` to its act.
- **Selection refuses a case whose input has the same text and another value.** `x=n` is such an input, when the module binds `n` again between the two cases. A suppression lets both run.
- **A tester cannot copy a case to draw other values of `random`.** The runner of the prototype seeds each case from its name, so two cases of one text can draw other values there. A suppression lets both run.
- **Under a suppression, the warning still says the fix.** A tester who keeps the default or the copy on purpose reads a fix that the tester turned down.
- **A second copy of a case runs under the reason that the tester gave for the first.** A suppression covers each case of the test.
- **A test that keeps a default shows no fault of its cases.** Each shows once the default goes, or under a suppression of `default-with-cases`.
- **The line of `default-with-cases` gives no line of the default.** It gives the line of each case that leaves out the input.

## Confirmation

`mise run test:wheel` checks in `tests/case_refused.bats` that selection refuses a test with cases that keeps a default, under `default-with-cases`.
It checks that each case that the query picks prints as blocked.
It checks that selection refuses the later of two cases whose inputs have one syntax tree, under `same-inputs`, and that the earlier runs.
It checks that a suppression of either check lets each case run.
`tests/case_refused.bats` and `tests/case.bats` check where the warning of each suppression shows.
[A case picks a fixture, sets a fixture's parameter, and nests `use` to reach a deeper one](a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md#decision-outcome) holds the other breaches of a case.

## Evidence

- **[no-default-rating-probes](../evidence/a-test-with-cases-has-no-default-and-no-duplicate-case/no-default-rating-probes/).** Probes of a blind rating's seeded failures, on a form with defaults and a form with none. After the raters scored, a script dropped one input of a case, in a fresh copy of each version. It then ran the runner, pyright and ty on each copy.
- **[duplicate-case-probes](../evidence/a-test-with-cases-has-no-default-and-no-duplicate-case/duplicate-case-probes/).** The output of probes of six pairs of cases, each two cases of one test that give the same inputs. A script ran the pairs under the runner, then compared each pair by text and by value.
- **[prototype-runner](../evidence/a-test-with-cases-has-no-default-and-no-duplicate-case/prototype-runner/).** The runner of a throwaway prototype of the test form, built for blind ratings. It began as a copy of an earlier form's runner, with eight changes that an API strategy agreed. Later prototypes changed it further.
