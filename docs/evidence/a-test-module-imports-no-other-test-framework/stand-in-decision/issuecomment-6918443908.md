## Resolved

**A stand-in enters a test as an argument, or as a patch that a suppression names. purba refuses a patch as `patched-name`, and a `Mock` with no spec as `mock-without-spec`. A tester departs from either with a suppression and a reason, and patches with the standard library's `unittest.mock`.**
A `with` stays a setup, and its body is part of the act. purba finds a patch in the test's syntax, and the report shows each suppressed one as a warning on every run.

```text
 def test_borrow():                                   # purba: suppress[patched-name] the library has no seam yet
     with mock.patch.object(lending, "Library", Stub):    def test_borrow():
         got = lending.borrow("Dune")                         with mock.patch.object(lending, "Library", Stub):
     assert got == "stub"                                         got = lending.borrow("Dune")
                                                              assert got == "stub"

 project error [patched-name]                         warning [patched-name] lending.Library: the library has no seam yet
   line 2 patches lending.Library                     passed
```

The two screens are predicted: the tasks below choose the words of each line.

### Decide

1. **A patch in a test's body is refused as `patched-name`, and its line names the target.** A patch is a call of `unittest.mock`'s `patch`, `patch.object`, `patch.dict` or `patch.multiple`; a call of `setattr`, `delattr`, `setitem`, `delitem`, `setenv` or `delenv` on the value of `pytest.MonkeyPatch.context()`; or an assignment, a `del` or a `setattr()` of a name or an item of a module that the test module imports. purba resolves each name through the module's imports, so the check gives no false positive.
2. **A mock with no spec is refused as `mock-without-spec`.** It is a `Mock`, `MagicMock`, `NonCallableMock`, `NonCallableMagicMock` or `AsyncMock` with no `spec` or `spec_set`, or a patch that gives no value, no `spec`, no `spec_set` and no `autospec`. A patch that gives no value is refused twice, once by each name.
3. **Both checks are in the practice tier of [What is the syntax of a departure, and what is the name of each strict check?](https://github.com/kalonji-tools/purba/issues/1014#issuecomment-6910701712).** A suppression turns each into a warning, and the test runs. A suppression ends when its breach ends: [the record](https://github.com/kalonji-tools/purba/blob/449b757/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L37-L39) fails a run on a suppression that suppresses nothing, so purba has no level for a temporary suppression.
4. **A patch of a name that the act calls is a `patched-name` like any other.** It checks nothing when its stand-in answers for the act, and its suppression shows that reason. A check of its own would refuse a stand-in that calls the real function.
5. **purba has no patch of its own, and a test needs no second framework to patch.** `unittest.mock` gives each thing that pytest's `MonkeyPatch` gives:

   | `MonkeyPatch` | the standard library |
   |---|---|
   | `setattr(mod, "X", Stub)` | `mock.patch.object(mod, "X", Stub)` |
   | `setenv("E", "vi")` | `mock.patch.dict(os.environ, {"E": "vi"})` |
   | `delenv("E")` | `del os.environ["E"]` inside `mock.patch.dict(os.environ)` |
   | `delattr(mod, "X")` | `del mod.X` inside `mock.patch.object(mod, "X")` |
   | `chdir("/")` | `contextlib.chdir("/")` |
   | `syspath_prepend(p)` | `mock.patch.object(sys, "path", [p, *sys.path])` |

6. **A `with` keeps the shape of [How does a test set up something that ends before its checks?](https://github.com/kalonji-tools/purba/issues/979#issuecomment-6881929565) under a patch.** Its entry is a setup and its body is part of the act. An expectation in the body reads under the patch, and one after the body reads after the undo. A test's patch never reaches another test, because each test runs in a process of its own.
7. **A stand-in that matches the type of the input that it replaces waits for `case()` and `use`.** `main` has no input, so no check of an input's type can run there.

### Considered

| question | weighed | chosen | from |
|---|---|---|---|
| whether a test may patch | a patch passes as a setup; a patch that gives a written value passes, and a mock that a patch makes is refused | every patch is refused, and a suppression shows it | `main` at 449b757 passes each `with` of a patch; the person asked to weigh the written value beside the others |
| a `Mock` with no spec | it passes | it is refused | `main` at 449b757; the issue's PY4 |
| how a tester patches | pytest's `MonkeyPatch.context()`; a patch of purba's own | `unittest.mock` | the person: "should purba has it's own MonkeyPatch exposed on it's API?", and "depending on a different test framework to import only one function is a big NO" |
| the tier of both checks | a fourth tier beside the three that the syntax of a departure names | the practice tier | the person: "I thought this was non of the three" |

A patch that passes lets a test check its own stand-in and show passed.
A written value lets Python check the stand-in, and it still hides a test that replaces the very function it calls; a suppression names that departure.
The standard library covers the six methods of `MonkeyPatch`, so a patch of purba's own would copy `unittest.mock`.
A suppressed patch keeps the outcome honest, since each expectation still reads a real value, which is the test of the practice tier.

### Measured

[A prototype](https://github.com/kalonji-tools/purba/tree/8b0af480c75100ac141a7abe7862042d5d092fcc/prototypes/1020-patch) ran 20 probe modules under the wheel of `main` at 449b757, on CPython 3.12.14 with pytest 9.2.0. [`runs/probes.txt`](https://github.com/kalonji-tools/purba/blob/8b0af480c75100ac141a7abe7862042d5d092fcc/prototypes/1020-patch/runs/probes.txt) holds each output.

| probe | on `main` |
|---|---|
| `with mock.patch.object(lending, "Library")`, then an expectation on the product | passed, exit 0 |
| `lending.Library = Stub` | passed, exit 0 |
| a patch of `lending.borrow`, which the act calls | passed, exit 0 |
| `@mock.patch.object(…)` | project error: the decorator is not purba's, exit 4 |
| a `monkeypatch` parameter | project error: no default, exit 4 |
| only `mock.assert_called_once_with(…)` after the act | project error: no expectation stated, exit 4 |
| the mock that `mock.patch.object(lending, "Library")` makes, read through a misspelled attribute, `fake.return_value.lendd.called == False` | passed, exit 0 |
| `mock.patch.object` and `MonkeyPatch.setattr` of a target that does not exist | failed at the `with`'s entry, exit 1; raised, exit 4 |
| `MonkeyPatch.setattr` with no value; a `Stub` with no `lend` | raised, exit 4; raised, exit 4 |
| an expectation in a `with` of a patch, then one after it; and a control that expects the patch after the undo | passed; the control failed, exit 1 |
| one test sets `lending.Library = None`, the next calls `lending.borrow` | both passed |
| the standard library's form of each `MonkeyPatch` method, with two controls | 6 passed; the controls failed and raised |

[`patches.py`](https://github.com/kalonji-tools/purba/blob/8b0af480c75100ac141a7abe7862042d5d092fcc/prototypes/1020-patch/patches.py) read the 4,458 test functions of the 9 pinned suites with `ast` ([counts](https://github.com/kalonji-tools/purba/blob/8b0af480c75100ac141a7abe7862042d5d092fcc/prototypes/1020-patch/runs/patches.txt)). A `monkeypatch` parameter is in 131, a `with freeze_time` in 54, a `with` of `unittest.mock`'s patch in 19, an assignment to an imported name in 8, and a `setattr()` of one in 2.
Of the 16 lines that open a `with …patch(` ([grep](https://github.com/kalonji-tools/purba/blob/8b0af480c75100ac141a7abe7862042d5d092fcc/prototypes/1020-patch/runs/greps.txt)), 10 give no value, so the mock they make has no spec, and 6 give one. Of 45 lines of a test file that call `Mock`, `MagicMock`, `NonCallableMock` or `AsyncMock`, 1 gives `spec=` on the same line.

### What it leaves

- **A patch that a library makes is not seen,** such as freezegun's `freeze_time`, and neither is a patch or a mock in a module that the test imports.
- **Where a stage forks against the undo of its `with`.** The next stage may start under the patch. Stages wait for `case()` and `use`, and the map's Out of scope line for them now holds it.
- **The cap on suppressed verdicts** needs a flag and a configuration key, so it waits for a milestone. The map's Out of scope section holds it.
- **The issues this answer opens:** [Refuse a patch, and a Mock with no spec, as strict checks of the practice tier](https://github.com/kalonji-tools/purba/issues/1031) builds both checks, and [Fail the run on a suppression that suppresses nothing](https://github.com/kalonji-tools/purba/issues/1032) builds the end of a suppression. Each waits for [Name each refusal by its strict check, and suppress a check above a test or a module with a reason](https://github.com/kalonji-tools/purba/issues/1026). [May a test module import another test framework, such as pytest?](https://github.com/kalonji-tools/purba/issues/1030) asks the wider question.

Assisted-by: Claude:claude-opus-5-5
