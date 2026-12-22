## The probes of round 1

### 1. What the load of a test module leaves open, in three suites

Each test module of loguru, click and toolz, imported alone into a new process. No module left a new file descriptor, a new shared mapping or a new thread. Each of the 108 modules imported.

| suite | commit | modules | imported | new descriptor | new shared mapping | new thread |
|---|---|---|---|---|---|---|
| loguru | `28349be3` (0.8.0) | 50 | 50 | 0 | 0 | 0 |
| click | `e38188e9` (8.5.1-25) | 43 | 43 | 0 | 0 | 0 |
| toolz | `451af60d` (1.2.0) | 15 | 15 | 0 | 0 | 0 |

- **The probe sees each object.** A module made to leave a file, a file open to append, a pipe, a socket pair, an `mmap.mmap(-1, 4096)` and a `multiprocessing.Lock()` shows 6 new descriptors and 2 new shared rows: `/dev/zero (deleted)` and `/dev/shm/sem.… (deleted)`. A module of `import os` alone shows none.
- **Two click modules open files as they load, and close them before the import ends.** `tests/test_deprecations.py` L43 reads the metadata of click. `tests/test_types/test_Path.py` L40 and L79 write and remove a temporary folder, in a `skipif`.
- **The commits are those of [the probe, 5](https://github.com/kalonji-tools/purba/issues/1601#issuecomment-7836877852).** CPython 3.12.14, GIL build, Linux 7.3.9. Each module is named and found as pytest's default `prepend` mode does, from the root of its suite.

What the numbers do not show:

- **The import only.** No fixture, `setup_module` or test ran. The probe did not run purba's load.
- **No pytest.** No rewrite of an assert, no plugin, and no `conftest.py`, but for 10 loguru modules that import theirs.
- **One Python and one system.** A path of an import that another version takes did not run.
- **Each module alone.** An object that a module opens only after another module loaded stays unseen.

<details><summary><code>probe_one.py</code>, <code>run.sh</code> and the output</summary>

```python
"""Import one test module into this fresh process; print what the import left open.

Usage: python -I probe_one.py <test_file> <out_json> [extra sys.path root ...]

sys.path and the module name follow pytest's default "prepend" import mode: the base dir is the
first parent of the file without an __init__.py, inserted at sys.path[0]. No conftest.py and no
collection runs, unless the module itself imports its conftest.
Diff: file descriptors keyed by (fd, st_dev, st_ino), and the shared rows ('s' in perms) of
/proc/self/maps. An audit hook logs each open/socket/mmap event with its stack, for attribution.
"""

import json
import os
import sys

O_ACCMODE, O_APPEND, O_NONBLOCK, O_CLOEXEC = 0o3, 0o2000, 0o4000, 0o2000000


def fds():
    out = {}
    for name in os.listdir("/proc/self/fd"):
        fd = int(name)
        try:  # the listing's own dir fd is closed by now: EBADF, skipped
            st = os.fstat(fd)
            target = os.readlink(f"/proc/self/fd/{fd}")
            with open(f"/proc/self/fdinfo/{fd}") as f:
                info = dict(line.split(":", 1) for line in f if ":" in line)
        except OSError:
            continue
        flags = int(info["flags"].strip(), 8)
        mode = ("r", "w", "rw", "?")[flags & O_ACCMODE]
        mode += "".join(n for b, n in ((O_APPEND, ",append"), (O_NONBLOCK, ",nonblock"), (O_CLOEXEC, ",cloexec")) if flags & b)
        out[(fd, st.st_dev, st.st_ino)] = {"fd": fd, "target": target, "flags": oct(flags), "mode": mode, "pos": int(info["pos"])}
    return out


def shared_maps():
    with open("/proc/self/maps") as f:
        return {line.rstrip("\n") for line in f if line.split()[1][3] == "s"}


def tasks():
    return len(os.listdir("/proc/self/task"))


EVENTS = {"open", "socket.__new__", "socket.socketpair", "mmap.__new__", "os.pipe", "subprocess.Popen", "os.fork", "os.posix_spawn"}
log = []
active = False


def hook(event, args):
    if active and event in EVENTS and not sys._getframe(1).f_code.co_filename.startswith("<frozen importlib"):
        stack, fr = [], sys._getframe(1)  # walk frames by hand: extract_stack would open source files
        while fr is not None:
            fn = fr.f_code.co_filename
            if not fn.startswith("<frozen") and not fn.endswith("probe_one.py"):
                stack.append(f"{fn}:{fr.f_lineno}")
            fr = fr.f_back
        log.append({"event": event, "args": repr(args)[:200], "stack": stack[:6]})


path = os.path.abspath(sys.argv[1])
parts, base = [os.path.splitext(os.path.basename(path))[0]], os.path.dirname(path)
while os.path.exists(os.path.join(base, "__init__.py")):
    parts.insert(0, os.path.basename(base))
    base = os.path.dirname(base)
for root in reversed(sys.argv[3:]):
    sys.path.insert(0, root)
sys.path.insert(0, base)
modname = ".".join(parts)

maps0, fds0, tasks0 = shared_maps(), fds(), tasks()
sys.addaudithook(hook)
result = {"module": modname, "file": path}
active = True
try:
    __import__(modname)
    result["imported"] = True
except BaseException as e:  # noqa: BLE001 - a failed import is a counted outcome
    result["imported"] = False
    result["error"] = f"{type(e).__name__}: {e}"[:300]
active = False
fds1, maps1, tasks1 = fds(), shared_maps(), tasks()
result["new_fds"] = [v for k, v in fds1.items() if k not in fds0]
result["new_shared_maps"] = sorted(maps1 - maps0)
result["tasks_before_after"] = [tasks0, tasks1]
result["events"] = log if (result["new_fds"] or result["new_shared_maps"]) else len(log)
with open(sys.argv[2], "w") as f:
    json.dump(result, f, indent=1)
os._exit(0)  # skip atexit/finalizers of the imported module
```

```bash
#!/usr/bin/env bash
# Imports each test module of loguru, click and toolz alone into a fresh CPython 3.12.14 process
# (probe_one.py), and writes out/<suite>/<n>.json per module. cwd = the suite root, as pytest's.
set -u
P=/tmp/claude-1617-68dc11/probe
run() {  # suite, test dir, extra sys.path roots...
  local suite=$1 dir=$2
  shift 2
  rm -rf "$P/out/$suite" && mkdir -p "$P/out/$suite"
  echo "== $suite $(git -C "$P/$suite" rev-parse --short HEAD)"
  local i=0
  while IFS= read -r f; do
    i=$((i + 1))
    (cd "$P/$suite" && timeout 120 "$P/venv-$suite/bin/python" -I "$P/probe_one.py" "$f" "$P/out/$suite/$i.json" "$@" \
      </dev/null >"$P/out/$suite/$i.log" 2>&1) || echo "exit $? on $f"
    [ -s "$P/out/$suite/$i.json" ] || echo "no result for $f"
  done < <(find "$P/$suite/$dir" \( -name 'test_*.py' -o -name '*_test.py' \) | sort)
  echo "$i modules"
}
run loguru tests
run click tests "$P/click/src"
run toolz toolz
```

```text
== loguru 28349be
50 modules
== click e38188e
43 modules
== toolz 451af60
15 modules
loguru: 50 modules / 50 imported / 0 new fd / 0 new shared map / 0 new thread
click: 43 modules / 43 imported / 0 new fd / 0 new shared map / 0 new thread
toolz: 15 modules / 15 imported / 0 new fd / 0 new shared map / 0 new thread
```

</details>

### 2. A copy of the file and of the mapping for each test, at the fork

The script plays the zygote: it opens a file and makes an anonymous shared `mmap`, then forks two tests. With the copy, each test's process opens the file again through `/proc/self/fd` at the offset of the zygote, and maps a private copy of the mapping at its address. Each test then reads `'a\n'` and 0. A process that the test forks then no longer sees what the test writes to the mapping, so a `multiprocessing` lock breaks. CPython 3.12.14, GIL build, Linux only.

```text
today
  test 1: readline 'a\n'  M[0] 0
  test 2: readline ''     M[0] 1
unshare at fork
  test 1: readline 'a\n'  M[0] 0
  test 2: readline 'a\n'  M[0] 0
zygote after: offset 0 M[0] 0
today  : test sees its child's write: True
unshare: test sees its child's write: False
```

<details><summary><code>unshare.py</code> and <code>child.py</code></summary>

```python
# Probe: can a forked test get its own copy of a file and a shared mmap that the
# zygote's load left, with no second load? Linux only.
import ctypes
import mmap
import os
import sys

MAP_FIXED = 0x10  # Linux value
libc = ctypes.CDLL(None, use_errno=True)
libc.mmap.restype = ctypes.c_void_p
libc.mmap.argtypes = [ctypes.c_void_p, ctypes.c_size_t, ctypes.c_int,
                      ctypes.c_int, ctypes.c_int, ctypes.c_long]

path = sys.argv[1]
with open(path, "w") as out:
    out.write("a\nb\n")

# what the load leaves
F = open(path)
M = mmap.mmap(-1, 1)


def unshare():
    # file: a new open file description of the same file, at the same offset,
    # under the same descriptor number
    number = F.fileno()
    offset = os.lseek(number, 0, os.SEEK_CUR)
    fresh = os.open(f"/proc/self/fd/{number}", os.O_RDONLY)
    os.lseek(fresh, offset, os.SEEK_SET)
    os.dup2(fresh, number)
    os.close(fresh)
    # anonymous shared mmap: a private copy at the same address
    view = (ctypes.c_char * len(M)).from_buffer(M)
    address = ctypes.addressof(view)
    data = bytes(view)
    del view
    got = libc.mmap(address, len(M), mmap.PROT_READ | mmap.PROT_WRITE,
                    mmap.MAP_PRIVATE | mmap.MAP_ANONYMOUS | MAP_FIXED, -1, 0)
    assert got == address, f"mmap gave {got:#x}, not {address:#x}: errno {ctypes.get_errno()}"
    ctypes.memmove(address, data, len(data))


def test(n, private):
    pid = os.fork()
    if pid == 0:
        if private:
            unshare()
        line = F.readline()
        before = M[0]
        M[0] = n
        print(f"  test {n}: readline {line!r:6} M[0] {before}", flush=True)
        os._exit(0)
    os.waitpid(pid, 0)


for private in (False, True):
    os.lseek(F.fileno(), 0, os.SEEK_SET)
    M[0] = 0
    print("unshare at fork" if private else "today")
    test(1, private)
    test(2, private)
print(f"zygote after: offset {os.lseek(F.fileno(), 0, os.SEEK_CUR)} M[0] {M[0]}")
```

```python
# After unshare, does a child that the test forks still share the mmap with the test?
import os, sys
sys.argv = ["x", "/tmp/claude-1617-68dc11/unshare/data2.txt"]
exec(open("/tmp/claude-1617-68dc11/unshare/unshare.py").read().split("def test(")[0])
for private in (False, True):
    M[0] = 0
    pid = os.fork()
    if pid == 0:  # the test's process
        if private:
            unshare()
        kid = os.fork()
        if kid == 0:  # a process the test starts, e.g. multiprocessing
            M[0] = 9
            os._exit(0)
        os.waitpid(kid, 0)
        print(f"{'unshare' if private else 'today  '}: test sees its child's write: {M[0] == 9}", flush=True)
        os._exit(0)
    os.waitpid(pid, 0)
```

</details>

Assisted-by: Claude:claude-opus-5-5
