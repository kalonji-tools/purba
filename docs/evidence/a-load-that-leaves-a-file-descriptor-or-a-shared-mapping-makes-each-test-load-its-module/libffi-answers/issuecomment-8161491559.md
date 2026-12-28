## The answers of the grilling

The person answered on 2026-12-28 with "agree", to "Purba opens it first".

| | the decision | weighed and not chosen | where it lands |
|---|---|---|---|
| D1 | The zygote counts the descriptor that libffi keeps, as it counts each other one. On Linux, purba makes one callback of `ctypes` before it forks a zygote. libffi then opens its file before the first list, so the descriptor is not new after the load. | the list leaves out a descriptor of a file whose code the process runs: a second rule to test, and a module that opens the file of its interpreter would share it between its tests · the descriptor counts as today: 9 loads in place of 1 | [the record of a load that leaves a descriptor](https://github.com/kalonji-tools/purba/blob/93b7e9ab/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md) |
| D2 | purba makes the callback once a run, in its own process. Each zygote and each holder inherits the descriptor. | | the same |
| D3 | On a Python without `ctypes`, purba makes no callback. | | the same |

So the zygote has no libffi descriptor to tell from a file that the module opened.

### What the probe gave

Each run has 4 tests of 2 expectations, on a wheel of [`69129938`](https://github.com/kalonji-tools/purba/commit/69129938). `crates/` and `python/` are the same at `93b7e9ab`. No code of purba makes the callback yet: in the runs of "first", a `sitecustomize.py` makes it as purba's own process starts.

| the module | CPython | `main` | the callback first |
|---|---|--:|--:|
| imports `ctypes` | 3.14.4, uv | 9 loads | 1 load |
| imports `ctypes` | 3.12.15 and 3.13.13, uv; 3.14.11, nixpkgs | 1 load | 1 load |
| makes a callback as it loads | each of the four | 9 loads | 1 load |
| imports `ctypes`, and each test makes a callback | 3.12.15 and 3.13.13, uv; 3.14.11, nixpkgs | 8 runs of a test's body | 4 |
| makes a callback with `cffi` as it loads | each of the four | 1 load | 1 load |
| opens the file of its interpreter | each of the four | 9 loads | 9 loads |

On CPython 3.14.4, on a wheel of [`a2c8fa57`](https://github.com/kalonji-tools/purba/commit/a2c8fa57), which seeds `random` first and lets a load add a warning filter:

| | without the callback | with it |
|---|--:|--:|
| 20 tests of a module that imports numpy, the median of 5 runs | 1,828 ms | 289 ms |
| the same with hypothesis | 259 ms | 217 ms |
| the same with `ctypes` alone | 222 ms | 112 ms |
| the same with no import | 134 ms | 129 ms |
| a library that makes a callback, which two modules import | the holder refuses it, 7 loads | the holder shares it, 1 load |

With the callback first, 4 tests each made 2,000 callbacks of their own, and called each one. Each gave its own value, and so did a callback of the load, on each of the four CPythons (`reuse.txt`).

### What libffi keeps

- **One descriptor for each process.** It reaches the file that holds libffi's code: the interpreter in uv's builds, and `libffi.so` in those of nixpkgs. It is open to read, at offset 0. 5,000 more callbacks opened no other one, and made no shared mapping (`what.txt`).
- **On uv's CPython 3.14.4 and 3.14.10 (free-threaded), it opens as `ctypes` loads.** On the five other builds, the first callback opens it.
- **20 of 49 imports of common libraries leave it on 3.14.4**, such as numpy, pandas, scipy and hypothesis. On 3.13.13, one does: numba (`imports.txt`). Each import ran in a process of its own, with `random` imported before the first list.
- **`import ctypes` and a callback take about 2 ms** (`cost.py`).

### What no probe shows

- No probe ran on macOS or on ARM. [`configure.ac` L401-L418 at `v3.8.0`](https://github.com/libffi/libffi/blob/v3.8.0/configure.ac#L401-L418) turns this file on for Linux and Cygwin, and not for macOS.
- The two other options have no build. What the first would do is a judgement.
- No probe ran on a Python without `ctypes`.

<details><summary><code>probe.sh</code></summary>

```bash
#!/usr/bin/env bash
# probe.sh PYTHON MODE SCENARIO: 4 tests with 2 expectations each, one run of purba at 69129938.
# MODE `main`: as it is. MODE `first`: purba's process makes one ctypes callback as Python starts, before any zygote forks.
set -u
K=${K:?} v=$1 m=$2 s=$3; D=$(mktemp -d); cd "$D" || exit 1
printf '[tool.purba]\n' >pyproject.toml; mkdir site
[[ $m = first ]] && printf 'import ctypes\nKEEP = ctypes.CFUNCTYPE(None)(lambda: None)\n' >site/sitecustomize.py
act='    got = 1\n'
case $s in
import) top='import ctypes\n' ;;
callback) top='import ctypes\nKEEP = ctypes.CFUNCTYPE(None)(lambda: None)\n' ;;
in-test) top='import ctypes\n' act='    keep = ctypes.CFUNCTYPE(ctypes.c_int)(lambda: 1)\n    got = keep()\n' ;;
cffi) top='import cffi\nF = cffi.FFI()\nKEEP = F.callback("int(void)", lambda: 1)\n' ;;
python) top='import sys\nOWN = open(sys.executable, "rb")\n' act='    got = OWN.read(4)\n' ;;
esac
{ printf "$top"'with open("loads", "a") as _f:\n    _f.write("x\\n")\n'
  for i in 1 2 3 4; do printf "def test_$i():\n    with open('bodies', 'a') as f:\n        f.write('x\\\\n')\n$act    assert got is not None\n    assert got != -1\n"; done; } >test_a.py
PYTHONPATH=site timeout 40 "$K/lib-$v/bin/purba" test_a.py >out 2>err
printf '%-9s %-8s %-6s loads %s  bodies %s  %s %s\n' "$s" "$v" "$m" "$(wc -l <loads)" "$(wc -l <bodies)" "$(grep -m1 case out)" "$(head -c 150 err)"
rm -r "$D"
```

</details>

<details><summary>Its output, <code>probe.txt</code></summary>

```text
2026-12-28T19:15:27Z
callback  3.12.15  first  loads 1  bodies 4  4 cases: 4 passed
callback  3.12.15  main   loads 9  bodies 8  4 cases: 4 passed
callback  3.13.13  first  loads 1  bodies 4  4 cases: 4 passed
callback  3.13.13  main   loads 9  bodies 8  4 cases: 4 passed
callback  3.14.11  first  loads 1  bodies 4  4 cases: 4 passed
callback  3.14.11  main   loads 9  bodies 8  4 cases: 4 passed
callback  3.14.4   first  loads 1  bodies 4  4 cases: 4 passed
callback  3.14.4   main   loads 9  bodies 8  4 cases: 4 passed
cffi      3.12.15  first  loads 1  bodies 4  4 cases: 4 passed
cffi      3.12.15  main   loads 1  bodies 4  4 cases: 4 passed
cffi      3.13.13  first  loads 1  bodies 4  4 cases: 4 passed
cffi      3.13.13  main   loads 1  bodies 4  4 cases: 4 passed
cffi      3.14.11  first  loads 1  bodies 4  4 cases: 4 passed
cffi      3.14.11  main   loads 1  bodies 4  4 cases: 4 passed
cffi      3.14.4   first  loads 1  bodies 4  4 cases: 4 passed
cffi      3.14.4   main   loads 1  bodies 4  4 cases: 4 passed
import    3.12.15  first  loads 1  bodies 4  4 cases: 4 passed
import    3.12.15  main   loads 1  bodies 4  4 cases: 4 passed
import    3.13.13  first  loads 1  bodies 4  4 cases: 4 passed
import    3.13.13  main   loads 1  bodies 4  4 cases: 4 passed
import    3.14.11  first  loads 1  bodies 4  4 cases: 4 passed
import    3.14.11  main   loads 1  bodies 4  4 cases: 4 passed
import    3.14.4   first  loads 1  bodies 4  4 cases: 4 passed
import    3.14.4   main   loads 9  bodies 8  4 cases: 4 passed
in-test   3.12.15  first  loads 1  bodies 4  4 cases: 4 passed
in-test   3.12.15  main   loads 1  bodies 8  4 cases: 4 passed
in-test   3.13.13  first  loads 1  bodies 4  4 cases: 4 passed
in-test   3.13.13  main   loads 1  bodies 8  4 cases: 4 passed
in-test   3.14.11  first  loads 1  bodies 4  4 cases: 4 passed
in-test   3.14.11  main   loads 1  bodies 8  4 cases: 4 passed
in-test   3.14.4   first  loads 1  bodies 4  4 cases: 4 passed
in-test   3.14.4   main   loads 9  bodies 8  4 cases: 4 passed
python    3.12.15  first  loads 9  bodies 8  4 cases: 4 passed
python    3.12.15  main   loads 9  bodies 8  4 cases: 4 passed
python    3.13.13  first  loads 9  bodies 8  4 cases: 4 passed
python    3.13.13  main   loads 9  bodies 8  4 cases: 4 passed
python    3.14.11  first  loads 9  bodies 8  4 cases: 4 passed
python    3.14.11  main   loads 9  bodies 8  4 cases: 4 passed
python    3.14.4   first  loads 9  bodies 8  4 cases: 4 passed
python    3.14.4   main   loads 9  bodies 8  4 cases: 4 passed
```

</details>

<details><summary><code>holder.sh</code></summary>

```bash
#!/usr/bin/env bash
# holder.sh MODE: two modules import one library, which imports `ctypes` and makes a callback. CPython 3.14.4, the wheel of a2c8fa57 with the agreed seed.
# MODE `main`: as it is. MODE `first`: purba's process makes one callback as Python starts.
set -u
K=${K:?} m=$1; D=$(mktemp -d); mkdir "$D/libs" "$D/p"; cd "$D/p" || exit 1
printf '[tool.purba]\n' >pyproject.toml
[[ $m = first ]] && printf 'import ctypes\nKEEP = ctypes.CFUNCTYPE(None)(lambda: None)\n' >"$D/libs/sitecustomize.py"
printf 'import ctypes\nKEEP = ctypes.CFUNCTYPE(None)(lambda: None)\nwith open("%s/lib", "a") as _f:\n    _f.write("x\\n")\nVALUE = 1\n' "$D" >"$D/libs/lib_ctypes.py"
for n in a b; do printf 'import lib_ctypes\ndef test_1():\n    got = lib_ctypes.VALUE\n    assert got == 1\ndef test_2():\n    got = lib_ctypes.VALUE\n    assert got == 1\n' >"test_$n.py"; done
PYTHONPATH=$D/libs PURBA_PROTO_SEED=feed PURBA_PROTO_SHARE=lead PURBA_PROTO_ALWAYS=1 PURBA_PROTO_FILTERS=import PURBA_PROTO_TOLD=1 timeout 40 "$K/seed-3.14.4/bin/purba" . >"$D/out" 2>"$D/err"
printf '%-6s loads of the library %s  %s  %s\n' "$m" "$(wc -l <"$D/lib")" "$(grep -m1 case "$D/out")" "$(grep -m1 holder "$D/err")"
rm -r "$D"
```

</details>

<details><summary>Its output, <code>holder.txt</code></summary>

```text
2026-12-28T19:16:13Z
first  loads of the library 1  4 cases: 4 passed  holder: holds lib_ctypes
main   loads of the library 7  4 cases: 4 passed  holder: refuses lib_ctypes: it leaves a file descriptor or a shared mapping
```

</details>

<details><summary><code>cost.sh</code></summary>

```bash
#!/usr/bin/env bash
# 20 tests of a module that imports one library, CPython 3.14.4: wall time, median of 5, one run at a time.
# The wheel is a2c8fa57 with the agreed seed, and lets a load add a warning filter.
K=${K:?}; D=$(mktemp -d); cd "$D" || exit 1; mkdir none first
printf '[tool.purba]\n' >pyproject.toml; printf 'import ctypes\nKEEP = ctypes.CFUNCTYPE(None)(lambda: None)\n' >first/sitecustomize.py
echo "load $(cut -d' ' -f1 /proc/loadavg)"
for lib in ctypes numpy hypothesis none; do
  { [ $lib = none ] || echo "import $lib"; for i in $(seq 20); do printf 'def test_%s():\n    got = 1\n    assert got == 1\n' "$i"; done; } >test_a.py
  for m in none first; do
    all=$(for _ in 1 2 3 4 5; do s=$(date +%s%N); PYTHONPATH=$D/$m PURBA_PROTO_SEED=feed PURBA_PROTO_FILTERS=import "$K/seed-3.14.4/bin/purba" test_a.py >out 2>&1; echo $((($(date +%s%N) - s) / 1000000)); done | sort -n | tr '\n' ' ')
    printf '%-10s %-5s median %5s ms (%s) %s\n' $lib $m "$(echo $all | cut -d' ' -f3)" "$all" "$(grep -m1 case out)"
  done
done; rm -r "$D"
```

</details>

<details><summary>Its output, <code>cost.txt</code></summary>

```text
load 2.89
ctypes     none  median   222 ms (221 221 222 225 293 ) 20 cases: 20 passed
ctypes     first median   112 ms (109 112 112 118 119 ) 20 cases: 20 passed
numpy      none  median  1828 ms (1471 1699 1828 2364 2394 ) 20 cases: 20 passed
numpy      first median   289 ms (255 284 289 303 340 ) 20 cases: 20 passed
hypothesis none  median   259 ms (231 243 259 285 654 ) 20 cases: 20 passed
hypothesis first median   217 ms (207 217 217 219 230 ) 20 cases: 20 passed
none       none  median   134 ms (129 130 134 136 142 ) 20 cases: 20 passed
none       first median   129 ms (119 128 129 131 133 ) 20 cases: 20 passed
```

</details>

<details><summary><code>reuse.sh</code></summary>

```bash
#!/usr/bin/env bash
# reuse.sh PYTHON: purba's process makes one callback first. The load makes one, and each of 4 tests makes 2,000 and calls each.
# `wrong` counts the callbacks that gave another value than their own.
set -u
K=${K:?} v=$1; D=$(mktemp -d); cd "$D" || exit 1; mkdir site
printf '[tool.purba]\n' >pyproject.toml; printf 'import ctypes\nKEEP = ctypes.CFUNCTYPE(None)(lambda: None)\n' >site/sitecustomize.py
{ printf 'import ctypes\nT = ctypes.CFUNCTYPE(ctypes.c_int)\nLOAD = T(lambda: 7)\n'
  for i in 1 2 3 4; do printf "def test_$i():\n    keep = [T(lambda n=n: n * $i) for n in range(2000)]\n    wrong = sum(f() != n * $i for n, f in enumerate(keep))\n    load = LOAD()\n    assert wrong == 0\n    assert load == 7\n"; done; } >test_a.py
PYTHONPATH=site timeout 40 "$K/lib-$v/bin/purba" test_a.py >out 2>&1; printf '%-8s %s\n' "$v" "$(grep -m1 case out)"; rm -r "$D"
```

</details>

<details><summary>Its output, <code>reuse.txt</code></summary>

```text
3.12.15  4 cases: 4 passed
3.13.13  4 cases: 4 passed
3.14.11  4 cases: 4 passed
3.14.4   4 cases: 4 passed
```

</details>

<details><summary><code>what.py</code></summary>

```python
"""What does each step leave open? One line per new descriptor: path, flags, offset, and the maps of that file."""
import os, sys
def fds():
    out = {}
    for n in os.listdir("/proc/self/fd"):
        try:
            p = os.readlink(f"/proc/self/fd/{n}")
            info = dict(l.split(":", 1) for l in open(f"/proc/self/fdinfo/{n}").read().splitlines() if ":" in l)
            out[int(n)] = (p, info["flags"].strip(), info["pos"].strip())
        except OSError:
            pass
    return out
def maps(p):
    return sorted({l.split()[1] for l in open("/proc/self/maps") if l.rstrip().endswith(p)})
def shared():
    return {l for l in open("/proc/self/maps") if l.split()[1][3] == "s"}
import random
seen, sh = fds(), shared()
def step(name, f):
    global seen, sh
    try: f()
    except ImportError as e: print(f"  {name}: {e}"); return
    now, s = fds(), shared()
    new = {n: v for n, v in now.items() if seen.get(n) != v}
    print(f"  {name}:", "; ".join(f"fd {n} {v[0]} flags {v[1]} pos {v[2]} maps {maps(v[0])}" for n, v in new.items()) or "nothing", "| shared:", len(s - sh))
    seen, sh = now, s
KEEP = []
def cb():
    import ctypes; KEEP.append(ctypes.CFUNCTYPE(ctypes.c_int)(lambda: 0)); KEEP[-1]()
def many():
    import ctypes
    KEEP.extend(ctypes.CFUNCTYPE(ctypes.c_int)(lambda: 0) for _ in range(5000))
def cffi_():
    import cffi; f = cffi.FFI(); KEEP.append((f, f.callback("int(void)", lambda: 1)))
print(sys.version.split()[0], sys.implementation._multiarch, os.path.realpath(sys.executable))
step("import ctypes", lambda: __import__("ctypes"))
step("first callback", cb)
step("5000 callbacks", many)
step("cffi callback", cffi_)
step("import numpy", lambda: __import__("numpy"))
```

</details>

<details><summary>Its output on seven builds, <code>what.txt</code></summary>

```text
3.12.14 x86_64-linux-gnu ~/.local/share/uv/python/cpython-3.12.14-linux-x86_64-gnu/bin/python3.12
  import ctypes: nothing | shared: 0
  first callback: fd 3 ~/.local/share/uv/python/cpython-3.12.14-linux-x86_64-gnu/bin/python3.12 flags 0100000 pos 0 maps ['r--p', 'r-xp', 'rw-p'] | shared: 0
  5000 callbacks: nothing | shared: 0
  cffi callback: No module named 'cffi'
  import numpy: No module named 'numpy'
3.12.15 x86_64-linux-gnu ~/.local/share/uv/python/cpython-3.12.15-linux-x86_64-gnu/bin/python3.12
  import ctypes: nothing | shared: 0
  first callback: fd 3 ~/.local/share/uv/python/cpython-3.12.15-linux-x86_64-gnu/bin/python3.12 flags 02100000 pos 0 maps ['r--p', 'r-xp', 'rw-p'] | shared: 0
  5000 callbacks: nothing | shared: 0
  cffi callback: No module named 'cffi'
  import numpy: No module named 'numpy'
3.13.13 x86_64-linux-gnu ~/.local/share/uv/python/cpython-3.13.13-linux-x86_64-gnu/bin/python3.13
  import ctypes: nothing | shared: 0
  first callback: fd 4 ~/.local/share/uv/python/cpython-3.13.13-linux-x86_64-gnu/bin/python3.13 flags 0100000 pos 0 maps ['r--p', 'r-xp', 'rw-p'] | shared: 0
  5000 callbacks: nothing | shared: 0
  cffi callback: No module named 'cffi'
  import numpy: No module named 'numpy'
3.14.4 x86_64-linux-gnu ~/.local/share/uv/python/cpython-3.14.4-linux-x86_64-gnu/bin/python3.14
  import ctypes: fd 4 ~/.local/share/uv/python/cpython-3.14.4-linux-x86_64-gnu/bin/python3.14 flags 0100000 pos 0 maps ['r--p', 'r-xp', 'rw-p'] | shared: 0
  first callback: nothing | shared: 0
  5000 callbacks: nothing | shared: 0
  cffi callback: No module named 'cffi'
  import numpy: No module named 'numpy'
3.14.10 x86_64-linux-gnu ~/.local/share/uv/python/cpython-3.14.10+freethreaded-linux-x86_64-gnu/bin/python3.14t
  import ctypes: fd 3 ~/.local/share/uv/python/cpython-3.14.10+freethreaded-linux-x86_64-gnu/bin/python3.14t flags 02100000 pos 0 maps ['r--p', 'r-xp', 'rw-p'] | shared: 0
  first callback: nothing | shared: 0
  5000 callbacks: nothing | shared: 0
  cffi callback: No module named 'cffi'
  import numpy: No module named 'numpy'
3.14.11 x86_64-linux-gnu /nix/store/m25558qh08q0f75xw8nkmffjhnrm55n6-python3-3.14.11/bin/python3.14
  import ctypes: nothing | shared: 0
  first callback: fd 3 /nix/store/ix4c85mg3dv6l7cxfd11zzhv27fr4bsw-libffi-3.8.3/lib/libffi.so.8.5.3 flags 02100000 pos 0 maps ['r--p', 'r-xp', 'rw-p'] | shared: 0
  5000 callbacks: nothing | shared: 0
  cffi callback: No module named 'cffi'
  import numpy: No module named 'numpy'
3.13.17 x86_64-linux-gnu /nix/store/kp6p38x6zb21n7gdlnp9nsm2aagq7sg2-python3-3.13.17/bin/python3.13
  import ctypes: nothing | shared: 0
  first callback: fd 3 /nix/store/mhdban9k5rif6n21v9wqnxpbh9kbq647-libffi-3.8.0/lib/libffi.so.8.5.0 flags 02100000 pos 0 maps ['r--p', 'r-xp', 'rw-p'] | shared: 0
  5000 callbacks: nothing | shared: 0
  cffi callback: No module named 'cffi'
  import numpy: No module named 'numpy'
```

</details>

<details><summary><code>imports.py</code></summary>

```python
"""Import one library with `random` first: which descriptors, shared mappings, threads does it leave? And is ctypes loaded?"""
import os, random, sys, threading
def fds():
    o = {}
    for n in os.listdir("/proc/self/fd"):
        try: o[n] = os.readlink(f"/proc/self/fd/{n}")
        except OSError: pass
    return o
def shared(): return {l.split()[0] for l in open("/proc/self/maps") if l.split()[1][3] == "s"}
name = sys.argv[1]
if "FIRST" in os.environ:
    import ctypes; _k = ctypes.CFUNCTYPE(None)(lambda: None)
b, s, t = fds(), shared(), threading.active_count()
try: __import__(name)
except BaseException as e: print(f"{name:14} RAISED {type(e).__name__}: {str(e)[:80]}"); os._exit(0)
new = [v for k, v in fds().items() if b.get(k) != v and "/proc/" not in v]
def kind(p):
    if p == os.path.realpath(sys.executable): return "LIBFFI(python)"
    return p.split("site-packages/")[-1]
print(f"{name:14} ctypes {'yes' if 'ctypes' in sys.modules else 'no ':3} left {[kind(p) for p in new] or '-'} shared {len(shared() - s)} threads {threading.active_count() - t}", flush=True)
os._exit(0)
```

</details>

<details><summary>Its output for 49 imports on two CPythons, <code>imports.txt</code></summary>

```text
3.13.13 aiohttp        ctypes no  left - shared 0 threads 0
3.13.13 attrs          ctypes no  left - shared 0 threads 0
3.13.13 bcrypt         ctypes no  left - shared 0 threads 0
3.13.13 _cffi_backend  ctypes no  left - shared 0 threads 0
3.13.13 cffi           ctypes no  left - shared 0 threads 0
3.13.13 click          ctypes no  left - shared 0 threads 0
3.13.13 colorama       ctypes yes left - shared 0 threads 0
3.13.13 cryptography   ctypes no  left - shared 0 threads 0
3.13.13 cryptography.hazmat.primitives.ciphers ctypes no  left - shared 0 threads 0
3.13.13 django         ctypes no  left - shared 0 threads 0
3.13.13 duckdb         ctypes yes left - shared 0 threads 0
3.13.13 flask          ctypes no  left - shared 0 threads 0
3.13.13 gevent         ctypes no  left - shared 0 threads 0
3.13.13 google.protobuf ctypes no  left - shared 0 threads 0
3.13.13 grpc           ctypes no  left - shared 0 threads 0
3.13.13 h5py           ctypes yes left - shared 0 threads 0
3.13.13 hypothesis     ctypes yes left - shared 0 threads 0
3.13.13 jinja2         ctypes no  left - shared 0 threads 0
3.13.13 lxml.etree     ctypes no  left - shared 0 threads 0
3.13.13 matplotlib     ctypes yes left - shared 0 threads 0
3.13.13 matplotlib.pyplot ctypes yes left - shared 0 threads 0
3.13.13 multiprocessing.sharedctypes ctypes yes left - shared 0 threads 0
3.13.13 nacl           ctypes no  left - shared 0 threads 0
3.13.13 networkx       ctypes no  left - shared 0 threads 0
3.13.13 numba          ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.13.13 numpy          ctypes yes left - shared 0 threads 0
3.13.13 pandas         ctypes yes left - shared 0 threads 0
3.13.13 PIL            ctypes no  left - shared 0 threads 0
3.13.13 polars         ctypes yes left - shared 0 threads 0
3.13.13 psutil         ctypes no  left - shared 0 threads 0
3.13.13 pyarrow        ctypes yes left - shared 0 threads 0
3.13.13 pydantic       ctypes no  left - shared 0 threads 0
3.13.13 pygit2         ctypes no  left - shared 0 threads 0
3.13.13 pyglet         ctypes no  left - shared 0 threads 0
3.13.13 requests       ctypes no  left - shared 0 threads 0
3.13.13 rich           ctypes no  left - shared 0 threads 0
3.13.13 scipy          ctypes yes left - shared 0 threads 0
3.13.13 scipy.integrate ctypes yes left - shared 0 threads 0
3.13.13 scipy.optimize ctypes yes left - shared 0 threads 0
3.13.13 sklearn        ctypes yes left - shared 0 threads 0
3.13.13 soundfile      ctypes yes left - shared 0 threads 0
3.13.13 sqlalchemy     ctypes no  left - shared 0 threads 0
3.13.13 sympy          ctypes yes left - shared 0 threads 0
3.13.13 tqdm           ctypes no  left - shared 0 threads 0
3.13.13 trio           ctypes yes left - shared 0 threads 0
3.13.13 twisted.internet.reactor ctypes yes left ['anon_inode:[eventpoll]', 'pipe:[115183836]', 'pipe:[115183836]'] shared 0 threads 0
3.13.13 uuid           ctypes no  left - shared 0 threads 0
3.13.13 uvloop         ctypes no  left - shared 0 threads 0
3.13.13 zmq            ctypes no  left - shared 0 threads 0
3.14.4 aiohttp        ctypes no  left - shared 0 threads 0
3.14.4 attrs          ctypes no  left - shared 0 threads 0
3.14.4 bcrypt         ctypes no  left - shared 0 threads 0
3.14.4 _cffi_backend  ctypes no  left - shared 0 threads 0
3.14.4 cffi           ctypes no  left - shared 0 threads 0
3.14.4 click          ctypes no  left - shared 0 threads 0
3.14.4 colorama       ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.14.4 cryptography   ctypes no  left - shared 0 threads 0
3.14.4 cryptography.hazmat.primitives.ciphers ctypes no  left - shared 0 threads 0
3.14.4 django         ctypes no  left - shared 0 threads 0
3.14.4 duckdb         ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.14.4 flask          ctypes no  left - shared 0 threads 0
3.14.4 gevent         ctypes no  left - shared 0 threads 0
3.14.4 google.protobuf ctypes no  left - shared 0 threads 0
3.14.4 grpc           ctypes no  left - shared 0 threads 0
3.14.4 h5py           ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.14.4 hypothesis     ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.14.4 jinja2         ctypes no  left - shared 0 threads 0
3.14.4 lxml.etree     ctypes no  left - shared 0 threads 0
3.14.4 matplotlib     ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.14.4 matplotlib.pyplot ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.14.4 multiprocessing.sharedctypes ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.14.4 nacl           ctypes no  left - shared 0 threads 0
3.14.4 networkx       ctypes no  left - shared 0 threads 0
3.14.4 numba          ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.14.4 numpy          ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.14.4 pandas         ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.14.4 PIL            ctypes no  left - shared 0 threads 0
3.14.4 polars         ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.14.4 psutil         ctypes no  left - shared 0 threads 0
3.14.4 pyarrow        ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.14.4 pydantic       ctypes no  left - shared 0 threads 0
3.14.4 pygit2         ctypes no  left - shared 0 threads 0
3.14.4 pyglet         ctypes no  left - shared 0 threads 0
3.14.4 requests       ctypes no  left - shared 0 threads 0
3.14.4 rich           ctypes no  left - shared 0 threads 0
3.14.4 scipy          ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.14.4 scipy.integrate ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.14.4 scipy.optimize ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.14.4 sklearn        ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.14.4 soundfile      ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.14.4 sqlalchemy     ctypes no  left - shared 0 threads 0
3.14.4 sympy          ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.14.4 tqdm           ctypes no  left - shared 0 threads 0
3.14.4 trio           ctypes yes left ['LIBFFI(python)'] shared 0 threads 0
3.14.4 twisted.internet.reactor ctypes yes left ['LIBFFI(python)', 'anon_inode:[eventpoll]', 'pipe:[115140052]', 'pipe:[115140052]'] shared 0 threads 0
3.14.4 uuid           ctypes no  left - shared 0 threads 0
3.14.4 uvloop         ctypes no  left - shared 0 threads 0
3.14.4 zmq            ctypes no  left - shared 0 threads 0
```

</details>

<details><summary><code>cost.py</code>, and the median of 15 runs</summary>

```python
import sys, time
import random
t = time.perf_counter(); import ctypes; u = time.perf_counter(); k = ctypes.CFUNCTYPE(None)(lambda: None); w = time.perf_counter()
print(f"{(u-t)*1e3:.2f} {(w-u)*1e3:.2f}")
# import ctypes, first callback, in ms: 1.89 0.07 on 3.13.13, and 1.82 0.02 on 3.14.4
```

</details>

Assisted-by: Claude:claude-opus-5-6
