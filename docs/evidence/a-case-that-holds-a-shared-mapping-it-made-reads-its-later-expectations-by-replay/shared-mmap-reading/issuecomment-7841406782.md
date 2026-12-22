## Spec, read against `main` at `42b56789`

### The answer

**purba refuses no expectation for the memory that it reads. A case whose process holds, at its first expectation, a shared mapping of memory that it did not hold as it started reads each later expectation by replay, as a case that holds a file descriptor it opened does.** [The probe of the routes](https://github.com/kalonji-tools/purba/issues/1621#issuecomment-7841311830) shows why. A fork shares an anonymous `mmap` with the process that forked it. So a fork that reads an expectation alone writes what the reading in order then reads. A replay runs the test again in a fork of the zygote, which makes its own mapping.

The person agreed on this answer in round 1 of this issue: replay on a new shared mapping, beside three other routes. A new record holds it (A1, A2). One pull request lands the record and the code, and closes this issue.

| file | change |
|---|---|
| new: `docs/decisions/a-case-that-holds-a-shared-mapping-it-made-reads-its-later-expectations-by-replay.md` | the record |
| `a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay.md` | one line links the new record (A2) |
| `each-test-runs-in-a-process-of-its-own.md` L44, L61 and L70 | a line beside L44 links the new record; the figure's `alt` and `opt` name the shared mapping beside the descriptor (A3) |
| `a-replay-runs-to-the-end-of-its-test-…` L6 | names the shared mapping beside the descriptor (A3) |
| `a-test-of-the-wheel-makes-each-fork-fail-…` L46 and L68 | L68 says that a test with no thread and no descriptor forks a reader, which turns false (A3) |
| `crates/assertion/src/load.rs` | `Readers` gains `mapped`, `false` unless a reader says so (A4); `forks` forks no reader when `mapped` holds (A5); the docs of `Readings` and `forks` name the shared mapping (A3) |
| new: `crates/execution/src/mappings.rs` | the list of the shared mappings, and its compare (A8) |
| `crates/execution/src/forked.rs` | the case's process lists its shared mappings as it starts, beside its descriptors (A6); `Forks::mapped` lists them again and compares; `Replays::mapped` asks `Forks`, as its `opened` does (A7); the doc of `call` names the shared mapping (A3) |
| `crates/execution/src/lib.rs` | `mod mappings;` |
| `tests/rules.bats` | T3-T6 |
| `docs/README.md` | `mise run fmt:index` lists the new record under each area it names |

**No blind rating is owed.** The answer picks no form that a tester writes, and no new line of the report ([the record of a blind rating, L31-L38](https://github.com/kalonji-tools/purba/blob/42b56789/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L31-L38)). Each line of the figure is a line that `main` prints today.

**`mapped` is a method of its own, and not a wider `opened`.** `opened` and its docs name a file descriptor; a mapping in them would make that name false.

The draft of the Decision Outcome. The person owns it.

```markdown
**Reach:** `crates/**` `tests/**`

**Area:** execution, assertion

**A case whose process holds, at its first expectation, a shared mapping of memory that it did not hold as it started reads each later expectation by replay.**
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

- **Each later expectation of such a case costs a replay.** A replay costs about 8 ms more than a fork that reads an expectation alone, and runs the act again.
- **Execution reads the list twice for each case.** One read of `/proc/self/maps` took 47.7 µs in Python on one machine.
- **A case replays when it holds a shared mapping that no expectation writes, such as the semaphore of a `multiprocessing` lock.** No probe counted such cases in a real suite.
- **A mapping that the module makes as it loads is in the zygote.** Execution then does not see it, and a replay shares it too.
- **A reading that writes a file by its name holds no mapping, and still reaches the reading in order.**
- **The probe ran on Linux only.**
```

Context: each fact with its source. A number goes in the table.

| fact | source |
|---|---|
| at its first expectation, the test's process forks once for each later expectation, before any reading, and forks none when a Python thread is alive or the case holds a file descriptor that it opened | [`load.rs` L745-L775](https://github.com/kalonji-tools/purba/blob/42b56789/crates/assertion/src/load.rs#L745-L775) |
| `mmap.mmap(-1, n)` holds no descriptor, and its flags are `MAP_SHARED` unless the caller names others | [CPython `mmapmodule.c` L1318-L1319 and L1212 at `v3.12.14`](https://github.com/python/cpython/blob/v3.12.14/Modules/mmapmodule.c#L1318-L1319) |
| read alone by a fork, an anonymous shared `mmap` that both expectations write gives `failed`, readings 1 and 2; one that only the second writes gives `readings-differ`, which blames the first | [the probe of the routes](https://github.com/kalonji-tools/purba/issues/1621#issuecomment-7841311830) |
| read alone by a replay, the same tests give `readings-differ` and `passed`; a private `mmap` and a `shared_memory` give `readings-differ` both ways | the same |
| `/proc/self/maps` marks an anonymous shared `mmap` `rw-s … /dev/zero (deleted)`, a `shared_memory` `rw-s … /dev/shm/psm_…`, and a private `mmap` `rw-p`; one read took 47.7 µs | the same |
| a `multiprocessing.Lock()` adds a row `rw-s … /dev/shm/sem.… (deleted)`, and a `multiprocessing.Queue()` adds three more | `semaphore.py` below |
| macOS gives a mapping with `MAP_SHARED`, anonymous or of a file, the inheritance `VM_INHERIT_SHARE` | [XNU `kern_mman.c` L808-L809](https://github.com/apple-oss-distributions/xnu/blob/ac9718fb/bsd/kern/kern_mman.c#L808-L809) and [L904-L905 at `ac9718fb`](https://github.com/apple-oss-distributions/xnu/blob/ac9718fb/bsd/kern/kern_mman.c#L904-L905) |
| a replay costs about 8 ms for each later expectation, and its act again; a fork that reads an expectation alone costs about 1 ms | [the probe of the descriptor rule, 4](https://github.com/kalonji-tools/purba/issues/1601#issuecomment-7836877852) |

Considered Options: what this issue weighed in round 1. Each is one line that says why it lost.

- **The forks read their expectations alone after the reading in order.** It reaches a file written by its name too, but gives a false `readings-differ` when only the second expectation writes, and it changes the order that [each test runs in a process of its own](https://github.com/kalonji-tools/purba/blob/42b56789/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L42) decided.
- **Refuse a reading that changes a shared mapping, as a reading that changes a stock is a breach.** It refuses a right test whose second expectation alone writes, and its new line owes a blind rating.
- **Leave it, and say so in a Downside.** A right test fails with readings that look like a fault of the code.

Confirmation: `mise run test:rust` checks that `forks` forks no reader when `mapped` holds, and the list and the compare of the mappings, on Linux and on macOS. `mise run test:wheel` checks the figure, a private `mmap`, and an `mmap` that the act closes.

### The code, test first

T1-T5 fail on `main`; T6 passes there, and guards the compare.

| # | test | on `main` |
|---|---|---|
| T1 | `crates/assertion/tests/load.rs`: readers whose `mapped` holds leave the case with no reader, and each later expectation waits for a replay | no `mapped` |
| T2 | `crates/execution`: a shared anonymous mapping made after the first list counts; a private one does not; one made and unmapped does not | no list |
| T3 | `tests/rules.bats`: an anonymous shared `mmap` that two expectations write gets `[readings-differ]` | `failed`, readings 1 and 2 |
| T4 | the same: an anonymous shared `mmap` that only the second expectation writes passes | `[readings-differ]` |
| T5 | the same: an act that makes an anonymous shared `mmap` replays, so `acts.txt` holds three acts | one act |
| T6 | the same: an act that makes a private `mmap`, or closes its shared one, forks its readers, so `acts.txt` holds one act | one act |

The "on `main`" cells of T3 and T4 come from [the probe of the routes](https://github.com/kalonji-tools/purba/issues/1621#issuecomment-7841311830). T5 and T6 count the acts as [the tests of an act that leaves a file open, L248-L285](https://github.com/kalonji-tools/purba/blob/42b56789/tests/rules.bats#L248-L285) do. T2 runs on Linux and on macOS in CI, and is the first probe of macOS.

| # | claim | evidence |
|---|---|---|
| A1 | No title on `main` answers the question. The nearest, "A case that holds a file descriptor it opened reads its later expectations by replay", answers a descriptor. | [`docs/README.md` L72](https://github.com/kalonji-tools/purba/blob/42b56789/docs/README.md?plain=1#L72) |
| A2 | The answer to a new question goes in a new record. The new record and the older one link each other, each in one line. | [`AGENTS.md` L62](https://github.com/kalonji-tools/purba/blob/42b56789/AGENTS.md?plain=1#L62), [the record of a new question, L47](https://github.com/kalonji-tools/purba/blob/42b56789/docs/decisions/a-new-question-gets-a-new-record.md?plain=1#L47) |
| A3 | These lines name a thread and a descriptor as the reasons for a replay: the process record [L44](https://github.com/kalonji-tools/purba/blob/42b56789/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L44), [L61](https://github.com/kalonji-tools/purba/blob/42b56789/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L61) and [L70](https://github.com/kalonji-tools/purba/blob/42b56789/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L70); the replay record [L6](https://github.com/kalonji-tools/purba/blob/42b56789/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md?plain=1#L6); the record of the library [L46 and L68](https://github.com/kalonji-tools/purba/blob/42b56789/docs/decisions/a-test-of-the-wheel-makes-each-fork-fail-through-a-library-it-preloads.md?plain=1#L46-L68); `load.rs` [L604-L611](https://github.com/kalonji-tools/purba/blob/42b56789/crates/assertion/src/load.rs#L604-L611) and [L745-L754](https://github.com/kalonji-tools/purba/blob/42b56789/crates/assertion/src/load.rs#L745-L754); `forked.rs` [L818-L820](https://github.com/kalonji-tools/purba/blob/42b56789/crates/execution/src/forked.rs#L818-L820). The lines that say only that a thread gives a replay stay true, and stay. | `git grep -n -i -E 'descriptor (that )?it opened\|holds a (file )?descriptor\|thread (is )?alive at the first'` over `docs`, `CONTEXT.md`, `crates` and `tests` |
| A4 | `Readers` gives `opened` a body that gives `false`, so a reader that needs no list writes none. | [`load.rs` L540-L545](https://github.com/kalonji-tools/purba/blob/42b56789/crates/assertion/src/load.rs#L540-L545) |
| A5 | `forks` records each later expectation for a replay, and forks none, when `threaded` or `opened` holds. | [`load.rs` L771-L774](https://github.com/kalonji-tools/purba/blob/42b56789/crates/assertion/src/load.rs#L771-L774) |
| A6 | The case's process lists its descriptors in `live_as_child`, before it loads the module or builds its inputs. | [`forked.rs` L218](https://github.com/kalonji-tools/purba/blob/42b56789/crates/execution/src/forked.rs#L218) |
| A7 | `Replays::opened` asks `Forks`. | [`forked.rs` L515-L517](https://github.com/kalonji-tools/purba/blob/42b56789/crates/execution/src/forked.rs#L515-L517) |
| A8 | `libc` 0.2.189, the version that `Cargo.lock` pins, gives `mach_task_self` and `proc_pidinfo`, and not `mach_vm_region`. So the list on macOS declares `mach_vm_region` and its struct in an `extern` block of its own, and adds no crate. | `grep -rn 'fn mach_vm_region\|fn mach_task_self\|fn proc_pidinfo'` over the crate's `src` |

<details><summary><code>semaphore.py</code> and its output, on the venv of the probe of the routes</summary>

```python
"""The shared rows of /proc/self/maps that a multiprocessing lock and queue add."""

import multiprocessing


def shared():
    with open("/proc/self/maps") as f:
        return [r for r in f.read().splitlines() if r.split()[1][3] == "s"]


before = shared()
lock = multiprocessing.Lock()
print("after Lock():", [r.split()[1:] for r in shared() if r not in before])
queue = multiprocessing.Queue()
print("after Queue():", [r.split()[1:] for r in shared() if r not in before])
```

```text
after Lock(): [['rw-s', '00000000', '00:25', '57098', '/dev/shm/sem.btilrS', '(deleted)']]
after Queue(): [['rw-s', '00000000', '00:25', '57101', '/dev/shm/sem.ZxJcaB', '(deleted)'], ['rw-s', '00000000', '00:25', '57100', '/dev/shm/sem.Laj6hq', '(deleted)'], ['rw-s', '00000000', '00:25', '57099', '/dev/shm/sem.YyCT2o', '(deleted)'], ['rw-s', '00000000', '00:25', '57098', '/dev/shm/sem.btilrS', '(deleted)']]
```

</details>

### Found, not in this issue

- **A reading that writes a file by its name fails a right test** (F1 and F2 of the probe). It holds no descriptor and no mapping. Round 1 gave it an issue of its own: [A reading that writes a file by its name fails a right test](https://github.com/kalonji-tools/purba/issues/1622).
- **`tempfile` gives `/tmp` on `main`.** [The record of a stock's undo, L119](https://github.com/kalonji-tools/purba/blob/42b56789/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L119) decides a folder for each case, and execution's design in depth builds it.

Assisted-by: Claude:claude-opus-5-5
