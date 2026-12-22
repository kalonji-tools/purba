# A case that holds a file descriptor it opened reads its later expectations by replay

## Context and Problem Statement

At the first expectation, the test's process forks once for each later expectation, to read that expectation alone, as [each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) says.
A fork shares the offset of a file, and the buffer of a pipe or a socket, with the process that forked it.
So a fork that reads an expectation alone moves what the reading in order then reads.

| fact | source |
|---|---|
| a child of `fork` gets a copy of each descriptor of its parent, which refers to the same open file description, so the two share the offset of the file | [`fork(2)`, Description, man-pages 6.20](https://man7.org/linux/man-pages/man2/fork.2.html#DESCRIPTION) |
| the form of the prototype refuses an open file, socket, pipe or `mmap` that two checks read, because a fork cannot seal it | [FORM.md L166 at 107b09a6](../evidence/a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay/rules-of-the-form/FORM.md#each-case-runs-alone) |
| the decision of an iterable left a file and a `StringIO` out of `iterator-read`, because "the rule of an open file" and `readings-differ` catch them | [issuecomment-6923849485.md L27-L28](../evidence/a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay/iterable-decision/issuecomment-6923849485.md) |
| no record and no code of `main` held a rule of an open file | `git grep -n -i -E 'open file\|file descriptor\|descriptor' 479c8f5d -- crates docs CONTEXT.md AGENTS.md LANDSCAPE.md` finds only purba's own descriptors, and a fact of `forkserver` |
| at its first expectation, the test's process forks once for each later expectation, before any reading, and forks none when a Python thread is alive | [`load.rs` L748-L795 at `479c8f5d`](https://github.com/kalonji-tools/purba/blob/479c8f5d/crates/assertion/src/load.rs#L748-L795) |
| read alone by a fork, a file that two expectations read gives `failed` with each reading `''`, one that only the second reads gives `readings-differ`, a pipe waits, and a socket raises | [issuecomment-7836877852.md L9, L12, L15-L16](../evidence/a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay/open-file-probe/issuecomment-7836877852.md) |
| read alone by a replay, the same tests give `readings-differ`, `passed`, `readings-differ` and `readings-differ` | [issuecomment-7836877852.md L315-L318](../evidence/a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay/open-file-probe/issuecomment-7836877852.md) |
| a fork that reads an expectation alone costs about 1 ms for each later expectation | [issuecomment-7836877852.md L5, L24](../evidence/a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay/open-file-probe/issuecomment-7836877852.md) |
| a replay costs about 8 ms more than such a fork for each later expectation, and runs its act again | [issuecomment-7836877852.md L24, L469-L475](../evidence/a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay/open-file-probe/issuecomment-7836877852.md) |
| under pytest, 33 of loguru's 1,692 tests, 15 of click's 2,651 and none of toolz's 193 would replay: each holds a new descriptor at its first assert, has two or more asserts, takes no `capfd`, and has no thread alive there | [issuecomment-7836877852.md L35, L37-L41](../evidence/a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay/open-file-probe/issuecomment-7836877852.md) |
| a model of their replays adds 35.5 s to loguru's 71.5 s, 30.2 s of it from two tests, and 0.2 s to click's 3.3 s | [issuecomment-7836877852.md L35, L39-L40](../evidence/a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay/open-file-probe/issuecomment-7836877852.md) |

## Considered Options

- **Refuse an expectation that reads a name that holds an open file or a socket.** A descriptor that an int or an attribute holds stays unseen. A new refusal owes [a blind rating](a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md#decision-outcome).
- **Leave it to `readings-differ`.** A right test fails with `''`. A single later reading blames the expectation before it. A pipe waits.
- **Put back the offset of each file after each fork that reads an expectation alone.** It covers a file alone.
- **Replay only when a later expectation reads a name that holds a file or a socket.** It replays fewer cases, and leaves a descriptor that an int or an attribute holds unseen.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution, assertion

**A case that holds, at its first expectation, a file descriptor that it did not hold as it started reads each later expectation by [replay](../../CONTEXT.md#replay).**
A fork shares the offset of a file, and the buffer of a pipe or a socket, with the process that forked it.
A fork that reads an expectation alone would move what the reading in order then reads.
A replay runs the test again in a fork of the zygote, and opens its own file, pipe or socket.

- **purba refuses no expectation for the file, the pipe or the socket that it reads.** A reading that depends on the reading before it gets `readings-differ`, as a reading of a `StringIO` does.
- **Execution lists the descriptors of the case's process as the process starts, and again at the first expectation.** The first list comes before the process loads the module or builds the inputs of the case. Execution compares each descriptor by its number, its device and its inode. So it sees a file, a socket and a pipe, whether a name, an attribute or an int holds it.
- **Each list leaves out a descriptor that reaches a folder.** Execution reads `/dev/fd` through a descriptor of its own, which reaches a folder, and its number can differ between two lists.
- **A list that execution cannot read counts as one that holds a new descriptor.** A replay reads a descriptor right, and a fork that reads an expectation alone may not.
- **A file that a fixture opens for an input of the case counts as one that the case opened.** A replay builds each input again.
- **The rest is as for a thread alive at the first expectation.** [Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) holds when the zygote forks each replay.
- **A shared mapping that the case made gives a replay too.** [A case that holds a shared mapping it made reads its later expectations by replay](a-case-that-holds-a-shared-mapping-it-made-reads-its-later-expectations-by-replay.md#decision-outcome) holds why.
- **A file that the module's load leaves open makes each test load the module.** [A load that leaves a file descriptor or a shared mapping makes each test load its module](a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md#decision-outcome) holds why.

Each test of the table closes its file or socket. One that leaves it open gives `[unexpected-warning]` first, as [a warning that the test does not expect is a project error of its case](a-warning-that-the-test-does-not-expect-is-a-project-error-of-its-case.md#decision-outcome) decides.

| the test | read alone by a fork | read alone by a replay |
|---|---|---|
| a file, two expectations read one line each | `failed`, each reading `''` | `[readings-differ] … holds after the expectations before it, and not when read alone` |
| a file, only the second expectation reads it | `[readings-differ] … holds when read alone, and not after the expectations before it` | `passed` |
| a pipe of `os.pipe`, two reads | the run waits | `[readings-differ]` |
| a socket, two reads | `raised: TimeoutError` | `[readings-differ]` |

**Downside:**

- **Each later expectation of such a case costs a replay.** A replay costs more than a fork that reads an expectation alone, and runs the act again.
- **A case replays when it holds a descriptor that no expectation reads, such as a log file that a logger keeps open.** Such cases are in loguru and click, and a few of them are slow.
- **The probe ran on Linux only.**

## Confirmation

`mise run test:rust` checks that the test's process forks none to read an expectation alone when `shares` holds.
It also checks the list and the compare of the descriptors.
`mise run test:wheel` checks the column of the replay in each row of the table.
It also checks a file that the act closes, and a file that a fixture opens.
It checks a file that a module opens as each test's process loads it.

[Does purba refuse an open file, socket, pipe or mmap that two checks read?](https://github.com/kalonji-tools/purba/issues/1601) decided the rule.

## Evidence

- **[rules-of-the-form](../evidence/a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay/rules-of-the-form/).** The rules sheet of a throwaway prototype of the test form, which a blind porter reads alone. It began as the rules of an earlier form, with eight changes that an API strategy agreed.
- **[iterable-decision](../evidence/a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay/iterable-decision/).** The agent's resolution of [How does a test check an iterable: a property of each item, a product that is lazy, and an iterator that a check empties?](https://github.com/kalonji-tools/purba/issues/1025), as it read on 2026-11-16. Its answer follows a blind rating against pytest and oxitest.
- **[open-file-probe](../evidence/a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay/open-file-probe/).** The agent's probe on [Does purba refuse an open file, socket, pipe or mmap that two checks read?](https://github.com/kalonji-tools/purba/issues/1601), as it read on 2026-12-18. It runs the wheel of `main` at `479c8f5d` on CPython 3.12.14.
