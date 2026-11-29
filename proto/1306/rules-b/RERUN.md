# How purba runs the failures again

A run in which a case fails, raises, or is blocked by a project error writes the ids of those cases to `.purba/failed.q` under the root, as one query:

```text
tests/test_a.py::test_fails | tests/test_a.py::test_raises
```

It also writes `.purba/.gitignore`, which holds `*`, so git ignores the folder. The line below the count names the file:

```text
tests/test_a.py::test_add passed
tests/test_a.py::test_fails failed
    assert 1 + 1 == 3
      expected  3
      reading   2
tests/test_a.py::test_raises raised: KeyError: 'key'
3 cases: 1 passed, 1 failed, 1 raised
rerun 1 failed, 1 raised: purba @.purba/failed.q
```

`purba @<file>` runs the query that the file holds. The path starts at the root, so the line names `@.purba/failed.q` from each folder. `@<file>` is a term of a query, so it combines with other terms: `purba 'tests & @.purba/failed.q'`.

Each run writes the file again from its own failures. A run with no failure removes the file, and prints no such line. A project error of a whole file, such as a test file that does not run, names no case, so the file does not hold it. That also holds for a run of one test that passes: the failures of the earlier run are gone, and you run them again by their ids.

A file that `@` names and that does not exist is refused, and purba exits 3:

```text
purba: invocation error: cannot read .purba/missing.q: No such file or directory (os error 2)
```

A run that cannot write `.purba/failed.q` stops before the count, and purba exits 3:

```text
purba: invocation error: cannot write .purba/failed.q: Permission denied (os error 13)
```
