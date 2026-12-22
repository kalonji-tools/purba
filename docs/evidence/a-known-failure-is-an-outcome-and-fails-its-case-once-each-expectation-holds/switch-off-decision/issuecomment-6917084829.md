## Resolved

**A tester switches a test off with `@purba.skip_if(condition, "reason")`, and marks a known gap in the code with `@purba.known_failure("reason")`. A skipped case and a known failure each show their reason, and neither fails a run.**
Both are names that a test uses, so they join with the first [milestone](https://github.com/kalonji-tools/purba/blob/449b757/CONTEXT.md#milestone), as [purba's public surface starts empty](https://github.com/kalonji-tools/purba/blob/449b757/docs/decisions/purbas-public-surface-starts-empty-and-has-no-plugin-api.md#decision-outcome) holds. Until then, `main` never shows a test that did not run as passed.

```text
 THE TEST                                          THE LINE                                        EXIT
 @purba.skip_if(sys.platform == "win32",           t.py::test_pipe skipped: needs a POSIX pipe     0
                "needs a POSIX pipe")
 @purba.skip_if(True, "off")                       t.py::test_x project error: the condition       4
                                                     of skip_if is a literal
 @purba.known_failure("parser #487")               t.py::test_ambiguous known failure: parser #487 0
   … and the bug is fixed                          t.py::test_ambiguous failed: a known failure    1
                                                     passed, so remove its mark
 pytestmark = pytest.mark.skip(…)                  t.py project error: purba has no mark for a     4
                                                     module
```

### Decide

1. **One mechanism switches a test off: `@purba.skip_if(condition, "reason")`.** A skip with no condition and a skip with a condition are one switch, so purba has no `skip`. Selection refuses a condition that is a literal, such as `True` or `1`, because it switches the test off everywhere.
2. **The reason of `skip_if` and of `known_failure` is a string literal that is not empty.** Selection refuses any other reason, as a project error for that test, so a reason never answers `unknown`.
3. **The condition runs once, when the module loads.** Python runs a decorator's arguments then. A condition that raises fails the load, and blocks each test of the module.
4. **A skipped case never runs.** Its line is `skipped: <reason>`, and the count names it: `2 cases: 1 passed, 1 skipped`. A skip never fails a run. A run whose every case was skipped exits 2, since no case ran.
5. **A known failure is strict.** `@purba.known_failure("reason")` takes no condition. A case in which an expectation fails gives the outcome `known failure`, with its reason. A case in which every expectation holds fails, and its line says to remove the mark. A raise stays `raised`, and a refusal stays a refusal. A known failure never fails a run, and counts as a case that ran.
6. **A test takes one switch.** Selection refuses `skip_if` and `known_failure` on one test.
7. **A missing module is a condition: `@purba.skip_if(find_spec("tzdata") is None, "needs tzdata")`, with the `import` inside the test.** A broken install is found, so its import raises in the test, and the case is `raised`. `find_spec` of a submodule raises when its package is missing, so that condition fails the load.
8. **purba has no skip while a case runs.** `pytest.skip`, `unittest.SkipTest` and `pytest.importorskip` in a test's body give `raised`, as on `main`. An `if` before such a call stays refused, since the act has one path.
9. **Selection refuses a `pytestmark` binding as a project error of the module.** On `main`, purba ignores it, and a test that pytest skips prints `passed`. [Refuse pytestmark, since purba has no mark for a module](https://github.com/kalonji-tools/purba/issues/1029) builds this now, and blocks [Which cases does a test of the installed purba send to show its strictness, and what does the tester see for each?](https://github.com/kalonji-tools/purba/issues/1017). Replaced: [Refuse pytestmark, since purba has no mark for a module](https://github.com/kalonji-tools/purba/issues/1029#issuecomment-6928339510) closes as absorbed. [Refuse a test module that imports pytest, as a strict check of the practice tier](https://github.com/kalonji-tools/purba/issues/1040) refuses the import of pytest in each pinned module that sets `pytestmark`.

### Measured

[The prototype](https://github.com/kalonji-tools/purba/tree/05d109251eea8f759b3017840b6f51f181655283/prototypes/1019-skip) ran each shape of a pytest skip under the wheel of `main` at 449b757, on CPython 3.12.14 with pytest 9.2.0 installed.

| the test | `main` prints | exit |
|---|---|---|
| `@pytest.mark.skipif(…)` | project error: the decorator `pytest.mark.skipif` is not purba's | 4 |
| `@pytest.mark.xfail(…)` | project error: the decorator `pytest.mark.xfail` is not purba's | 4 |
| `pytest.skip("not here")` in the body | raised: Skipped: not here | 4 |
| `if win: pytest.skip(…)`, not taken | project error: line 6 went one way only | 4 |
| `pytest.importorskip("no_such_module_xyz")` | raised: Skipped: could not import … | 4 |
| `raise unittest.SkipTest(…)` | raised: SkipTest: not here | 4 |
| `pytest.skip(…, allow_module_level=True)` | project error: Skipped: module off, and the test is blocked | 4 |
| `pytestmark = pytest.mark.skip(…)` | passed | 0 |

In the 1,899 tests at the module's level of the 9 pinned suites, 134 carry a skip with a condition: 89 on the platform, 34 on Python's version, 8 on a missing module. 124 of the 127 written in place give a literal reason, and 3 give none. None carries a skip with no condition; 11 tests in a class do. 22 skip in their body, 15 through `pytest.skip` and 7 through `pytest.importorskip`. Three modules set `pytestmark`.

The 9 suites hold 22 `xfail`, and none is strict. 14 of them sit in dateutil's class `TestParseUnimplementedCases`, and 17 give no reason. No test carries both a skip and an `xfail`.

pytest 9.2.0 on [a lax and a strict `xfail`](https://github.com/kalonji-tools/purba/blob/05d109251eea8f759b3017840b6f51f181655283/prototypes/1019-skip/xfail/test_xf.py):

| | the bug is still there | the bug is fixed |
|---|---|---|
| lax `xfail` | `XFAIL`, exit 0 | `XPASS`, exit 0 |
| strict `xfail` | `XFAIL`, exit 0 | `FAILED [XPASS(strict)]`, exit 1 |

pytest's documentation calls the lax form "a manual quarantine, and is rather dangerous to use permanently" ([`flaky.rst`](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/explanation/flaky.rst?plain=1#L53)), and gives the use of an `xfail` as "a feature not yet implemented, or a bug not yet fixed" ([`skipping.rst`](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/how-to/skipping.rst?plain=1#L17-L18)). [The Python survey](https://github.com/kalonji-tools/purba/blob/fb412067ca0f36ebca38bb8f6d71d15fbd3084bd/research/python-testing-practices.md#p14-do-not-leave-tests-switched-off) found that pandas and pip set `xfail_strict = true`. None of the sources of the three surveys calls a strict `xfail` a smell.

### Considered

| question | weighed | chosen | from |
|---|---|---|---|
| how a tester switches a test off | `@purba.skip` (the record), `@skip` and `@skip_if` (the form of #1015), one `skip_if` | one `skip_if`, with a condition | [a test carries only purba's own decorators](https://github.com/kalonji-tools/purba/blob/449b757/docs/decisions/a-test-carries-only-purbas-own-decorators.md?plain=1#L36), [the form](https://github.com/kalonji-tools/purba/blob/107b09a66bcdc7a4a8cba9cdd421beb96608e287/prototypes/1015-form/FORM.md?plain=1#L107), and the person's words: "skip and skip_if is redundant they are both the same machenism" |
| a test that is expected to fail | a lax `xfail`, a strict one | strict | this issue's question, and the person's question: "what is the diff between xfail and strict xfail?" |
| the name of the mark | `xfail`, an expected failure (the record), a name that says what it is | `known_failure` | [purba is always strict](https://github.com/kalonji-tools/purba/blob/449b757/docs/decisions/purba-is-always-strict.md?plain=1#L43), and the person's words: "I would like a more clear name" |
| a test that needs a module | a skip of its own, as `pytest.importorskip`, and a condition of `skip_if` | a condition of `skip_if` | the person's question: "would import or skip also belong to conditional skip?" |
| a module's `pytestmark` | ignored (`main`), refused | refused | the code of `main` |

### What it leaves

- **A condition that is a name bound to `True` switches a test off everywhere.** Selection refuses only a literal.
- **A known gap that shows on one platform has no strict mark.** A tester skips it there with `skip_if`, so a fix there goes unseen. 3 of the 22 `xfail` in the 9 suites hold a condition.
- **A known failure whose code raises stays `raised`.** 2 of the 22 `xfail` name `raises=`.
- **The records wait for the end of this map.** [purba is always strict](https://github.com/kalonji-tools/purba/blob/449b757/docs/decisions/purba-is-always-strict.md?plain=1#L43) names a skip and an expected failure, [a test carries only purba's own decorators](https://github.com/kalonji-tools/purba/blob/449b757/docs/decisions/a-test-carries-only-purbas-own-decorators.md?plain=1#L36) names `@purba.skip`, and [a run exits 0 only when it checked something](https://github.com/kalonji-tools/purba/blob/449b757/docs/decisions/a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md) leaves the code of a skipped test open. The [outcome](https://github.com/kalonji-tools/purba/blob/449b757/CONTEXT.md#outcome) gains `skipped` and `known failure`. "Expected failure" would read as a failed [expectation](https://github.com/kalonji-tools/purba/blob/449b757/CONTEXT.md#expectation).

Assisted-by: Claude:claude-opus-5-5

