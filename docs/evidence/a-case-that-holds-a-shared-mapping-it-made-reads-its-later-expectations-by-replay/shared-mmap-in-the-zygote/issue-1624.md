## What happens

On `main` at `42b56789`, a shared `mmap` that a test module makes as it loads reaches each test of the module. Each test's process is a fork of the zygote, which holds the mapping. A fork keeps the mapping, and a write to it reaches each process that maps it. So a test reads what the test before it wrote.

```python
import mmap

M = mmap.mmap(-1, 1)
B = bytearray(1)


def test_a_writes():
    M[0] = 1
    B[0] = 1
    assert M[0] == 1


def test_b_reads_the_mmap():
    assert M[0] == 0


def test_c_reads_the_bytearray():
    assert B[0] == 0
```

```text
test_zygote.py::test_a_writes passed
test_zygote.py::test_b_reads_the_mmap failed
    assert M[0] == 0
      expected  0
      reading   1
test_zygote.py::test_c_reads_the_bytearray passed
3 cases: 2 passed, 1 failed
```

The `bytearray` of the same module stays the test's own. Each of three runs gives the same lines, on the wheel of `42b56789`, CPython 3.12.14, Linux.

<details><summary>The script and its output</summary>

`$V` is the venv of the wheel of `42b56789`.

```bash
echo "== C. the wheel of $(git -C /tmp/claude-1621-894c2b/clone rev-parse --short HEAD): a shared mmap that the zygote makes as it loads the module"
W=$(mktemp -d /tmp/claude-1621-894c2b/mutant/zygote-XXXX)
cd "$W" || exit 1
printf '%s\n' 'import mmap' '' 'M = mmap.mmap(-1, 1)' 'B = bytearray(1)' '' '' \
  'def test_a_writes():' '    M[0] = 1' '    B[0] = 1' '    assert M[0] == 1' '' '' \
  'def test_b_reads_the_mmap():' '    assert M[0] == 0' '' '' \
  'def test_c_reads_the_bytearray():' '    assert B[0] == 0' >test_zygote.py
printf '[tool.purba]\n' >pyproject.toml
cat test_zygote.py | sed 's/^/   | /'
echo "python: $("$V/bin/python" -c 'import sys; print(sys.version.split()[0], sys.abiflags or "-")')"
for i in 1 2 3; do
  echo "-- run $i"
  timeout 60 "$V/bin/purba" test_zygote.py
  echo "exit $?"
done
```

```text
== C. the wheel of 42b56789: a shared mmap that the zygote makes as it loads the module
   | import mmap
   | 
   | M = mmap.mmap(-1, 1)
   | B = bytearray(1)
   | 
   | 
   | def test_a_writes():
   |     M[0] = 1
   |     B[0] = 1
   |     assert M[0] == 1
   | 
   | 
   | def test_b_reads_the_mmap():
   |     assert M[0] == 0
   | 
   | 
   | def test_c_reads_the_bytearray():
   |     assert B[0] == 0
python: 3.12.14 -
-- run 1
test_zygote.py::test_a_writes passed
test_zygote.py::test_b_reads_the_mmap failed
    assert M[0] == 0
      expected  0
      reading   1
test_zygote.py::test_c_reads_the_bytearray passed
3 cases: 2 passed, 1 failed
rerun 1 failed: purba @.purba/failed.q
exit 1
-- run 2
test_zygote.py::test_a_writes passed
test_zygote.py::test_b_reads_the_mmap failed
    assert M[0] == 0
      expected  0
      reading   1
test_zygote.py::test_c_reads_the_bytearray passed
3 cases: 2 passed, 1 failed
rerun 1 failed: purba @.purba/failed.q
exit 1
-- run 3
test_zygote.py::test_a_writes passed
test_zygote.py::test_b_reads_the_mmap failed
    assert M[0] == 0
      expected  0
      reading   1
test_zygote.py::test_c_reads_the_bytearray passed
3 cases: 2 passed, 1 failed
rerun 1 failed: purba @.purba/failed.q
exit 1
```

</details>

## Facts

- **Each test runs in a process of its own, and "no change that a test makes in memory reaches another test"** ([the record of a process for each test, L32](https://github.com/kalonji-tools/purba/blob/42b56789/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L32)). A shared mapping is memory that the kernel gives to each process that maps it.
- **"Memory mappings created in the parent shall be retained in the child process"** ([POSIX `fork()`](https://pubs.opengroup.org/onlinepubs/9799919799/functions/fork.html)). **"The mapping type is retained across fork()"**, and **"If MAP_SHARED is specified, write references shall change the underlying object"** ([POSIX `mmap()`](https://pubs.opengroup.org/onlinepubs/9799919799/functions/mmap.html)).
- **[A file that a test module opens as it loads reaches each test of the module](https://github.com/kalonji-tools/purba/issues/1617) asks the same for a file, a socket or a pipe.** Its question does not name a mapping.
- **[A reading that writes an anonymous shared mmap fails a right test](https://github.com/kalonji-tools/purba/issues/1621) reads each later expectation by replay when a case holds a shared mapping that it made.** A replay is a fork of the zygote too, so [its pull request](https://github.com/kalonji-tools/purba/pull/1623) leaves a mapping that the load made as it is, and names it in its Downside.

## Question

Does purba keep a shared mapping that a module's load makes from reaching a second test, and how?

Assisted-by: Claude:claude-opus-5-5
