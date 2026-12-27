## Answer

The tools compare a computed float in four ways.
Some take a function that gives true or false, such as `math.isclose`.
Some take an assertion method, such as `assertAlmostEqual` or `assert_allclose`.
Some put an object on the expected side, such as pytest's `approx`.
Some give a whole-structure comparison a tolerance, such as `go-cmp` and pandas.

No default is common to them, and three kinds of default each drew complaints.
An absolute default passes a wrong small value: `assertAlmostEqual`, `np.isclose`, pandas and polars all pass `1e-12` against `5e-12`.
A purely relative default passes only `0.0` itself against an expected `0.0`: `math.isclose` and `assert_allclose` fail any other value there until the test sets an absolute tolerance.
pytest joins a relative `1e-6` with a small absolute `1e-12`, so it fails the first pair and passes `1e-12` against `0.0`.
Six of the tools below have no default, and ask the test for a number each time.

Only the expected-side object and the whole-structure forms reach a float inside a dict.
In Home Assistant, the one counted project that compares whole records, 57% of the `approx` calls sit in or around an expected container.
In the numeric projects almost none do.

As purba's rules stand, `main` takes neither form of [How does a test compare a float that the code under test computed?](https://github.com/kalonji-tools/purba/issues/1865).
Each needs a change to a rule, and the changes differ.

| tool | the tester writes | the tolerance sits | default | relative and absolute join by | same answer when the sides swap |
|---|---|---|---|---|---|
| pytest `approx` | `x == approx(0.3)` | in the object on the expected side | rel `1e-6`, abs `1e-12` | the larger | no |
| `assertAlmostEqual` | `self.assertAlmostEqual(x, 0.3)` | in the call | 7 decimal places | absolute only | yes |
| `math.isclose` | `assert math.isclose(x, 0.3)` | in the call | rel `1e-9`, abs `0.0` | the larger | yes |
| `np.isclose`, `np.allclose` | `assert np.allclose(x, 0.3)` | in the call | rel `1e-5`, abs `1e-8` | the sum | no |
| `assert_allclose` | `assert_allclose(x, 0.3)` | in the call | rel `1e-7`, abs `0` | the sum | no |
| `assert_almost_equal` | `assert_almost_equal(x, 0.3)` | in the call | 7 decimal places | absolute only | yes |
| pandas `testing` | `assert_frame_equal(a, b)` | in the call | rel `1e-5`, abs `1e-8` | the larger | yes |
| polars `testing` | `assert_frame_equal(a, b)` | in the call | rel `1e-5`, abs `1e-8` | the larger | yes |
| dirty-equals `IsApprox` | `x == IsApprox(0.3)` | in the object on the expected side | 1% of the value read | absolute only | no |
| PyHamcrest `close_to` | `assert_that(x, close_to(0.3, 1e-9))` | in the matcher | none | absolute only | yes |
| assertpy `is_close_to` | `assert_that(x).is_close_to(0.3, 1e-9)` | in the call | none | either one | absolute yes, relative no |
| Jest, Vitest | `expect(x).toBeCloseTo(0.3)` | in the call | 2 decimal places | absolute only | yes |
| JUnit 5 | `assertEquals(0.3, x, 1e-9)` | in the call | none (exact) | absolute only | yes |
| AssertJ | `assertThat(x).isCloseTo(0.3, within(1e-9))` | in the call | none | one or the other | absolute yes, percentage no |
| Hamcrest | `assertThat(x, closeTo(0.3, 1e-9))` | in the matcher | none | absolute only | yes |
| Catch2 `WithinRel` | `CHECK_THAT(x, WithinRel(0.3))` | in the matcher | rel 100 epsilon | the tester joins matchers | yes |
| GoogleTest | `EXPECT_DOUBLE_EQ(x, 0.3)`, `EXPECT_NEAR(x, 0.3, 1e-9)` | in the call | 4 ULPs; none | separate macros | yes |
| RSpec | `expect(x).to be_within(1e-9).of(0.3)` | in the matcher | none | one or the other | absolute yes, percentage no |
| go-cmp | `cmp.Equal(x, y, cmpopts.EquateApprox(0, 1e-9))` | in an option | none | the larger | yes |
| Rust `approx` | `assert_relative_eq!(x, 0.3)` | in the macro | rel epsilon, abs smallest normal number | the larger | yes |
| Rust `float-cmp` | `assert_approx_eq!(f64, x, 0.3)` | in the macro | abs epsilon, or 4 ULPs | either one | yes |

**What I ran and what I read.**
Probes ran on Linux 7.3.9 on 2026-12-27, on uv CPython 3.13.13.
Packages: pytest 9.2.0, numpy 2.5.5, pandas 3.1.2, polars 2.2.0, dirty-equals 0.11, PyHamcrest 2.1.0, deepdiff 9.3.0 and assertpy 2.36.1.
I ran the Python libraries, and only read the tools outside Python.
"Ran" marks a probe. Each judgement of my own says "a judgement".

### The form, its default, and the reason for the default

