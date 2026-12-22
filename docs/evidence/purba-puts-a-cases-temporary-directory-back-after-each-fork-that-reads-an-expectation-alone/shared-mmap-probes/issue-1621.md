## What happens

On `main` at `42b56789`, an anonymous shared `mmap` that a reading writes fails a right test. At its first expectation, the test's process forks to read the second expectation alone. That fork writes the shared memory before the reading in order, so the reading in order gets 1 and 2, not 0 and 1.

```python
def taker(m):
    """Each call gives the byte at 0, and adds one to it: a reading that writes."""

    def take():
        n = m[0]
        m[0] = n + 1
        return n

    return take


def test_anonymous_shared_counter():
    take = taker(mmap.mmap(-1, 1))
    assert take() == 0
    assert take() == 1
```

```text
test_mmap.py::test_anonymous_shared_counter failed
    assert take() == 0
      expected  0
      reading   1
    assert take() == 1
      expected  1
      reading   2
```

The same test with a `bytearray`, or with an `mmap` of a file, gets `[readings-differ]`, as a reading that depends on the one before it should. Each of five runs gives the same lines.

<details><summary>the probe: <code>test_mmap.py</code>, <code>run.sh</code> and its output, on the wheel of <code>42b56789</code>, CPython 3.12.14, Linux</summary>

```python
import mmap

DATA = "/tmp/claude-probe-open-file-894c2b/probe/mmap/count.bin"  # holds one zero byte


def taker(m):
    """Each call gives the byte at 0, and adds one to it: a reading that writes."""

    def take():
        n = m[0]
        m[0] = n + 1
        return n

    return take


# M1: an anonymous mmap that two checks read one byte each; the position is the process's own
def test_anonymous_two_reads():
    m = mmap.mmap(-1, 2)
    m.write(b"ab")
    m.seek(0)
    assert m.read(1) == b"a"
    assert m.read(1) == b"b"


# M2: an anonymous shared mmap; each check's reading adds one to its byte
def test_anonymous_shared_counter():
    take = taker(mmap.mmap(-1, 1))
    assert take() == 0
    assert take() == 1


# M3: M2 with a bytearray, which a fork copies
def test_bytearray_counter():
    take = taker(bytearray(1))
    assert take() == 0
    assert take() == 1


# M4: M2 with an mmap of a file; the mmap holds a descriptor of its own
def test_file_shared_counter():
    with open(DATA, "r+b") as f:
        m = mmap.mmap(f.fileno(), 1)
    take = taker(m)
    assert take() == 0
    assert take() == 1
```

```bash
#!/usr/bin/env bash
# Runs the mmap probe on the wheel of this clone (main 42b56789), five times.
set -u
D=/tmp/claude-probe-open-file-894c2b
V="$D/venv-42b56789"
cd "$D/probe/mmap"
printf '[tool.purba]\n' > pyproject.toml
if [ ! -x "$V/bin/purba" ]; then
  mise exec -C "$D" -- python -m venv "$V"
  "$V/bin/pip" install -q "$D"/target/wheels/purba-0.0.0-cp312-abi3-manylinux_2_34_x86_64.whl
fi
echo "== git: $(git -C "$D" rev-parse --short HEAD)  python: $("$V/bin/python" -c 'import sys; print(sys.version.split()[0], sys.abiflags or "-")')"
for i in 1 2 3 4 5; do
  printf '\0' > count.bin
  echo "== run $i: purba test_mmap.py"
  timeout 60 "$V/bin/purba" test_mmap.py; echo "exit $?"
done
```

