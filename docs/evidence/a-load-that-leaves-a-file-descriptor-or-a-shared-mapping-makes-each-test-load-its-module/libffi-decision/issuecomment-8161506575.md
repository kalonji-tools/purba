## Spec

**The zygote counts the descriptor that libffi keeps open, as it counts each other one, and on Linux purba makes one callback of `ctypes` before it forks a zygote.** The person decided it in [the answers of the grilling](https://github.com/kalonji-tools/purba/issues/1909#issuecomment-8161491559). Each purba line below is at `93b7e9ab`. No line of `crates/` changes, and [What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides when the callback is built.

### 1. No new record

[A new question gets a new record](https://github.com/kalonji-tools/purba/blob/93b7e9ab/docs/decisions/a-new-question-gets-a-new-record.md) only when no title on `main` answers it. The title of [a load that leaves a file descriptor or a shared mapping makes each test load its module](https://github.com/kalonji-tools/purba/blob/93b7e9ab/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md) answers this one: each new descriptor counts.

### 2. Lines of records that change

| record | today | with this decision |
|---|---|---|
| [a load that leaves a descriptor, L51](https://github.com/kalonji-tools/purba/blob/93b7e9ab/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md?plain=1#L51) | the descriptor of `/dev/urandom` counts too | a new item after it: **The descriptor that libffi keeps counts too.** On Linux, libffi opens the file that holds its own code no later than at the first callback of `ctypes`, and keeps it. purba makes one callback in its own process, before it forks the first zygote or the first holder. So both lists hold the descriptor. On a Python without `ctypes`, purba makes none. |
| [the same, L34](https://github.com/kalonji-tools/purba/blob/93b7e9ab/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md?plain=1#L34) | the last of the Considered Options | a new option after it: **Leave out a descriptor of a file whose code the process runs, such as libffi's.** It is a second rule to test. The tests of a module that opens the file of its interpreter would share that file. That is a judgement. |
| [the same, L66](https://github.com/kalonji-tools/purba/blob/93b7e9ab/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md?plain=1#L66) | a file that a C library keeps counts the same | "a C library" becomes "another C library". A new Downside after it: on Linux, each test finds `ctypes` in `sys.modules`, and holds libffi's file open, even when its module imports no `ctypes`. |
| [the same, L10-L26](https://github.com/kalonji-tools/purba/blob/93b7e9ab/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md?plain=1#L10-L26) | the facts | the facts of section 3 |
| [the same, L78-L83](https://github.com/kalonji-tools/purba/blob/93b7e9ab/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md?plain=1#L78-L83) | the checks, and the issues that decided | adds: No command checks yet that purba makes the callback before the first list. On Linux, a module that makes a callback as it loads shows it: its body runs once. It also names this issue. |
| [each test runs in a process of its own, L61](https://github.com/kalonji-tools/purba/blob/93b7e9ab/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L61) | purba adds to a test only what the list names | the list adds: on Linux, `ctypes` and the file that libffi keeps open. It links the first record for why. |
| [the holder, L64](https://github.com/kalonji-tools/purba/blob/93b7e9ab/docs/decisions/a-holder-loads-the-libraries-at-the-top-of-a-module.md?plain=1#L64) | an import hook is no reason to refuse | a new item after it: **The file that libffi keeps open is no reason to refuse.** purba opens it before it forks the first holder. It links the first record. |
| [cases run one at a time if each test loads the module, L50](https://github.com/kalonji-tools/purba/blob/93b7e9ab/docs/decisions/cases-run-one-at-a-time-if-each-test-loads-the-module.md?plain=1#L50) | its last sentence says that this issue asks about another descriptor | that sentence becomes an item of its own: until purba makes that callback, on Linux, each test of a module that makes a callback of `ctypes` as it loads, loads that module. On uv's CPython 3.14.4, `import ctypes` is enough, and numpy imports it. |

### 3. The facts

The last two rows, and the runs on 3.12.15 and on 3.14.11 of nixpkgs, came after the person's answer.

| fact | source |
|---|---|
| on Linux, libffi opens the file that holds its own code, keeps the descriptor, and does so once | [`src/tramp.c` L254 and L398 at `v3.8.0`](https://github.com/libffi/libffi/blob/v3.8.0/src/tramp.c#L254) |
| that descriptor is at offset 0, and 5,000 more callbacks opened no other one and made no shared mapping, on seven builds of CPython | [the answers](https://github.com/kalonji-tools/purba/issues/1909#issuecomment-8161491559), `what.txt` |
| a module of 4 tests that makes a callback as it loads loaded 9 times on `main`, and once where purba's process made a callback first, on four builds of CPython | [the answers](https://github.com/kalonji-tools/purba/issues/1909#issuecomment-8161491559), `probe.txt` |
| where each test made its first callback itself, the bodies ran 8 times on `main` and 4 times with the callback first, on three of the four | the same |
| a module that opens the file of its interpreter loaded 9 times on each of the four, with the callback first and without it | the same |
| on uv's CPython 3.14.4, 20 of 49 imports of common libraries left the descriptor; on 3.13.13, one did | [the answers](https://github.com/kalonji-tools/purba/issues/1909#issuecomment-8161491559), `imports.txt` |
| on CPython 3.14.4, 20 tests of a module that imports numpy took 1,828 ms, and 289 ms with the callback first, the median of 5 runs | [the answers](https://github.com/kalonji-tools/purba/issues/1909#issuecomment-8161491559), `cost.txt` |
| on CPython 3.14.4, a holder refused a library that makes a callback, and shared it with the callback first | [the answers](https://github.com/kalonji-tools/purba/issues/1909#issuecomment-8161491559), `holder.txt` |
| with the callback first, each of 2,000 callbacks of each of 4 tests gave its own value | [the answers](https://github.com/kalonji-tools/purba/issues/1909#issuecomment-8161491559), `reuse.txt` |

**Disclosed:**

- **`main` keeps the extra loads until the callback is built.**
- **The callback is simulated.** A `sitecustomize.py` made it in purba's own process. No code of purba makes it yet.
- **Each run on Linux pays about 2 ms**, also one that uses no `ctypes`.
- **A test that checks that its library does not import `ctypes` fails under purba on Linux**, because `ctypes` is in `sys.modules` already. That is a judgement.
- **On some builds, a program that a test starts by `os.exec` inherits the descriptor.** uv's 3.12.14, 3.13.13, and 3.14.4 open it without `O_CLOEXEC` (`what.txt`). `subprocess` closes it by default.
- **The change of "each test runs in a process of its own" was not in the round.** Its L61 lists all that purba adds to a test, so the list must name this too.
- **Another library that keeps a descriptor still counts.** twisted's reactor leaves an epoll and a pipe (`imports.txt`).
- **The change adds no term to `CONTEXT.md`.**

Assisted-by: Claude:claude-opus-5-6
