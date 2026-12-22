# A case sits in the module of its test

## Context and Problem Statement

[A case picks a fixture, sets a fixture's parameter, and nests `use` to reach a deeper one](a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md#decision-outcome) gives a [case](../../CONTEXT.md#case) its form, `case(…)`.
No record says in which module a `case(…)` sits.

| fact | source |
|---|---|
| a run whose query names one file parses one file | [the record of a query, L94](https://github.com/kalonji-tools/purba/blob/b9d46b3a/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L94) |
| selection imports no test file, so it cannot learn the value of a name | [the record of the seam, L43](https://github.com/kalonji-tools/purba/blob/b9d46b3a/docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md?plain=1#L43) |
| command lends only each selected module to assertion | [`LANDSCAPE.md`, L57](https://github.com/kalonji-tools/purba/blob/b9d46b3a/LANDSCAPE.md?plain=1#L57) |
| a suppression acts at a test or a module, and purba counts it as used only when it turns a violation of a selected test into a warning | [the record of a suppression, L48 and L64](https://github.com/kalonji-tools/purba/blob/b9d46b3a/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L48-L64) |
| selection refuses a test name that a module imports with `from`, whatever the name holds | [the record of a test's decorators, L58](https://github.com/kalonji-tools/purba/blob/b9d46b3a/docs/decisions/a-test-carries-only-purbas-own-decorators.md?plain=1#L58) |
| the runner of the prototype refuses a case of a test of another module, and runs each other test | [run.py L3112-L3115 at 1b614296](../evidence/a-case-sits-in-the-module-of-its-test/prototype-runner/run.py#L3112-L3115), [redteam.txt at 8165f03a](../evidence/a-case-sits-in-the-module-of-its-test/other-module-breach-runs/redteam.txt) |
| in one blind round, which compares only with itself, with 5 as best, on what the line tells: the line of a case of a test of another module scored 5.00, and the line of the runner of the prototype 2.33; the line of a case of a fixture scored 4.67, and the line of the runner 3.67 | [issuecomment-7649991888.md L3, L7, L9, L20, L22](../evidence/a-case-sits-in-the-module-of-its-test/other-module-rating/issuecomment-7649991888.md) |
| for a case of a test of another module, the line of the runner of the prototype says that a test is a function named `test…`, though the case names such a function, and gives no change to make | [issuecomment-7649991888.md L28, L37](../evidence/a-case-sits-in-the-module-of-its-test/other-module-rating/issuecomment-7649991888.md) |
| an import gives selection the name of a module, and how a test module imports a module beside it is an open question | [`crates/parsing/src/facts.rs`, L358-L390](https://github.com/kalonji-tools/purba/blob/4c69abc2/crates/parsing/src/facts.rs#L358-L390), [issue-637.md L1-L3, L24-L25](../evidence/a-case-sits-in-the-module-of-its-test/import-beside-question/issue-637.md) |

## Considered Options

- **A case sits in any module.** The cases of a test then change with the files that a run parses.
- **`case-of-another-module` in the practice tier.** purba reads no expectation of a test in a module that the run does not select. No site of a suppression reaches such a test either.
- **The line of the runner of the prototype.** It gives no change to make.
- **Execution refuses a case of a fixture.** Selection reads the name of the first argument of `case(…)` before execution runs. By that name, selection already tells such a case from a case of a test of another module.
- **The line of a case of a test of another module names the file of that module.** Selection reads only the name of the module that an import gives, and no record says how an import finds a file.

## Decision Outcome

**Reach:** `crates/**` `tests/**` `/CONTEXT.md`

**Area:** fixtures

**A [case](../../CONTEXT.md#case) sits in the module of its test.**
Selection refuses a `case(…)` of a test of another module, under `case-of-another-module`.
It tells such a case from a case of a fixture by the name of the first argument of `case(…)`.

```python
# test_b.py
from test_a import test_x as x

def writer() -> Writer: ...

two  = case(x, n=2)       # refused: [case-of-another-module]
mine = case(writer, n=2)  # refused: a case of a fixture, with no bracket
```

- **A run reads the cases of a test only in the module of that test.** A `case(…)` of another module makes no test one with cases. So `test_x`, which no `case(…)` of `test_a.py` names, keeps its defaults, and runs as one case. `default-with-cases` and `same-inputs` read only the cases in `test_a.py`.
- **A run that names only the module of the test says nothing of a `case(…)` of that test in another module.** It parses one file, as [purba picks a test by its name, and the tests of a run by one query](purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md#decision-outcome) says. Each run that parses `test_b.py` refuses `two`.
- **Selection tells the two refusals apart by the name of the first argument of `case(…)`.** A name that starts with `test`, or that an import binds from such a name, gets `case-of-another-module`. A dotted name, such as `test_a.test_x`, counts by its last name. Any other first argument gets the line of a case of a fixture, which names no check and has no bracket. Selection reads which statement binds the name, and not its value. So selection refuses a case of a fixture, and execution does not.
- **purba never suppresses `case-of-another-module`.** No site of a suppression reaches such a case, because the module of the case holds no test of it. purba also reads no expectation of a test in a module that the run does not select.
- **Each line is a project error of the module that holds the `case(…)`, and blocks no test.** The line holds the path of that module, as the line of an unused suppression does.
- **The line of a case of a test of another module names the test by its name in its own module.** It names that module as its import names it. A first argument that no import binds names no module. It names the line number of the case after the name of the case, as the person picked after a blind rating, in [issuecomment-7746954313.md L7, L19](../evidence/a-case-sits-in-the-module-of-its-test/case-lines-rating/issuecomment-7746954313.md). That line is the line where the `case(…)` starts, as the person picked, in [issuecomment-7750587195.md L7, L9](../evidence/a-case-sits-in-the-module-of-its-test/case-lines-rating/issuecomment-7750587195.md).

  ```
  tests/loguru/test_more.py project error: [case-of-another-module] format_question (line 4) is a case of test_format, a test of the module test_add_option_format: a case sits in the module of its test, so move it beside test_format
  tests/loguru/test_add_option_format.py project error: writer_case is a case of writer, a fixture: a case is of a test, a function named `test…`; to set an input of the fixture writer, give it in a case of a test: `case(test_…, x=use(writer, key=…))`, or where the test does not name writer, `x=use(f, y=use(writer, key=…))`
  ```

[A suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) holds the tier of `case-of-another-module`.

**Downside:**

- **The line of a case of a fixture calls the name a fixture, whatever the name holds.** Selection cannot tell a fixture from another function. A first argument that is no name, such as a `lambda`, gets that line too. The line names it by its text.
- **The line of a case of a test of another module names a module, and not a file.** The tester finds the file of that module.
- **`from test_a import test_x`, with no alias, also gets `name-without-def`.** The tester then reads two lines for one `case(…)`.
- **A run of `test_a.py` alone runs `test_x` on its defaults, and says nothing of `two`.**
- **No probe shows that purba reads no expectation of a test in a module that the run does not select.** The tier of `case-of-another-module` rests in part on command's line in `LANDSCAPE.md`.

## Confirmation

`mise run test:wheel` checks in `tests/case_refused.bats` that a case of a test of another module is a project error of its module, which blocks no test.
It checks a case that names its test by an alias, by a dotted name, or by a name that no import binds.
It checks a case of a fixture too.
It checks that a run of the module of that test runs the test once, on its default.
It checks that a suppression of `case-of-another-module` is a fault.

`tests/case_refused.bats` checks that the line of `case-of-another-module` names the line where the `case(…)` starts, also in a case over several lines.
[A case picks a fixture, sets a fixture's parameter, and nests `use` to reach a deeper one](a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md#decision-outcome) holds the other breaches of a case.

## Evidence

- **[prototype-runner](../evidence/a-case-sits-in-the-module-of-its-test/prototype-runner/).** The runner of a throwaway prototype of the test form, built for blind ratings. It began as a copy of an earlier form's runner, with eight changes that an API strategy agreed. Later prototypes changed it further.
- **[other-module-breach-runs](../evidence/a-case-sits-in-the-module-of-its-test/other-module-breach-runs/).** The runner's lines and exit codes for three breaches seeded in fresh copies of each form's port. They come from a blind rating of a pipeline that sits in one module. After the raters scored, a script ran each port whole, then the seeded file alone.
- **[other-module-rating](../evidence/a-case-sits-in-the-module-of-its-test/other-module-rating/).** The agent's resolution of [How do raters who know nothing of the design score a pipeline that sits in one module, and the lines that refuse a case or a stage of another module?](https://github.com/kalonji-tools/purba/issues/1470), as it read on 2026-12-12. Three raters scored the forms "any" and "one" blind.
- **[import-beside-question](../evidence/a-case-sits-in-the-module-of-its-test/import-beside-question/).** The agent's question of [How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637), as it read on 2026-10-25. It states the open question on `main` at `770ebb6`.
- **[case-lines-rating](../evidence/a-case-sits-in-the-module-of-its-test/case-lines-rating/).** The agent's resolution of [Rate blind the lines of a case that leaves out an input, unpacks its inputs, gives a key that its test does not take, or gives an expected value that is no literal, of a case of another module, and of a case that a default blocks](https://github.com/kalonji-tools/purba/issues/1554), and its replacement of two sentences, as they read on 2026-12-15. Three raters scored each line blind.
