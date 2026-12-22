## Resolved

**A test module that imports pytest is refused as `foreign-framework`, a strict check of the practice tier. The refusal reaches every test of the module, and a suppression with a reason lets them run.**
Only pytest counts as another test framework. `unittest` and `unittest.mock` stay allowed.

```text
 import pytest                                  # purba: suppress-module[foreign-framework] the suite still runs under pytest
                                                import pytest
 import shop
                                                import shop

 def test_price():
     got = shop.price(3)                        def test_price():
     assert got == 6                                got = shop.price(3)
                                                    assert got == 6

 test_price project error: [foreign-framework]  test_price passed
   line 1 imports pytest, a test framework          ⚠ suppressed [foreign-framework] line 1 imports pytest,
   that is not purba                                  a test framework that is not purba
 1 case: 1 blocked; 1 project error                   reason: the suite still runs under pytest
 exit 4                                         1 case: 1 passed; 1 suppressed
                                                exit 0
```

The two screens are predicted, and the line of each is cut to fit here: the task below builds the words.
On `main` at 88a2c9d, the left module passes with exit 0.

### Decide

1. **A test module that imports pytest is refused as `foreign-framework`.** An import is `import pytest`, `import pytest as pt`, `from pytest import …`, and the same of `_pytest` or of a module under either, such as `_pytest.monkeypatch`. The line names the line of the import and the module: `line 1 imports pytest, a test framework that is not purba`.
2. **The check is in the practice tier of [What is the syntax of a departure, and what is the name of each strict check?](https://github.com/kalonji-tools/purba/issues/1014#issuecomment-6910701712).** Its suppression keeps the outcome honest: an import of pytest changes no hook, filter or handler that purba guards, so each expectation still reads a real value.
3. **An import at the module's level reaches every test of the module.** Each test's line carries the clause beside its other clauses. `# purba: suppress-module[foreign-framework] <reason>` lifts it for every test, and `# purba: suppress[foreign-framework] <reason>` above one test lifts it for that test. An import inside a test reaches that test only.
4. **Only pytest is another test framework.** `unittest` and `unittest.mock` stay allowed: [May a test patch a name inside its act, or does a stand-in enter only as an input?](https://github.com/kalonji-tools/purba/issues/1020#issuecomment-6918443908) chose `unittest.mock`, and [A test in a class never runs, and the run can exit 0](https://github.com/kalonji-tools/purba/issues/1018) refuses a test in a `TestCase`. Hypothesis and freezegun are libraries that a test calls, and no test file of the 9 pinned suites imports nose, nose2, testtools or ward.
5. **purba reads the syntax of the test module only.** It does not see an import through `importlib.import_module` or `__import__`, nor an import in a module that the test module imports.
6. **The other refusals of pytest's names stay.** A test that reads `pytest.mark.parametrize` shows `[foreign-framework]` and `[foreign-decorator]`. A `pytestmark` binding takes no refusal of its own, so [Refuse pytestmark, since purba has no mark for a module](https://github.com/kalonji-tools/purba/issues/1029#issuecomment-6928339510) closes as absorbed.

### Considered

| question | weighed | chosen | from |
|---|---|---|---|
| whether a test module may import pytest | it passes | it is refused as `foreign-framework`, and a suppression lets it run | `main` at 88a2c9d passes the import alone; the person on #1020: "depending on a different test framework to import only one function is a big NO" |

An import that passes lets a module carry a second framework that purba never shows.
A helper under `@pytest.fixture` passes today, though no test of purba's ever calls it.
A suppression of the practice tier lets a suite that is still moving from pytest keep running, and the report shows each such test.

### Measured

[A prototype](https://github.com/kalonji-tools/purba/tree/88d23b905e4d6bd865d740950357ed2ee364ee4f/prototypes/1030-framework) ran 15 probe modules under the wheel of `main` at 88a2c9d, on CPython 3.12.14 with pytest 9.2.0 and hypothesis 6.170.15. [`runs/probes.txt`](https://github.com/kalonji-tools/purba/blob/88d23b905e4d6bd865d740950357ed2ee364ee4f/prototypes/1030-framework/runs/probes.txt) holds each output.

| probe | on `main` |
|---|---|
| `import pytest`, or `from pytest import approx` that no test reads | passed, exit 0 |
| a helper under `@pytest.fixture` beside a test that takes no fixture | passed, exit 0 |
| `pytest.MonkeyPatch.context()` | passed, exit 0 |
| `import hypothesis`, `import unittest`, `from unittest import mock` | passed, exit 0 |
| `with pytest.raises(…)`, `with pytest.warns(…)` | project error `[no-expectation]`, exit 4 |
| `pytest.skip()` in a test | raised `Skipped`, exit 4 |
| `pytest.fail()` under an `if` | project error `[second-path]`, exit 4 |
| `pytest.importorskip()`, `pytest.skip(allow_module_level=True)` | the module did not load, exit 4 |
| `@pytest.mark.parametrize` on a test with a parameter | project error `[foreign-decorator]` and no default, exit 4 |
| the same, suppressed, with the list `[1, 2]` and the default `n=3` | passed on `n=3`, exit 0; neither item of the list runs |

[`runs/sidefx.txt`](https://github.com/kalonji-tools/purba/blob/88d23b905e4d6bd865d740950357ed2ee364ee4f/prototypes/1030-framework/runs/sidefx.txt): an import of pytest leaves the import hooks, the warning filters, `showwarning`, `excepthook`, the handlers of `SIGINT` and `SIGALRM`, the threads and the trace function as they were. It adds one `atexit` callback and 237 modules, in 113 ms.

[`runs/counts.txt`](https://github.com/kalonji-tools/purba/blob/88d23b905e4d6bd865d740950357ed2ee364ee4f/prototypes/1030-framework/runs/counts.txt): of the 189 test files of the 9 pinned suites, 119 import pytest, 26 `unittest`, 9 `hypothesis`, 3 `freezegun`, and none nose, nose2, testtools or ward.
[`runs/pertest.txt`](https://github.com/kalonji-tools/purba/blob/88d23b905e4d6bd865d740950357ed2ee364ee4f/prototypes/1030-framework/runs/pertest.txt): the 119 files hold 1,657 test functions at the top level. 834 read a name that the import binds, 493 take a parameter with no default, and 330, in 51 files, do neither. Those 330 are the tests that the refusal blocks and no other check of pytest's names does.

### What it leaves

- **A suppressed `@pytest.mark.parametrize` on a parameter with a default passes, and its list never runs.** The suppression's reason is the only sign of it.
- **The issue this answer opens:** [Refuse a test module that imports pytest, as a strict check of the practice tier](https://github.com/kalonji-tools/purba/issues/1040) builds it.

Assisted-by: Claude:claude-opus-5-5

