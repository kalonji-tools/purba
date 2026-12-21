# How test runners make the pieces of a test fit together, and which pairs each refuses

This file answers [#1332](https://github.com/kalonji-tools/purba/issues/1332).
It is never merged.

## Answer

No surveyed runner judges every pair of pieces. Each refuses a few pairs, and lets the rest run.
Most pairs that a runner refuses are two declarations that it reads at one time.
Examples are two parametrizations of one argument, a mark on a fixture, and a case that does not match the parameters.
pytest refuses such a pair at collection, and one collection error stops the whole session before any test runs (p04).
rstest refuses such a pair at compile time (r01, r02, r03, r06, r08).
Playwright Test refuses a test that asks for an unknown fixture at load time, and then runs no test at all (pw02).
vitest refuses a file that carries an unknown tag or a removed signature, and runs the other files (v05, v11).
JUnit warns at discovery about two competing test annotations, and then runs both (J01).
ward refuses one pair, two `each` of unequal length, and it does so by an uncaught crash before the run (w03).

The pairs that runners keep in silence are mostly pairs of pieces that set how a test runs.
Skip wins over an expected failure in pytest, vitest and Playwright, in either order (p01, v02, pw05).
In ward the upper decorator wins, because skip and xfail write the same slot (w01).
An expected failure absorbs an expected raise that saw no raise in pytest, ward, vitest and Playwright (p02, w02, v04, pw04). Only pytest can narrow this, with `xfail(raises=…)`.
pytest's xfail also absorbs a fixture that broke, and ward's xfail does not (p17, w07).
vitest runs the body of a test marked both `.only` and `.skip`, and never runs the body of a `.todo` (v01, v03).
JUnit's `@Disabled` hides the configuration error of a parameterized test with no source (J02).

Two runners register a tag with its meaning.
pytest registers a marker in `markers` with an optional description. An unknown marker warns, and refuses only under `strict_markers` or `strict` (p08).
vitest has required each tag in its config since 4.1, by default, and refuses a file that carries an unknown tag (v05). Its error lists every registered tag with its description.
Neither runner requires the description, and neither names the nearest tag (p08b, v05).
JUnit and Playwright check only the syntax of a tag (J03, pw01). ward checks nothing, and a string in place of a list becomes a set of letters (w11). rstest has no tag.

The tiers: [A] a probe in this file ran it, or a line of code or documentation at the cited version says it. [B] a primary source says it, but no probe ran it, or it rests on what a listing does not hold. [C] not established. A claim marked "judgment" is my reading, not a measurement.

### The pairs, across the runners

"Before" means before the first test of the session runs: collection, discovery, compile or load. "File" means at the collection of one file, while other files still run. "During" means at the setup or the call of that one test.

| pair of pieces | pytest 9.2.0 | JUnit 6.1.3 | rstest 0.29.1 | ward 0.68.0b0 | vitest 5.1.2 | Playwright 1.65.1 |
|---|---|---|---|---|---|---|
| skip + expected failure | keeps skip, during (p01) | no expected failure | no expected failure | keeps the upper one, at import (w01) | keeps skip, file (v02) | keeps skip, during (pw05) |
| expected failure + an expected raise that saw no raise | keeps xfail, during; `raises=` makes it fail (p02) | no expected failure | no expected failure | keeps xfail, during (w02) | keeps fails, during (v04) | keeps fail, during (pw04) |
| expected failure + a fixture that breaks | keeps xfail, during (p17) | no expected failure | no expected failure | the test fails, during (w07) | not probed | not probed |
| skip + an input that is broken | keeps skip; the fixture never runs (p17) | keeps `@Disabled` over a missing source (J02) | not probed | keeps skip (w07) | not probed | not probed |
| a mark on a fixture | **refuses**, before (p06) | no such slot | **warns**, compile; the mark does nothing (r11) | ignores the mark (w06) | no such slot | no such slot |
| two pieces that each make a test | no such pair | **warns**, before; runs both (J01) | **refuses** `#[test]` above `#[rstest]`, compile; one test below it (r08, r07) | no such pair | keeps `.only` over `.skip`, and `.todo` over a body, file (v01, v03) | not probed |
| the same piece twice | keeps the inner xfail or skipif (p23); **refuses** two parametrizations of one argument and `@fixture` twice, before (p05, p20) | not probed | **warns** that the second is unused; keeps the first `ignore`, but checks the second `should_panic`'s message (r16b, r18, r19); **refuses** `#[case]` and `#[values]` on one argument (r03) | skip and xfail share one slot, and the upper wins (w01) | not probed | not probed |
| parametrization + a fixture of the same name | keeps the case value, before (p03) | not probed | not probed | keeps `@using` over the default (w10) | not probed | not probed |
| parametrization + a test that lacks the parameter | **refuses**, before (p04) | keeps the first columns; `STRICT` fails the case, during (J06) | **refuses** a case that does not match, compile (r01) | crashes before the run on unequal `each` (w03) | not probed | no built-in parametrization |
| parametrization + a fixture in the same test | not probed | not probed | not probed | runs (w04) | `.each`: the test fails, during; `.for` runs (v09) | no built-in parametrization |
| a test asks for an input that no fixture supplies | the test errors at setup; `--collect-only` lists it (p07) | the test fails, during (J05) | **refuses**, compile (r09) | the test fails, during (w12) | passes `undefined` in silence (v09) | **refuses** the run, before (pw02) |
| a tag + a name that no registry holds | **warns**, before; **refuses** under strict (p08) | no registry; runs (J03) | no tag | no registry; runs (w09) | **refuses** the file (v05) | no registry; runs, but the tag needs `@` (pw01) |
| a filter + a misspelled tag | selects nothing, exit 5; **refuses** under strict (p08c) | selects nothing, exit 0 (J03) | no tag | selects nothing, exit 3 (w09) | **refuses** the run (v05) | "No tests found", exit 1 (pw06) |

### Tags: how each runner registers one

| runner | where a test carries a tag | the registry | does a registered tag carry its meaning? | a test carries an unknown tag | a filter names an unknown tag | the error names |
|---|---|---|---|---|---|---|
| pytest 9.2.0 | `@pytest.mark.slow` | `markers = ["slow: <description>"]`, or `config.addinivalue_line` in a hook | optional: "everything past the `:` … is an optional description"; `--markers` prints it | warning by default; collection error under `strict_markers` or `strict` | `-m slwo` selects nothing; usage error under strict | ``'slwo' not found in `markers` configuration option``: no list, no nearest |
| JUnit 6.1.3 | `@Tag("slow")` | none | — | any name with valid syntax is a tag; bad syntax warns, and the tag is dropped | `--include-tag slwo` selects nothing | — |
| rstest 0.29.1 | no tag | — | — | — | — | — |
| ward 0.68.0b0 | `@test("…", tags=["slow"])` | none | — | runs; nothing checks it | `--tags slwo` selects nothing, exit 3 | — |
| vitest 5.1.2 | `{ tags: ['slow'] }`, a `describe`'s tags, or a `@module-tag slow` comment | `test.tags: [{ name, description?, timeout?, retry?, skip?, fails?, priority? }]` | optional `description`; `--list-tags` prints it | refuses the file (`strictTags`, default `true`) | refuses the run, even with `--no-strict-tags` | every registered tag, each with its description: no nearest |
| Playwright 1.65.1 | `{ tag: '@slow' }`, or `@slow` in the title | none | — | any name that starts with `@` | `--grep @slwo` finds no test, exit 1 | — |

## 1. pytest

pytest 9.2.0 on CPython 3.12.15, `$S/venvs/pytest/bin/python -I -m pytest -p no:cacheprovider` (Appendix A) [A].

The pieces: a mark (`@pytest.mark.<name>`, which is a tag when the name is the project's own), a skip (`skip`, `skipif`), an expected failure (`xfail`), a parametrization (`parametrize`, `pytest.param`), a fixture (`@pytest.fixture`, an argument, `usefixtures`), and an expected raise (`with pytest.raises`).

**Before the run means collection.** A collection error interrupts the session before any test runs: `if session.testsfailed and not …continue_on_collection_errors: raise session.Interrupted(…)` ([main.py L400-L404](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/main.py#L400-L404)) [A].
In p04, `test_ok.py` holds a passing test, and the run printed `Interrupted: 1 error during collection` and `1 error in 0.07s`, exit 2 [A].
`--continue-on-collection-errors` runs the other files: `1 passed, 1 error`, exit 1 (p04b) [A]. The refused file still does not run.
**During the run means setup or call.** pytest evaluates skip and xfail marks in `pytest_runtest_setup`, skip first ([skipping.py L247-L255](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/skipping.py#L247-L255)) [A].

### 1a. The pairs pytest refuses, warns about, or keeps one of

| pair | what pytest does | when | evidence |
|---|---|---|---|
| any mark + a fixture, in either order | **refuses**: `Marks cannot be applied to fixtures.` A tag, `skip` and `usefixtures` alike | before | p06; [structures.py L517-L521](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/mark/structures.py#L517-L521), [fixtures.py L1443-L1447](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/fixtures.py#L1443-L1447) [A] |
| `@pytest.fixture` + `@pytest.fixture` | **refuses**: `@pytest.fixture is being applied more than once to the same function 'f'` | before | p20; [fixtures.py L1438-L1441](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/fixtures.py#L1438-L1441) [A] |
| `parametrize("x")` + `parametrize("x")` | **refuses**: `duplicate parametrization of 'x'` | before | p05; [python.py L1194-L1198](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/python.py#L1194-L1198) [A] |
| `parametrize("y")` + a test that takes no `y` | **refuses**: `In test_p.py::test_x: function uses no argument 'y'` | before | p04; [python.py L1585-L1599](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/python.py#L1585-L1599) [A] |
| `pytest.param(…, marks=usefixtures(…))` | **refuses**: `pytest.param cannot add pytest.mark.usefixtures` | before | p22; [structures.py L131-L135](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/mark/structures.py#L131-L135) [A] |
| an unknown mark (a misspelled tag) | **warns**: `PytestUnknownMarkWarning: Unknown pytest.mark.slwo - is this a typo?`; **refuses** under `--strict-markers` or `strict = true` | before | p08; [structures.py L643-L658](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/mark/structures.py#L643-L658) [A] |
| `-m` + a tag that no marker registers | selects nothing: `1 deselected`, exit 5; under strict, **refuses**: `Unknown marker(s) in '-m' expression: slwo`, exit 4 | before | p08c; [mark/\_\_init\_\_.py L296-L316](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/mark/__init__.py#L296-L316) [A] |
| `usefixtures()` with no name | **warns**: `usefixtures() in test_p.py::test_a without arguments has no effect` | before: the warning names the line, not the test (judgment) | p14; [fixtures.py L1960-L1968](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/fixtures.py#L1960-L1968) [A] |
| parametrize + a fixture of the same name | keeps the case value; the fixture never runs; no warning, even under `-W error` | before | p03; [fixtures.rst L1848-L1881](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/how-to/fixtures.rst?plain=1#L1848-L1881) [A] |
| skip + xfail, in either order | keeps skip, even over `xfail(strict=True)` | during | p01; [skipping.py L247-L255](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/skipping.py#L247-L255) [A] |
| skip + a fixture that raises | keeps skip; the fixture never runs | during | p17 [A] |
| xfail + a fixture that raises | keeps xfail: `XFAIL at setup of test_p.py::test_xfail`, also under `strict=True` | during | p17; [skipping.py L288-L302](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/skipping.py#L288-L302): any `call.excinfo`, so setup too [A] |
| xfail + a `pytest.raises` that sees no raise | keeps xfail: `XFAIL test_p.py::test_xfail_absorbs_did_not_raise` | during | p02 [A] |
| `xfail(raises=ValueError)` + a `pytest.raises` that sees no raise | the test fails: `Failed: DID NOT RAISE ValueError` | during | p02; [skipping.py L289-L304](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/skipping.py#L289-L304) [A] |
| xfail + xfail; skipif + skipif | keeps the inner one, the mark nearest the `def`: `[XPASS(strict)] inner`, `SKIPPED … inner` | during | p23 [A]. `evaluate_xfail_marks` returns the first mark that applies ([skipping.py L214-L240](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/skipping.py#L214-L240)), and `store_mark` appends each mark as it is applied, inner first ([structures.py L525](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/mark/structures.py#L525)) (judgment from the two lines) |
| skip on the test + xfail on one case | keeps skip for every case | during | p15 [A] |

```text
$ cat test_above.py            # p06, one of three files, in part
@pytest.mark.skip(reason="r")
@pytest.fixture
def f():
    return 1
$ pytest -q -rA
ERROR test_above.py - Failed: Marks cannot be applied to fixtures.
ERROR test_below.py - Failed: Marks cannot be applied to fixtures.
ERROR test_tag.py - Failed: Marks cannot be applied to fixtures.
!!!!!!!!!!!!!!!!!!! Interrupted: 3 errors during collection !!!!!!!!!!!!!!!!!!!!
exit 2
```

- **The documentation lags the code.** "Marks can only be applied to tests, having no effect on fixtures" ([mark.rst L30-L31](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/how-to/mark.rst?plain=1#L30-L31)) [A]. pytest 9.2.0 refuses such a mark instead (p06) [A].

### 1b. The pairs pytest runs

- skip + parametrize: each case is skipped (p15) [A].
- `xfail(strict=True)` + a `pytest.raises` that catches its raise: the test passes, so strict xfail fails it, `[XPASS(strict)]` (p02) [A]. This is xfail's own rule, not a rule of the pair.
- `xfail(run=False)`: the test is not run, `XFAIL … [NOTRUN]` (p21) [A].

### 1c. Misuse of one piece that pytest catches

| misuse | what pytest does | when | evidence |
|---|---|---|---|
| `@pytest.mark.parametrise` | **refuses**: `Unknown 'parametrise' mark, did you mean 'parametrize'?`; this check ignores strict | before | p09; [structures.py L639-L641](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/mark/structures.py#L639-L641) [A] |
| an empty parameter set | skips: `got empty parameter set for (x)`; **refuses** under `empty_parameter_set_mark = fail_at_collect` | before | p10; [reference.rst L1578-L1586](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/reference/reference.rst?plain=1#L1578-L1586) [A] |
| two cases with the same id | renames them `a0` and `a1`; **refuses** under `strict_parametrization_ids` | before | p11; [reference.rst L2523](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/reference/reference.rst?plain=1#L2523) [A] |
| an xfail that passes | `XPASS`, exit 0; fails under `strict_xfail` | during | p12; [reference.rst L2575](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/reference/reference.rst?plain=1#L2575) [A] |
| `skipif(True)` with no reason | the test errors: `you need to specify reason=STRING when using booleans as conditions`; `--collect-only` lists it | during | p18 [A] |
| `pytest.raises()` with nothing to match | the test fails: `ValueError: You must specify at least one parameter to match on.` | during | p16; [raises.py L621-L622](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/raises.py#L621-L622) [A] |
| `pytest.raises(42)` | the test fails: `TypeError: Expected a BaseException type, but got 'int'` | during | p16 [A] |
| `pytest.raises(ValueError, match="")` | **warns**: `matching against an empty string will *always* pass`; the test passes | during | p16; [raises.py L382-L390](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/raises.py#L382-L390) [A] |
| `pytest.raises(Exception)` around a `KeyError` | passes, with no warning | — | p16 [A] |
| a test that returns a value | **warns**: `PytestReturnNotNoneWarning` | during | p19 [A] |
| a fixture named `test_fx` | not collected as a test; no warning | before | p13; [python.py L389-L396](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/python.py#L389-L396) [A] |
| a fixture name that no fixture defines | the test errors at setup: `fixture 'missing' not found`; `--collect-only` lists all 3 tests, exit 0 | during | p07 [A] |

- **`strict = true` turns on four checks at once.** It enables `strict_config`, `strict_markers`, `strict_parametrization_ids` and `strict_xfail`, and future strictness options too ([reference.rst L2437-L2471](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/reference/reference.rst?plain=1#L2437-L2471)) [A]. It is new in 9.0 [A].

## 2. JUnit Jupiter

JUnit Jupiter 6.1.3 through `junit-platform-console-standalone-6.1.3.jar`, and 5.14.5 through `…-1.14.5.jar`, on OpenJDK 21.0.13.1 (Appendix A) [A].
Every probe gave the same verdict on both versions (J01-J07) [A]. 5.14.5 is the last release of the JUnit 5 line that Maven Central lists (Appendix C).

The pieces: `@Test`, `@ParameterizedTest` with a source, `@RepeatedTest`, `@TestFactory`, `@Disabled` (a skip), `@Tag`, a method parameter that a `ParameterResolver` supplies (the fixture), and `assertThrows` (an expected raise, in the body).
**JUnit has no expected failure.** The package `org.junit.jupiter.api` at r6.1.3 holds no such annotation ([the package](https://github.com/junit-team/junit-framework/tree/r6.1.3/junit-jupiter-api/src/main/java/org/junit/jupiter/api)) [B: an absence in a listing].

**Before the run means discovery.** An engine reports a "discovery issue" with a severity of INFO, WARNING or ERROR. An issue at or above the critical severity stops the engine's tests, and the default critical severity is ERROR ([discovery-issues.adoc L20-L30](https://github.com/junit-team/junit-framework/blob/r6.1.3/documentation/modules/ROOT/pages/running-tests/discovery-issues.adoc?plain=1#L20-L30)) [A].
Each issue in the probes below is a WARNING, so the run went on (J01, J03, J04) [A].
**The check of a source, an arity or a resolver is during the run.** A parameterized test's configuration error fails that test when it runs (J02, J06) [A].

### 2a. The pairs JUnit refuses, warns about, or keeps one of

| pair | what JUnit does | when | evidence |
|---|---|---|---|
| `@Test` + `@RepeatedTest(2)` | **warns**: `Possible configuration error: method [...] resulted in multiple TestDescriptors [...]`; runs both: one plain test and 2 repetitions | before | J01; [MethodSelectorResolver.java L114-L124](https://github.com/junit-team/junit-framework/blob/r6.1.3/junit-jupiter-engine/src/main/java/org/junit/jupiter/engine/discovery/MethodSelectorResolver.java#L114-L124) [A] |
| `@Test` + `@ParameterizedTest` on `m(int x)` | **warns** the same; runs both; the `@Test` copy fails: `No ParameterResolver registered for parameter [int x]` | before, then during | J01 [A] |
| `@Disabled` + `@ParameterizedTest` with no source | keeps `@Disabled`: `disabledNoSource(int) ↷ off`; the configuration error never shows | during | J02 [A] |
| `@Tag("very slow")` + a test | **warns**: `Invalid tag syntax in @Tag("very slow") … Tag will be ignored.`; the test runs with no tag | before | J03; [JupiterTestDescriptor.java L108-L124](https://github.com/junit-team/junit-framework/blob/r6.1.3/junit-jupiter-engine/src/main/java/org/junit/jupiter/engine/descriptor/JupiterTestDescriptor.java#L108-L124) [A] |
| `@ParameterizedTest` + a `@CsvSource` row with more columns than parameters | keeps the first columns, in silence: `[1] a = "1" ✔`; `argumentCountValidation = STRICT` fails the case | during | J06; [ParameterizedTest.java L362-L381](https://github.com/junit-team/junit-framework/blob/r6.1.3/junit-jupiter-params/src/main/java/org/junit/jupiter/params/ParameterizedTest.java#L362-L381) [A] |
| any WARNING + `junit.platform.discovery.issue.severity.critical=warning` | **refuses** the engine: `encountered 3 critical issues during test discovery`; `0 tests started`, exit 1 | before | J04b; [LauncherConstants.java L227-L251](https://github.com/junit-team/junit-framework/blob/r6.1.3/junit-platform-launcher/src/main/java/org/junit/platform/launcher/LauncherConstants.java#L227-L251) [A] |

```text
$ cat J01CompetingTest.java    # in part
@Test
@RepeatedTest(2)
void testAndRepeated() {}
$ java -jar console.jar execute -cp classes --select-class probe.J01CompetingTest
(1) [WARNING] Possible configuration error: method [void probe.J01CompetingTest.testAndRepeated()] resulted in multiple TestDescriptors [...TestTemplateTestDescriptor, ...TestMethodTestDescriptor]. This is typically the result of annotating a method with multiple competing annotations such as @Test, @RepeatedTest, @ParameterizedTest, @TestFactory, etc.
│     ├─ testAndRepeated() ✔
│     ├─ testAndRepeated() ✔
│     │  ├─ repetition 1 of 2 ✔
│     │  └─ repetition 2 of 2 ✔
```

### 2b. Misuse of one piece that JUnit catches

| misuse | what JUnit does | when | evidence |
|---|---|---|---|
| `@Test` on a private, a static or a non-`void` method | **warns**: `@Test method '…' must not be private. It will not be executed.`; the method does not run | before | J04; [IsTestableMethod.java L55-L78](https://github.com/junit-team/junit-framework/blob/r6.1.3/junit-jupiter-engine/src/main/java/org/junit/jupiter/engine/discovery/predicates/IsTestableMethod.java#L55-L78) [A] |
| `@ParameterizedTest` with no source | the test fails: `Configuration error: You must configure at least one arguments source` | during | J02; [ParameterizedInvocationContextProvider.java L63-L69](https://github.com/junit-team/junit-framework/blob/r6.1.3/junit-jupiter-params/src/main/java/org/junit/jupiter/params/ParameterizedInvocationContextProvider.java#L63-L69) [A] |
| `@MethodSource("nosuch")` | the test fails: `Could not find factory method [nosuch]` | during | J06 [A] |
| `@ValueSource(ints = {})` | the test fails: `Exactly one type of input must be provided in the @ValueSource annotation, but there were 0` | during | J06 [A] |
| `@RepeatedTest(0)` | the test fails: `must be declared with a positive 'value'` | during | J07 [A] |
| a parameter that no resolver supplies | the test fails: `ParameterResolutionException` | during | J05 [A] |
| `assertThrows(IllegalStateException.class, () -> {})` | the test fails: `Expected java.lang.IllegalStateException to be thrown, but nothing was thrown.` | during | J07 [A] |
| `assertThrows(Exception.class, …)` around an `IllegalStateException` | passes, with no warning | — | J07 [A] |
| `--include-tag slwo` | selects nothing: `0 tests found`, exit 0 | before | J03b [A] |

## 3. rstest, on top of Rust's libtest

rstest 0.29.1 on cargo and rustc 1.95.0, each probe a file of `tests/` run with `cargo test -q --test <name> -- --include-ignored` (Appendix A) [A].

The pieces: `#[rstest]`, `#[case(…)]` with a `#[case]` argument, `#[values(…)]`, a fixture (a `#[fixture]` function, matched to an argument by name), `#[timeout(…)]`, and from libtest `#[test]`, `#[should_panic]` (an expected raise) and `#[ignore]` (a skip).
**rstest has no tag and no expected failure.** Its list of attributes names neither ([lib.rs L602-L622](https://github.com/la10736/rstest/blob/v0.29.1/rstest/src/lib.rs#L602-L622)) [B: an absence in a listing].
rstest's own `#[ignore]` on an argument means "ignore an argument used by a custom test function" ([lib.rs L621](https://github.com/la10736/rstest/blob/v0.29.1/rstest/src/lib.rs#L621)), so the word names two pieces [A].

**Before the run means compile time.** The macro emits each error it finds as a `compile_error!` ([error.rs L27-L37](https://github.com/la10736/rstest/blob/v0.29.1/rstest_macros/src/error.rs#L27-L37)) [A]. A compile error stops the test binary; each probe is its own binary, so one probe's error stops only its own run (Appendix A) [A].

### 3a. The pairs rstest and libtest refuse, warn about, or keep one of

| pair | what happens | when | evidence |
|---|---|---|---|
| `#[case]` + `#[values(2, 3)]` on one argument | **refuses**: `Duplicate argument: 'x' is already defined.` | compile | r03; [error.rs L230-L254](https://github.com/la10736/rstest/blob/v0.29.1/rstest_macros/src/error.rs#L230-L254) [A] |
| `#[case(1, 2)]` + one `#[case]` argument | **refuses**: `Wrong case signature: should match the given parameters list.` | compile | r01; [error.rs L274-L282](https://github.com/la10736/rstest/blob/v0.29.1/rstest_macros/src/error.rs#L274-L282) [A] |
| a `#[case]` argument + no `#[case(…)]` | **refuses**: `No cases for this argument.` | compile | r02; [error.rs L364-L373](https://github.com/la10736/rstest/blob/v0.29.1/rstest_macros/src/error.rs#L364-L373) [A] |
| `#[should_panic]` + a test that returns `Result` | **refuses** (libtest): ``functions using `#[should_panic]` must return `()` ``, with and without rstest | compile | r06, r17; [test.rs L577-L579](https://github.com/rust-lang/rust/blob/1.95.0/compiler/rustc_builtin_macros/src/test.rs#L577-L579) [A] |
| `#[test]` above `#[rstest]` | **refuses** (libtest): `functions used as tests can not have any arguments` | compile | r08; [test.rs L573-L575](https://github.com/rust-lang/rust/blob/1.95.0/compiler/rustc_builtin_macros/src/test.rs#L573-L575) [A] |
| an argument that names no fixture | **refuses**: ``error[E0433]: cannot find module or crate `missing` in this scope`` | compile | r09 [A] |
| `#[ignore]` or `#[should_panic]` + a `#[fixture]` | **warns**: `` `#[ignore]` attribute cannot be used on inherent methods ``, "will become a hard error in a future release"; the marks do nothing: the test that uses both fixtures runs and passes, `1 passed; 0 failed; 0 ignored` | compile | r11, r11b [A] |
| `#[should_panic]` + `#[should_panic(expected = "boom")]` | **warns** `unused attribute` on the second; yet the test checks the second's message. A panic of "bang" fails: `expected substring: "boom"` | compile, then during | r13, r18; the same in plain libtest, r19 [A] |
| `#[ignore = "a"]` + `#[ignore = "b"]` | **warns** `unused attribute` on the second; keeps the first: `test ignored_twice ... ignored, a` | compile | r16, r16b [A] |
| `#[timeout(50ms)]` + a bare `#[should_panic]` | keeps `should_panic`: the timeout's panic counts as the expected panic, and the test passes | during | r10; [timeout.rs L28](https://github.com/la10736/rstest/blob/v0.29.1/rstest/src/timeout.rs#L28) [A] |
| `#[should_panic]` placed above the first `#[case]` | applies to that case only; the next case fails | compile | r05; "Every function's attributes that preceding a `#[case]` attribute will be used in this test case" ([lib.rs L838-L842](https://github.com/la10736/rstest/blob/v0.29.1/rstest/src/lib.rs#L838-L842)) [A] |

```text
$ cat tests/r10_timeout_should_panic.rs    # in part
#[rstest]
#[timeout(Duration::from_millis(50))]
#[should_panic]
fn slow_but_expected_to_panic() { std::thread::sleep(Duration::from_millis(500)); }
$ cargo test -q --test r10_timeout_should_panic -- --include-ignored
slow_expected_boom --- FAILED
 note: panic did not contain expected string
      panic message: "Timeout 50ms expired"
 expected substring: "boom"
test result: FAILED. 1 passed; 1 failed; …
```

The passing test is `slow_but_expected_to_panic`. The failing one carries `#[should_panic(expected = "boom")]` (r10) [A].

- **For two `should_panic`, rustc's warning calls unused the attribute that the run uses.** The warning points at line 3, `#[should_panic(expected = "boom")]`, as unused. The run then checks "boom" (r19) [A]:

  ```text
  $ cargo test --test r19_libtest_should_panic_twice_bang
  warning: unused attribute
   --> tests/r19_libtest_should_panic_twice_bang.rs:3:1
  test plain_twice_bang - should panic ... FAILED
        panic message: "bang"
   expected substring: "boom"
  ```

### 3b. The pairs rstest runs

- `#[case]` × `#[values]` on two arguments: the product, `product::case_1::y_1_10` and 5 more (r04) [A].
- `#[test]` below the cases of `#[rstest]`: one test. An attribute whose path ends in `test` "replaces the default `#[test]` attribute" ([lib.rs L1316-L1320](https://github.com/la10736/rstest/blob/v0.29.1/rstest/src/lib.rs#L1316-L1320)) (r07) [A].
- `#[ignore]` + `#[should_panic]`: with `--include-ignored`, the test runs, panics and passes (r14) [A].
- `#[timeout]` + `#[should_panic(expected = "boom")]`: the message check catches the timeout, and the test fails (r10) [A].

### 3c. Misuse of one piece

- **`#[values()]` gives no test, in silence.** `running 0 tests`, `0 filtered out`, exit 0, no warning (r12) [A].
- **`#[should_panic(expected = "boom")]` over a panic of "bang"** fails the test, during the run (r15) [A].

## 4. ward

ward 0.68.0b0 on CPython 3.12.15, `$S/venvs/ward/bin/python -I -m ward --progress-style none` (Appendix A) [A].
**ward is archived.** GitHub marks `darrenburns/ward` archived, and its last release is from 2023-12-18 (Appendix C) [A]. I keep it because its fixture sits in a typed default, as purba's `use(…)` does (judgment).

The pieces: `@test("description", tags=[…])`, `@skip(reason, when=…)`, `@xfail(reason, when=…)`, `each(…)` in a default (the parametrization), a fixture as a default or through `@using(…)`, and `with raises(…)` in the body.

### 4a. The pairs ward refuses, or keeps one of

| pair | what ward does | when | evidence |
|---|---|---|---|
| `@skip` + `@xfail` | keeps the upper decorator: `XFAI … xfail above skip`, `SKIP … skip above xfail`. Both write the one `ward_meta.marker` slot | at import | w01; [testing.py L89-L93](https://github.com/darrenburns/ward/blob/f41c6164f3923660e3b03c3797913fab23496699/ward/testing.py#L89-L93), [L126-L129](https://github.com/darrenburns/ward/blob/f41c6164f3923660e3b03c3797913fab23496699/ward/testing.py#L126-L129) [A] |
| `each(1, 2)` + `each(1, 2, 3)` | **refuses** by a crash: a traceback ending in `ParameterisationError`, exit 1, no test runs, `--dry-run` too | before | w03 [A]. The run counts the cases for its header before it runs any test ([\_run.py L216-L218](https://github.com/darrenburns/ward/blob/f41c6164f3923660e3b03c3797913fab23496699/ward/_run.py#L216-L218), [\_suite.py L26-L30](https://github.com/darrenburns/ward/blob/f41c6164f3923660e3b03c3797913fab23496699/ward/_suite.py#L26-L30)). The handler that would fail only this test ([\_suite.py L57-L58](https://github.com/darrenburns/ward/blob/f41c6164f3923660e3b03c3797913fab23496699/ward/_suite.py#L57-L58)) is never reached (judgment from the lines) |
| `@xfail` + a `raises` that sees no raise | keeps xfail: `XFAI … xfail absorbs a raises that saw no raise` | during | w02; [testing.py L212-L217](https://github.com/darrenburns/ward/blob/f41c6164f3923660e3b03c3797913fab23496699/ward/testing.py#L212-L217) [A] |
| `@xfail` + a fixture that raises | the test fails: `FixtureError: Unable to resolve fixture 'broken'` | during | w07; [testing.py L203-L205](https://github.com/darrenburns/ward/blob/f41c6164f3923660e3b03c3797913fab23496699/ward/testing.py#L203-L205) [A] |
| `@skip` + a fixture that raises | keeps skip; the fixture never runs | during | w07; [testing.py L190-L193](https://github.com/darrenburns/ward/blob/f41c6164f3923660e3b03c3797913fab23496699/ward/testing.py#L190-L193) [A] |
| `@skip` or `@xfail` + `@fixture` | ignores the mark; the test that uses both fixtures passes | — | w06 [A] |
| `@using(x=a)` + a default `x=b` | keeps `@using`, in silence: the test sees `a` | during | w10; [testing.py L585-L590](https://github.com/darrenburns/ward/blob/f41c6164f3923660e3b03c3797913fab23496699/ward/testing.py#L585-L590) [A] |
| a default that is a plain function, not a fixture | passes the function itself, in silence | during | w05; [testing.py L543-L548](https://github.com/darrenburns/ward/blob/f41c6164f3923660e3b03c3797913fab23496699/ward/testing.py#L543-L548) [A] |

### 4b. The pairs ward runs

- `each` + a fixture beside it, and `each` of fixtures: 4 cases pass (w04) [A].

### 4c. Misuse of one piece

- **An xfail that passes fails the session.** `XPAS … xfail that passes`, exit 1 (w08); `will_fail_session` holds `FAIL` and `XPASS` ([testing.py L477-L479](https://github.com/darrenburns/ward/blob/f41c6164f3923660e3b03c3797913fab23496699/ward/testing.py#L477-L479)) [A].
- **`tags="slow"` becomes four tags of one letter.** `--tags s` selects the test, and `--tags slow` finds 0 tests, exit 3 (w11) [A]. The tag expression tests `self.name in set(values)` ([model.py L58-L60](https://github.com/cucumber/tag-expressions/blob/v4.1.0/python/cucumber_tag_expressions/model.py#L58-L60)), and `set("slow")` is a set of letters (judgment from the line).
- **A test parameter with no default fails when it runs:** `TypeError: _() missing 1 required positional argument: 'x'` (w12) [A].

## 5. vitest

vitest 5.1.2 on node v24.22.3, `vitest run --root . --reporter=verbose`, with `globals: true` (Appendix A) [A].

The pieces: `test`; the chained modifiers `.skip`, `.only`, `.todo`, `.fails` and `.concurrent` ([suite.ts L951](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/runtime/runner/suite.ts#L951)); `.skipIf` and `.runIf`; an options object (`skip`, `fails`, `tags`, `timeout`, `retry`); `.each` and `.for` (the parametrization); a fixture through `test.extend`, named in a destructured first argument; and `expect(…).toThrow()` in the body.

**The check sits at the collection of each file.** vitest imports a file, and each call of `test()` builds a task then ([suite.ts L314-L343](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/runtime/runner/suite.ts#L314-L343)) [A]. An error there fails that file, and the other files still run (v05, v11) [A].
**One precedence line settles four pairs.** `mode: options.only ? 'only' : options.skip ? 'skip' : options.todo ? 'todo' : 'run'` ([suite.ts L386](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/runtime/runner/suite.ts#L386)) [A].

### 5a. The pairs vitest refuses, or keeps one of

| pair | what vitest does | when | evidence |
|---|---|---|---|
| `.only` + `.skip`, in either order | keeps only: the body runs, and `plain` beside it is skipped | file | v01; [suite.ts L386](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/runtime/runner/suite.ts#L386) [A] |
| `.fails` + `.skip`; `.skipIf(true)` + `.fails` | keeps skip | file | v02 [A] |
| `.todo` + a body; `.todo` + `.fails` | keeps todo: the body never runs | file | v03 [A] |
| `.fails` + a `toThrow` that saw no throw | keeps fails: `1 expected fail` | during | v04 [A] |
| a tag that no config holds | **refuses** the file: `The tag "slwo" is not defined in the configuration. Available tags are: - slow: takes over a second - db`; the untagged test in the same file does not run either | file | v05; [suite.ts L319-L325](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/runtime/runner/suite.ts#L319-L325), [tags.ts L37-L51](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/runtime/runner/utils/tags.ts#L37-L51) [A] |
| a tag + a config with no tags | **refuses** the file: `The Vitest config doesn't define any "tags"` | file | v06 [A] |
| a tag that carries `skip: true` + the test's own `skip: false` | keeps the test's own option: the test runs | file | v07; [suite.ts L343](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/runtime/runner/suite.ts#L343); "Options defined on the test itself always win" ([test-tags.md L134](https://github.com/vitest-dev/vitest/blob/v5.1.2/docs/guide/test-tags.md?plain=1#L134)) [A] |
| a tag that carries `fails: true` + a body that passes | the test fails: `Expect test to fail` | during | v07 [A] |
| `.each` + a fixture | the callback gets no context: `TypeError: Cannot read properties of undefined (reading 'one')`; `.for` gets it and passes | during | v09; [suite.ts L737-L790](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/runtime/runner/suite.ts#L737-L790), [L792-L816](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/runtime/runner/suite.ts#L792-L816) [A] |
| an extended test + a first argument that is not destructured | the test fails: `FixtureParseError: The 1st argument inside a fixture must use object destructuring pattern` | during | v09; [fixture.ts L709-L719](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/runtime/runner/fixture.ts#L709-L719) [A] |
| an extended test + a fixture name that no fixture defines | passes `undefined`, in silence | during | v09 [A] |
| `.only` + a CI environment | each `.only` test fails: `Unexpected .only modifier. Remove it or pass --allowOnly argument` | file | v01b; [tasks.ts L380-L385](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/utils/tasks.ts#L380-L385) [A] |

```text
$ cat vitest.config.mjs        # v05
export default { test: { globals: true, include: ["*.test.js"], tags: [{ name: 'slow', description: 'takes over a second' }, { name: 'db' }] } }
$ cat a.test.js
test('tagged slwo', { tags: ['slwo'] }, () => {})
test('untagged in the same file', () => {})
$ vitest run
 ✓ b.test.js > another file 2ms
 FAIL  a.test.js [ a.test.js ]
Error: The tag "slwo" is not defined in the configuration. Available tags are:
- slow: takes over a second
- db
 Test Files  1 failed | 1 passed (2)
      Tests  1 passed (1)
exit 1
```

### 5b. The pairs vitest runs

- `.each` + `{ skip: true }`: each case is skipped. `.fails.each`: each case is an expected failure (v10) [A].
- `.for` + a fixture: each case gets the fixture (v09) [A].

### 5c. Misuse of one piece, and the registry itself

| misuse | what vitest does | when | evidence |
|---|---|---|---|
| options as the third argument, `test(name, fn, { retry: 2 })` | **refuses** the file: `Signature "test(name, fn, { ... })" was deprecated in Vitest 3 and removed in Vitest 4` | file | v11; [suite.ts L262-L270](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/runtime/runner/suite.ts#L262-L270) [A] |
| a `.fails` test that passes | the test fails: `Expect test to fail` | during | v04; [run.ts L755-L757](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/runtime/runner/run.ts#L755-L757) [A] |
| a test with no body | a todo | file | v03; [suite.ts L394-L396](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/runtime/runner/suite.ts#L394-L396) [A] |
| two tags of one name in `test.tags` | **refuses** at startup: `Tag name "slow" is already defined in "test.tags". Tag names must be unique.` | before | v08; [resolveConfig.ts L288-L320](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/node/config/resolveConfig.ts#L288-L320) [A] |
| a tag name with a space | **refuses** at startup: `Tag name "very slow" is invalid. Tag names cannot contain spaces.` | before | v08b [A] |
| `--tags-filter` names an unknown tag | **refuses** the run, with or without `--no-strict-tags`: `The tag pattern "slwo" is not defined in the configuration` | before any test | v05; "Vitest will always throw an error if `--tags-filter` flag defines a tag not present in the config" ([stricttags.md L14](https://github.com/vitest-dev/vitest/blob/v5.1.2/docs/config/stricttags.md?plain=1#L14)) [A] |
| a `// @module-tag slwo` comment | **refuses** the file before vitest imports it: the error is the tag's, not the file's own `throw` | before the import | v12; vitest reads the comment from the file's text by a regular expression ([test-helpers.ts L60-L79](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/utils/test-helpers.ts#L60-L79)) [A] |

- **A filter does not skip the import of a file whose comment tag it excludes.** With `--tags-filter='!slow'`, the file that carries `// @module-tag slow` was still imported: `Error: b was imported` (v12) [A].
- **`--no-strict-tags` turns off the check of a test's tag.** The test tagged `slwo` then passes (v05) [A].

## 6. Playwright Test

Playwright Test 1.65.1 on node v24.22.3, with no browser, `playwright test --reporter=list` (Appendix A) [A].
I added it to the five because ward is archived. Playwright Test checks its fixtures at load time, which no other runner here does for a JavaScript test (judgment).

The pieces: `test`, `test.skip`, `test.fail`, `test.fixme`, `test.slow` and `test.only`; a tag (`{ tag: '@slow' }`); an annotation (`{ annotation: { type } }`); a fixture through `test.extend`, named in a destructured first argument; and `expect(…).toThrow()` in the body.

### 6a. The pairs Playwright Test refuses, or keeps one of

| pair | what Playwright Test does | when | evidence |
|---|---|---|---|
| a test + a fixture parameter that no fixture defines | **refuses** the run: `Test has unknown parameter "nosuch".`; the test in the other file does not run either | before (load) | pw02; [fixtures.ts L250-L256](https://github.com/microsoft/playwright/blob/v1.65.1/packages/playwright/src/common/fixtures.ts#L250-L256) [A] |
| a worker fixture + the test fixture it depends on | **refuses** the run: `worker fixture "w" cannot depend on a test fixture "t"` | before (load) | pw03; [fixtures.ts L203-L205](https://github.com/microsoft/playwright/blob/v1.65.1/packages/playwright/src/common/fixtures.ts#L203-L205) [A] |
| `test.fail()` + `test.skip()`, in either order, and by annotation | keeps skip: `3 skipped` | during, or at load for an annotation | pw05; "else if (annotation.type === 'fail' && this.expectedStatus !== 'skipped')" ([test.ts L325-L331](https://github.com/microsoft/playwright/blob/v1.65.1/packages/playwright/src/common/test.ts#L325-L331), [testInfo.ts L264-L272](https://github.com/microsoft/playwright/blob/v1.65.1/packages/playwright/src/worker/testInfo.ts#L264-L272)) [A] |
| `test.fail` + a `toThrow` that saw no throw | keeps fail: the test counts as passed | during | pw04 [A] |

### 6b. Misuse of one piece

- **A tag without `@` stops the run:** `Error: Tag must start with '@'`, then `Error: No tests found`, exit 1 (pw01; [validators.ts L35-L39](https://github.com/microsoft/playwright/blob/v1.65.1/packages/playwright/src/common/validators.ts#L35-L39)) [A].
- **A `test.fail` that passes fails:** `Expected to fail, but passed.` (pw04) [A].
- **`--grep @slwo` finds no test:** `Error: No tests found`, exit 1 (pw06) [A]. Playwright keeps no list of tags, so it cannot tell a misspelled tag from an absent one (judgment).

## 7. What the runners share

- **Skip wins over an expected failure** in pytest, vitest and Playwright, in either order (p01, v02, pw05) [A]. ward, the fourth runner that has both, keeps the upper decorator (w01) [A].
- **An expected failure absorbs an expected raise that saw no raise** in pytest, ward, vitest and Playwright (p02, w02, v04, pw04) [A]. rstest's bare `#[should_panic]` absorbs a timeout in the same way (r10) [A]. Only pytest narrows it: `xfail(raises=ValueError)` lets `DID NOT RAISE` fail the test (p02) [A].
- **A skip hides a broken input** in pytest, ward and JUnit (p17, w07, J02) [A]. Each evaluates the skip before it builds the input (skipping.py L247-L255; ward testing.py L190-L196; judgment for JUnit from J02).
- **The silent keeps follow a precedence that the code writes down.** vitest writes it in one expression (suite.ts L386), Playwright in two branches (test.ts L328-L331), and pytest in the order of setup (skipping.py L249-L255) [A]. No runner's documentation that I read lists the precedence as a table (judgment).
- **A refusal before the run comes from a runner that sees every declaration of a test at one time.** That is rstest's macro, pytest's decorators at import, Playwright's fixture graph at load, and vitest's `test()` call (judgment from sections 1, 3, 5 and 6).
- **A refusal reaches different spans.** pytest stops the session (p04), Playwright the run (pw02), vitest one file (v05), rstest one test binary (r01), and JUnit only the engine and only under a lower critical severity (J04b) [A].
- **pytest and vitest each let a tester turn a check off.** pytest has `--continue-on-collection-errors` for the other files (p04b), and its mark checks refuse only under `strict` [A]. vitest has `--no-strict-tags` (v05) and `allowOnly` (v01b) [A]. JUnit's switch works the other way: the critical severity turns a warning into a refusal (J04b) [A]. rstest's warnings are rustc lints, which `allow` can silence (judgment, not probed).
- **No runner requires a tag's meaning.** pytest takes `markers = ["slow"]` and prints `@pytest.mark.slow:` (p08b) [A]. vitest's `description` is an optional `string` ([tags.md L54-L58](https://github.com/vitest-dev/vitest/blob/v5.1.2/docs/config/tags.md?plain=1#L54-L58)) [A].
- **No runner names the nearest registered tag.** pytest names only the unknown one (p08), and vitest lists all of them (v05) [A].

## 8. Where the findings touch the map's settled points

These are facts beside the points that [the map](https://github.com/kalonji-tools/purba/issues/1331) settled. They pick no rule.

- **"Selection judges a pair before the run."** In every runner, some pairs are judged during the run. pytest judges skip + xfail at setup (p01), and every runner with an expected failure judges its absorption of a raise during the run (section 7) [A].
- **"Two pieces that do not fit are a project error, and no suppression lets it run."** pytest and vitest each ship a switch that lets the rest of the run, or a refused tag, go on. JUnit runs each pair that it only warns about, unless its critical severity is lowered (section 7) [A].
- **"A test that carries a tag the table does not hold is a project error that names the nearest registered tag."** vitest refuses the same case and lists every tag with its meaning; no runner names the nearest (v05) [A]. The selection record now says "purba says nothing about a misspelled tag" ([L156](https://github.com/kalonji-tools/purba/blob/dfef8bf6/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L156)) and "A tag needs no declaration" ([L133](https://github.com/kalonji-tools/purba/blob/dfef8bf6/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L133)) [A].
- **"A tag with no meaning is a project error."** Neither runner with a registry requires the meaning (p08b; tags.md L54-L58) [A].
- **"Selection reads each piece from the source before the run, and takes only literals."** vitest reads one piece that way: a `@module-tag` comment, by a regular expression, before the import (v12) [A]. rstest reads every piece at compile time from the tokens (section 3) [A]. pytest, JUnit, ward and Playwright read a piece from a live object after the import (judgment).
- **"A misuse of a piece is a strict check."** pytest's `strict = true` gathers four such checks, and states that it will gather future ones (section 1c) [A].
- **`known_failure` and `with raises(…)`.** Four runners let an expected failure absorb the failed verdict of an expected raise (section 7). Only pytest offers a narrowing (`raises=`) [A].

## 9. What I could not establish, and what rests on judgment

- **Pairs I did not probe:** an expected failure + a broken fixture in vitest and Playwright; two pieces that each make a test in Playwright; a parametrization + a fixture of the same name in JUnit, rstest and vitest; the same piece twice in JUnit, vitest and Playwright [C].
- **pytest plugins were not surveyed.** A plugin may add marks and checks [C].
- **JUnit was run only through the console launcher.** Maven Surefire and Gradle may set the discovery-issue severity in their own way [C]. JUnit 6.2.0-M1 exists and was not measured [C].
- **ward's master branch holds a commit after its last release** (2024-07-05, `3289bd641e9bd6992e7d4169f290d73e89c35661`), which I did not measure [C].
- **vitest ran only in node.** Its browser mode and typecheck mode did not run [C].
- **Playwright ran with no browser.** Fixtures such as `page` did not run [C].
- **The absences rest on listings:** JUnit's package holds no expected-failure annotation, and rstest's attribute list holds no tag [B].
- **Judgments:**
  - Why pytest keeps the inner xfail (1a).
  - That pytest's `usefixtures()` warning comes at collection (1a).
  - Why ward's unequal `each` crashes, not fails one test (4a).
  - Why `tags="slow"` becomes letters in ward (4c).
  - That a refusal before the run needs every declaration at one time (7).
  - That rstest's warnings can be silenced by `allow` (7).

## Appendix A. Commands

All ran on 2026-11-30.
`$S` is `/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/19571764-62f2-4340-b924-02729f63e3c3/scratchpad`.
Each probe writes its test files into its own directory under `$S/probes/<runner>/`, then runs the runner there. The probe id is that directory's prefix.
A key that ends in `b` names a second run of the same directory with one option more or less (p04b, v01b, J03b, J04b, r11b, r16b), except p08b and v08b, which are directories of their own.
Each package was installed into its own new directory, and each source was cloned at its release tag into `$S/src/`.

| keys | command |
|---|---|
| p01-p23, p04b, p08b, p08c | `bash $S/scripts/pytest_probes.sh > $S/probes/pytest.log`; each run is `$S/venvs/pytest/bin/python -I -m pytest -p no:cacheprovider <args>` in `$S/probes/pytest/<key>_*/`, where the venv is `uv venv --python 3.12` with `uv pip install pytest==9.2.0`. Config, when a probe needs it, is a `pytest.toml` with `[pytest] markers = ["slow: takes over a second"]` |
| J01-J07, J03b, J04b | `nix-shell -p jdk --run "bash $S/scripts/junit_probes.sh"`: `javac -parameters -cp console.jar`, then `java -jar console.jar execute -cp classes --disable-banner --disable-ansi-colors --details=tree --select-class probe.<Class>`; J03b adds `--include-tag slwo`, J04b adds `--config junit.platform.discovery.issue.severity.critical=warning`. The jars came from Maven Central, and their SHA-1 matched the published `.sha1` |
| r01-r19, r11b, r16b | `nix-shell -p cargo rustc --run "bash $S/scripts/rstest_probes.sh"`: one crate with `rstest = "=0.29.1"` as a dev-dependency, one file in `tests/` per probe, `cargo test -q --test <key> -- --include-ignored`, with `CARGO_HOME`, `CARGO_TARGET_DIR` and `HOME` under `$S/probes/rstest/`. r11b and r18 ran again with no `--include-ignored`; r16b and r19 ran as `cargo test --test <key>`, with no `-q`, so libtest prints each test's line |
| w01-w12 | `bash $S/scripts/ward_probes.sh`; each run is `$S/venvs/ward/bin/python -I -m ward --progress-style none <args>` with `NO_COLOR=1 TERM=dumb COLUMNS=110`, where the venv holds `ward==0.68.0b0` |
| v01-v12, v01b, v08b | `nix-shell -p nodejs --run "bash $S/scripts/vitest_probes.sh"`; vitest from `npm install --ignore-scripts vitest@5.1.2` in its own directory; each run is `node …/vitest.mjs run --root . --reporter=verbose` with a `vitest.config.mjs` that sets `globals: true`; v01b sets `CI=true` |
| pw01-pw06 | `nix-shell -p nodejs --run "bash $S/scripts/playwright_probes.sh"`; Playwright from `npm install --ignore-scripts @playwright/test@1.65.1` with `PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1`; each run is `node …/cli.js test --reporter=list` with `testMatch: '*.spec.js', workers: 1` |
| sources | `git clone --depth 1 --branch <tag>` of each project at the tag in Appendix B; `curl -sfL https://raw.githubusercontent.com/rust-lang/rust/1.95.0/compiler/rustc_builtin_macros/src/test.rs`; `curl -sfL https://raw.githubusercontent.com/cucumber/tag-expressions/v4.1.0/python/cucumber_tag_expressions/model.py` |
| liveness | `gh api repos/<owner>/<repo> --jq .archived,.pushed_at`; `gh api repos/<owner>/<repo>/releases/latest`; the PyPI JSON API, crates.io, the npm registry and Maven Central's `maven-metadata.xml` for the latest versions |

## Appendix B. Versions

| tool | source read | version measured |
|---|---|---|
| pytest | tag `9.2.0`, commit `ae1d0ff57b8bd4252da9ade7353523ac0ac73281` | 9.2.0, CPython 3.12.15 |
| JUnit | tag `r6.1.3`, commit `f59f60d2cebdf2224235d81f781b1f310cbc8138` | Jupiter 6.1.3 and 5.14.5 (console 6.1.3 and 1.14.5), OpenJDK 21.0.13.1 |
| rstest | tag `v0.29.1`, commit `1ba1fd96029848ebf640c474aaf6969beee923e3` | 0.29.1, cargo and rustc 1.95.0 |
| Rust libtest macros | tag `1.95.0`, `compiler/rustc_builtin_macros/src/test.rs` | rustc 1.95.0 |
| ward | tag `release/0.68.0b0`, commit `f41c6164f3923660e3b03c3797913fab23496699` | 0.68.0b0, CPython 3.12.15 |
| cucumber-tag-expressions | tag `v4.1.0` | 4.1.0, as ward's dependency |
| vitest | tag `v5.1.2`, commit `a718e12109d7b98bac10c9f376dfeb6fe1ec309f` | 5.1.2, node v24.22.3 |
| Playwright Test | tag `v1.65.1`, commit `bbd948344ea9a60bf1e6f125c02ca99b2b51593b` | 1.65.1, node v24.22.3, no browser |

## Appendix C. Liveness

| project | latest release | date | state |
|---|---|---|---|
| pytest-dev/pytest | 9.2.0 | 2026-10-27 | active, pushed 2026-11-30 |
| junit-team/junit-framework | r6.1.3; 6.2.0-M1 on Maven Central; 5.14.5 is the last 5.x | 2026-08-07 | active, pushed 2026-11-30 |
| la10736/rstest | v0.29.1 | 2026-11-29 | active, pushed 2026-11-29 |
| darrenburns/ward | 0.68.0b0 on PyPI | 2023-12-18 | **archived**; last commit on master 2024-07-05 |
| vitest-dev/vitest | v5.1.2 | 2026-11-25 | active, pushed 2026-11-30 |
| microsoft/playwright | v1.65.1 | 2026-11-13 | active, pushed 2026-11-30 |
