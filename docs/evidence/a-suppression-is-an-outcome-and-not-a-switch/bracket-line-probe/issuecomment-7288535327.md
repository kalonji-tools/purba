## Probe: purba prints the three brackets after `project error:`

The row that `f0a0ab22` adds to the fact and source table states a behaviour, and [a claim links what decides it L44](https://github.com/kalonji-tools/purba/blob/0f1a5876/docs/decisions/a-claim-links-what-decides-it.md?plain=1#L44) asks a probe for a behaviour. The [second post pass](https://github.com/kalonji-tools/purba/pull/1340#issuecomment-7288380260) named it.

On a clone of `f0a0ab22`, the plain wheel: `maturin build`, a fresh venv, `pip install` the wheel, then

```
bats --print-output-on-failure \
  -f 'no id can hold is a project error|name is near test is a project error|waits for any child takes the reader' \
  tests/failed_q.bats tests/name_near.bats tests/kinds.bats
```

The control, with no change:

```
1..3
ok 1 a path that no id can hold is a project error, and the rerun runs the other failure
ok 2 a function whose name is near test is a project error, and the test beside it runs
ok 3 a hook of the test that waits for any child takes the reader, and it is a project error
```

The mutant renames each bracket in the code: `[unnamed-path]` to `[unnamed-path-x]` in `crates/selection/src/stage_one.rs`, `[name-near]` to `[name-near-x]` in `crates/selection/src/near.rs`, and `[reaped]` to `[reaped-x]` in `crates/execution/src/zygote.rs` and `crates/assertion/src/load.rs`.

```
not ok 1 a path that no id can hold is a project error, and the rerun runs the other failure
# -tests/test_a b.py project error: [unnamed-path] the path holds " ", which an id cannot hold; rename the file
# +tests/test_a b.py project error: [unnamed-path-x] the path holds " ", which an id cannot hold; rename the file
not ok 2 a function whose name is near test is a project error, and the test beside it runs
# -tests/test_a.py::tset_sub project error: [name-near] tset_sub is not a test, and its name is near the prefix test
# +tests/test_a.py::tset_sub project error: [name-near-x] tset_sub is not a test, and its name is near the prefix test
not ok 3 a hook of the test that waits for any child takes the reader, and it is a project error
# -test_reap.py::test_reaps project error: [reaped] a wait in the test took the process that purba forked to read assert got == 2 alone; leave purba's children unwaited
# +test_reap.py::test_reaps project error: [reaped-x] a wait in the test took the process that purba forked to read assert got == 2 alone; leave purba's children unwaited
```

Each case fails on its bracket alone, so the three bats lines that the row links check the behaviour that it states. The mutant of `[reaped]` changes three sites, and the probe runs one case of the three that [`tests/kinds.bats`](https://github.com/kalonji-tools/purba/blob/f0a0ab22/tests/kinds.bats#L389) holds.

Assisted-by: Claude:claude-opus-5-5
