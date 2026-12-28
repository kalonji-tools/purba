## Probe: a test can see the order on a Python that has `os.getrandom`

[The spec](https://github.com/kalonji-tools/purba/issues/1832#issuecomment-8159716947) says under "Disclosed" that no test can see the order of the seed and the first list on a Python with `os.getrandom`. That is false. CPython reads `/dev/urandom` where `getrandom()` does not work too ([`bootstrap_hash.c` L445-L446 at `v3.13.13`](https://github.com/python/cpython/blob/v3.13.13/Python/bootstrap_hash.c#L445-L446)). So a run where the system refuses that syscall shows the order.

On uv's CPython 3.12.15, on Linux, a module of 4 tests that imports `random`:

| | `main`, a wheel of `69129938` | with the seed, a wheel of `a2c8fa57` |
|---|--:|--:|
| the syscall works ([the answers](https://github.com/kalonji-tools/purba/issues/1832#issuecomment-8159710152), `probe.txt`) | 1 load | 1 load |
| the system refuses the syscall | 9 loads | 1 load |

`refuse.py` refuses the syscall by a seccomp filter, and then starts the command:

```python
"""refuse.py COMMAND...: runs COMMAND with getrandom(2) refused by EPERM. Linux x86-64."""
import ctypes, os, struct, sys
libc = ctypes.CDLL(None, use_errno=True)
f = lambda code, jt, jf, k: struct.pack("HBBI", code, jt, jf, k)
# load the number of the syscall; 318 is getrandom; EPERM for it, allow each other
code = f(0x20, 0, 0, 0) + f(0x15, 0, 1, 318) + f(0x06, 0, 0, 0x00050001) + f(0x06, 0, 0, 0x7FFF0000)
buf = ctypes.create_string_buffer(code)
class Prog(ctypes.Structure):
    _fields_ = [("len", ctypes.c_ushort), ("filter", ctypes.c_void_p)]
prog = Prog(4, ctypes.addressof(buf))
assert libc.prctl(38, 1, 0, 0, 0) == 0
assert libc.prctl(22, 2, ctypes.byref(prog), 0, 0) == 0, os.strerror(ctypes.get_errno())
os.execv(sys.argv[1], sys.argv[1:])
```

`probe-refused.sh` is `probe.sh` of the answers, but for one line. `PY` is the CPython 3.12.15 above:

```text
$ diff probe.sh probe-refused.sh
17c17
< "$K/venv-$w-$v/bin/purba" test_a.py >out 2>/dev/null
---
> "$PY" "$K/final/refuse.py" "$K/venv-$w-$v/bin/purba" test_a.py >out 2>/dev/null
```

Its output:

```text
2026-12-28T18:26:50Z
random  3.12.15  main    loads 9  bodies 8  4 cases: 4 passed
random  3.12.15  seed    loads 1  bodies 4  4 cases: 4 passed
```

Assisted-by: Claude:claude-opus-5-6
