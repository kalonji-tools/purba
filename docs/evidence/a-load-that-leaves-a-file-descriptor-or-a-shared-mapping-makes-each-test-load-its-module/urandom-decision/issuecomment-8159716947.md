## Spec

**The zygote counts the descriptor of `/dev/urandom` as it counts each other one, and purba seeds `random` before the zygote takes its first list.** The person decided it in [the answers of the grilling](https://github.com/kalonji-tools/purba/issues/1832#issuecomment-8159710152). Each purba line below is at `69129938`. No line of `crates/` changes, and [What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides when the seed is built.

### 1. No new record

[A new question gets a new record](https://github.com/kalonji-tools/purba/blob/69129938/docs/decisions/a-new-question-gets-a-new-record.md) only when no title on `main` answers it. The title of [a load that leaves a file descriptor or a shared mapping makes each test load its module](https://github.com/kalonji-tools/purba/blob/69129938/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md) answers this one: each new descriptor counts.

### 2. Lines of records that change

| record | today | with this decision |
|---|---|---|
| [a load that leaves a descriptor, L42](https://github.com/kalonji-tools/purba/blob/69129938/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md?plain=1#L42) | names a file that the load opened to append | a new item after it: **The descriptor of `/dev/urandom` counts too.** A CPython without `os.getrandom` opens it when `random` is imported, and keeps it. purba seeds `random` before the zygote takes its first list, so both lists hold it. |
| [the same, L26](https://github.com/kalonji-tools/purba/blob/69129938/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md?plain=1#L26) | the last of the Considered Options | a new option after it: **Leave out a descriptor that reaches `/dev/urandom`.** It is a second rule to test. Once purba seeds `random` first, it helps only a module that opens `/dev/urandom` itself. None of the 610 test modules of six suites left such a descriptor. |
| [the same, L57](https://github.com/kalonji-tools/purba/blob/69129938/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md?plain=1#L57) | a module whose load keeps a file, such as a log, loads for each test | adds: So does a module that opens `/dev/urandom` itself, and keeps it. |
| [the same, L10-L19](https://github.com/kalonji-tools/purba/blob/69129938/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md?plain=1#L10-L19) | the facts | the facts of section 3 |
| [the same, L62-L67](https://github.com/kalonji-tools/purba/blob/69129938/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md?plain=1#L62-L67) | the checks | adds: No command checks yet that purba seeds `random` before the first list. |
| [the seed of `random`, L45](https://github.com/kalonji-tools/purba/blob/69129938/docs/decisions/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew.md?plain=1#L45) | before the zygote loads a module, purba seeds `random` | adds: It does so before the zygote takes its first list of descriptors, and also in a zygote that loads nothing. It links the record above for why. |
| [the holder, L66](https://github.com/kalonji-tools/purba/blob/69129938/docs/decisions/a-holder-loads-the-libraries-at-the-top-of-a-module.md?plain=1#L66) | purba seeds `random` in the holder before each library loads | adds: It does so before the holder lists its descriptors, so the holder shares a library that imports `random`. |
| [the holder, L95](https://github.com/kalonji-tools/purba/blob/69129938/docs/decisions/a-holder-loads-the-libraries-at-the-top-of-a-module.md?plain=1#L95) | waits on this issue | the line goes |
| [cases run one at a time if each test loads the module, L50](https://github.com/kalonji-tools/purba/blob/69129938/docs/decisions/cases-run-one-at-a-time-if-each-test-loads-the-module.md?plain=1#L50) | waits on this issue | the sentence about this issue goes, and the item links the first record. The sentence about `ctypes` stays, in words of its own |

### 3. The facts that the person weighed

| fact | source |
|---|---|
| CPython reads `/dev/urandom` through a descriptor that it keeps open | [`bootstrap_hash.c` L325-L353 at `v3.13.13`](https://github.com/python/cpython/blob/v3.13.13/Python/bootstrap_hash.c#L325-L353) |
| on CPython 3.13.13, which has no `os.getrandom`, a module of 4 tests that imports `random` loaded 9 times on `main`, and once where purba seeded `random` before the first list | [the answers](https://github.com/kalonji-tools/purba/issues/1832#issuecomment-8159710152), `probe.txt` |
| there, a module whose load leaves a thread loaded 9 times on `main`, and 5 times where the zygote that loads nothing got the seed too | the same |
| there, a holder refused a library that imports `random`, and shared it where purba seeded `random` first | [the answers](https://github.com/kalonji-tools/purba/issues/1832#issuecomment-8159710152), `holder.txt` |
| there, 578 of 610 test modules of six suites left `/dev/urandom` open; none left a descriptor where `random` was imported before the first list | [`left-summary.txt` L2-L8 at `19267c5a`](https://github.com/kalonji-tools/purba/blob/19267c5a/proto/1857/raw/left-summary.txt#L2-L8), and the answers |
| a module that opens `/dev/urandom` itself loaded 9 times on 3.12.15, 3.13.13 and 3.14.4, with the seed and without | [the answers](https://github.com/kalonji-tools/purba/issues/1832#issuecomment-8159710152), `probe.txt` |

**Disclosed:**

- **`main` keeps the extra loads until the seed is built.** uv's builds since the release `20260728` have `os.getrandom`, so they do not get them.
- **On a Python with `os.getrandom`, no test can see the order of the seed and the first list.** The issue that builds the seed picks the check.
- **[Does the zygote count the descriptor that libffi keeps open for `ctypes`?](https://github.com/kalonji-tools/purba/issues/1909) stays open.** This decision says nothing on it.
- **The change adds no term to `CONTEXT.md`.**

Assisted-by: Claude:claude-opus-5-6
