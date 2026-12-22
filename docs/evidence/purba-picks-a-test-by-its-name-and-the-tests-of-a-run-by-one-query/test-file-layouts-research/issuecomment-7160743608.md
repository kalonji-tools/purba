## Resolved

[`research/test-layouts.md` at `e94f4626`](https://github.com/kalonji-tools/purba/blob/e94f4626878baf96cee3482cf4bfc2684b80d213/research/test-layouts.md), on the branch `research/test-layouts`. The branch is never merged. The probes, the measure and the counts are in [`research/test-layouts/`](https://github.com/kalonji-tools/purba/tree/e94f4626878baf96cee3482cf4bfc2684b80d213/research/test-layouts), over 18 pinned repositories: the 9 suites, Django 6.1.3, three Django applications, Flask, FastAPI, CPython, NumPy and LangChain.

The file decides nothing. Section 3 gives four layers for each layout: the file, the test, the run and the root.

- **The name of a file is the smallest of Django's gaps.** `startapp` writes `polls/tests.py`, and Django's runner finds `test*.py`. But 978 of the 995 files in the Django group that match `test_*.py` or `*_test.py` hold only methods of a class, and a Django test needs settings and a test database before it runs.
- **A test in a class is already refused out loud.** [A test returns nothing, and the first part that sees a breach refuses it, L93](https://github.com/kalonji-tools/purba/blob/cfc09617/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L93). [purba's public surface has no plugin API, L46](https://github.com/kalonji-tools/purba/blob/cfc09617/docs/decisions/purbas-public-surface-starts-empty-and-has-no-plugin-api.md?plain=1#L46) makes a Django database a fixture that each test names.
- **Outside Django, unittest's `test*.py` adds few test files, and some library modules.** It adds 1 file with no test in the 9 suites. It also takes `flask/testing.py`, `rest_framework/test.py` and `fastapi/testclient.py`.
- **No repository names its root by `[tool.purba]`.** 0 of 52 `pyproject.toml` files hold it.
- **One repository with several projects gives a root for each project.** LangChain holds 22 `pyproject.toml`, and none at its root.

### Red team

| claim | probe | result |
|---|---|---|
| `startapp` writes `polls/tests.py`, and Django's runner skips `models_test.py`, `check_models.py`, a folder with no `__init__.py`, and a top-level function | `django/run.sh` again, in a new empty folder, Django 6.1.3, CPython 3.13.13 | the same output as `out.txt` but one timing line; `Found 4 test(s)` |
| 209 of Django's 211 `tests.py` hold a test | new: `git ls-files` on the clone at 6.1.3, base name `tests.py`, then `grep` for an indented `def test` | 211 files, 209 with such a `def` |
| 978 of 995 files hold only methods | the column `P_methods_only` of `summary.tsv`: 619 + 55 + 273 + 31 | 978 of 628 + 60 + 276 + 31 = 995; not counted again apart from the measure |
| Django's runner takes `test*.py` and the label `.` | [`runner.py` L784-L786 and L963-L964](https://github.com/django/django/blob/6.1.3/django/test/runner.py#L784-L786) | `default="test*.py"`; `test_labels or ["."]` |
| no repository names its root by `[tool.purba]`; LangChain has no `pyproject.toml` at its root | new: `git ls-files '*pyproject.toml'` in each of the 18 clones, then `grep -F '[tool.purba'` | 0 files; LangChain lists 22, and 0 at its root |

Not run again: the counts of the other layouts and CPython's `regrtest`, which is cited from source. No purba wheel ran, since stage one is not built.

Assisted-by: Claude:claude-opus-5-5
