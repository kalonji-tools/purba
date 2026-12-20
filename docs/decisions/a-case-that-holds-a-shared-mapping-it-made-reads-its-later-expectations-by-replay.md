# A case that holds a shared mapping it made reads its later expectations by replay

## Context and Problem Statement

At the first expectation, the test's process forks once for each later expectation, to read that expectation alone, as [each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) says.
A fork shares each mapping of memory with `MAP_SHARED` with the process that forked it.
So a fork that reads an expectation alone can write what the reading in order then reads.
[A case that holds a file descriptor it opened reads its later expectations by replay](a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay.md#decision-outcome) does not see an anonymous `mmap`, which holds no descriptor.

| fact | source |
|---|---|
| `mmap.mmap(-1, n)` holds no descriptor, and its flags are `MAP_SHARED` unless the caller names others | [CPython `mmapmodule.c` L1318-L1319](https://github.com/python/cpython/blob/v3.12.14/Modules/mmapmodule.c#L1318-L1319) and [L1212 at `v3.12.14`](https://github.com/python/cpython/blob/v3.12.14/Modules/mmapmodule.c#L1212) |
| a child of `fork` keeps each mapping of its parent and its type, and a write to a `MAP_SHARED` mapping changes the object that it maps | [POSIX `fork()`](https://pubs.opengroup.org/onlinepubs/9799919799/functions/fork.html) and [POSIX `mmap()`](https://pubs.opengroup.org/onlinepubs/9799919799/functions/mmap.html) |
| read alone by a fork, an anonymous shared `mmap` that both expectations write gives `failed` with the readings 1 and 2, and one that only the second writes gives `readings-differ` | [the probe of the routes](https://github.com/kalonji-tools/purba/issues/1621#issuecomment-7841311830) |
| read alone by a replay, the same tests give `readings-differ` and `passed` | the same |
| read alone by a fork, a `bytearray` that both expectations write gives `readings-differ` | [the probe of the question](https://github.com/kalonji-tools/purba/issues/1621) |
| an anonymous shared `mmap` that the zygote makes as it loads the module carries the write of one test to the next test | [the probe of the zygote](https://github.com/kalonji-tools/purba/issues/1624) |
| `/proc/self/maps` marks an anonymous shared `mmap` and a `shared_memory` `rw-s`, and a private `mmap` `rw-p` | the same |
| one read of `/proc/self/maps` took 47.7 µs, the mean of 2,000 reads in Python | the same |
| a `multiprocessing.Lock()` adds a row `rw-s … /dev/shm/sem.… (deleted)` | [`semaphore.py` of the spec](https://github.com/kalonji-tools/purba/issues/1621#issuecomment-7841406782) |
| macOS gives a mapping with `MAP_SHARED` the inheritance `VM_INHERIT_SHARE` | [XNU `kern_mman.c` L808-L809](https://github.com/apple-oss-distributions/xnu/blob/ac9718fb/bsd/kern/kern_mman.c#L808-L809) and [L904-L905 at `ac9718fb`](https://github.com/apple-oss-distributions/xnu/blob/ac9718fb/bsd/kern/kern_mman.c#L904-L905) |
| for each later expectation, a replay costs about 8 ms more than a fork that reads it alone, and runs the act again | [the probe of the descriptor rule, 4](https://github.com/kalonji-tools/purba/issues/1601#issuecomment-7836877852) |

## Considered Options

- **The forks read their expectations alone after the reading in order.** It reaches a file that a reading writes by its name too. It gives a false `readings-differ` when only the second expectation writes. It changes the order that [each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) decides.
- **Refuse a reading that changes a shared mapping, as a reading that changes a stock is a breach.** It refuses a right test whose second expectation alone writes. Its new line owes [a blind rating](a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md#decision-outcome). [purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) holds the rule of a stock.
- **Leave it, and say so in a Downside.** A right test fails with readings that look like a fault of the code.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution, assertion

**A case that holds, at its first expectation, a shared mapping that it did not hold as it started reads each later expectation by [replay](../../CONTEXT.md#replay).**
A fork shares such a mapping with the process that forked it.
A fork that reads an expectation alone would write what the reading in order then reads.
A replay runs the test again in a fork of the zygote, and makes its own mapping.

- **purba refuses no expectation for the memory that it reads.** A reading that depends on the reading before it gets `readings-differ`, as a reading of a `bytearray` does.
- **On Linux, execution lists each mapping that `/proc/self/maps` marks as shared, as the process starts, and again at the first expectation.** The first list comes before the process loads the module or builds the inputs of the case. Execution compares each mapping by its addresses, its device and its inode. So it sees an anonymous `mmap`, a `shared_memory`, and the semaphore of a `multiprocessing` lock.
- **On macOS, execution lists each region whose inheritance is `VM_INHERIT_SHARE`, and compares each by its address and its size.** macOS gives that inheritance to each mapping with `MAP_SHARED`.
- **A list that execution cannot read counts as one that holds a new mapping.**
- **The rest is as for a file descriptor that the case opened.** [A case that holds a file descriptor it opened reads its later expectations by replay](a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay.md#decision-outcome) holds it.

| the test | read alone by a fork | read alone by a replay |
|---|---|---|
| an anonymous shared `mmap`, both expectations write | `failed`, readings 1 and 2 | `[readings-differ] … holds after the expectations before it, and not when read alone` |
| an anonymous shared `mmap`, only the second expectation writes | `[readings-differ] … holds when read alone, and not after the expectations before it` | `passed` |

**Downside:**

- **Each later expectation of such a case costs a replay.** A replay costs more than a fork that reads an expectation alone, and runs the act again.
- **Execution reads the list as each process of a case starts, and may read it again at the first expectation.**
- **A case replays when it holds a shared mapping that no expectation writes, such as the semaphore of a `multiprocessing` lock.** No probe counted such cases in a real suite.
- **A mapping that the module makes as it loads is in the zygote, when the zygote loads the module.** Execution then does not see it, and a replay shares it too. It also reaches each test of the module.
- **A file that a reading writes by its name gives the case no mapping, so this rule does not replay the case.** [purba puts a case's temporary directory back after each fork that reads an expectation alone](purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone.md#decision-outcome) holds what execution does with that file.
- **The probe ran on Linux only.**

## Confirmation

`mise run test:rust` checks that the test's process forks none to read an expectation alone when `mapped` holds.
It also checks the list on Linux and on macOS: a shared page, anonymous or of a file, and a private one.
It checks the parse of the rows of `/proc/self/maps`, and the compare of the mappings.
`mise run test:wheel` checks the column of the replay in each row of the table.
It also checks a shared `mmap` that a fixture makes, and one that the module makes as each test's process loads it.
It also checks a private `mmap`, and a shared one that the act closes.

[A reading that writes an anonymous shared mmap fails a right test](https://github.com/kalonji-tools/purba/issues/1621) decided the rule.
[A shared mmap that a test module makes as it loads reaches each test of the module](https://github.com/kalonji-tools/purba/issues/1624) asks what purba does with a mapping that the load makes.
