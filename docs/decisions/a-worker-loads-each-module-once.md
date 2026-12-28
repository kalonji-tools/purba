# A worker loads each module once, and command hands each module once

## Context and Problem Statement

Dispatch hands execution one test at a time.
The tests of `test_a.py` share one module.
Each slice of the walking skeleton needs to know what crosses to dispatch, and how often a module loads.

| fact | source |
|---|---|
| pytest 9.0.3 runs the body of a test module once for its three tests | [issuecomment-6252106214.md L17-L19](../evidence/a-worker-loads-each-module-once/module-body-runs-probe/issuecomment-6252106214.md) |
| a selected test, the rewritten text of its module and the text of each assert cross as plain data | [command lends one parse to selection and assertion](https://github.com/kalonji-tools/purba/blob/f40c283/docs/decisions/command-lends-one-parse-to-selection-and-assertion.md#decision-outcome) |

## Considered Options

- **Execution loads the module again for each test.** The module body then runs once for each test. An outcome can then differ from pytest's.
- **Each selected test carries the rewritten text of its module.** Each test of a module then carries a copy of the same text.

## Decision Outcome

**Reach:** `crates/**` `/LANDSCAPE.md`

**Area:** execution

**A worker loads each module once, and command hands each module once.**
The module body runs once for its tests, as under pytest.
The worker of the module's [zygote](../../CONTEXT.md#zygote) loads it.
Each test's process starts from the module as the load left it.

```mermaid
sequenceDiagram
  participant command
  participant execution
  participant worker as the zygote's worker
  command->>execution: each module once, as assertion's rewrite of it, and its selected tests
  execution->>worker: the module, to load it before its first test
  loop each selected test
    execution->>worker: a function's name, the name of its case if it has one, each stock that blocks it, and each check of fixtures that a suppression of its test reaches
  end
```

The sequence of one run in [the landscape](../../LANDSCAPE.md#the-parts-and-their-dependencies) draws these hand-offs too.
A worker does not load a module again after the module fails to load.
Execution runs none of that module's tests.

[Execution calls a test by its function's name, and reporting prints the identity it is given](execution-calls-a-test-by-its-functions-name.md#decision-outcome) holds why execution takes a function's name.
[A holder loads the libraries at the top of a module](a-holder-loads-the-libraries-at-the-top-of-a-module.md#decision-outcome) holds which libraries load before the module does.

**Downside:**

- **A module whose load leaves a Python thread alive, a descriptor, a shared mapping or a process loads again in the process of each test.** Its body then runs once more than its tests and their replays.
  [A load that leaves a file descriptor or a shared mapping makes each test load its module](a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md#decision-outcome) holds the rule for a descriptor and a mapping.
  [A load that leaves a process alive makes each test load its module, and the process is a breach of each case](a-load-that-leaves-a-process-alive-makes-each-test-load-its-module-and-the-process-is-a-breach-of-each-case.md#decision-outcome) holds the rule for a process.

## Confirmation

`mise run test:rust` checks that a zygote loads a module once for two of its tests.
It checks that a module that fails to load runs its body once for two of its tests.
It checks that execution runs no test of such a module, and hands each on as blocked.
It checks that the second of two tests reads the module as its load left it, and not as the first test changed it.
`mise run test:wheel` checks that a module body runs once for all its tests.

`mise run test:rust` does not check that command hands each module once.
Stage one gives each test file once, by its path from the [root](../../CONTEXT.md#root), so command hands each module at most once.
[Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) says how each test reaches the module that its zygote loaded.

## Evidence

- **[module-body-runs-probe](../evidence/a-worker-loads-each-module-once/module-body-runs-probe/).** The agent's probe on [What does each part hand the next when the walking skeleton runs purba test_a.py, and where is that drawn?](https://github.com/kalonji-tools/purba/issues/564), as it read on 2026-10-18. It ran pytest 9.0.3 on a module of three tests that counts each run of its body. The body ran once, and all three tests passed.
