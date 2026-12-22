## What happens

On `main` at `479c8f5d`, a file that a test module opens as it loads reaches each test of the module. Each test's process is a fork of the zygote, which holds the open file. A fork shares the offset of an open file with the process that forked it. So a test reads from where the test before it stopped.

```python
F = open("/tmp/claude-probe-open-file-894c2b/probe/data.txt")  # holds "a\nb\n"; opened at load


def test_first_reads_a():
    assert F.readline() == "a\n"


def test_second_reads_a():
    assert F.readline() == "a\n"
```

```text
test_module_file.py::test_first_reads_a passed
test_module_file.py::test_second_reads_a failed
    assert F.readline() == "a\n"
      expected  'a\n'
      reading   ''
2 cases: 1 passed, 1 failed
```

Alone, the second test passes. [The probe, 3](https://github.com/kalonji-tools/purba/issues/1601#issuecomment-7836877852) holds the script and its output, on the wheel of `479c8f5d`, CPython 3.12.14, Linux.

## Facts

- **Each test runs in a process of its own, and "no change that a test makes in memory reaches another test"** ([the record of a process for each test, L32](https://github.com/kalonji-tools/purba/blob/479c8f5d/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L32)). The offset of an open file is held by the kernel, and not in the memory of the process.
- **A Python thread alive after the load makes each test load the module in its own process** ([the same record, L38](https://github.com/kalonji-tools/purba/blob/479c8f5d/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L38)). No record names a file that the load leaves open.
- **"A file, a database or a socket is no copy, so each case reaches the same one"** ([the record of a stock's undo, L6](https://github.com/kalonji-tools/purba/blob/479c8f5d/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L6)). That record answers with a stock, an input of a case. A file that the module opens is no input.
- **[The spec of Does purba refuse an open file, socket, pipe or mmap that two checks read?](https://github.com/kalonji-tools/purba/issues/1601#issuecomment-7836883973) reads each later expectation by replay when a case holds a descriptor that it opened.** A replay is a fork of the zygote too, so that spec leaves a file that the load opened as it is, and names it in its Downside.

## Question

Does purba keep a file, socket or pipe that a module's load leaves open from reaching a second test, and how?

Assisted-by: Claude:claude-opus-5-5
