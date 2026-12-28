# A load that leaves a file descriptor or a shared mapping makes each test load its module

## Context and Problem Statement

The [zygote](../../CONTEXT.md#zygote) loads a module once, and forks a process for each [test](../../CONTEXT.md#test) of it, as [each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) says.
A fork shares the offset of a file and the buffer of a pipe or a socket with the process that forked it.
It shares each mapping with `MAP_SHARED` too.
So a file or a shared mapping that the load leaves reaches each test of the module.

| fact | source |
|---|---|
| a child of `fork` gets a copy of each descriptor of its parent, which refers to the same open file description, so the two share the offset of a file | [`fork(2)`, Description, man-pages 6.20](https://man7.org/linux/man-pages/man2/fork.2.html#DESCRIPTION) |
| a child of `fork` keeps each mapping of its parent and its type, and a write to a `MAP_SHARED` mapping changes the object that it maps | [POSIX `fork()`](https://pubs.opengroup.org/onlinepubs/9799919799/functions/fork.html) and [POSIX `mmap()`](https://pubs.opengroup.org/onlinepubs/9799919799/functions/mmap.html) |
| a file that a test module opens as it loads gives `''` to a second test that reads a line, after the first test read `'a\n'`; alone, the second test passes | [issue-1617.md L3-L26](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/open-file-at-load/issue-1617.md) |
| an anonymous shared `mmap` that a test module makes as it loads carries the write of one test to the next test; a `bytearray` of the same module does not | [issue-1624.md L3-L36, L38-L113](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/shared-mmap-in-the-zygote/issue-1624.md) |
| when a Python thread is alive after the load, the zygote ends, purba forks a zygote that loads nothing, and each test's process loads the module | [`forked.rs` L87-L90](https://github.com/kalonji-tools/purba/blob/4fc8e362/crates/execution/src/forked.rs#L87-L90) and [`zygote.rs` L188-L199 at `4fc8e362`](https://github.com/kalonji-tools/purba/blob/4fc8e362/crates/execution/src/zygote.rs#L188-L199) |
| a test's process lists its descriptors and its shared mappings as it starts, before it loads the module | [`forked.rs` L219-L220 at `4fc8e362`](https://github.com/kalonji-tools/purba/blob/4fc8e362/crates/execution/src/forked.rs#L219-L220) |
| imported alone, none of the 108 test modules of loguru, click and toolz left a new descriptor, a new shared mapping or a new thread | [issuecomment-7894761301.md L5](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/open-file-at-load/issuecomment-7894761301.md) and [issuecomment-7895360314.md L28-L31](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/open-file-at-load/issuecomment-7895360314.md) |
| with a private copy of the file and of the mapping, each test read `'a\n'` and 0, and a process that a test forked did not see what the test wrote to the mapping | [issuecomment-7894761301.md L160](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/open-file-at-load/issuecomment-7894761301.md) |

## Considered Options

- **Leave it, and say so in a Downside.** A right test fails with readings that look like a fault of the code. "No change that a test makes in memory reaches another test" stays false.
- **Refuse the module, with a line that names what its load left.** Its new line owes [a blind rating](a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md#decision-outcome). A tester cannot change a library that opens a file as it loads.
- **Give each test a private copy of the file and of the mapping, at the fork.** A process that the test forks then does not share the mapping with the test, so a `multiprocessing` lock breaks. A pipe and a socket have no copy, which no probe measured.
- **Leave out a file that the load opened to append, such as a log.** It is a second rule to test. The probe found no such load.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution

**A load that leaves a new file descriptor or a new shared mapping makes each test load the module in its own process.**
A Python thread alive after the load does the same.
A test that loads the module opens its own file, pipe or socket, and makes its own mapping.
A process alive after the load makes each test load the module too, as [a load that leaves a process alive makes each test load its module, and the process is a breach of each case](a-load-that-leaves-a-process-alive-makes-each-test-load-its-module-and-the-process-is-a-breach-of-each-case.md#decision-outcome) says.
After each of these loads, the cases of the module run one at a time, as [cases run one at a time if each test loads the module](cases-run-one-at-a-time-if-each-test-loads-the-module.md#decision-outcome) says.

- **The zygote lists its descriptors and its shared mappings just before the load, and again just after it.** The lists and their compares are those of [a case that holds a file descriptor it opened](a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay.md#decision-outcome) and of [a case that holds a shared mapping it made](a-case-that-holds-a-shared-mapping-it-made-reads-its-later-expectations-by-replay.md#decision-outcome).
- **A list that the zygote cannot read counts as one that holds a new descriptor or a new mapping.**
- **A file that the load opened to append, such as a log, counts too.**
- **A test's process that loads the module lists its descriptors and its shared mappings before the load.** So what the load opens or maps counts as the case's own. The case then reads each later expectation by [replay](../../CONTEXT.md#replay).
- **The rest is as for a Python thread alive after the load.** [Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) holds it.

| the module | before this record | now |
|---|---|---|
| opens a file as it loads; two tests each read one line | the second test `failed`, with the reading `''` | each test `passed` |
| makes an anonymous shared `mmap` as it loads; a test writes 1, the next test reads 0 | the next test `failed`, with the reading 1 | each test `passed` |
| opens a file to append as it loads, and keeps it | the body runs once | the body runs once more for each test |

**Downside:**

- **Such a module runs its body and its `atexit` functions once more than its tests and their replays.** A module whose load leaves a thread alive does the same.
  [A worker loads each module once, and command hands each module once](a-worker-loads-each-module-once.md#decision-outcome) and [A module resets at its top, and purba has no `@before` and neither calls nor refuses `setup_module` or `setup_function`](a-module-resets-at-its-top-and-purba-has-no-before-and-neither-calls-nor-refuses-setup-module-or-setup-function.md#decision-outcome) name both.
- **Each later expectation of a case of such a module costs a replay.**
- **A module whose load keeps a file that no test reads, such as a log, loads for each test too.** A file that a C library keeps counts the same.
- **The probe of the three suites ran the import only, on Linux, on CPython 3.12.14.**

## Confirmation

`mise run test:wheel` checks that a file that a module opens as it loads reaches no other test.
It checks the same of an anonymous shared `mmap` that the module makes as it loads.
It checks that a module body that keeps a file open to append runs once more for each test.
It checks that a module body that closes its file runs once.
The `wheel` job runs these checks on Linux and on macOS.
`mise run test:rust` checks that a list of descriptors or of mappings that did not read counts as one that holds a new item.

[A file that a test module opens as it loads reaches each test of the module](https://github.com/kalonji-tools/purba/issues/1617) and [A shared mmap that a test module makes as it loads reaches each test of the module](https://github.com/kalonji-tools/purba/issues/1624) decided the rule.

## Evidence

- **[open-file-at-load](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/open-file-at-load/).** The agent's report of the defect [A file that a test module opens as it loads reaches each test of the module](https://github.com/kalonji-tools/purba/issues/1617), with its probes, as they read on 2026-12-18 and 2026-12-20. It shows the defect on `main` at `479c8f5d`. The probes import 108 test modules of three suites alone, and count what each import leaves open.
- **[shared-mmap-in-the-zygote](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/shared-mmap-in-the-zygote/).** The agent's report of the defect [A shared mmap that a test module makes as it loads reaches each test of the module](https://github.com/kalonji-tools/purba/issues/1624), as it read on 2026-12-18. It shows the defect on `main` at `42b56789`.