```text
== git: 42b56789  python: 3.12.14 -
== run 1: purba test_mmap.py
test_mmap.py::test_anonymous_two_reads project error: [readings-differ] assert m.read(1) == b"b" holds after the expectations before it, and not when read alone
test_mmap.py::test_anonymous_shared_counter failed
    assert take() == 0
      expected  0
      reading   1
    assert take() == 1
      expected  1
      reading   2
test_mmap.py::test_bytearray_counter project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_mmap.py::test_file_shared_counter project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
4 cases: 1 failed, 3 blocked; 3 project errors
rerun 1 failed, 3 blocked: purba @.purba/failed.q
exit 1
== run 2: purba test_mmap.py
test_mmap.py::test_anonymous_two_reads project error: [readings-differ] assert m.read(1) == b"b" holds after the expectations before it, and not when read alone
test_mmap.py::test_anonymous_shared_counter failed
    assert take() == 0
      expected  0
      reading   1
    assert take() == 1
      expected  1
      reading   2
test_mmap.py::test_bytearray_counter project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_mmap.py::test_file_shared_counter project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
4 cases: 1 failed, 3 blocked; 3 project errors
rerun 1 failed, 3 blocked: purba @.purba/failed.q
exit 1
== run 3: purba test_mmap.py
test_mmap.py::test_anonymous_two_reads project error: [readings-differ] assert m.read(1) == b"b" holds after the expectations before it, and not when read alone
test_mmap.py::test_anonymous_shared_counter failed
    assert take() == 0
      expected  0
      reading   1
    assert take() == 1
      expected  1
      reading   2
test_mmap.py::test_bytearray_counter project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_mmap.py::test_file_shared_counter project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
4 cases: 1 failed, 3 blocked; 3 project errors
rerun 1 failed, 3 blocked: purba @.purba/failed.q
exit 1
== run 4: purba test_mmap.py
test_mmap.py::test_anonymous_two_reads project error: [readings-differ] assert m.read(1) == b"b" holds after the expectations before it, and not when read alone
test_mmap.py::test_anonymous_shared_counter failed
    assert take() == 0
      expected  0
      reading   1
    assert take() == 1
      expected  1
      reading   2
test_mmap.py::test_bytearray_counter project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_mmap.py::test_file_shared_counter project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
4 cases: 1 failed, 3 blocked; 3 project errors
rerun 1 failed, 3 blocked: purba @.purba/failed.q
exit 1
== run 5: purba test_mmap.py
test_mmap.py::test_anonymous_two_reads project error: [readings-differ] assert m.read(1) == b"b" holds after the expectations before it, and not when read alone
test_mmap.py::test_anonymous_shared_counter failed
    assert take() == 0
      expected  0
      reading   1
    assert take() == 1
      expected  1
      reading   2
test_mmap.py::test_bytearray_counter project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
test_mmap.py::test_file_shared_counter project error: [readings-differ] assert take() == 1 holds after the expectations before it, and not when read alone
4 cases: 1 failed, 3 blocked; 3 project errors
rerun 1 failed, 3 blocked: purba @.purba/failed.q
exit 1
```

</details>

## Facts

- **"A case that holds, at its first expectation, a file descriptor that it did not hold as it started reads each later expectation by replay"** ([the record of a case that holds a descriptor it opened, L36](https://github.com/kalonji-tools/purba/blob/42b56789/docs/decisions/a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay.md?plain=1#L36)). Execution sees what a case holds only through its list of descriptors ([L42](https://github.com/kalonji-tools/purba/blob/42b56789/docs/decisions/a-case-that-holds-a-file-descriptor-it-opened-reads-its-later-expectations-by-replay.md?plain=1#L42)).
- **`mmap.mmap(-1, n)` holds no descriptor** ([CPython `mmapmodule.c` L1318-L1319 at `v3.12.14`](https://github.com/python/cpython/blob/v3.12.14/Modules/mmapmodule.c#L1318-L1319)), and its flags are `MAP_SHARED` unless the caller names others ([L1212](https://github.com/python/cpython/blob/v3.12.14/Modules/mmapmodule.c#L1212)). So a fork shares its memory, and execution's list does not show it.
- **An `mmap` of a file holds a copy of the file's descriptor** ([L1344](https://github.com/python/cpython/blob/v3.12.14/Modules/mmapmodule.c#L1344)), so execution replays its case. That is test M4 above.
- **A reading that only reads an anonymous `mmap` moves a position that is the process's own.** Test M1 above gets `[readings-differ]`, as a `StringIO` does. Only a reading that writes the shared memory fails a right test.

## Question

Does purba keep a reading that writes an anonymous shared `mmap` from reaching the reading in order, and how?

Assisted-by: Claude:claude-opus-5-5
