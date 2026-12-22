## Spec correction

Agreed by the person who decides, on 2026-11-30, in a terminal session. No location on GitHub holds the agreement, so this claim is unmeasured.

### A path that holds `::`

[The spec](https://github.com/kalonji-tools/purba/issues/1308#issuecomment-7272730455) refused a path that holds a character that no id can hold. It missed a file name that holds `::`, each of whose characters an id can hold. An id splits at its first `::`, [selection query.rs L417-L420](https://github.com/kalonji-tools/purba/blob/a76e5924/crates/selection/src/query.rs#L417-L420), so the id of a test in such a file names nothing. *(See [correction 2](https://github.com/kalonji-tools/purba/issues/1308#issuecomment-7273590496): the statement runs to L421.)* [The test critique](https://github.com/kalonji-tools/purba/pull/1320#issuecomment-7273112747), finding 6, found it.

On a wheel of [`95f51b82`](https://github.com/kalonji-tools/purba/commit/95f51b82), the code of `a76e5924` and the tests alone, CPython 3.12.14 on linux, in a project of git with `[tool.purba]` and a failing `test_x` in `test_a::b.py` and in `test_ok.py`:

```text
$ purba
test_a::b.py::test_x failed
    assert 1 == 2
      expected  2
      reading   1
test_ok.py::test_x failed
    assert 1 == 2
      expected  2
      reading   1
2 cases: 2 failed
rerun 2 failed: purba @.purba/failed.q
exit 1
$ cat .purba/failed.q
test_a::b.py::test_x | test_ok.py::test_x
$ purba @.purba/failed.q
purba: invocation error: test_a::b.py::test_x names no test; the nearest is test_ok.py
exit 3
```

The change now reads:

- **Stage one refuses a path that holds a character that no id can hold, or `::`.** The line names `"::"` where it names a character: `test_a::b.py project error: [unnamed-path] the path holds "::", which an id cannot hold; rename the file`. A name with one `:` stays a test file.

The raters scored the words of a character, and not of `::`. *(See [correction 2](https://github.com/kalonji-tools/purba/issues/1308#issuecomment-7273590496): the lines of the report.)* That the form is the one they scored is a judgement.

### The third disclosure

The spec's third disclosure said: "A term that could name only a test of a refused file is an invocation error, and the line does not print." That holds for `name(…)`, and is false for an id of a folder. Such an id names a folder that stage one entered, so the check of the terms passes. A wheel of the code of the pull request, before its push, showed both. The probes of the pull request show them at the pushed head. *(See [correction 2](https://github.com/kalonji-tools/purba/issues/1308#issuecomment-7273590496): the probes, D3 and D3b.)*

The disclosure now reads:

- **A `name(…)` that could name only a test of a refused file is an invocation error, and the line does not print.** The check of the terms stops the run before the lines of the files: [command lib.rs L296](https://github.com/kalonji-tools/purba/blob/a76e5924/crates/command/src/lib.rs#L296). An id of a folder whose only test file is refused prints the line, counts `0 cases; 1 project error`, and exits 4. *(See [correction 2](https://github.com/kalonji-tools/purba/issues/1308#issuecomment-7273590496): the probes, D3 and D3b.)*

Assisted-by: Claude:claude-opus-5-5