| tool | formula, in the source | the reason that the project states |
|---|---|---|
| pytest `approx` | `abs(expected - actual) <= max(rel * abs(expected), abs)` ([approx.py L602](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/approx.py#L602), [approx.py L614-L652](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/approx.py#L614-L652)). With only `abs` given, the relative part drops out ([approx.py L865-L877](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/approx.py#L865-L877)) | "nothing but 0.0 itself is relatively close to 0.0", so it adds a small absolute part ([approx.py L843-L853](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/approx.py#L843-L853)). The author called the numbers "the ones I made up" ([comment on the pull request](https://github.com/pytest-dev/pytest/issues/1441#issuecomment-193949932), 2016) |
| `assertAlmostEqual` | `round(abs(a - b), 7) == 0`, or `abs(a - b) <= delta` ([case.py L932-L952](https://github.com/python/cpython/blob/v3.13.13/Lib/unittest/case.py#L932-L952)) | none found. The documentation says that places are decimal places "and not *significant digits*" ([unittest.rst L1220-L1237](https://github.com/python/cpython/blob/v3.13.13/Doc/library/unittest.rst?plain=1#L1220-L1237)) |
| `math.isclose` | `abs(a - b) <= max(rel_tol * max(abs(a), abs(b)), abs_tol)` ([math.rst L334-L361](https://github.com/python/cpython/blob/v3.13.13/Doc/library/math.rst?plain=1#L334-L361), [mathmodule.c L3193-L3219](https://github.com/python/cpython/blob/v3.13.13/Modules/mathmodule.c#L3193-L3219)) | rel `1e-9` is "about half of the precision available to a python float" ([pep-0485.rst L418-L428](https://github.com/python/peps/blob/e003f7d714e00bf9432f4caffe9b7f8e3a69282d/peps/pep-0485.rst?plain=1#L418-L428)). abs is `0.0` because "Any non-zero default might result in user's tests passing totally inappropriately" ([pep-0485.rst L165-L176](https://github.com/python/peps/blob/e003f7d714e00bf9432f4caffe9b7f8e3a69282d/peps/pep-0485.rst?plain=1#L165-L176)) |
| `np.isclose` | `abs(a - b) <= atol + rtol * abs(b)` ([numeric.py L2360-L2367](https://github.com/numpy/numpy/blob/v2.5.5/numpy/_core/numeric.py#L2360-L2367)) | a nonzero `atol` "is not an accident. It's needed to get sensible default behavior for any test where the expected result includes exact zeros" ([comment](https://github.com/numpy/numpy/issues/10161#issuecomment-350504835), 2017) |
| `assert_allclose` | the same sum, with rtol `1e-7` and atol `0` ([utils.py L1671](https://github.com/numpy/numpy/blob/v2.5.5/numpy/testing/_private/utils.py#L1671), [utils.py L1683-L1686](https://github.com/numpy/numpy/blob/v2.5.5/numpy/testing/_private/utils.py#L1683-L1686)) | none found |
| `assert_almost_equal` | `abs(desired - actual) < 1.5 * 10**-7` ([utils.py L524](https://github.com/numpy/numpy/blob/v2.5.5/numpy/testing/_private/utils.py#L524), [utils.py L635](https://github.com/numpy/numpy/blob/v2.5.5/numpy/testing/_private/utils.py#L635)) | none found. Its documentation points to `assert_allclose` instead ([utils.py L517-L520](https://github.com/numpy/numpy/blob/v2.5.5/numpy/testing/_private/utils.py#L517-L520)) |
| pandas | `math.isclose` for each float ([testing.pyx L293](https://github.com/pandas-dev/pandas/blob/v3.1.2/pandas/_libs/testing.pyx#L293)) with rtol `1e-5`, atol `1e-8` ([asserters.py L85-L86](https://github.com/pandas-dev/pandas/blob/v3.1.2/pandas/_testing/asserters.py#L85-L86)) | none found |
| polars | `max(rel_tol * max(abs(l), abs(r)), abs_tol)` ([utils.rs L228-L246](https://github.com/pola-rs/polars/blob/py-2.2.0/crates/polars-testing/src/asserts/utils.rs#L228-L246), defaults in [series.py L46-L47](https://github.com/pola-rs/polars/blob/py-2.2.0/py-polars/src/polars/testing/asserts/series.py#L46-L47)) | none found |
| dirty-equals | `abs(expected - x) <= delta`, where `delta` is `abs(x / 100)` of the value read ([_numeric.py L125-L146](https://github.com/samuelcolvin/dirty-equals/blob/2c16d32e7a21537ce038506cb8bc7d4bc84d6c97/dirty_equals/_numeric.py#L125-L146)) | none found |
| PyHamcrest | `fabs(x - value) <= delta`, with a required `delta` ([iscloseto.py L31-L43](https://github.com/hamcrest/PyHamcrest/blob/1549210667b5a1dc3e3e0ee7041688d9529a7165/src/hamcrest/library/number/iscloseto.py#L31-L43)) | no default |
| assertpy | a tolerance, or `rel=` as a fraction of the expected value, is required ([numeric.py L577-L637](https://github.com/assertpy/assertpy/blob/3469fadfe551814c4f34468c622f6c5cfbacb4a4/assertpy/numeric.py#L577-L637)) | no default |

- **`np.isclose` and `assert_allclose` are neighbours with different defaults.** A numpy maintainer called that "rather annoying", and kept it for backwards compatibility ([comment](https://github.com/numpy/numpy/issues/3183#issuecomment-15695603), 2013).
- **Hypothesis** gives no advice on a tolerance. A grep of its documentation finds only `sum(lst) == pytest.approx(1)`, with the comment "ignore floating point errors" ([custom-strategies.rst L149-L150](https://github.com/HypothesisWorks/hypothesis/blob/v6.179.0/hypothesis/docs/tutorial/custom-strategies.rst?plain=1#L149-L150)).
- **deepdiff** is exact unless the test sets `significant_digits` or `math_epsilon` ([diff.py L195-L205](https://github.com/seperman/deepdiff/blob/9.3.0/deepdiff/diff.py#L195-L205)). `math_epsilon` does not work with `ignore_order` on nested items ([diff.py L309-L312](https://github.com/seperman/deepdiff/blob/9.3.0/deepdiff/diff.py#L309-L312)).

### When the two sides swap

PEP 485 names the two views.
A symmetric rule answers "are these two numbers close to each other?".
A rule on one side answers "Is the computed value within x% of this known value?" ([pep-0485.rst L342-L373](https://github.com/python/peps/blob/e003f7d714e00bf9432f4caffe9b7f8e3a69282d/peps/pep-0485.rst?plain=1#L342-L373)).
`math.isclose` took the first, and pytest and numpy took the second.

A swap changes the answer only at the very edge of the tolerance.
Ran: `1.0 == approx(1.0000010000005)` is true, and `1.0000010000005 == approx(1.0)` is false.
Of 3000 random pairs near each tool's edge, a swap changed 2 for `approx`, 12 for `np.isclose` and 1 for `assert_allclose`.
It changed none for `math.isclose`, pandas and polars.
Catch2 drew a complaint: [Approx is not symmetric](https://github.com/catchorg/Catch2/issues/1746) (2019, closed). Its maintainer kept `Approx` as it is, and added the symmetric `WithinRel` ([release-notes.md L1238-L1241](https://github.com/catchorg/Catch2/blob/v3.16.1/docs/release-notes.md?plain=1#L1238-L1241)).

### Near zero

Ran, with each default:

| pair | `approx` | `assertAlmostEqual` | `math.isclose` | `np.isclose` | `assert_allclose` | pandas, polars |
|---|---|---|---|---|---|---|
| `0.1 + 0.2` and `0.3` | pass | pass | pass | pass | pass | pass |
| `1e-12` and `5e-12` | fail | **pass** | fail | **pass** | fail | **pass** |
| `1e-9` and `2e-9` | fail | **pass** | fail | **pass** | fail | **pass** |
| `1e-12` and `0.0` | pass | pass | **fail** | pass | **fail** | pass |
| `1.00001` and `1.0` | fail | fail | fail | pass | fail | pass |
| `1e10 + 1` and `1e10` | pass | **fail** | pass | pass | pass | pass |

- **How a test sets an absolute tolerance:** `approx(0, abs=1e-9)`, `delta=` or `places=`, `abs_tol=`, `atol=`, and `abs_tol=` in polars.
- **A sum that should give zero meets the same split.** Ran: `0.1 * 3 - 0.3` against `0` passes with `approx`, and fails with `math.isclose`.
- **`approx(1e9)` accepts a gap of 1000.** Ran: `1_797_000_000 == approx(1_797_001_000)` is true, so a relative default is wide for a large whole number such as a Unix time.
- **`assertAlmostEqual` ends at about half of the last place.** Ran: `5e-8` against `0` passes, and `5.1e-8` fails.

### Special values

Ran, with each default. "raises" is a `TypeError`, unless the cell names another.

| pair | `approx` | `assertAlmostEqual` | `math.isclose` | `np.isclose` | `assert_allclose` |
|---|---|---|---|---|---|
| `nan` and `nan` | fail; `nan_ok=True` passes | fail | fail | fail; `equal_nan=True` passes | **pass** |
| `inf` and `inf` | pass | pass | pass | pass | pass |
| `inf` and `-inf`, `1e308` and `inf` | fail | fail | fail | fail | fail |
| `-0.0` and `0.0` | pass | pass | pass | pass | pass |
| `3` and `3.0000001` | pass | fail | fail | pass | pass |
| `10**400` and `10**400 + 1` | `OverflowError` | fail | `OverflowError` | `OverflowError` | `OverflowError` |
| `True` and `1.0` | pass | pass | pass | pass | pass |
| `1.0` and `True` | fail | pass | pass | pass | pass |
| `Decimal` and `Decimal` | pass | pass | pass | raises | raises |
| `Decimal` and `float` | raises | raises | pass | raises | raises |
| `Fraction` and `float` | pass | pass | pass | pass | raises |
| two complex numbers | pass | pass | raises; `cmath.isclose` works | pass | pass |
| two equal `datetime` | raises, asks for a tolerance | pass | raises | raises | raises |
| two numpy arrays | pass | `ValueError` | raises | pass | pass |
| `np.float32(0.1)` and `0.1` | pass | pass | **fail** | pass | pass |

- pandas and polars pass `nan` against `nan`, and fail an `int` column against a float column (ran). Both compare the type of the column first.
- `approx` takes a `datetime` only with `abs=timedelta(...)` ([approx.py L681-L746](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/approx.py#L681-L746)). `assertAlmostEqual` takes `delta=timedelta(...)`. Both ran.
- A `Decimal` against a `float` drew [`pytest.approx` fails with `TypeError` when testing approximate value of a `decimal.Decimal`](https://github.com/pytest-dev/pytest/issues/8495) (2021, open). The maintainers did not agree on an error or a conversion.
- `inf == IsApprox(inf)` is false, and `close_to(inf, 1)` fails for `inf` (ran). The gap of two infinities is `nan`.

### Inside a container

- **A function or a method for one number stops at the container.** `math.isclose` and `assertAlmostEqual` raise for an unequal list, tuple, set or dict (ran).
- **`approx` around a whole container reaches one level.** A list, a tuple, the values of a dict and an array work (ran). Any nested container raises since 9.2.0 ([changelog.rst L214-L218](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/changelog.rst?plain=1#L214-L218)), and a set raises since 7.1.0 ([changelog.rst L3495](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/changelog.rst?plain=1#L3495)). Other values inside compare by strict equality ([approx.py L879-L891](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/approx.py#L879-L891)). A dataclass does too, so a field of `0.1 + 0.2` fails against `0.3` (ran).
- **`approx` as one item reaches any depth of a dict value, a list, a tuple or a dataclass field.** Python's own `==` walks there (ran).
- **It cannot be a set item or a dict key.** Its `__hash__` is `None` ([approx.py L605](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/approx.py#L605)), so Python raises "unhashable type" (ran). `IsApprox` does the same (ran).
- **The numpy forms** take nested lists of one shape, and raise for a dict or a set (ran).
- **pandas and polars** reach each cell, and the floats of a list in a cell (ran). In the probe, polars also reached the float field of a dataclass, and pandas did not.
- **deepdiff** walks any structure, and its tolerance then holds for each number in it.

### What a failure shows

Ran, for `0.4` against `0.3`:

| form | value | expected | tolerance | gap | the text |
|---|---|---|---|---|---|
| `== approx(0.3)` | yes | yes | yes | no | `Obtained: 0.4`, `Expected: 0.3 ± 3.0e-07` |
| `== approx([...])` | yes | yes | yes | yes, the largest | a table of index, obtained and expected |
| `{"t": approx(0.3)}` | yes | yes | yes | no | `{'t': 0.4} != {'t': 0.3 ± 3.0e-07}` |
| `math.isclose` under pytest | yes | yes | no | no | `False = <built-in function isclose>(0.4, 0.3)` |
| `abs(x - 0.3) < 1e-9` under pytest | no | no | yes | yes | `0.10000000000000003 < 1e-09` |
| `assertAlmostEqual` | yes | yes | yes | yes | `0.4 != 0.3 within 7 places (0.10000000000000003 difference)` |
| `assert_allclose` | yes | yes | yes | yes | both tolerances, the index, both arrays, the largest gaps |
| `assert_almost_equal`, one number | yes | yes | yes | no | `not almost equal to 7 decimals` |
| pandas | yes | yes | no | no | the values and the first that differs |
| polars | yes | yes | no | no | "values not within tolerance" and both series |
| PyHamcrest | yes | yes | yes | yes | `<0.4> differed by <0.10000000000000003>` |
| assertpy | yes | yes | yes | no | `within tolerance <1e-09>, but was not` |

- **One text breaks in pytest 9.2.0.** When a string differs in `approx({...})`, the detail reads "representation of details failed" (ran; [pytest.approx loses mismatch details for same-key mappings with unequal strings](https://github.com/pytest-dev/pytest/issues/15009) (2026, open)).

### Outside Python

I read these tools and ran none.

| tool | formula and default | near zero, `nan` and infinity | containers | a failure shows |
|---|---|---|---|---|
| Jest 30.5.2 | `abs(e - r) < 10**-2 / 2` ([matchers.ts L177-L191](https://github.com/jestjs/jest/blob/v30.5.2/packages/expect/src/matchers.ts#L177-L191)) | absolute, so `0.004` passes against `0`. Equal infinities pass | `expect.closeTo` as an item ([ExpectAPI.md L1007-L1022](https://github.com/jestjs/jest/blob/v30.5.2/docs/ExpectAPI.md?plain=1#L1007-L1022), [asymmetricMatchers.ts L346-L386](https://github.com/jestjs/jest/blob/v30.5.2/packages/expect/src/asymmetricMatchers.ts#L346-L386)) | value, expected, precision, both gaps ([print.ts L60-L86](https://github.com/jestjs/jest/blob/v30.5.2/packages/expect/src/print.ts#L60-L86)) |
| Vitest 5.1.2 | the same ([jest-expect.ts L451-L474](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/expect/src/jest-expect.ts#L451-L474)) | the same | `expect.closeTo` ([jest-asymmetric-matchers.ts L330-L355](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/expect/src/jest-asymmetric-matchers.ts#L330-L355)) | value, expected, both gaps |
| JUnit 6.1.3, the Jupiter API of JUnit 5 | `abs(a - b) <= delta`; exact by bits with no delta ([AssertionUtils.java L93-L121](https://github.com/junit-team/junit-framework/blob/r6.1.3/junit-jupiter-api/src/main/java/org/junit/jupiter/api/AssertionUtils.java#L93-L121)) | equal `nan` pass; with no delta `0.0` and `-0.0` differ | arrays with one delta ([AssertArrayEquals.java L156](https://github.com/junit-team/junit-framework/blob/r6.1.3/junit-jupiter-api/src/main/java/org/junit/jupiter/api/AssertArrayEquals.java#L156)) | value and expected, no delta ([AssertEquals.java L195-L203](https://github.com/junit-team/junit-framework/blob/r6.1.3/junit-jupiter-api/src/main/java/org/junit/jupiter/api/AssertEquals.java#L195-L203)) |
| AssertJ 3.27.7 | `within(d)`, strict `byLessThan(d)`, or a percentage of the expected value ([Numbers.java L185-L195](https://github.com/assertj/assertj/blob/assertj-build-3.27.7/assertj-core/src/main/java/org/assertj/core/internal/Numbers.java#L185-L195), [Numbers.java L231-L241](https://github.com/assertj/assertj/blob/assertj-build-3.27.7/assertj-core/src/main/java/org/assertj/core/internal/Numbers.java#L231-L241)) | equal `nan` pass | its default comparators for fields use `1e-15` for a `double` ([TypeComparators.java L35-L39](https://github.com/assertj/assertj/blob/assertj-build-3.27.7/assertj-core/src/main/java/org/assertj/core/internal/TypeComparators.java#L35-L39)) | value, expected, offset, gap ([ShouldBeEqualWithinOffset.java L20-L40](https://github.com/assertj/assertj/blob/assertj-build-3.27.7/assertj-core/src/main/java/org/assertj/core/error/ShouldBeEqualWithinOffset.java#L20-L40)) |
| Hamcrest 3.0 | `abs(x - v) <= error`, required ([IsCloseTo.java L24-L61](https://github.com/hamcrest/JavaHamcrest/blob/v3.0/hamcrest/src/main/java/org/hamcrest/number/IsCloseTo.java#L24-L61)) | equal infinities fail | as a matcher inside others (a judgement) | value, expected, error, and the gap beyond the error |
| Catch2 3.16.1 | `WithinRel` 100 epsilon, `WithinAbs`, `WithinULP` ([comparing-floating-point-numbers.md L22-L98](https://github.com/catchorg/Catch2/blob/v3.16.1/docs/comparing-floating-point-numbers.md?plain=1#L22-L98)) | `Approx(0)` matches only 0 ([comparing-floating-point-numbers.md L129-L141](https://github.com/catchorg/Catch2/blob/v3.16.1/docs/comparing-floating-point-numbers.md?plain=1#L129-L141)) | not checked | value and the rule in words ([catch_matchers_floating_point.cpp L88-L90](https://github.com/catchorg/Catch2/blob/v3.16.1/src/catch2/matchers/catch_matchers_floating_point.cpp#L88-L90), [catch_matchers_floating_point.cpp L177-L181](https://github.com/catchorg/Catch2/blob/v3.16.1/src/catch2/matchers/catch_matchers_floating_point.cpp#L177-L181)) |
| GoogleTest 1.18.0 | 4 ULPs, or `abs_error` ([assertions.md L262-L303](https://github.com/google/googletest/blob/v1.18.0/docs/reference/assertions.md?plain=1#L262-L303)) | `nan` equals nothing ([gtest-internal.h L337-L349](https://github.com/google/googletest/blob/v1.18.0/googletest/include/gtest/internal/gtest-internal.h#L337-L349)) | matchers `DoubleEq`, `DoubleNear` ([matchers.md L74-L92](https://github.com/google/googletest/blob/v1.18.0/docs/reference/matchers.md?plain=1#L74-L92)) | `EXPECT_NEAR`: value, expected, error, gap ([gtest.cc L1753-L1760](https://github.com/google/googletest/blob/v1.18.0/googletest/src/gtest.cc#L1753-L1760)) |
| RSpec 3.13.2 | `abs(x - v) <= delta`, or `percent_of` ([be_within.rb L14-L36](https://github.com/rspec/rspec/blob/rspec-v3.13.2/rspec-expectations/lib/rspec/matchers/built_in/be_within.rb#L14-L36)) | the tester's delta | `a_value_within` as an item ([composing_matchers.feature L39](https://github.com/rspec/rspec/blob/rspec-v3.13.2/rspec-expectations/features/composing_matchers.feature#L39)) | value, expected, delta, no gap ([be_within.rb L40-L53](https://github.com/rspec/rspec/blob/rspec-v3.13.2/rspec-expectations/lib/rspec/matchers/built_in/be_within.rb#L40-L53)) |
| go-cmp 0.7.0 | `max(fraction * min(abs(x), abs(y)), margin)` ([equate.go L35-L72](https://github.com/google/go-cmp/blob/v0.7.0/cmp/cmpopts/equate.go#L35-L72)) | `nan` and infinity need their own options ([equate.go L77-L86](https://github.com/google/go-cmp/blob/v0.7.0/cmp/cmpopts/equate.go#L77-L86)) | each float at any depth, since it is an option | not checked |
| Rust `approx` 0.7.2 | relative epsilon and absolute `MIN_POSITIVE` ([relative_eq.rs L75-L113](https://github.com/brendanzab/approx/blob/538c90d8d521f9e73059363825a48bef306173f5/approx/src/relative_eq.rs#L75-L113)), or 4 ULPs ([ulps_eq.rs L45-L71](https://github.com/brendanzab/approx/blob/538c90d8d521f9e73059363825a48bef306173f5/approx/src/ulps_eq.rs#L45-L71)) | an expected 0 needs `epsilon =` | not checked | left and right only ([macros.rs L83](https://github.com/brendanzab/approx/blob/538c90d8d521f9e73059363825a48bef306173f5/approx/src/macros.rs#L83)) |
| Rust `float-cmp` 0.10.0 | equal, or within epsilon, or within 4 ULPs ([eq.rs L199-L259](https://github.com/mikedilger/float-cmp/blob/493f312acf68c860dd6137cc375b41d48916efde/src/eq.rs#L199-L259)) | epsilon covers it | not checked | left and right only ([macros.rs L24](https://github.com/mikedilger/float-cmp/blob/493f312acf68c860dd6137cc375b41d48916efde/src/macros.rs#L24)) |

**Tools that count ULPs, and why:**

- **GoogleTest** counts 4. One operation is off by at most 0.5 ULP, so "4 should be enough for ordinary use" ([gtest-internal.h L280-L292](https://github.com/google/googletest/blob/v1.18.0/googletest/include/gtest/internal/gtest-internal.h#L280-L292)). `EXPECT_DOUBLE_EQ` exists to "automatically pick a default error bound that is appropriate for the operands" ([gtest.h L1990](https://github.com/google/googletest/blob/v1.18.0/googletest/include/gtest/gtest.h#L1990)).
- **`float-cmp`** says that rounding error grows in ULPs and not in absolute terms ([README.md L59-L70](https://github.com/mikedilger/float-cmp/blob/0.6.0/README.md?plain=1#L59-L70)). It also says that "there is no perfect default value that is always appropriate" ([README.md L22-L26](https://github.com/mikedilger/float-cmp/blob/0.6.0/README.md?plain=1#L22-L26)).
- **numpy** has `assert_array_almost_equal_nulp` and `assert_array_max_ulp` ([utils.py L1785-L1848](https://github.com/numpy/numpy/blob/v2.5.5/numpy/testing/_private/utils.py#L1785-L1848)). The 1.4.0 notes call it more robust when values fluctuate a lot ([1.4.0-notes.rst L113-L118](https://github.com/numpy/numpy/blob/v2.5.5/doc/source/release/1.4.0-notes.rst?plain=1#L113-L118)).
- **Catch2** has `WithinULP` ([comparing-floating-point-numbers.md L76-L98](https://github.com/catchorg/Catch2/blob/v3.16.1/docs/comparing-floating-point-numbers.md?plain=1#L76-L98)), and **Rust `approx`** has `ulps_eq`.
- **ULPs fail near zero.** Ran in numpy: `1e-17` is `4.35e18` ULPs from `0`, and `0.1 + 0.2` is 1 ULP from `0.3`.

### The cost

**A tolerance that hid a wrong value**

| tool | complaint | answer |
|---|---|---|
| numpy | [numpy.isclose vs math.isclose](https://github.com/numpy/numpy/issues/10161) (2017, closed): tests pass that should not | [closed](https://github.com/numpy/numpy/issues/10161#issuecomment-5050019140): "I don't think we will change NumPy's behaviour" |
| numpy | [assert_almost_equal has bad behavior (decimals=) (Trac #1543)](https://github.com/numpy/numpy/issues/2140) (2012, closed): `1e-19` passes against `1e-99`, and neighbours at `1e99` fail | a maintainer agreed; the function stays |
| PEP 485 | its author resolved to check his own `allclose` tests for this ([pep-0485.rst L178-L181](https://github.com/python/peps/blob/e003f7d714e00bf9432f4caffe9b7f8e3a69282d/peps/pep-0485.rst?plain=1#L178-L181)) | the default became `0.0` |
| Catch2 | `1e-14 == Approx(1e-15).epsilon(0.01)` once passed ([comment](https://github.com/catchorg/Catch2/issues/1444#issuecomment-439720149), 2018) | the default scale became `0.0` in 2.0.1 ([release-notes.md L1772-L1775](https://github.com/catchorg/Catch2/blob/v3.16.1/docs/release-notes.md?plain=1#L1772-L1775)) |
| Catch2 | [Approx(inf) == everything](https://github.com/catchorg/Catch2/issues/1763) (2019, closed) | fixed in 2.10.0 ([release-notes.md L1231](https://github.com/catchorg/Catch2/blob/v3.16.1/docs/release-notes.md?plain=1#L1231)) |
| AssertJ | [Double.NaN isCloseTo always true](https://github.com/assertj/assertj/issues/984) (2017, closed) | fixed in 2.8.0 and 3.8.0 |

**A default that surprised near zero, or at a large value**

| tool | complaint | answer |
|---|---|---|
| Catch2 | [Approx(0.0) does not approx anything](https://github.com/catchorg/Catch2/issues/1444) (2018, closed) | kept. The documentation now says "We strongly recommend against using `Approx` when writing new code" ([comparing-floating-point-numbers.md L111](https://github.com/catchorg/Catch2/blob/v3.16.1/docs/comparing-floating-point-numbers.md?plain=1#L111)) |
| `float-cmp` | [Need to do something about comparing numbers to zero](https://github.com/mikedilger/float-cmp/issues/13) (2018, closed): a tiny gap is 4.8e18 ULPs | an epsilon was added |
| Jest | [toBeCloseTo() matcher does not handle large numbers as expected](https://github.com/jestjs/jest/issues/5218) (2018, closed as not planned) | "created for decimal numbers, not large numbers" |
| Vitest | [Checking `expect.toBeCloseTo` uses absolute difference, there should be a `expect.toBeRelativelyCloseTo` for checking ratios are close to 1](https://github.com/vitest-dev/vitest/issues/10957) (2026, open) | a maintainer pointed to `expect.extend` |

**A count of decimal places that misled**

| tool | complaint | answer |
|---|---|---|
| pandas | [pd.testing.assert_frame_equal doesn't do precision according to the doc](https://github.com/pandas-dev/pandas/issues/25068) (2019, closed) and [(DOC): Explain the choice of absolute/relative tolerance for check_less_precise in assert_almost_equal](https://github.com/pandas-dev/pandas/issues/21528) (2018, closed): "digits" switched between absolute and relative by size | `check_less_precise` was removed in 2.0.0 ([v2.0.0.rst L944](https://github.com/pandas-dev/pandas/blob/v3.1.2/doc/source/whatsnew/v2.0.0.rst?plain=1#L944)) for `rtol` and `atol` |
| CPython | [Floating point rounding error bug in assertAlmostEqual](https://github.com/python/cpython/issues/117456) (2024, closed) and [unittest: assertAlmostEqual rounding error](https://github.com/python/cpython/issues/74700) (2017, closed) | "not a bug" |

**A container that the form did not reach**

| tool | complaint | answer |
|---|---|---|
| pytest | [TypeError with pytest.approx on nested dictionaries](https://github.com/pytest-dev/pytest/issues/3164) (2018, open) | "expected". A maintainer suggested [`approx` on each item](https://github.com/pytest-dev/pytest/issues/3164#issuecomment-361599821); another would prefer [a new API](https://github.com/pytest-dev/pytest/issues/3164#issuecomment-1167220856) |
| pytest | [`pytest.approx` does not raise in mixed data type nested structures](https://github.com/pytest-dev/pytest/issues/10210) (2022, closed) | fixed in 9.2.0: it now raises |
| pytest | [approx-like behavior for dataclasses](https://github.com/pytest-dev/pytest/issues/6632) (2020, closed) | a user showed `approx` on the field; another said that it helps only when the test builds the instance |
| Jest | [Close comparison between float numbers within objects](https://github.com/jestjs/jest/issues/3654) (2017, closed) | "very specific"; `expect.closeTo` came later ([Add asymmetric matcher expect.closeTo](https://github.com/jestjs/jest/issues/10314) (2020, closed)) |
| polars | [assert_frame_equal no tolerance with pl.List columns](https://github.com/pola-rs/polars/issues/9264) (2023, closed) | closed as completed. 2.2.0 passes a list in a cell (ran) |

**A failure that did not show the gap or the tolerance**

| tool | complaint | answer |
|---|---|---|
| CPython | [unittest's assertAlmostEqual improved error message](https://github.com/python/cpython/issues/74376) (2017, closed) | the gap was added in 3.7 |
| numpy | [ENH: assert_allclose show indices and values of maximum differences on failure](https://github.com/numpy/numpy/issues/28827) (2025, closed) | the 1.17.0 notes added the largest gaps ([1.17.0-notes.rst L378-L384](https://github.com/numpy/numpy/blob/v2.5.5/doc/source/release/1.17.0-notes.rst?plain=1#L378-L384)); 2.4.0 added the index ([2.4.0-notes.rst L453-L459](https://github.com/numpy/numpy/blob/v2.5.5/doc/source/release/2.4.0-notes.rst?plain=1#L453-L459)) |
| pandas | [BUG: assert_frame_equal failure message hides float differences below display.precision](https://github.com/pandas-dev/pandas/issues/71509) (2026, closed): the text showed `1.0` against `1.0` | closed as completed. I did not check the release |
| Rust `approx` | [Give acceptable range on assertion failure](https://github.com/brendanzab/approx/issues/78) (2022, open) | open |
| Hamcrest | [isCloseTo() shows wrong delta in mismatch description](https://github.com/hamcrest/JavaHamcrest/issues/8) (2012, closed) | "correct but misleading"; the text changed |

**A default or a formula that changed between releases**

- numpy 1.12.0 changed the formula of `assert_almost_equal`: "some very delicate tests may fail" ([1.12.0-notes.rst L193-L203](https://github.com/numpy/numpy/blob/v2.5.5/doc/source/release/1.12.0-notes.rst?plain=1#L193-L203)).
- Rust `approx` changed the absolute part of `relative_eq` from epsilon ([lib.rs L274](https://github.com/brendanzab/approx/blob/v0.5.1/src/lib.rs#L274), 0.5.1) to `MIN_POSITIVE`. The 0.7.0 changelog calls it a "bugfix for small values" ([CHANGELOG.md L8](https://github.com/brendanzab/approx/blob/538c90d8d521f9e73059363825a48bef306173f5/CHANGELOG.md?plain=1#L8)).
- Catch2 2.0.1 changed the scale, as above.
- polars 1.31.0 added the two tolerances and read only the right side. In 2.2.0 it takes the larger, on both sides. I read both sources, and found no release note.
- pytest's changelog names no change of `1e-6` or `1e-12` since `approx` joined in 3.0.0 ([changelog.rst L9733](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/changelog.rst?plain=1#L9733)).

**A mistake in the form.** pytest calls `assert approx(actual, expected)` "apparently common", because it always passed. It raises since 7.0.0 ([changelog.rst L3632-L3646](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/changelog.rst?plain=1#L3632-L3646)).

### The use

I counted calls in test files with an AST script, `count.py`: `python -I count.py <clone>...`. "Own" is the share that sets a tolerance.

| project, commit | `approx` | `assert_allclose` | `assert_almost_equal`, one number or an array | `isclose`, `allclose` | `abs(...) < t` | `round(...) ==` | `==` a float literal |
|---|---|---|---|---|---|---|---|
| networkx 3.7, `49ca2290` | 450, own 81% | 40, own 30% | 56, own 71% | 45 | 10 | 15 | 82 |
| pint, `bbbb2451` | 51, own 3% | 5, own 0% | 4 | 22 | 7 | 34 | 50 |
| shapely 2.2.0, `229c71f7` | 42, own 14% | 39, own 0% | 1, and 2 `assertAlmostEqual` | 0 | 0 | 2 | 33 |
| scikit-learn 1.10.0, `6bc0bbcc` | 343, own 20% | 2014, own 26% | 2052, own 25% | 53 | 20 | 0 | 103 |
| scipy 1.18.1, `e4e854ea` | 13, own 46% | 5934, own 52% | 3011, own 17% | 231 | 65 | 1 | 115 |
| statsmodels 0.15.0, `278ff995` | 1 | 5696, own 59% | 1919, own 80% | 75 | 1 | 0 | 32 |
| astropy 8.0.3, `b31ef844` | 3 | 2080, own 35% | 226, own 32% | 719 | 40 | 2 | 347 |
| Home Assistant, `cb8a564a` | 901, own 13% | 0 | 0 | 32 | 43 | 101 | 1525 |

scipy also has 3271 calls of its own `xp_assert_close`, and astropy has 716 of `assert_quantity_allclose`.

- **Inside a container.** A second script, `shape.py`, sorts each `approx` call by what holds it. Home Assistant has 513 of 901 in or around a container: 430 as a dict value, 34 in a tuple, and 49 around a whole list or tuple. Of the rest, 301 stand alone, 45 sit in an argument of a call, and 42 sit in a row of a decorator such as `parametrize`. networkx has 2 of 450, scikit-learn has 4 of 343, and pint has none.
- **No `approx` of six projects sits in a set or as a dict key** (`literal.py`). pytest's object cannot, so this shows no demand either way.
- **The expected value is often no literal.** By purba's rule of a literal it is one in 553 of 901 calls of Home Assistant, 119 of 450 of networkx and 92 of 343 of scikit-learn. It is one in 39 of 51 of pint and 22 of 42 of shapely.
- **The tolerance mostly is one.** That holds for 124 of 126 in Home Assistant, 367 of 367 in networkx and 54 of 72 in scikit-learn.
- **44 calls of Home Assistant sit in a decorator,** such as `parametrize`.

What the pattern misses: a project's own wrapper, and an expected container held in a variable.
What it overcounts: `==` a float literal also takes an echoed setting such as `r["alpha"] == 0.1`, and `abs(...) < t` also takes a real limit.
It counts a bare `isclose` that a file imports from `math` with numpy (3 in Home Assistant).
I read a sample of each form in each project, and not each hit.
Eight files of Home Assistant did not parse under Python 3.13.

### The fit with purba

I read the rules at `1c78b2ab`, and ran no build of purba. The probe of [How does a test compare a float that the code under test computed?](https://github.com/kalonji-tools/purba/issues/1865) ran the refused lines.

| form | [`startswith`, `endswith`, `isinstance`](https://github.com/kalonji-tools/purba/blob/1c78b2ab/docs/decisions/isinstance-takes-a-class-by-its-name-and-startswith-and-endswith-take-an-expected-value.md?plain=1#L35) | [an input inside a container](https://github.com/kalonji-tools/purba/blob/1c78b2ab/docs/decisions/an-input-may-sit-inside-the-expected-list-tuple-set-or-dict.md?plain=1#L32) | [the kit reads only a literal](https://github.com/kalonji-tools/purba/blob/1c78b2ab/docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md?plain=1#L43) |
|---|---|---|---|
| `abs(x - 0.3) < 1e-9`, `round(x, 9) == 0.3` | taken: each is one comparison with a literal | taken, for one number | no piece |
| a call for one number: `math.isclose(x, 0.3)` | needs a change: the list of calls is closed | does not meet it: no container | no piece |
| an object on the expected side: `== approx(0.3)` | does not use it: it is a comparison | needs a change: a call is no literal | fits with literal arguments; refuses a name or `Decimal("0.3")` |
| the object around a container: `== approx([...])` | the same | needs the same change | fits with a literal list |
| an assertion method: `assert_allclose(x, 0.3)` | needs a change: it is no `assert` expression | does not meet it | no piece |
| a tolerance for the whole comparison, as in go-cmp | needs a new form | the expected value stays a literal | not known: no form is sketched |

**A call, as `isinstance` is one**

- The parser takes three calls by name, and no keyword argument ([shape.rs L155-L180](https://github.com/kalonji-tools/purba/blob/1c78b2ab/crates/parsing/src/shape.rs#L155-L180)). So `abs_tol=` needs a second change, and a test against `0` needs `abs_tol=`.
- The expected value can stay a literal, as the argument of `startswith` does. Each tolerance can be a literal too.
- The function is symmetric, so nothing in it says which argument is the reading. purba must pick a side by a rule (a judgement).
- purba already words such a check, as in `to start with 'ann'` ([judge.rs L210-L237](https://github.com/kalonji-tools/purba/blob/1c78b2ab/crates/assertion/src/judge.rs#L210-L237)). So a line could name the tolerance (a judgement).

**An object on the expected side**

- `is_literal` refuses every call ([literal.rs L6-L14](https://github.com/kalonji-tools/purba/blob/1c78b2ab/crates/parsing/src/literal.rs#L6-L14)), so today it is `computed-expected`. That holds at the top and inside a dict.
- The record of the container lets a name stand where a case gives a literal. The object could stand in the same places, but not as a set item or a dict key, unless it has a hash (a judgement).
- A case must give a literal too. So `case(expect=approx(0.3))` needs its own answer.
- The kit says that a piece hands data, and never a live object ([record L49](https://github.com/kalonji-tools/purba/blob/1c78b2ab/docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md?plain=1#L49)). An object whose `__eq__` decides is live in the case's process. Whether that is an exception is open (a judgement).
- `==` fails when a bool meets a value that is not a bool, at the same place ([judge.rs L40-L82](https://github.com/kalonji-tools/purba/blob/1c78b2ab/crates/assertion/src/judge.rs#L40-L82), [record L36-L39](https://github.com/kalonji-tools/purba/blob/1c78b2ab/docs/decisions/a-bool-equals-only-a-bool-in-an-expectation.md?plain=1#L36-L39)). So a reading `True` would fail against the object, where pytest passes `True == approx(1.0)` (read, and not run).
- purba prints the `repr` of both sides whole ([judge.rs L241-L260](https://github.com/kalonji-tools/purba/blob/1c78b2ab/crates/assertion/src/judge.rs#L241-L260)). A `repr` such as `0.3 ± 3.0e-07` would show the tolerance, and nothing would show the gap (a judgement).
- The piece must also answer the 15 rows of the kit's checklist ([record L57-L75](https://github.com/kalonji-tools/purba/blob/1c78b2ab/docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md?plain=1#L57-L75)).

**For and against each form, from the evidence above**

| form | evidence for | evidence against |
|---|---|---|
| a call for one number | the standard library has it, with a stated reason for its default. It reads `Decimal` against `float`. Most `approx` calls of the numeric projects hold one number | it reaches no container. It fails against `0` by default. It raises for a complex number and an array. Under pytest its failure shows no tolerance. The expected value is often no literal |
| an object on the expected side | it reaches any depth but a set item or a dict key. 464 of the 901 `approx` calls of Home Assistant (51%) are an item of a dict or a tuple. Jest and RSpec added the same | pytest still draws reports on nested containers and mixed types. A failed item shows no gap. The expected value is often no literal |

**What the two issues say, and the evidence**

- #1865 says that the object "works at any depth". That holds for a dict value, a list, a tuple and a dataclass field, and not for a set item or a dict key.
- #1865 lists "a wide tolerance can hide a wrong value" against the object alone. The same holds for `abs_tol=`, `abs(...) < t` and `round(...)`, as the table of #1865 shows for the last two.
- #1865 lists "no new name" for `math.isclose`. The name is known, and its default still fails each value but `0` itself against `0`.

### Gaps

- I ran no tool outside Python. Its behaviour comes from its source and its documentation.
- I probed one Python, 3.13.13 with a GIL. #1865 ran 3.12.14. I tried no free-threaded build.
- I searched the trackers by words in titles, with a few searches of bodies. The list of complaints is a sample, and not a full count.
- I found no stated reason for the defaults of `assertAlmostEqual`, `assert_allclose`, pandas, polars and dirty-equals. An older mailing list may hold one, and I did not search any.
- I did not check what a failure of go-cmp shows, or how Catch2 and the two Rust crates treat a container.
- The count of a numpy form "in a container" sees only a literal list, so I left it out of the table.
- I read dirty-equals, PyHamcrest and assertpy at a later commit than the released version that I ran.
- I did not look at PyTorch, JAX, testfixtures, syrupy or pytest-regressions.
