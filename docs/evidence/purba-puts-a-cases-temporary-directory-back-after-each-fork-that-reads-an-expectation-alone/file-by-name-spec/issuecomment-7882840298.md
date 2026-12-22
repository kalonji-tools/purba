> ⚠️ **Partly replaced by [spec correction 1](https://github.com/kalonji-tools/purba/issues/1622#issuecomment-7883256873), [spec correction 2](https://github.com/kalonji-tools/purba/issues/1622#issuecomment-7884323126), [spec correction 3](https://github.com/kalonji-tools/purba/issues/1622#issuecomment-7884606701) and [spec correction 4](https://github.com/kalonji-tools/purba/issues/1622#issuecomment-7884838282), 2026-12-20.** Correction 1 lists the claims below that were wrong, and the parts where the change departs from this spec. Corrections 2, 3 and 4 list what the person changed in the put-back, and the lines that follow the post passes of #1642. Correction 1 holds three faults of its own. Its claim 1 shows no script, and [the probe of a working directory](https://github.com/kalonji-tools/purba/pull/1642#issuecomment-7884485320) shows `audit-all.py`. Its change 2 says that this spec listed none of four places, but the file table below lists the first. Its change 5 gives the 78 with no command: `printf %s "docs(decisions): put a case's temporary directory back after each fork (#1622)" | wc -m` gives 78.

## Spec, read against `main` at `73040e1a`

### The answer

**After each fork that reads an expectation alone, execution puts the case's temporary directory back as it was before the first fork. purba refuses no expectation for a file that it writes.** A fork shares the file system with the process that forked it, so a fork that reads an expectation alone writes the file that the reading in order then reads. A copy of the directory, put back at its path, undoes each write of the fork in it.

The person agreed on this answer in round 1, beside a replay of a case whose fork opens a file to write, and a Downside alone. In round 2, the person agreed that this issue lands the record, and that the build follows. One pull request lands the record, and closes this issue.

| file | change |
|---|---|
| new: `docs/decisions/purba-puts-a-cases-temporary-directory-back-after-each-fork-that-reads-an-expectation-alone.md` | the record |
| `a-case-that-holds-a-shared-mapping-it-made-reads-its-later-expectations-by-replay.md` L58 and L71 | L58 links the new record; L71 says that this issue decided, where it says "asks" |
| `each-test-runs-in-a-process-of-its-own.md` after L45, and after L65 | a line links the new record; in the figure, the loop of the forks puts the directory back |
| `docs/README.md` | `mise run fmt:index` lists the new record under each area that it names |

**No code and no test.** `main` has no temporary directory for each case, and [the record of a stock's undo, L210](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L210) gives its build to the design in depth of execution.

**No blind rating is owed.** The answer picks no form that a tester writes, and no new line of the report ([the record of a blind rating, L31-L38](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L31-L38)). A directory that execution cannot copy gives a replay. One that it cannot move aside gives `temporary-directory-left`, a breach that [the record of a stock's undo, L153](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L153) names.

### What the person decides

1. **No issue of the build.** Round 2 agreed to file one. The spec files none, for two facts that round 2 did not show:
   - [The record of a stock's undo, L210](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L210) gives the temporary directory of each case to the design in depth of execution, and [the record of a replay, L117](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md?plain=1#L117) gives it the rest of the replay.
   - [A line of a replay names no expectation, and an undo of a replay that raises or leaves a stock changed prints nothing](https://github.com/kalonji-tools/purba/issues/1640) was filed because no record gave its lines to a design in depth.

   So the new record's Confirmation says "The design in depth of execution builds it, with the temporary directory of each case". The other way files "Build the temporary directory of each case and of each replay, and put the case's directory back after each fork", blocked by this issue, and the Confirmation names that issue.

### What the spec decides beyond the agreed answers

These seven:

1. **A case whose directory execution cannot copy reads each later expectation by replay**, as a case whose list of mappings execution cannot read does.
2. **A directory that execution cannot move aside after a fork is `temporary-directory-left` of the case.** The readings in order then read what the fork wrote.
3. **A link in the directory stays a link, and execution does not follow it.**
4. **The path stays the same.** The act may hold it, as the probe's `appender` does.
5. **A case that reads its later expectations by replay forks none, so execution copies no directory.**
6. **Area: execution, assertion.** Assertion forks each reader in `load.rs`; execution owns the directory.
7. **One commit**, `docs(decisions): put a case's temporary directory back after each fork (#1622)`. Its body says that the record of a shared mapping asked this question in two lines, and now links the answer.

### The draft of the record

The person owns the Decision Outcome.

```markdown
**Reach:** `crates/**` `tests/**`

**Area:** execution, assertion

**After each fork that reads an expectation alone, execution puts the case's temporary directory back as it was before the first fork.**
A fork shares the file system with the process that forked it.
A fork that reads an expectation alone would write a file that the reading in order then reads.
A copy of the directory, put back at its path, undoes each write of the fork in it, by Python, by C code or by a child process.

- **purba refuses no expectation for a file that it writes.** A reading that depends on the reading before it gets `readings-differ`, as a reading of a `bytearray` does.
- **Before the first fork, execution copies the directory.** After each fork ends, execution moves the directory aside, and puts a copy of that first copy at its path. The act may hold the path, so the path stays the same.
- **A link in the directory stays a link, and execution does not follow it.**
- **A case whose directory execution cannot copy reads each later expectation by [replay](../../CONTEXT.md#replay)**, as a case whose list of mappings execution cannot read does.
- **A directory that execution cannot move aside after a fork is `temporary-directory-left` of the case.** The readings in order then read what the fork wrote.
- **A case that reads its later expectations by replay forks none, so execution copies no directory.**

| the test | read alone by a fork | read alone by a fork, with the directory put back |
|---|---|---|
| a file in the case's temporary directory, written by its name, both expectations write | `failed`, readings 2 and 3 | `[readings-differ] … holds after the expectations before it, and not when read alone` |
| the same file, only the second expectation writes | `[readings-differ] … holds when read alone, and not after the expectations before it` | `passed` |

**Downside:**

- **Each fork costs a copy of the directory.** A case that writes a large file before its first expectation copies it once for each later expectation. No probe measured the copy.
- **A file that a fork writes outside the case's temporary directory still reaches the reading in order.** In the tree, the walk after the case finds it as `file-left-in-tree`. Elsewhere, nothing sees it.
- **A path that the module builds from `tempfile` as the zygote loads it points outside the case's directory.**
- **Only a simulation in Python ran the rule, on Linux.**
```

Considered Options, each from round 1:

```markdown
- **The fork ends before it opens a file to write, and the case reads each later expectation by replay.** A hook of Python's audit events sees an `open` by Python. It sees no `open` for a write of `sqlite3` or of a child process. Each later expectation then costs a replay. A replay meets a file outside its own temporary directory after the case wrote it, and can get a false `readings-differ` there.
- **Leave it, and say so in a Downside.** A right test fails with readings that look like a fault of the code.
```

Confirmation:

```markdown
No check runs it yet.
The design in depth of execution builds it, with the temporary directory of each case.
`mise run test:wheel` will check each row of the table.

[A reading that writes a file by its name fails a right test](https://github.com/kalonji-tools/purba/issues/1622) decided the rule.
```

Context: each fact with its source.

| fact | source |
|---|---|
| at the first expectation, the test's process forks once for each later expectation, one fork at a time, before any reading, and forks none when a Python thread is alive, or the case holds a file descriptor that it opened or a shared mapping that it made | [`load.rs` L859-L906](https://github.com/kalonji-tools/purba/blob/73040e1a/crates/assertion/src/load.rs#L859-L906) |
| read alone by a fork, a file in `tempfile`'s folder that both expectations write by its name gives `failed` with the readings 2 and 3, and one that only the second writes gives `readings-differ` | [the probe of the routes](https://github.com/kalonji-tools/purba/issues/1621#issuecomment-7841311830) |
| read alone by a replay, the second test gives `readings-differ` too, since the replay runs after the case and meets its file | the same |
| a temporary directory for each case changes neither test, since the case and its forks share it | the same |
| each case gets a temporary directory of its own, that `TMPDIR` and `tempfile` point to; `main` has none | [the record of a stock's undo, L119](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L119); `git grep -n -i -E 'TMPDIR\|tempdir\|temporary-directory' 73040e1a -- 'crates/*/src/*'` finds nothing |
| in a simulation of the fork rule in Python, a copy of the folder put back after each fork gives `readings-differ` for the first test, and `passed` for the second; without it, the simulation gives the lines of `main` | `simulate.py` below |
| a Python audit hook gets an `open` event for a write by Python, only a `sqlite3.connect` event for a write by `sqlite3`, and only a `subprocess.Popen` event for a write by a child process | `audit.py` below |
| for each later expectation, a replay costs about 8 ms more than a fork that reads it alone, and runs the act again | [the probe of the descriptor rule, 4](https://github.com/kalonji-tools/purba/issues/1601#issuecomment-7836877852) |

<details><summary>the probe: <code>simulate.py</code>, <code>audit.py</code> and their output, CPython 3.12.14, Linux</summary>

`simulate.py` models the order of [the record of a process of its own, L42](https://github.com/kalonji-tools/purba/blob/73040e1a/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L42). It is not purba.

```python
"""Simulate purba's fork rule (each-test-runs-in-a-process-of-its-own.md L42)
on F1 and F2 of the probe of the routes, without and with the case's folder
put back after each fork. Not purba: a model of its order of readings."""

import os
import shutil
import sys
import tempfile


def lines(path):
    if not os.path.exists(path):
        return 0
    with open(path) as f:
        return len(f.readlines())


def appender(path):
    def append(line):
        with open(path, "a") as f:
            f.write(line + "\n")
        return lines(path)

    return append


def f1(folder):
    append = appender(os.path.join(folder, "f1.txt"))
    return [lambda: append("a") == 1, lambda: append("b") == 2]


def f2(folder):
    path = os.path.join(folder, "f2.txt")
    append = appender(path)
    return [lambda: lines(path) == 0, lambda: append("b") == 1]


def run(test, restore):
    root = tempfile.mkdtemp(prefix="sim-")
    folder = os.path.join(root, "case")
    os.mkdir(folder)
    expectations = test(folder)  # the act, before the first expectation
    if restore:
        spare = os.path.join(root, "spare")
        shutil.copytree(folder, spare, symlinks=True)
    alone = {}
    for k in range(1, len(expectations)):  # one fork at a time, before any reading
        pid = os.fork()
        if pid == 0:
            os._exit(0 if expectations[k]() else 1)
        _, status = os.waitpid(pid, 0)
        alone[k] = os.waitstatus_to_exitcode(status) == 0
        if restore:
            trash = os.path.join(root, "trash")
            os.rename(folder, trash)
            shutil.copytree(spare, folder, symlinks=True)
            shutil.rmtree(trash)
    in_order = [e() for e in expectations]
    left = open(os.path.join(folder, os.listdir(folder)[0])).read().split() if os.listdir(folder) else []
    shutil.rmtree(root)
    for k, verdict in alone.items():
        if verdict != in_order[k]:
            side = "holds when read alone, and not after" if verdict else "holds after …, and not when read alone"
            return f"[readings-differ] expectation {k + 1} {side}; file reads {' '.join(left)}"
    if all(in_order):
        return f"passed; file reads {' '.join(left)}"
    return f"failed, in order {in_order}; file reads {' '.join(left)}"


if __name__ == "__main__":
    print(sys.version.split()[0], sys.platform)
    for name, test in (("F1 both write", f1), ("F2 2nd writes", f2)):
        for restore in (False, True):
            label = "put back" if restore else "main    "
            print(f"{name}  {label}  ▸ {run(test, restore)}")
```

Three runs give the same lines:

```text
== run 1
3.12.14 linux
F1 both write  main      ▸ failed, in order [False, False]; file reads b a b
F1 both write  put back  ▸ [readings-differ] expectation 2 holds after …, and not when read alone; file reads a b
F2 2nd writes  main      ▸ [readings-differ] expectation 2 holds when read alone, and not after; file reads b b
F2 2nd writes  put back  ▸ passed; file reads b
== run 2
3.12.14 linux
F1 both write  main      ▸ failed, in order [False, False]; file reads b a b
F1 both write  put back  ▸ [readings-differ] expectation 2 holds after …, and not when read alone; file reads a b
F2 2nd writes  main      ▸ [readings-differ] expectation 2 holds when read alone, and not after; file reads b b
F2 2nd writes  put back  ▸ passed; file reads b
== run 3
3.12.14 linux
F1 both write  main      ▸ failed, in order [False, False]; file reads b a b
F1 both write  put back  ▸ [readings-differ] expectation 2 holds after …, and not when read alone; file reads a b
F2 2nd writes  main      ▸ [readings-differ] expectation 2 holds when read alone, and not after; file reads b b
F2 2nd writes  put back  ▸ passed; file reads b
```

`audit.py`:

```python
"""Which writes to a folder does a Python audit hook see as an `open` event?"""

import os
import sqlite3
import subprocess
import sys
import tempfile

folder = tempfile.mkdtemp(prefix="audit-")
seen = []


def hook(event, args):
    if folder in repr(args):
        seen.append(f"{event} {args!r}"[:110])


sys.addaudithook(hook)

with open(os.path.join(folder, "python.txt"), "a") as f:
    f.write("x\n")
connection = sqlite3.connect(os.path.join(folder, "sqlite.db"))
connection.execute("create table t (x)")
connection.commit()
connection.close()
subprocess.run(["sh", "-c", f"echo x >> {folder}/child.txt"], check=True)

print(sys.version.split()[0], sys.platform)
print("files:", sorted(os.listdir(folder)))
print("events naming the folder:")
for line in seen:
    print("  ", line)
```

```text
3.12.14 linux
files: ['child.txt', 'python.txt', 'sqlite.db']
events naming the folder:
   open ('/tmp/audit-z0ghz4w2/python.txt', 'a', 525377)
   sqlite3.connect ('/tmp/audit-z0ghz4w2/sqlite.db',)
   subprocess.Popen ('sh', ['sh', '-c', 'echo x >> /tmp/audit-z0ghz4w2/child.txt'], None, None)
   os.listdir ('/tmp/audit-z0ghz4w2',)
```

</details>

Assisted-by: Claude:claude-opus-5-5





