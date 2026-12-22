> ⚠️ **Completed, 2026-12-17.** This comment shows no command and no output. [The probe of its commands](https://github.com/kalonji-tools/purba/issues/1611#issuecomment-7803130498) shows each. It also narrows the last row: no split `==` compares a bool, and the only split that names a bool is a `!=` of `Sentinel`.

**Probe: where a type gate and Python's own operator split, in four real suites.**

The probe ran on 2026-12-17, in the session, on CPython 3.12.15 and pytest 9.2.0. It runs a suite's own tests through a pytest plugin. With `-o enable_assertion_pass_hook=true`, pytest hands `pytest_assertrepr_compare` both values of each passing comparison of an assert. The plugin logs each `==` and `!=` where Python's verdict and the gate's differ. The gate is the 1015 runner's `differs` ([run.py L1981](https://github.com/kalonji-tools/purba/blob/b7ef9322/prototypes/1015-form/rating-1575/forms/main/run.py#L1981)), with a NaN as in Python, and `!=` that fails on another type. A control file of six tests logged its five splits, and nothing for its test of one type.

| suite | commit | tests | assert lines that split |
|---|---|---|---|
| loguru | [`28349be3`](https://github.com/Delgan/loguru/tree/28349be3cd740867bc947eef741c69370ca45735) | 1644 passed, 1 failed | 1 |
| freezegun | [`92d61b3f`](https://github.com/spulec/freezegun/tree/92d61b3f5c31942a1039713574487bdcfcdbbfff) | 143 passed | 16 |
| click | [`656c391b`](https://github.com/pallets/click/tree/656c391b60c93f2cb052967f7e9c66a8d678900d) | 2682 passed | 3 |
| more-itertools | [`a54fa18c`](https://github.com/more-itertools/more-itertools/tree/a54fa18cd4c8be04382216eb026ec686fda69e3d) | 779 passed | 0 |

flask 3.1.2 stopped at an error of collection, so the probe says nothing of it.

**Each of the 20 lines is a check that passes in Python, and that the gate fails:**

| kind | lines | examples |
|---|---|---|
| `==` of a float and an int | 9 | click [`test_termui.py` L152](https://github.com/pallets/click/blob/656c391b60c93f2cb052967f7e9c66a8d678900d/tests/test_termui.py#L152) `progress.eta == expected` reads `5.0` for the input `5`; loguru [`test_exceptions_catch.py` L375](https://github.com/Delgan/loguru/blob/28349be3cd740867bc947eef741c69370ca45735/tests/test_exceptions_catch.py#L375) `a(50) == 2` reads `100 / 50`; freezegun [`test_asyncio.py` L21](https://github.com/spulec/freezegun/blob/92d61b3f5c31942a1039713574487bdcfcdbbfff/tests/test_asyncio.py#L21) `time.time() == 86400` |
| `==` of a mapping and a dict | 1 | click [`test_testing.py` L399](https://github.com/pallets/click/blob/656c391b60c93f2cb052967f7e9c66a8d678900d/tests/test_testing.py#L399) `os.environ == env_orig` |
| `!=` of another type | 10 | click [`test_sentinel.py` L55](https://github.com/pallets/click/blob/656c391b60c93f2cb052967f7e9c66a8d678900d/tests/test_utils/test_sentinel.py#L55) `value != real_value` over 26 values; freezegun [`test_class_import.py` L47](https://github.com/spulec/freezegun/blob/92d61b3f5c31942a1039713574487bdcfcdbbfff/tests/test_class_import.py#L47) `result.__class__ != FakeDatetime` |
| `==` of a bool and a number | 0 | |

In each of the 20, the author meant Python's verdict. The gate caught no bug.

**What the probe does not see:** a comparison outside an assert, an assert in a file that pytest does not rewrite, and a check that fails. It reads the left side as the reading. It found no `==` of a bool and a number either way, so it shows no cost of a rule on bools alone, and no catch.

**The person narrowed the candidate on 2026-12-17, in the session:** a bool is never a number, and the rest is as Python. The body of this issue now rates that rule.

