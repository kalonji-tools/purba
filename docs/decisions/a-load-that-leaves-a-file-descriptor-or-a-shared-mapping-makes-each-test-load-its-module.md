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
| where neither `getrandom()` nor `getentropy()` works, CPython reads `/dev/urandom` through a descriptor that it keeps open | [`Python/bootstrap_hash.c` L445-L446](https://github.com/python/cpython/blob/v3.13.13/Python/bootstrap_hash.c#L445-L446) and [L325-L353](https://github.com/python/cpython/blob/v3.13.13/Python/bootstrap_hash.c#L325-L353) at `v3.13.13` |
| on uv's CPython 3.13.13, which has no `os.getrandom`, a module of 4 tests that imports `random` loaded 9 times on `main`, and once where purba seeded `random` before the zygote took its first list of descriptors | [issuecomment-8159710152.md L18, L80-L81](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/urandom-answers/issuecomment-8159710152.md) |
| on the same CPython, such a module whose load also leaves a thread that ends before the first expectation loaded 9 times on `main`, and 5 times where the zygote that loads nothing got the seed too | [issuecomment-8159710152.md L20, L86-L87](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/urandom-answers/issuecomment-8159710152.md) |
| on the same CPython, the [holder](../../CONTEXT.md#holder) of a prototype refused a library that imports `random`, and shared it where purba seeded `random` first | [issuecomment-8159710152.md L27, L124-L125](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/urandom-answers/issuecomment-8159710152.md) |
| on the same CPython, 610 of the 676 test modules of six suites loaded, and 578 of them left `/dev/urandom` open; none left a descriptor where the script of the probe imported `random` before its own first list | [issuecomment-8159710152.md L30, L167-L172](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/urandom-answers/issuecomment-8159710152.md) |
| a module of 4 tests that opens `/dev/urandom` itself loaded 9 times on CPython 3.12.15, 3.13.13 and 3.14.4, with the seed and without it | [issuecomment-8159710152.md L72-L77](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/urandom-answers/issuecomment-8159710152.md) |
| on uv's CPython 3.12.15, which has `os.getrandom`, a module of 4 tests that imports `random` loaded 9 times on `main` where the system refused the syscall `getrandom`, and once with the seed | [issuecomment-8160118630.md L10, L44-L45](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/refused-getrandom-probe/issuecomment-8160118630.md) |
| on Linux, libffi with static trampolines opens the file that holds its own code, keeps the descriptor, and does so once | [`src/tramp.c` L31](https://github.com/libffi/libffi/blob/v3.8.0/src/tramp.c#L31), [L254](https://github.com/libffi/libffi/blob/v3.8.0/src/tramp.c#L254) and [L398](https://github.com/libffi/libffi/blob/v3.8.0/src/tramp.c#L398) at `v3.8.0` |
| libffi uses no static trampolines where its build turns them off, as Debian 13 does, or where a page of memory is larger than their map | [`debian/rules` L55 at `3.4.8-2`](https://sources.debian.org/src/libffi/3.4.8-2/debian/rules/#L55) and [`src/tramp.c` L427-L432 at `v3.8.0`](https://github.com/libffi/libffi/blob/v3.8.0/src/tramp.c#L427-L432) |
| on each of seven builds of CPython on Linux x86_64, from uv or nixpkgs, libffi opened that file at offset 0, and 5,000 more callbacks of `ctypes` opened no other one and made no shared mapping; on uv's 3.14.4 and 3.14.10, it opened the file as `ctypes` loaded | [issuecomment-8161491559.md L268-L307](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/libffi-answers/issuecomment-8161491559.md) |
| on uv's CPython 3.12.15, 3.13.13 and 3.14.4, and on 3.14.11 of nixpkgs, a module of 4 tests that makes a callback of `ctypes` as it loads loaded 9 times on `main`, and once where purba's own process made a callback before it forked the zygote | [issuecomment-8161491559.md L21, L82-L89](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/libffi-answers/issuecomment-8161491559.md) |
| on uv's CPython 3.14.4, a module of 4 tests that only imports `ctypes` loaded 9 times on `main`, and once with the callback of purba's process | [issuecomment-8161491559.md L19, L104-L105](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/libffi-answers/issuecomment-8161491559.md) |
| on uv's CPython 3.12.15 and 3.13.13, and on 3.14.11 of nixpkgs, where each test made its first callback itself, the bodies of 4 tests ran 8 times on `main`, and 4 times with the callback of purba's process | [issuecomment-8161491559.md L22, L106-L111](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/libffi-answers/issuecomment-8161491559.md) |
| on uv's CPython 3.12.15, 3.13.13 and 3.14.4, and on 3.14.11 of nixpkgs, a module of 4 tests that opens the file of its interpreter loaded 9 times, with the callback of purba's process and without it | [issuecomment-8161491559.md L24, L114-L121](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/libffi-answers/issuecomment-8161491559.md) |
| on uv's CPython 3.12.15, 3.13.13 and 3.14.4, and on 3.14.11 of nixpkgs, with the callback of purba's process, each of 2,000 callbacks that each of 4 tests made gave its own value | [issuecomment-8161491559.md L36, L210-L213](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/libffi-answers/issuecomment-8161491559.md) |
| on uv's CPython 3.14.4, 20 of 49 imports of common libraries that loaded left the descriptor of libffi, and numpy was one of them; on 3.13.13, one of the 49 did | [issuecomment-8161491559.md L42, L345-L442](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/libffi-answers/issuecomment-8161491559.md) |
| on uv's CPython 3.14.4, on the wheel of a prototype, 20 tests of a module that imports numpy took 1,828 ms without the callback of purba's process, and 289 ms with it, the median of 5 runs | [issuecomment-8161491559.md L30, L181-L182](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/libffi-answers/issuecomment-8161491559.md) |
| on uv's CPython 3.14.4, the holder of a prototype refused a library that makes a callback of `ctypes`, and shared it with the callback of purba's process | [issuecomment-8161491559.md L34, L149-L150](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/libffi-answers/issuecomment-8161491559.md) |

## Considered Options

- **Leave it, and say so in a Downside.** A right test fails with readings that look like a fault of the code. "No change that a test makes in memory reaches another test" stays false.
- **Refuse the module, with a line that names what its load left.** Its new line owes [a blind rating](a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md#decision-outcome). A tester cannot change a library that opens a file as it loads.
- **Give each test a private copy of the file and of the mapping, at the fork.** A process that the test forks then does not share the mapping with the test, so a `multiprocessing` lock breaks. A pipe and a socket have no copy, which no probe measured.
- **Leave out a file that the load opened to append, such as a log.** It is a second rule to test. The probe found no such load.
- **Leave out a descriptor that reaches `/dev/urandom`.** It is a second rule to test. Once purba seeds `random` first, it helps only a module that opens `/dev/urandom` itself. That is a judgement. Of the test modules that loaded in six suites, none left a descriptor of `/dev/urandom` that it opened itself.
- **Leave out a descriptor of a file whose code the process runs, such as libffi's.** It is a second rule to test. The tests of a module that opens the file of its interpreter would share that file. That is a judgement.
- **Count the descriptor of libffi, and make no callback first.** On uv's CPython 3.14.4, each test of a module that imports numpy then loads the module again.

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
- **The descriptor of `/dev/urandom` counts too.** On Linux, a CPython without `os.getrandom` opens it when `random` is imported, and keeps it. purba seeds `random` before the zygote takes its first list, so both lists hold it. [purba seeds `random` in each case, and a replay and a reader draw what their case drew](purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew.md#decision-outcome) holds the seed.
- **The descriptor that libffi keeps counts too.** On Linux, libffi with static trampolines opens the file that holds its own code, and keeps it. It does so no later than at the first callback of `ctypes`. purba makes one callback in its own process, before it forks the first zygote or the first [holder](../../CONTEXT.md#holder). So both lists hold the descriptor. On a Python without `ctypes`, purba makes none.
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
- **A module whose load keeps a file that no test reads, such as a log, loads for each test too.** So does a module that opens `/dev/urandom` itself, and keeps it. A file that another C library keeps counts the same.
- **Where Python has `ctypes`, each test finds it in `sys.modules`, even when its module does not import it.** Where libffi opens its file, each test holds that file open too.
- **On macOS on ARM, libffi maps a page for its callbacks, and each child shares that page.** Its code says so ([`closures.c` L236-L238 at `v3.5.2`](https://github.com/libffi/libffi/blob/v3.5.2/src/closures.c#L236-L238)). No probe shows that the callback of purba maps that page before the zygote takes its first list.
- **No probe of libffi's descriptor ran on macOS, on ARM, or with a libffi that has no static trampolines.**
- **The probe of the three suites ran the import only, on Linux, on CPython 3.12.14.**

## Confirmation

`mise run test:wheel` checks that a file that a module opens as it loads reaches no other test.
It checks the same of an anonymous shared `mmap` that the module makes as it loads.
It checks that a module body that keeps a file open to append runs once more for each test.
It checks that a module body that closes its file runs once.
The `wheel` job runs these checks on Linux and on macOS.
`mise run test:rust` checks that a list of descriptors or of mappings that did not read counts as one that holds a new item.

`mise run test:wheel` checks in `tests/seed.bats` that purba seeds `random` before the first list. There, a module that imports `random` runs its body once, though the system refuses the syscall `getrandom`.
It checks there that purba makes the callback of `ctypes` before the first list. A module that makes a callback as it loads runs its body once. Where libffi opens no file, that check passes even if purba makes no callback.
It checks there that purba runs a test on a Python that has no `ctypes`.

[A file that a test module opens as it loads reaches each test of the module](https://github.com/kalonji-tools/purba/issues/1617) and [A shared mmap that a test module makes as it loads reaches each test of the module](https://github.com/kalonji-tools/purba/issues/1624) decided the rule.
[Does the zygote count the descriptor of `/dev/urandom` that Python keeps open when it has no `os.getrandom`?](https://github.com/kalonji-tools/purba/issues/1832) decided that the descriptor of `/dev/urandom` counts.
[Does the zygote count the descriptor that libffi keeps open for `ctypes`?](https://github.com/kalonji-tools/purba/issues/1909) decided that the descriptor of libffi counts.

## Evidence

- **[open-file-at-load](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/open-file-at-load/).** The agent's report of the defect [A file that a test module opens as it loads reaches each test of the module](https://github.com/kalonji-tools/purba/issues/1617), with its probes, as they read on 2026-12-18 and 2026-12-20. It shows the defect on `main` at `479c8f5d`. The probes import 108 test modules of three suites alone, and count what each import leaves open.
- **[shared-mmap-in-the-zygote](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/shared-mmap-in-the-zygote/).** The agent's report of the defect [A shared mmap that a test module makes as it loads reaches each test of the module](https://github.com/kalonji-tools/purba/issues/1624), as it read on 2026-12-18. It shows the defect on `main` at `42b56789`.
- **[urandom-answers](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/urandom-answers/).** The agent's table of the answers on [Does the zygote count the descriptor of `/dev/urandom` that Python keeps open when it has no `os.getrandom`?](https://github.com/kalonji-tools/purba/issues/1832), with its probes, as it read on 2026-12-28, before post pass 1 marked it. The probes ran on Linux, with uv's builds of CPython. In `probe.sh`, `main` is a wheel of `69129938`, and `seed` is a wheel of `a2c8fa57` with `PURBA_PROTO_SEED=feed`. In `holder.sh` and `cost.sh`, `main` and `feed` are modes of the wheel of `a2c8fa57`, and `main` seeds nothing.
- **[urandom-decision](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/urandom-decision/).** The agent's spec on [Does the zygote count the descriptor of `/dev/urandom` that Python keeps open when it has no `os.getrandom`?](https://github.com/kalonji-tools/purba/issues/1832), as it read on 2026-12-28, before post pass 1 marked it. It reads `main` at `69129938`. The person agreed to it.
- **[refused-getrandom-probe](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/refused-getrandom-probe/).** The agent's probe on the pull request [docs(decisions): seed random before the zygote lists descriptors](https://github.com/kalonji-tools/purba/pull/1932), as it read on 2026-12-28. Its script runs `probe.sh` of the urandom-answers on Linux, and a seccomp filter refuses the syscall `getrandom`. It shows that the spec is wrong where it says that no test can see the order of the seed and the first list.
- **[libffi-answers](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/libffi-answers/).** The agent's table of the answers on [Does the zygote count the descriptor that libffi keeps open for `ctypes`?](https://github.com/kalonji-tools/purba/issues/1909), with its probes, as it read on 2026-12-28, before post pass 1 marked it. The probes ran on Linux x86_64. At `69129938` and `a2c8fa57`, no code of purba made the callback. So a `sitecustomize.py` makes it, only in a run called `first` and in each run of `reuse.sh`. `probe.sh` and `reuse.sh` ran on a wheel of `69129938`, and `holder.sh` and `cost.sh` ran on a wheel of `a2c8fa57`.
- **[libffi-decision](../evidence/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module/libffi-decision/).** The agent's spec on [Does the zygote count the descriptor that libffi keeps open for `ctypes`?](https://github.com/kalonji-tools/purba/issues/1909), as it read on 2026-12-28, before post pass 1 marked it. It reads `main` at `93b7e9ab`. The person agreed to it.
