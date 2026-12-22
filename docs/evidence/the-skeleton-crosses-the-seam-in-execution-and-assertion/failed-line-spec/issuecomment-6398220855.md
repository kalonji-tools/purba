## Spec

A test fails only when the last assert that ran did not hold and the test raised `AssertionError`. An `AssertionError` that no assert raised gives an error in place of an outcome, as it does today when no assert ran. I read each item against `main` at `8ac69c9`, and ran the change and its tests on a copy of that tree.

| test | today | after |
|---|---|---|
| an assert holds, then a helper raises `AssertionError` | `failed: assert 1 == 1` | `error: AssertionError: from a helper, not an assert` |
| an assert holds, then `unittest`'s `assertEqual` fails | `failed: assert x == 1` | `error: AssertionError: 1 != 2` |
| `AssertionError` before any assert ran | `error` | unchanged |
| an assert does not hold | `failed: assert 1 == 2` | unchanged |

### What the test becomes

The issue left this open. I weighed both answers, and the person chose.

- **An error, with the error's text.** Chosen. A failed line then always quotes an assert that did not hold. [A tester runs purba on one module](https://github.com/kalonji-tools/purba/blob/8ac69c9/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md) rejects on line 25 that a test that gave an error prints as failed, because the tester cannot tell a defect that an assert found from an error that stopped the test.
- **A failure, with the error's text.** Rejected. A failed line then names no assert, and purba counts a check that it never saw. pytest 9.1.1 does this. On the module below it prints `FAILED` for all three tests.

### The change

**`crates/assertion/src/lib.rs`**: `_purba_ran` tests the value once, records the index beside whether the value held, and gives back that `bool`. The assert then tests a `bool`, so `__bool__` still runs once.

```rust
fn __call__(&self, index: usize, value: &Bound<'_, PyAny>) -> PyResult<bool> {
    // the IndexError check is unchanged
    let held = value.is_truthy()?;
    *self.last.lock().unwrap_or_else(PoisonError::into_inner) = Some((index, held));
    Ok(held)
}
```

`watch` gives the source text of the last assert that ran beside whether it held: `Option<(&str, bool)>`.

**`crates/execution/src/lib.rs`**: the failed arm takes only an assert that did not hold.

```rust
(Err(err), Some((assert, false))) if err.is_instance_of::<PyAssertionError>(self.py) => {
    Kind::Failed { assert: assert.to_owned() }
}
```

The doc comments of `Kind::Failed` and `Worker::run` say the same.

### The tests

| test | crate | today |
|---|---|---|
| an `AssertionError` after an assert that held is an error | execution | fails: `Outcome { kind: Failed { assert: "assert 1 == 1" } }` |
| an `AssertionError` before any assert is an error | execution | passes. No test covered this branch |
| an assert tests its value once | assertion | passes. It fails with `left: 2` on the mutant where the mark tests the value and gives the value back |
| the mark gives back whether its value held (replaces the mark gives its value back) | assertion | does not compile: `watch` gives `Option<&str>` |
| the three tests that read `watch` | assertion | do not compile, for the same reason |

The first push holds the two execution tests and the once test, and its run fails on the helper test alone. The assertion tests that read the new type of `watch` go with the change, because they cannot compile before it.

Measured on the copy: `cargo test --all-targets` passes, `cargo clippy --all-targets` passes, and `bats tests` on the built wheel passes. The mutant that drops `false` from the failed arm fails the helper test alone.

### The record

[The skeleton crosses the seam in execution and assertion](https://github.com/kalonji-tools/purba/blob/8ac69c9/docs/decisions/the-skeleton-crosses-the-seam-in-execution-and-assertion.md) holds the false line. I draft its Decision Outcome. The person owns it.

- Line 30, assertion's row: what crosses becomes "the module that assertion's load makes from the rewritten source, the index of the last assert that ran, and whether it held".
- Line 36: "The call records the index of the assert that ran" becomes "The call tests the value once, records the index of the assert and whether it held, and gives back that `bool`."
- Line 37 becomes: "**A test fails only when the last assert that ran did not hold, and the test raised `AssertionError`.** The failed line quotes the source text of that assert. Assertion's rewrite copies that text from the module that command lends it. An `AssertionError` that no assert raised gives an error in place of an outcome."
- Considered Options adds: "**An `AssertionError` that no assert raised fails, with the error's text.** Rejected. A failed line then names no assert, and purba counts a check that it never saw."
- Downside adds: "**A check that raises `AssertionError` with no assert gives an error, where pytest reports a failure.** `unittest`'s `assertEqual` is one. A run of only such a test exits 4."
- Downside adds: "**A test that catches the `AssertionError` of an assert that did not hold, and then raises `AssertionError` with no assert, fails on the caught assert.** The mark records the last assert that ran, and not the error that it raised."
- Confirmation, lines 52 and 54, add that the loaded module gives whether the last assert held, that an assert tests its value once, and that `AssertionError` gives an error when no assert ran or the last one held.

### Files

| file | change |
|---|---|
| `crates/assertion/src/lib.rs` | `_purba_ran` records and gives back whether the value held. `watch` gives it |
| `crates/execution/src/lib.rs` | the failed arm, and two doc comments |
| `crates/assertion/tests/load.rs` | one new test, one renamed and rewritten, three that read the new type |
| `crates/execution/tests/run.rs` | two new tests |
| `docs/decisions/the-skeleton-crosses-the-seam-in-execution-and-assertion.md` | the lines above |

### What checks it

`mise run test` runs the tests above. At the post pass I run this module on the wheel built from the branch, and quote its output. On the copy it printed:

```python
def test_non_assert_error():
    assert 1 == 1
    raise AssertionError("from a helper, not an assert")

def test_unittest_style():
    import unittest
    x = 1
    assert x == 1
    unittest.TestCase().assertEqual(x, 2)

def test_false_assert():
    assert 1 == 1
    assert 1 == 2
```

```
$ purba test_attr.py; echo "exit=$?"
test_attr.py::test_non_assert_error error: AssertionError: from a helper, not an assert
test_attr.py::test_unittest_style error: AssertionError: 1 != 2
test_attr.py::test_false_assert failed: assert 1 == 2
3 tests: 0 passed, 1 failed, 0 unknown, 2 errors
exit=1
```

### Out of scope

- Which exit code an error gives. [How does purba's exit code name the phase and the kind of what went wrong?](https://github.com/kalonji-tools/purba/issues/609) asks it.

### Decided in this thread

- An error, in place of a failure: the person chose it in the session.

Assisted-by: Claude:claude-opus-5-5
