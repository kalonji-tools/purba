## Task

**Refuse a patch, and a `Mock` with no spec, in a test's body, as two strict checks of the practice tier.**

[May a test patch a name inside its act, or does a stand-in enter only as an input?](https://github.com/kalonji-tools/purba/issues/1020) decides both checks.
[Name each refusal by its strict check, and suppress a check above a test or a module with a reason](https://github.com/kalonji-tools/purba/issues/1026) builds the names and the suppression, and this task adds two names to its practice tier.

Today the wheel of `main` at 88a2c9d passes a test that patches the function its act calls ([probe](https://github.com/kalonji-tools/purba/blob/8b0af480c75100ac141a7abe7862042d5d092fcc/prototypes/1020-patch/probes/test_08_cut_patched.py)):

```python
from unittest import mock

import lending


def test_patch_the_code_under_test():
    with mock.patch.object(lending, "borrow", return_value="lent Dune"):
        got = lending.borrow("Dune")
    assert got == "lent Dune"
```

```text
test_08_cut_patched.py::test_patch_the_code_under_test passed
1 case: 1 passed
```

After (predicted). [This screen is replaced](https://github.com/kalonji-tools/purba/issues/1031#issuecomment-6928761758): the patch gives no value, so it is refused twice.

```text
test_08_cut_patched.py::test_patch_the_code_under_test project error: [patched-name] line 7 patches lending.borrow, and a stand-in enters a test as an argument
1 case: 1 blocked; 1 project error
```

- **Selection refuses a patch in a test's body as `patched-name`, and the line names its target,** such as `lending.Library` or `os.environ["EDITOR"]`. Its words are `line 7 patches lending.borrow, and a stand-in enters a test as an argument`. A patch is each of these, with each name resolved through the module's imports:
  - a call of `unittest.mock`'s `patch`, `patch.object`, `patch.dict` or `patch.multiple`, in a `with` or not;
  - an assignment, a `del` or a `setattr()` of a name or an item of a module that the test module imports, such as `lending.Library = Stub` or `os.environ["EDITOR"] = "vi"`.
- **Selection refuses a mock with no spec as `mock-without-spec`.** A mock with no spec is a call of `Mock`, `MagicMock`, `NonCallableMock`, `NonCallableMagicMock` or `AsyncMock` with no `spec` or `spec_set`, or a patch that gives no value, no `spec`, no `spec_set` and no `autospec`. `create_autospec(X)` passes. Its words are `line 7 makes a mock with no spec, and a mock has the spec of what it stands for`.
- **A patch that gives no value is refused twice, once by each name,** on one line, as each refused test is today. A suppression of `patched-name` alone leaves the `mock-without-spec` refusal.
- **Both checks are in the practice tier.** A suppression turns each into a warning, and the test runs.
- **A patch of a name that the act calls is a `patched-name` like any other.** No check of its own refuses it.
- **A patch as a decorator stays `foreign-decorator`.**

The checks read syntax, so they give no false positive. They do not see:

- a patch that a library makes, such as freezegun's `freeze_time`;
- a patch or a mock in a module that the test imports;
- a patch or a mock in a function of the test module that the test calls, since selection reads only the test's body, as it does for a private name today. In the test files of the 9 pinned suites, 7 of 47 calls of a mock class sit in a function at the module's level that is not a test, and no patch does;
- a patch through pytest's `MonkeyPatch`. purba has no patch of its own, as [May a test patch a name inside its act, or does a stand-in enter only as an input?](https://github.com/kalonji-tools/purba/issues/1020#issuecomment-6918443908) decides, and it reads no API of another test framework. [Refuse a test module that imports pytest, as a strict check of the practice tier](https://github.com/kalonji-tools/purba/issues/1040) refuses the import itself.

Assisted-by: Claude:claude-opus-5-5


