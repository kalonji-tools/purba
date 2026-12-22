## Probe: a working directory under a put-back, and the audit events of `sqlite3`

A probe of the OS and of Python, not of purba. Each script ran 3 times, with CPython 3.12.14 on Linux, from the worktree of this pull request at `46ee7dbc`.

### A working directory under a put-back

`$ mise exec -- python -I cwd.py`

The act makes `sub/` and writes `act.txt` in the working directory. A fork writes `fork.txt` there by its name, and ends. Then the script puts the directory back in one of four ways, and reads from the working directory.

```text
3.12.14 linux
move                cwd case       getcwd: aside              ./fork.txt: True   ./act.txt: True
move                cwd case/sub   getcwd: aside/sub          ./fork.txt: True   ./act.txt: True
in_place            cwd case       getcwd: case               ./fork.txt: False  ./act.txt: True
in_place            cwd case/sub   getcwd: FileNotFoundError  ./fork.txt: False  ./act.txt: False
sync                cwd case       getcwd: case               ./fork.txt: False  ./act.txt: True
sync                cwd case/sub   getcwd: case/sub           ./fork.txt: False  ./act.txt: True
in_place_then_chdir  cwd case       getcwd: case               ./fork.txt: False  ./act.txt: True
in_place_then_chdir  cwd case/sub   getcwd: case/sub           ./fork.txt: False  ./act.txt: True
```

The 3 runs print the same lines.

<details><summary><code>cwd.py</code></summary>

```python
"""Where does a working directory inside a case's directory go, when a fork
writes in it and the directory is put back? A probe of the OS and Python, not
of purba. The act makes sub/ and writes act.txt in the working directory; the
fork writes fork.txt there by its name."""

import os
import shutil
import sys
import tempfile


def fork_writes():
    pid = os.fork()
    if pid == 0:
        with open("fork.txt", "a") as f:
            f.write("b\n")
        os._exit(0)
    os.waitpid(pid, 0)


def empty(case):
    for name in os.listdir(case):
        path = os.path.join(case, name)
        shutil.rmtree(path) if os.path.isdir(path) and not os.path.islink(path) else os.remove(path)


def move(case, spare, root):
    os.rename(case, os.path.join(root, "aside"))
    shutil.copytree(spare, case, symlinks=True)


def in_place(case, spare, root):
    empty(case)
    shutil.copytree(spare, case, symlinks=True, dirs_exist_ok=True)


def sync(case, spare, root=None):
    """Keep each directory that the first copy holds; remove the rest; copy each file back."""
    keep = set(os.listdir(spare))
    for name in os.listdir(case):
        path = os.path.join(case, name)
        if name not in keep:
            shutil.rmtree(path) if os.path.isdir(path) and not os.path.islink(path) else os.remove(path)
    for name in keep:
        source, target = os.path.join(spare, name), os.path.join(case, name)
        if os.path.isdir(source) and not os.path.islink(source):
            if not (os.path.isdir(target) and not os.path.islink(target)):
                if os.path.lexists(target):
                    os.remove(target)
                os.mkdir(target)
            sync(target, source)
        else:
            if os.path.isdir(target) and not os.path.islink(target):
                shutil.rmtree(target)
            elif os.path.lexists(target):
                os.remove(target)
            shutil.copy2(source, target, follow_symlinks=False)


def in_place_then_chdir(case, spare, root):
    saved = os.getcwd()
    in_place(case, spare, root)
    os.chdir(saved)


def run(way, inside):
    root = tempfile.mkdtemp(prefix="cwd-")
    case = os.path.join(root, "case")
    work = os.path.join(case, inside)
    os.makedirs(os.path.join(case, "sub"))
    os.chdir(work)
    with open("act.txt", "w") as f:
        f.write("a\n")
    spare = os.path.join(root, "spare")
    shutil.copytree(case, spare, symlinks=True)
    fork_writes()
    globals()[way](case, spare, root)
    try:
        where = os.path.relpath(os.getcwd(), root)
    except FileNotFoundError:
        where = "FileNotFoundError"
    print(
        f"{way:18}  cwd {('case/' + inside).rstrip('/.'):9}  getcwd: {where:17}"
        f"  ./fork.txt: {os.path.exists('fork.txt')!s:5}  ./act.txt: {os.path.exists('act.txt')}"
    )
    os.chdir("/")
    shutil.rmtree(root)


print(sys.version.split()[0], sys.platform)
for way in ("move", "in_place", "sync", "in_place_then_chdir"):
    for inside in (".", "sub"):
        run(way, inside)
```

</details>

### The audit events of a write by `sqlite3`

`$ mise exec -- python -I audit-all.py`

The hook keeps the name of each event, with no filter.

```text
3.12.14 ['sqlite3.connect', 'sqlite3.connect/handle']
```

<details><summary><code>audit-all.py</code></summary>

```python
"""Every audit event, unfiltered, around one write by sqlite3."""

import os
import sqlite3
import sys
import tempfile

folder = tempfile.mkdtemp(prefix="audit-all-")
seen = []
sys.addaudithook(lambda event, args: seen.append(event))
connection = sqlite3.connect(os.path.join(folder, "s.db"))
connection.execute("create table t (x)")
connection.commit()
connection.close()
print(sys.version.split()[0], sorted(set(seen)))
os.remove(os.path.join(folder, "s.db"))
os.rmdir(folder)
```

</details>

Assisted-by: Claude:claude-opus-5-5
