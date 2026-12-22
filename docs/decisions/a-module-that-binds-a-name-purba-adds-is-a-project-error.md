# A module that binds a name purba adds is a project error

## Context and Problem Statement

Assertion puts a hook in each module that it loads.
Each marked assert calls the hook.
The hook shares the module's namespace with the tester's own names, so a name of the tester can replace it.

| fact | source |
|---|---|
| assertion puts `_purba_ran` in the module's namespace, beside the tester's own names | [`assertion`](https://github.com/kalonji-tools/purba/blob/f7c521b/crates/assertion/src/lib.rs#L199) |
| purba prints `unknown: no assert ran` for a module that defines `_purba_ran` and then fails an assert, and exits 2 | [issuecomment-6439623735.md L3, L28-L30](../evidence/a-module-that-binds-a-name-purba-adds-is-a-project-error/assert-mechanics-reach/issuecomment-6439623735.md), on a wheel from `f7c521b` |
| a check of the hook after the body catches a `def`, a `def` with a full-width letter, a `del`, an `import *` and a `globals().update` | [issuecomment-6444973004.md L9, L11-L17](../evidence/a-module-that-binds-a-name-purba-adds-is-a-project-error/assert-mechanics-reach/issuecomment-6444973004.md), on CPython 3.12, 3.14 and 3.14t |
| a check of the hook after each test catches a test that rebinds it | [issuecomment-6444973004.md L9, L11, L18](../evidence/a-module-that-binds-a-name-purba-adds-is-a-project-error/assert-mechanics-reach/issuecomment-6444973004.md), on CPython 3.12, 3.14 and 3.14t |
| a code object holds the local names of its function in `co_varnames`, `co_cellvars` and `co_freevars` | [the data model of Python](https://docs.python.org/3.12/reference/datamodel.html#code-objects) |
| Python normalises each name with NFKC when it compiles the module | [the reference of Python](https://docs.python.org/3.12/reference/lexical_analysis.html#identifiers) |
| execution gives a test an error when its call returns one that is not a failed assert | [`execution`](https://github.com/kalonji-tools/purba/blob/f7c521b/crates/execution/src/lib.rs#L207-L217) |

## Considered Options

- **A name that the module never writes.** It needs a walk of every name, and a name that command, dispatch and execution carry to the load. It misses `import *` and `globals().update(…)`.
- **A module that writes `_purba_ran` is an error that parsing shows.** Parsing sees only the text, and `import *` and `globals().update(…)` bind the name when the module runs.

## Decision Outcome

**Reach:** `crates/assertion/**`

**Area:** assertion

**A module that binds a name purba adds is a project error.**
The checks below stay inside assertion, and they see what the module binds when it runs.

- **The rule holds for each name of a hook that a rewrite adds:** `_purba_ran`, `_purba_read`, `_purba_reads`, `_purba_step`, `_purba_with`, `_purba_enters`, `_purba_missed` and each later hook.
- **Before the body of the module runs, the load checks that no function holds such a name as a local name.**
- **After the body runs, the load checks that each such name still holds what purba put there.**
- **When either check fails, the load fails.** The error is `NameError: <file> binds _purba_ran, the name of purba's assert hook`. For `_purba_read` or `_purba_reads`, it names purba's expectation hook instead. For `_purba_step` it names purba's step hook, for `_purba_with` or `_purba_enters` it names purba's with hook, and for `_purba_missed` it names purba's try hook.
- **After each test, assertion checks the hook again.** When the hook changes, that test has the outcome `raised`, with that `NameError`. Assertion then puts the hook back for the next test.

**Downside:**

- **A test module may not bind `_purba_ran`.** The name is not on the [public surface](../../CONTEXT.md#public-surface), and only the error names it.
- **A binding at the level of the module shows after the body ran.** The effects of the body stay.
- **A test that calls the hook on purpose can still forge a pass.** [A failure's kind is what the part that first sees it observes](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) names that limit.
- **A class body that binds `_purba_ran`, and asserts in that body, still forges a pass.** The name is an attribute of the class, and neither check reads it.
- **A test that rebinds the hook gives its error as the result of its call.** It prints as `raised`, and not as a project error.
- **`_purba_items` and `_purba_item`, the names that hold the reading and each item of an `all()` or an `any()`, are no hooks.** No check refuses a test that binds them. Inside an `all()` or an `any()`, the `<check>` of such a test reads purba's value, and not the test's.

## Confirmation

`mise run test:rust` checks that a module that binds `_purba_ran` fails to load with that `NameError`.
It checks a `def`, a full-width `def`, a `del`, an `import *` and a `globals().update`.
It checks a local name, a parameter, a loop target, a full-width local name and a closure.
It checks that a test that rebinds `_purba_ran` gives that `NameError`, even when its assert fails.
It checks that the next test finds the hook back.

It checks that a module that binds `_purba_read` fails to load, with the error that names the expectation hook.
It checks that a test that rebinds `_purba_read` gives that error, and that the next test reads through the hook.
`crates/assertion/tests/load.rs` holds each of these checks.

## Evidence

- **[assert-mechanics-reach](../evidence/a-module-that-binds-a-name-purba-adds-is-a-project-error/assert-mechanics-reach/).** The agent's post of the answers of two rounds on [How does purba keep its assert mechanics out of the reach of the tester's code?](https://github.com/kalonji-tools/purba/issues/660), and its spec that replaced its first one, as they read on 2026-10-27. They show the outcome of a module that binds the name of purba's assert hook, today and under each way weighed.
