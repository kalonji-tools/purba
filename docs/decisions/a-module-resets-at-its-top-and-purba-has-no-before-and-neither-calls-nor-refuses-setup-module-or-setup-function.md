# A module resets at its top, and purba has no `@before` and neither calls nor refuses `setup_module` or `setup_function`

## Context and Problem Statement

In [each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome), a [zygote](../../CONTEXT.md#zygote) loads the module once, and forks each test.
What the import of a module leaves reaches each of its tests.
No record says where a test resets that state.

| fact | source |
|---|---|
| on `main`, a call at the top of a module reaches each test, and with no call each test reads what the import left | [the probe, 1](https://github.com/kalonji-tools/purba/issues/1484#issuecomment-7670080096) |
| on `main`, with a thread alive after the load, the module loads in the process of each test, and the call at the top runs in each | [the probe, 2](https://github.com/kalonji-tools/purba/issues/1484#issuecomment-7670080096) |
| on `main`, a `raise` at the top of a module, and a call there of a function whose body raises, each give one project error of the module, which names no line of the module and no function; each test prints `blocked: … did not load` | [the probe, 3](https://github.com/kalonji-tools/purba/issues/1484#issuecomment-7670080096), [the probe of a call that raises](https://github.com/kalonji-tools/purba/pull/1510#issuecomment-7675678034) |
| on `main`, purba calls neither `setup_module` nor `setup_function`, and the test that needed the reset fails | [the probe, 5](https://github.com/kalonji-tools/purba/issues/1484#issuecomment-7670080096) |
| the 1015 form runs `@before(fn)` at the start of each case of the test that carries it | [FORM.md L150-L155 at 7d7d4d03](../evidence/a-module-resets-at-its-top-and-purba-has-no-before-and-neither-calls-nor-refuses-setup-module-or-setup-function/rules-of-the-form/FORM.md#fixtures-a-shared-setup) |
| an earlier answer picked `@before` on each test over a reset in each signature, and over `before_each` at the level of the module | [How does a test reuse an arrange, an act and an assert?, its table of choices](https://github.com/kalonji-tools/purba/issues/1010#issuecomment-6902837623) |
| in the 1015 runner, loguru's port prints the same lines of outcomes with `@before` on each test and with one call at the top, once the line numbers are taken out | [the probe, 4](https://github.com/kalonji-tools/purba/issues/1484#issuecomment-7670080096) |
| in one blind round, which compares only with itself, with 5 as best: each rater gave both forms the same score on criteria 1 to 7; on clarity, both scored 4.00 and oxitest 4.33; on the line of a reset that raises, `@before` scored 5.00 and the call at the top 2.33, where the 1015 runner refuses the file and drops its cases from the count | [the blind rating](https://github.com/kalonji-tools/purba/issues/1493#issuecomment-7673108595) |
| oxitest's port resets in a fixture with `autouse=True`, which reaches each test that never named it | [`__fixtures__.py` L28 at 03fbaaac](../evidence/a-module-resets-at-its-top-and-purba-has-no-before-and-neither-calls-nor-refuses-setup-module-or-setup-function/oxitest-autouse-reset/__fixtures__.py#L28) |
| of the 189 test files of the 9 pinned suites, none defines `setup_module`, `teardown_module`, `setup_function` or `teardown_function` at the level of the module | [the count](https://github.com/kalonji-tools/purba/issues/1494#issuecomment-7673585836) |

## Considered Options

- **`@before(fn)` on each test, as the prototype of the form has it.** A test that leaves out `@before` runs with no reset, and no line says so. `@before` also needs a name in the kit, a step of execution, an order beside fixtures and a line of its own.
- **A fixture of the reset that each test names.** Each test names it, and each case of a test with cases names it.
- **Selection refuses a module that defines `setup_module` or `setup_function`, under `foreign-framework`.** It also refuses a module that defines `setup_module` and calls it at its top, which is the reset that this record asks for.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** fixtures, execution, selection

**A call at a module's top resets what its import left, and purba has no `@before` and neither calls nor refuses `setup_module` or `setup_function`.**
A test can leave out `@before`, but the call at the top reaches each test.
A module that needs `setup_module` or `setup_function` calls it at its top, and a refusal of either would refuse that module.

```python
import loguru


def reset_logger() -> None:
    loguru.logger.remove()


reset_logger()  # once, at the top: each case forks from the state after it


def test_format() -> None: ...
```

- **The zygote runs the call once, as it loads the module.** Each case forks from the state after the call. What a case changes in memory ends with its process.
- **When the load leaves a Python thread alive, a file descriptor or a shared mapping, each test loads the module in its own process.** The call then runs in the process of each test.
  [A load that leaves a file descriptor or a shared mapping makes each test load its module](a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md#decision-outcome) holds the rule for a descriptor and a mapping.
- **The [kit](../../CONTEXT.md#kit) holds no `before`.**
- **A reset that only some tests need is a fixture that those tests name.** Each case of a test with cases names it, as [a test with cases has no default and no duplicate case](a-test-with-cases-has-no-default-and-no-duplicate-case.md#decision-outcome) says.
- **Selection treats `setup_module` and `setup_function` as any other function of its module.**

[Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) holds the load of a module and the fork of each test.

**Downside:**

- **A reset that raises stops the load of its module.** The module gives one [project error](../../CONTEXT.md#project-error), and each of its tests prints as blocked. [A load that raised names the top-level line where it stopped, and the frame that raised](a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised.md#decision-outcome) holds what the project error names.
- **Only a comment, or the fork of each case, tells a reader that the one call covers each case.**
- **The line of a test that needed `setup_module` or `setup_function` does not say that purba did not call it.**
- **A `teardown_function` that a suite from pytest keeps does not run, and no line says so.** The watch of the tree names a case that leaves a file, as [purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) says.

## Confirmation

`mise run test:wheel` checks in `tests/zygote.bats` that a module body runs once for all its tests.
It checks there that a module body that leaves a thread alive runs once more for each test.
No command checks that purba calls no `setup_module` or `setup_function`.

## Evidence

- **[rules-of-the-form](../evidence/a-module-resets-at-its-top-and-purba-has-no-before-and-neither-calls-nor-refuses-setup-module-or-setup-function/rules-of-the-form/).** The rules sheet of a throwaway prototype of the test form, which a blind porter reads alone. It began as the rules of an earlier form, with eight changes that an API strategy agreed. Later prototypes and ratings added rules to it.
- **[oxitest-autouse-reset](../evidence/a-module-resets-at-its-top-and-purba-has-no-before-and-neither-calls-nor-refuses-setup-module-or-setup-function/oxitest-autouse-reset/).** The oxitest port's fixtures file for a loguru test, from a blind rating of a reset at a module's top. The port came from loguru's own conftest, and the rating reused it from an earlier rating.
