# How test runners let a case pick a fixture or set a fixture's input, and what their users complain about

This file answers [#1424](https://github.com/kalonji-tools/purba/issues/1424).
It is never merged.
It gives evidence. It does not choose purba's form.

Tiers: **[A]** a probe in this file ran it, or a line of code or documentation at the cited version says it. **[B]** a primary source says it, but no probe ran it. **[C]** not established.
A claim marked "judgment" is my reading, not a measurement.
Probe keys (P1, R1, W1, V1, PW1, J1) point to the runner's section and to Appendix A.
Every probe ran on 2026-12-04, outside the repository, in `/tmp/purba-research-1424/`.

The three behaviours, in the words of the issue:

- **PICK**: a case chooses which fixture supplies an argument.
- **TUNE**: a case sets an input of a fixture.
- **FAN OUT**: a fixture has cases of its own, so every test that uses it runs once per case.

## Answer

No surveyed runner gives all three behaviours in a form that a type checker checks and that the test's own line shows.
rstest comes nearest for PICK and TUNE. A case is a Rust expression, so rustc checks it, and it sits on the case attribute (R1, R2, R7). But rstest has no FAN OUT (R3), and a case must rebuild by hand every fixture between it and the one it tunes (R2).
pytest has all three, and a type checker checks none of them (P2, P10). Each crosses by a string name, and `request.param` is typed `Any` [A].
FAN OUT is the least visible behaviour everywhere it exists. In pytest a test that names only `repo` ran twice because `db`, one level down, has two params (P4). pytest's docs call this a feature: "Test functions usually do not need to be aware of their re-running" [A].
vitest and Playwright put TUNE in a `describe` block, not on the test (V1, PW1). Their type definitions check the key and the value (V3, PW3). At run time, both runners accept a key that names no fixture, in silence (V4, PW2).
JUnit has FAN OUT only, since 5.13, through `@ParameterizedClass` (J2). It refuses a case value and a resolver for one parameter, but only when that invocation runs (J1).

The collisions are mostly silent.
A pytest case whose name is a fixture's name replaces the fixture. The fixture never runs, and no warning appears, even under `-W error` (P5). This re-verifies [pieces-that-fit p03](https://github.com/kalonji-tools/purba/blob/cdfb432a/research/pieces-that-fit.md?plain=1#L88).
rstest does the same with a `#[case]` argument, with no warning (R4). ward drops a whole `each` when `@using` names the same argument (W1).
Two values for one fixture in one place: vitest and Playwright keep the last one for every test in the block, also for a test written above it (V1, PW1). pytest and rstest refuse two declarations on one argument before the run (P7, R5, R6).
A fixture with cases meets a test with cases: pytest and JUnit run the product (P4, J2). A pytest case on the fixture's own name replaces the fixture's params (P4).

The complaints concentrate on PICK in pytest.
[pytest#349](https://github.com/pytest-dev/pytest/issues/349), "Using fixtures in pytest.mark.parametrize", is open since 2013 and has 703 reactions.
Three plugins fill the gap. Together they had about 3.5 million downloads in the last month. Two of them broke on a pytest release: the original pytest-lazy-fixture at pytest 8, and pytest-cases at pytest 9.1 (P0, section 8).
In vitest and Playwright the complaints are about TUNE for a single test. Playwright closed that request as not planned ([#27138](https://github.com/microsoft/playwright/issues/27138)).
A count of reactions or downloads is a measure, not a ranking of pain.

### The three behaviours, across the runners

Each cell gives: supported or not, and the form; **types**: does a type checker or compiler check the link; **line**: does the test's own line (its signature or its decorator) show it.

| runner (version run) | PICK | TUNE | FAN OUT |
|---|---|---|---|
| pytest 9.2.0 | **partial**: a dispatching fixture with `indirect=True` and `request.getfixturevalue(request.param)` (P1). types: no (P2). line: the decorator holds the fixture's name as a string; `--setup-plan` does not list the picked fixture (P1) | **✓** `parametrize("stocked", [...], indirect=True)` and `request.param` (P3). types: no, `request.param` is `Any` (P2). line: the decorator; it can tune a fixture that the signature does not name (P3) | **✓** `@pytest.fixture(params=[...])` (P4). types: no. line: **no**, also through a fixture one level down (P4) |
| pytest-lazy-fixtures 1.4.1 | **✓** `lf("sqlite_db")` in the case (P1). types: no (P2). line: the decorator, as a string; `--setup-plan` lists the picked fixture (P1) | not its own form; pytest's `indirect` | not its own form |
| pytest-cases 3.10.1 | **✓** `fixture_ref(sqlite_db)`, by reference or by name (P9). types: no (P10). line: the decorator | not its own form found [C] | **✓** `@fixture` with `@parametrize` on the fixture (P9). types: no. line: no |
| rstest 0.29.1 | **✓** per case, an expression: `#[case(sqlite_db::default())]` (R1); per test, `#[from(pg_db)]`. types: **yes**, rustc (R7). line: **yes**, the case attribute | **✓** per test `#[with(...)]` on the argument; per case, `#[case(stocked::get(vec!["Dune"]))]` (R2). types: **yes**. line: **yes**. A deeper fixture must be rebuilt by hand: `lib::get(stocked::get(...))` (R2) | **✗** `#[values]` on a fixture does not compile (R3) |
| ward 0.68.0b0 (archived) | **✓** `db=each(sqlite_db, pg_db, "plain")` (W1). types: not measured. line: **yes**, the default value | **✗** no form found [C] | **✗** a fixture's `each` is passed in raw, as `Each(args=...)`, and the test runs once (W1) |
| vitest 5.1.2 | **partial**: per `describe`, `test.override('db', ({ pgDb }) => pgDb)` (V2); per case, only by destructuring every candidate, which builds them all (V1). A dynamic `ctx[name]` is refused (V1). types: yes, tsc. line: no | **✓** per `describe`: `test.override('books', books)`; one `describe` per case (V1). types: **yes**, tsc (V3); at run time an unknown key is ignored (V4). line: **no** | **partial**: per project only, with `{ injected: true }` and `provide` (V2). types: not measured. line: no |
| Playwright Test 1.65.2 | **partial**: per file or `describe`, `test.use({ db: async ({ pgDb }, use) => use(pgDb) })` (PW1). types: yes, tsc (PW3). line: no | **✓** an option fixture `[default, { option: true }]` and `test.use({ books })` per file or `describe` (PW1); not per test (#27138). types: **yes**, tsc (PW3); at run time an unknown key becomes a new fixture (PW2). line: **no** | **partial**: per project only, `projects[].use` (PW1). types: not measured. line: no |
| JUnit Jupiter 6.1.3 | **✗** a case and a resolver for one parameter are refused (J1). A test template can register a resolver per invocation [B] | **✗** per case. Per test, a resolver can read an annotation on the parameter, e.g. `@TempDir(cleanup = …)` [B] | **✓** `@ParameterizedClass` (experimental since 5.13) (J2). types: no; conversion is at run time, and a resolver returns `Object` [A]. line: the class's annotation, not the method's |
| GoogleTest 1.18.0 (docs only) | ✗ none found [C] | ✗ none found [C] | **✓** a fixture class `TestWithParam<T>`; the test line `TEST_P(FooTest, DoesBlah)` names the fixture class and `_P`; the cases sit in `INSTANTIATE_TEST_SUITE_P`, elsewhere [B]. types: `T` is a C++ type (judgment) |
| Jest 30.5.2 (docs only) | ✗ no fixture API [A] | ✗ | ✗ |

### The collisions, across the runners

| collision | pytest 9.2.0 (+ plugins) | rstest 0.29.1 | ward 0.68.0b0 | vitest 5.1.2 | Playwright 1.65.2 | JUnit 6.1.3 |
|---|---|---|---|---|---|---|
| **(a)** a case value and a fixture share a name | the case wins; the fixture never runs; no warning under `-W error` (P5). `lf("db")` for an argument named `db`: `recursive dependency involving fixture 'db' detected`, at setup (P5). `fixture_ref(sqlite_db)` for an argument named `sqlite_db`: works (P9) | the `#[case]` wins; the fixture never runs; no warning (R4) | `@using(db=…)` and `db=each(1, 2)`: `@using` wins; one test, not two; no warning (W1) | `.each` passes only the case object; no fixture (V1). `.for` passes the case and the fixtures as two arguments, so no clash (V1) | no case value exists. `test.use({ nobooks })` adds a new fixture in silence (PW2); tsc refuses it (PW3) | **refused** when the invocation runs: `Discovered multiple competing ParameterResolvers` (J1) |
| **(b)** two values for one fixture | two cases of one test: two instances. For a module-scoped fixture, pytest **reorders** tests so that equal values share one instance (P6, P8). Two declarations on one test: **refused** at collection, `duplicate parametrization of 'stocked'` (P7) | **refused** at compile time: two `#[with]` (R5); `#[case]` with `#[with]` (R6) | n/a: no TUNE | two `test.override` in one `describe`: the **last wins for every test in it**, also the test above it (V1). An inner `describe` wins over an outer one [A, docs] | two `test.use` in one `describe`: the **last wins for both tests** (PW1). `test.use` wins over the project's value (PW1) | n/a: no TUNE |
| **(c)** a fixture with cases meets a test with cases | the product: 2 × 3 = 6 items, ids `[sqlite-1]` (P4). A case on the fixture's own name replaces its params, direct or indirect (P4). pytest 9.1.0 refused the indirect form, and a revert undid that (#14591) | n/a: a fixture has no cases (R3) | n/a: a fixture's `each` is not expanded (W1) | the project × the file: every test runs once per project, also tests that do not use the fixture (V2) | the project × the `describe` blocks: 7 tests × 2 projects = 14 (PW1) | the product, nested under each class case: 2 × 3 (J2) |

### Complaints and gap-filling plugins

All numbers were measured on 2026-12-04 with `gh api` and the pypistats API (Appendix A).

| runner | behaviour | source | state | reactions (total / +1) | what it says |
|---|---|---|---|---|---|
| pytest | PICK | [#349](https://github.com/pytest-dev/pytest/issues/349) "Using fixtures in pytest.mark.parametrize" | open since 2013-08-30; 124 comments | 703 / 582 | a maintainer, 2025-04-03: "external implementation currently break down the moment one of the fixtures we depend on is actually parameterized" ([comment](https://github.com/pytest-dev/pytest/issues/349#issuecomment-2775508768)) |
| pytest | PICK | [#3244](https://github.com/pytest-dev/pytest/issues/3244) "Integrate pytest-lazy-fixtures into core?" | open since 2018-02-21 | 12 / 12 | "A very old and common question is 'how can I use fixtures for parametrization?'" |
| pytest | PICK | [#11532](https://github.com/pytest-dev/pytest/issues/11532) "Using Fixtures as Parameters" | open since 2023-10-21 | 18 / 18 | "the parameter id order is wrong" |
| pytest | PICK | [#4666](https://github.com/pytest-dev/pytest/issues/4666) "getfixturevalue does not support parametrized fixtures" | closed 2019-01-22 | 0 / 0 | a maintainer, 2023-10-06: "Getfixturevalue has no idea what parameter to pick if a fixture wasn't considered at collection time" ([comment](https://github.com/pytest-dev/pytest/issues/4666#issuecomment-1750009780)) |
| pytest | TUNE | [#8109](https://github.com/pytest-dev/pytest/issues/8109) "Add a more obvious way to pass parameters to fixture functions" | open since 2020-12-08 | 59 / 44 | "The syntax, especially the `indirect=...` bit, is rather confusing" |
| pytest | (c) | [#14591](https://github.com/pytest-dev/pytest/issues/14591) "pytest 9.1.0 does not allow overriding fixture's parameters via … `indirect=True` anymore" | closed 2026-06-15, by a revert | 4 / 3 | "attempting to do so now results in `duplicate parametrization of {fixture_name}` error" |
| pytest | FAN OUT | [#3960](https://github.com/pytest-dev/pytest/issues/3960) "Idea: @pytest.mark.parametrize on @pytest.fixture" | closed not planned 2026-07-21 | 13 / 13 | the close: "The `pytest-cases` plugin implements this if you need it" ([comment](https://github.com/pytest-dev/pytest/issues/3960#issuecomment-5039664548)) |
| pytest-lazy-fixture 0.6.3 | PICK | [TvoroG#65](https://github.com/TvoroG/pytest-lazy-fixture/issues/65) "Raise error with `pytest==8.0.0`" | open since 2024-01-29; last release 2020-02-01 | 85 / 85 | the plugin fails on pytest 8; 355,629 downloads in the last month |
| pytest-lazy-fixtures 1.4.1 | PICK | [dev-petrov#5](https://github.com/dev-petrov/pytest-lazy-fixtures/issues/5) "Problem with parametrized fixture as dependency of a lazy fixture" | closed 2024-02-06 | 4 / 4 | the successor fork; 2,259,806 downloads in the last month |
| pytest-cases 3.10.1 | PICK, FAN OUT | [smarie#385](https://github.com/smarie/python-pytest-cases/issues/385) "`TypeError: IdMaker.__init__()` … with pytest 9.1.0" | open since 2026-06-15 | 22 / 22 | the plugin does not load on pytest 9.1 or later (P0); 901,729 downloads in the last month |
| rstest | FAN OUT | [#29](https://github.com/la10736/rstest/issues/29) "Fixture as set of values" | open since 2019-04-23 | 8 / 4 | the maintainer: "For fixture annotation is impossible to implement it without some dirty hack because procedural macro process function one at the time" ([comment](https://github.com/la10736/rstest/issues/29#issuecomment-1234478263)) |
| rstest | PICK | [#172](https://github.com/la10736/rstest/issues/172) "Use fixtures in in cases" | open since 2022-12-19 | 2 / 2 | the maintainer: "the procedural macro that expand the tests cannot know nothing about the available fixtures" ([comment](https://github.com/la10736/rstest/issues/172#issuecomment-1357410818)) |
| vitest | TUNE | [#6226](https://github.com/vitest-dev/vitest/issues/6226) "Enable configuring fixtures per test" | closed 2025-03-19 by `test.scoped`, now `test.override` | 7 / 7 | "configuring the way the fixture is initialized per test/per test suite would be great" |
| vitest | PICK | [#4642](https://github.com/vitest-dev/vitest/issues/4642) "Provide test context to `test.each()`" | closed 2024-06-11 by `test.for`; 41 comments | 6 / 6 | "fixtures are unavailable when using `test.each()`" |
| Playwright | TUNE | [#27138](https://github.com/microsoft/playwright/issues/27138) "Allow to set test.use options per single test" | closed not planned 2026-10-31 | 56 / 56 | a user: "the last `test.use()` will just override the previous ones" ([comment](https://github.com/microsoft/playwright/issues/27138#issuecomment-1740324944)); this is collision (b), seen in PW1 |
| Playwright | cases | [#7036](https://github.com/microsoft/playwright/issues/7036) "Add support for test.each / describe.each" | closed 2024-06-17 as "completed", but declined | 83 / 83 | the team: "using a `forEach` loop is preferable to `test.each`" ([comment](https://github.com/microsoft/playwright/issues/7036#issuecomment-2173954919)) |
| JUnit | FAN OUT | [#878](https://github.com/junit-team/junit-framework/issues/878) "Introduce support for parameterized classes" | closed 2025-02-28 by `@ParameterizedClass` (5.13); open for 7.7 years | 148 / 148 | "apply this … to the test class so that all tests in that class are parameterized the same way" |
| JUnit | TUNE | [#944](https://github.com/junit-team/junit-framework/issues/944) "Provide access to arguments of parameterized tests in lifecycle callback methods" | closed not planned 2025-03-14; 44 comments | 4 / 4 | a case's arguments do not reach the set-up methods |
| Jest | all | [#13209](https://github.com/jestjs/jest/issues/13209) "Extensible, type-friendly and explicit test/expect API" | closed not planned 2022-11-08, by the stale bot | 1 / 1 | "Include the `fixture` concept to help factor setup and cleanup code out of tests files" |

ward is archived. A search of its tracker found no fixture or `each` issue with more than 3 reactions [B].

## 1. pytest 9.2.0

CPython 3.13.13, `venvs/pytest`: pytest 9.2.0, pytest-lazy-fixtures 1.4.1, mypy 2.4.1. Each run is `$P -I -m pytest -p no:cacheprovider`, where `$P` is that venv's python (Appendix A).

### 1a. PICK

pytest has no form in which a case names a fixture.
The documented route is `indirect=True`: the case value goes to a fixture of the argument's name, as `request.param` ([parametrize.rst L355-L384](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/example/parametrize.rst?plain=1#L355-L384)) [A].
So a PICK needs a dispatching fixture that calls `request.getfixturevalue(request.param)`.

```python
# P1, in part (pick/test_pick.py)
@pytest.fixture
def db(request: pytest.FixtureRequest) -> str:
    return request.getfixturevalue(request.param)

@pytest.mark.parametrize("db", ["sqlite_db", "pg_db"], indirect=True)
def test_copy_indirect(db: str) -> None: ...

@pytest.mark.parametrize("store", [lf("sqlite_db"), lf("pg_db")])     # pytest-lazy-fixtures
def test_copy_lf(store: str) -> None: ...
```

```text
$ $P -I -m pytest -p no:cacheprovider -v -s
test_pick.py::test_copy_indirect[sqlite_db] indirect got sqlite  PASSED
test_pick.py::test_copy_indirect[pg_db] indirect got pg  PASSED
test_pick.py::test_copy_lf[sqlite_db] lf got sqlite  PASSED
test_pick.py::test_copy_lf[pg_db] lf got pg  PASSED
test_pick.py::test_copy_body[sqlite_db] body got sqlite  PASSED
test_pick.py::test_copy_body[pg_db] body got pg  PASSED
$ $P -I -m pytest -p no:cacheprovider --setup-plan -q
        SETUP    F db['sqlite_db']
        test_pick.py::test_copy_indirect[sqlite_db] (fixtures used: db, request)
        SETUP    F sqlite_db
        SETUP    F store[None]
        test_pick.py::test_copy_lf[sqlite_db] (fixtures used: store)
```

- The `indirect` route hides the picked fixture from `--setup-plan`. The plan lists `db`, and not `sqlite_db` (P1) [A].
- pytest's own source says why: "Dynamically requested fixtures (using `request.getfixturevalue("foo")`) are not included here" ([fixtures.py L522-L523](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/fixtures.py#L522-L523)) [A].
- `lf` puts the picked fixture into the plan: `SETUP F sqlite_db` (P1) [A].
- `getfixturevalue` returns `Any` ([fixtures.py L675](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/fixtures.py#L675)). `mypy --strict` on P1 reports only `Returning Any from function declared to return "str"` [A].
- `getfixturevalue` cannot fetch a fixture with params that collection did not see. A maintainer: "the only valid choice is to fail" ([#4666 comment](https://github.com/pytest-dev/pytest/issues/4666#issuecomment-1750009780)) [A, not probed].

### 1b. TUNE

```python
# P3, in part (tune/test_tune.py)
@pytest.fixture
def stocked(request: pytest.FixtureRequest) -> list[str]:
    return list(getattr(request, "param", ()))

@pytest.fixture
def lib(stocked: list[str]) -> dict[str, list[str]]:
    return {"shelf": stocked}

@pytest.mark.parametrize("stocked", [("Dune",)], indirect=True)
def test_lend_transitive(lib: dict[str, list[str]]) -> None: ...
```

```text
test_tune.py::test_lend_direct[stocked0] direct ['Dune']
test_tune.py::test_lend_direct[stocked1] direct ['Dune', 'Emma']
test_tune.py::test_lend_transitive[stocked0] transitive {'shelf': ['Dune']}
test_tune.py::test_default default []
test_tune.py::test_lend_factory[books0] factory ['Dune']
5 passed
```

- A case tunes `stocked`, and the test's signature names only `lib` (P3) [A]. The decorator shows `stocked`; the signature does not.
- A direct case does the same to a fixture the test does not name: "the value of the fixture can be overridden this way even if the test doesn't use it directly" ([fixtures.rst L1848-L1882](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/how-to/fixtures.rst?plain=1#L1848-L1882)) [A].
- The fixture reads its default with `getattr(request, "param", …)`. `request.param` raises `AttributeError` when no case set it ([fixtures.py L529-L531](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/fixtures.py#L529-L531)) [A].
- The common alternative is a factory fixture that the body calls (`test_lend_factory`). The case then does not reach the fixture (judgment).

### 1c. Types (P2)

```python
# P2, in part (types/test_types.py)
@pytest.fixture
def count() -> int: return 1

@pytest.mark.parametrize("name", [lf("count")])
def test_lf_wrong_type(name: str) -> None: ...

@pytest.mark.parametrize("stocked", [3], indirect=True)      # stocked expects a tuple
def test_indirect_wrong_input(stocked: list[str]) -> None: ...

@pytest.mark.parametrize("name", [lf("cuont")])               # a typo
def test_lf_typo(name: str) -> None: ...
```

```text
$ $P -I -m mypy --strict test_types.py
Success: no issues found in 1 source file
$ $P -I -m pytest -p no:cacheprovider -q -rA
ERROR test_types.py::test_indirect_wrong_input[3] - TypeError: 'int' object is not iterable
ERROR test_types.py::test_lf_typo[cuont]          (fixture 'cuont' not found)
FAILED test_types.py::test_lf_wrong_type[count] - AssertionError: got int
```

- mypy finds none of the three faults [A]. pytest finds each one only when that test sets up [A].
- `request.param` is declared `Any`. The source: "Technically `param` is only (possibly) defined on SubRequest, not FixtureRequest, but the typing of that is still in flux so this cheats" ([fixtures.py L528-L536](https://github.com/pytest-dev/pytest/blob/9.2.0/src/_pytest/fixtures.py#L528-L536)) [A].
- `lf` takes `name: str` and returns a `LazyFixtureWrapper` (`lazy_fixture.py`, line 35 of the installed 1.4.1) [A].

### 1d. FAN OUT, and collision (c)

```python
# P4, in part (fanout/test_fanout.py)
@pytest.fixture(params=["sqlite", "pg"])
def db(request): return request.param

@pytest.fixture
def repo(db): return f"repo on {db}"

def test_transitive(repo): ...                                 # names only repo

@pytest.mark.parametrize("n", [1, 2, 3])
def test_product(db, n): ...

@pytest.mark.parametrize("db", ["mysql"])
def test_override_direct(db): ...

@pytest.mark.parametrize("db", ["mysql"], indirect=True)
def test_override_indirect(db): ...
```

```text
$ $P -I -m pytest -p no:cacheprovider -v -s -W error
test_fanout.py::test_direct[sqlite] PASSED
test_fanout.py::test_direct[pg] PASSED
test_fanout.py::test_transitive[sqlite] PASSED
test_fanout.py::test_transitive[pg] PASSED
test_fanout.py::test_product[sqlite-1] PASSED   … [sqlite-2] [sqlite-3] [pg-1] [pg-2] [pg-3]
test_fanout.py::test_override_direct[mysql] override direct mysql
test_fanout.py::test_override_indirect[mysql] override indirect mysql
12 passed
```

- A test that names only `repo` runs twice (P4) [A]. Nothing on its line says so.
- The docs state the intent: "Test functions usually do not need to be aware of their re-running" ([fixtures.rst L1268-L1273](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/how-to/fixtures.rst?plain=1#L1268-L1273)) [A].
- (c) A fixture with 2 cases and a test with 3 cases give 6 items. The fixture's case leads the id: `[sqlite-1]` (P4) [A].
- (c) A case on the fixture's own name replaces the fixture's params, in both the direct and the indirect form. One item runs, with `mysql` (P4) [A].
- pytest 9.1.0 refused the indirect form with `duplicate parametrization`. The report ([#14591](https://github.com/pytest-dev/pytest/issues/14591)) was closed by a revert [A]. P4 shows that 9.2.0 accepts it again [A].

### 1e. Collision (a): a case and a fixture share a name

```python
# P5 (collide_a/test_a.py)
@pytest.fixture
def db() -> str:
    ran.append("db"); return "fixture value"

@pytest.mark.parametrize("db", ["case value"])
def test_shadow(db: str) -> None: ...

@pytest.mark.parametrize("nodb", ["x"], indirect=True)
def test_indirect_no_fixture(nodb: str) -> None: ...

@pytest.mark.parametrize("db", [lf("db")])
def test_lf_self(db: str) -> None: ...
```

```text
$ $P -I -m pytest -p no:cacheprovider -v -s -W error -rA
test_a.py::test_shadow[case value] shadow got 'case value' fixture ran 0
E       fixture 'nodb' not found
E       recursive dependency involving fixture 'db' detected
PASSED test_a.py::test_shadow[case value]
ERROR test_a.py::test_indirect_no_fixture[x]
ERROR test_a.py::test_lf_self[db]
```

- The case value replaces the fixture. The fixture never runs. No warning appears, even under `-W error` (P5) [A]. This is the documented override of 1b, met by accident (judgment).
- `indirect=True` on a name that has no fixture fails at setup, not at collection (P5) [A].
- An `lf` that names the fixture its argument shadows fails at setup, as a recursive dependency (P5) [A]. pytest-cases accepts the same shape (P9).

### 1f. Collision (b): two values for one fixture

```python
# P6, in part (collide_b/test_b.py)
@pytest.fixture(scope="module")
def stocked(request): ...                       # prints SETUP and the books

@pytest.mark.parametrize("stocked", [("Dune",), ("Emma",)], indirect=True)
def test_one(stocked): ...

@pytest.mark.parametrize("stocked", [("Dune",)], indirect=True)
def test_two(stocked): ...

def test_three(stocked): ...
```

```text
test_b.py::test_one[stocked0]   SETUP stocked ('Dune',)
test_b.py::test_two[stocked0]   test_two ('Dune',)
test_b.py::test_one[stocked1]   SETUP stocked ('Emma',)
test_b.py::test_three   SETUP stocked ()
4 passed
```

- pytest moved `test_two` between the two cases of `test_one`, so that one `('Dune',)` instance serves both (P6) [A]. The docs call this "Automatic grouping of tests by fixture instances" ([fixtures.rst L1554-L1561](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/how-to/fixtures.rst?plain=1#L1554-L1561)) [A].
- P8 gives `test_two` the value `("Zed",)` instead. pytest then builds a third instance and keeps the written order [A]. So pytest shares an instance by equal value, not by position.
- One test with two declarations for one name is refused at collection (P7) [A]:

```text
# P7: the class has parametrize("stocked", [("Dune",)], indirect=True); the method has parametrize("stocked", [("Emma",)])
test_b2.py::TestLend::test_lend: duplicate parametrization of 'stocked'
!!!!!!!!!!!!!!!!!!!! Interrupted: 1 error during collection !!!!!!!!!!!!!!!!!!!!
```

## 2. The pytest plugins

### 2a. pytest-lazy-fixtures 1.4.1

- PICK: `lf("name")` in a case ([README.md L37](https://github.com/dev-petrov/pytest-lazy-fixtures/blob/1.4.1/README.md?plain=1#L37)) [A]. P1 ran it [A].
- `lfc(callable, lf("x"), …)` calls a function with fixture values ([README.md L113-L126](https://github.com/dev-petrov/pytest-lazy-fixtures/blob/1.4.1/README.md?plain=1#L113-L126)) [A, not probed]. It builds a case value. It does not set an input of a fixture (judgment).
- It is the successor of TvoroG's pytest-lazy-fixture, which fails on pytest 8 ([TvoroG#65](https://github.com/TvoroG/pytest-lazy-fixture/issues/65)) [A].

### 2b. pytest-cases 3.10.1

pytest-cases 3.10.1 does not load on pytest 9.2.0 (P0):

```text
$ venvs/cases/bin/python -I -m pytest -q        # pytest 9.2.0
    _idval = IdMaker([], [], None, None, None, None, None)._idval
E   TypeError: IdMaker.__init__() takes 7 positional arguments but 8 were given
```

With pytest pinned to 9.0.2, it loads. P9 and P10 ran there [A].

```python
# P9 (cases/test_cases.py), in part
@parametrize("db", [fixture_ref(sqlite_db), fixture_ref(pg_db), "plain"])
def test_copy(db: str) -> None: ...

@fixture
@parametrize("books", [("Dune",), ("Emma",)])
def stocked(books): return list(books)

def test_lend(stocked): ...

@parametrize("sqlite_db", [fixture_ref(sqlite_db)])
def test_self(sqlite_db: str) -> None: ...
```

```text
test_cases.py::test_copy[sqlite_db] pick got sqlite
test_cases.py::test_copy[pg_db] pick got pg
test_cases.py::test_copy[plain] pick got plain
test_cases.py::test_lend[books0] fan out got ['Dune']
test_cases.py::test_lend[books1] fan out got ['Emma']
test_cases.py::test_self[sqlite_db] self got sqlite
6 passed
```

- PICK: `fixture_ref` takes "the name of the fixture to reference, or the fixture function itself" ([fixture_parametrize_plus.py L146-L160](https://github.com/smarie/python-pytest-cases/blob/3.10.1/src/pytest_cases/fixture_parametrize_plus.py#L146-L160)) [A]. A case can mix fixtures and plain values (P9) [A].
- A reference to the function lets an editor follow it to the fixture (judgment). mypy still does not check its type (P10: `fixture_ref(count)` with `count -> int` into `name: str`; mypy `Success`, pytest `AssertionError: got int`) [A].
- FAN OUT: `@fixture` reads `@parametrize` marks on a fixture ([pytest_goodies.md L6-L8](https://github.com/smarie/python-pytest-cases/blob/3.10.1/docs/pytest_goodies.md?plain=1#L6-L8)) [A]. P9 ran it [A].
- The docs expect to deprecate `@fixture` "if/when `@pytest.fixture` supports `@pytest.mark.parametrize`" (L12-L13) [A]. pytest closed that request as not planned ([#3960](https://github.com/pytest-dev/pytest/issues/3960)) [A].

## 3. rstest 0.29.1

cargo and rustc 1.99.0. One crate with `rstest = "0.29.1"` as a dev-dependency, one file in `tests/` per probe, `cargo test -q --test <key> -- --nocapture` (Appendix A).

```rust
// R1 (tests/pick.rs), in part
#[rstest]
#[case::sqlite(sqlite_db::default())]
#[case::pg(pg_db::default())]
fn copy(#[case] db: String) { println!("pick got {db}"); }

#[rstest]
fn copy_from(#[from(pg_db)] db: String) { println!("from got {db}"); }

// R2 (tests/tune.rs), in part
#[fixture]
fn stocked(#[default(vec![])] books: Vec<&'static str>) -> Vec<&'static str> { books }
#[fixture]
fn lib(stocked: Vec<&'static str>) -> String { format!("shelf {stocked:?}") }

#[rstest]
fn lend_with(#[with(vec!["Dune"])] stocked: Vec<&'static str>) { … }

#[rstest]
#[case::one(stocked::get(vec!["Dune"]))]
#[case::two(stocked::get(vec!["Dune", "Emma"]))]
fn lend_case(#[case] stocked: Vec<&'static str>) { … }

#[rstest]
#[case::deep(lib::get(stocked::get(vec!["Dune"])))]
fn lend_deep(#[case] lib: String) { … }
```

```text
pick got sqlite
pick got pg
from got pg
test result: ok. 3 passed
case got ["Dune"]
default got shelf []
case got ["Dune", "Emma"]
deep got shelf ["Dune"]
with got ["Dune"]
test result: ok. 5 passed
```

- PICK and TUNE per case are plain Rust expressions in the case attribute (R1, R2) [A]. rustc checks them (R7) [A]:

```text
// R7: #[case(count::default())] where count returns i32, into #[case] db: String
error[E0308]: mismatched types
  --> tests/types.rs:9:18
   |    expected `String`, found `i32`
```

- `fixture::get(...)` and `fixture::default()` are functions that the macro generates ([render/fixture.rs L109-L114](https://github.com/la10736/rstest/blob/v0.29.1/rstest_macros/src/render/fixture.rs#L109-L114)) [A]. A search of `rstest/src/lib.rs` and `README.md` at the tag found no mention of `::get(` (judgment from a grep).
- The maintainer's own advice for #172 is to call the fixture's function in the case ([comment](https://github.com/la10736/rstest/issues/172#issuecomment-1357410818)) [A].
- TUNE per test is `#[with(v1, …)]` on the argument ([lib.rs L446-L470](https://github.com/la10736/rstest/blob/v0.29.1/rstest/src/lib.rs#L446-L470)) [A]. It applies to every case of the test (judgment from the attribute's place).
- A case that tunes a fixture one level down must build each level: `lib::get(stocked::get(…))` (R2) [A]. In pytest, one `indirect` case reaches `stocked` through `lib` (P3).
- FAN OUT does not exist (R3) [A]:

```text
// R3: #[fixture] fn db(#[values("sqlite", "pg")] name: &str) -> String
error: cannot find attribute `values` in this scope
 --> tests/fanout.rs:5:9
```

- (a) A `#[case] db` beats a fixture `db`. The fixture, which panics, never ran. rustc printed no warning about it (R4) [A]:

```text
// R4: #[fixture] fn db() -> String { panic!("the fixture ran") }; #[case("case value".to_string())] fn shadow(#[case] db: String)
shadow got case value
test result: ok. 1 passed
```

- (b) Two values on one argument are refused at compile time (R5, R6) [A]. The messages come from [error.rs L23 and L248](https://github.com/la10736/rstest/blob/v0.29.1/rstest_macros/src/error.rs#L23):

```text
// R5: #[with(vec!["Dune"])] #[with(vec!["Emma"])] stocked
error: You cannot use 'with' attribute more than once for the same argument
// R6: #[case(vec!["Emma"])] … #[case] #[with(vec!["Dune"])] stocked
error: Duplicate argument: 'stocked' is already defined.
```

- (c) n/a: a fixture has no cases (R3).

## 4. ward 0.68.0b0 (archived)

CPython 3.12.15, `venvs/ward/bin/python -I -m ward --progress-style none --path test_ward.py --no-capture-output`, with `NO_COLOR=1 TERM=dumb COLUMNS=110`.

```python
# W1 (test_ward.py), in part
@test("pick {db}")
def _(db: str = each(sqlite_db, pg_db, "plain")) -> None: ...

@fixture
def fanned(name: str = each("a", "b")) -> str:
    return f"fanned {name!r}"

@test("fan out")
def _(f: str = fanned) -> None: ...

@test("using vs each {db}")
@using(db=sqlite_db)
def _(db: str = each(1, 2)) -> None: ...
```

```text
pick got sqlite      PASS  test_ward:19[1/3] pick sqlite
pick got pg          PASS  test_ward:19[2/3] pick pg
pick got plain       PASS  test_ward:19[3/3] pick plain
fan out got fanned Each(args=('a', 'b'))     PASS  test_ward:30 fan out
using vs each got sqlite                      PASS  test_ward:36 using vs each sqlite
```

- PICK is native, on the test's signature: "If any of the items inside `each` is a fixture, that fixture will be resolved and injected" ([writing_tests.rst L150-L152](https://github.com/darrenburns/ward/blob/f41c6164f3923660e3b03c3797913fab23496699/docs/source/guide/writing_tests.rst?plain=1#L150-L152)) [A]. W1 ran it [A].
- FAN OUT does not exist: "Currently, `each` can only be used in the signature of *tests*" ([writing_tests.rst L215](https://github.com/darrenburns/ward/blob/f41c6164f3923660e3b03c3797913fab23496699/docs/source/guide/writing_tests.rst?plain=1#L215)) [A].
- An `each` on a fixture is not refused. The fixture received the raw `Each(args=('a', 'b'))`, and the test ran once (W1) [A].
- (a) `@using(db=sqlite_db)` over `db=each(1, 2)` gives one test with `sqlite`. The two cases vanish with no warning (W1) [A].
- ward has no TUNE form that I found [C]. A ward fixture's parameters are other fixtures (judgment from the docs above).

## 5. vitest 5.1.2

node v24.21.0, TypeScript 7.0.2. vitest from `npm install --ignore-scripts vitest` in its own directory. Each run is `node node_modules/vitest/vitest.mjs run --root . --reporter=verbose --no-color`.

```ts
// V1 (vitest/probe.test.ts), in part
const test = base
  .extend('sqliteDb', async () => { built.push('sqlite'); return 'sqlite' })
  .extend('pgDb', async () => { built.push('pg'); return 'pg' })
  .extend('books', [] as string[])
  .extend('stocked', ({ books }) => [...books])

test.for(['sqliteDb', 'pgDb'] as const)('pick destructure %s', (name, { sqliteDb, pgDb }) => { … })
test.for(['sqliteDb', 'pgDb'] as const)('pick dynamic %s', (name, ctx) => { console.log(ctx[name]) })

for (const books of [['Dune'], ['Dune', 'Emma']]) {
  describe(`tune ${books.join('+')}`, () => {
    test.override('books', books)
    test('lend', ({ stocked }) => { … })
  })
}

describe('two overrides', () => {
  test.override('books', ['one'])
  test('first', ({ stocked }) => { … })
  test.override('books', ['two'])
  test('second', ({ stocked }) => { … })
})

test.each([{ stocked: ['case value'] }])('each shadow', ({ stocked }) => { … })
test.for([{ stocked: ['case value'] }])('for no shadow', (c, { stocked }) => { … })
```

```text
pick destructure sqliteDb sqlite built so far sqlite,pg
pick destructure pgDb pg built so far sqlite,pg,sqlite,pg
tune got [ 'Dune' ]
tune got [ 'Dune', 'Emma' ]
first got [ 'two' ]
second got [ 'two' ]
each shadow got [ 'case value' ]
for got case [ 'case value' ] and fixture []
 × probe.test.ts > pick dynamic sqliteDb
   → The 2nd argument inside a fixture must use object destructuring pattern, e.g. ({ task } => {}). Instead, received "ctx".
 Tests  2 failed | 8 passed (10)
```

- PICK per case: a `.for` case can only choose among fixtures it destructures. Each case built both `sqlite` and `pg` (V1) [A].
- A dynamic read, `ctx[name]`, is refused (V1) [A]. vitest reads the destructured names to decide which fixtures to build ([fixture.ts L712](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/runtime/runner/fixture.ts#L712)) [A].
- PICK per `describe`: `test.override('db', ({ pgDb }) => pgDb)` (V2, below) [A].
- TUNE: `test.override` sets "fixture values for all tests within the current suite and its nested suites. This must be called at the top level of a `describe` block" ([test.md L290-L292](https://github.com/vitest-dev/vitest/blob/v5.1.2/docs/api/test.md?plain=1#L290-L292)) [A]. So a TUNE per case needs one `describe` per case (V1) [A].
- (b) Two overrides in one `describe`: both tests got `['two']`, also `first`, which is written above the second override (V1) [A]. The source keeps one entry per suite in a map, `this._overrides.set(suite, registrations)` ([fixture.ts L92-L111](https://github.com/vitest-dev/vitest/blob/v5.1.2/packages/vitest/src/runtime/runner/fixture.ts#L92-L111)) [A].
- An inner `describe` wins over an outer one ([test-context.md L817-L842](https://github.com/vitest-dev/vitest/blob/v5.1.2/docs/guide/test-context.md?plain=1#L817-L842)) [A, not probed].
- (a) `.each` gives the test only the case object, so no fixture is visible. `.for` gives the case and the fixtures as two arguments, so the names do not clash (V1) [A]. The docs: `test.for` is the "Alternative to `test.each` to provide `TestContext`" ([test.md L603-L607](https://github.com/vitest-dev/vitest/blob/v5.1.2/docs/api/test.md?plain=1#L603-L607)) [A].

```ts
// V2 (vitest2/probe2.test.ts), in part; vitest.config.mjs has two projects, a and b, with provide: { url: '/a' } and { url: '/b' }
const test = base
  .extend('sqliteDb', () => 'sqlite').extend('pgDb', () => 'pg')
  .extend('db', ({ sqliteDb }) => sqliteDb)
  .extend('url', { injected: true }, '/default')

for (const pick of ['sqlite', 'pg'] as const) {
  describe(`pick ${pick}`, () => {
    test.override('db', pick === 'pg' ? ({ pgDb }) => pgDb : ({ sqliteDb }) => sqliteDb)
    test('copy', ({ db }) => { … })
  })
}
test('reads url', ({ url }) => { … })
```

```text
 ✓ |b| probe2.test.ts > pick sqlite > copy      (override pick got sqlite)
 ✓ |b| probe2.test.ts > pick pg > copy          (override pick got pg)
 ✓ |b| probe2.test.ts > reads url               (url /b)
 ✓ |a| probe2.test.ts > pick sqlite > copy
 ✓ |a| probe2.test.ts > pick pg > copy
 ✓ |a| probe2.test.ts > reads url               (url /a)
 Tests  6 passed (6)
```

- FAN OUT exists only by project: an `{ injected: true }` fixture takes a value from each project's `provide` ([test-context.md L668-L670](https://github.com/vitest-dev/vitest/blob/v5.1.2/docs/guide/test-context.md?plain=1#L668-L670)) [A].
- Every test in the file ran once per project, also the tests that do not use `url` (V2) [A].

Types (V3, `tsc --noEmit --strict` on `types.check.ts`) and the run-time check (V4):

```text
// V3: test.override('books', 3); test.override('nobooks', ['x']); ({ stocked }) => { const n: number = stocked }
types.check.ts(8,26): error TS2769: … Argument of type 'number' is not assignable to parameter of type 'string[]'.
types.check.ts(9,17): error TS2769: … Argument of type '"nobooks"' is not assignable to parameter of type '"$__file" | "$__test" | "$__worker" | "books" | "stocked"'.
types.check.ts(10,41): error TS2322: Type 'string[]' is not assignable to type 'number'.
// V4: the same unknown override, run by vitest
got []
 ✓ p3.test.ts > unknown override > lend
```

- tsc checks the key and the value of an override, and the fixture's type in the test (V3) [A].
- vitest itself runs an override of an unknown key with no error (V4) [A]. The docs say "you cannot introduce new fixtures inside `test.override`" ([test-context.md L844](https://github.com/vitest-dev/vitest/blob/v5.1.2/docs/guide/test-context.md?plain=1#L844)) [A]. Only the type checker enforces it (V3, V4).

## 6. Playwright Test 1.65.2

node v24.21.0, TypeScript 7.0.2, no browser. Playwright from `npm install --ignore-scripts @playwright/test` with `PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1`. Each run is `node node_modules/@playwright/test/cli.js test --reporter=list`. The config has two projects, `p1` and `p2`, each with `use: { books: [...] }`, and `workers: 1`.

```ts
// PW1, in part. fixtures.ts:
export const test = base.extend<F>({
  books: [[], { option: true }],
  stocked: async ({ books }, use) => { await use([...books]) },
  sqliteDb: async ({}, use) => { await use('sqlite') },
  pgDb: async ({}, use) => { await use('pg') },
  db: async ({ sqliteDb }, use) => { await use(sqliteDb) },
})
// probe.spec.ts:
for (const books of [['Dune'], ['Dune', 'Emma']]) {
  test.describe(`tune ${books.join('+')}`, () => {
    test.use({ books })
    test('lend', ({ stocked }) => { … })
  })
}
for (const pick of ['sqlite', 'pg']) {
  test.describe(`pick ${pick}`, () => {
    test.use({ db: pick === 'pg' ? async ({ pgDb }, use) => { await use(pgDb) } : async ({ sqliteDb }, use) => { await use(sqliteDb) } })
    test('copy', ({ db }) => { … })
  })
}
test.describe('two uses', () => {
  test.use({ books: ['one'] })
  test('first', ({ stocked }) => { … })
  test.use({ books: ['two'] })
  test('second', ({ stocked }) => { … })
})
test('project value', ({ stocked }) => { … })
```

```text
Running 14 tests using 1 worker
tune got [ 'Dune' ]              ✓ [p1] › tune Dune › lend
tune got [ 'Dune', 'Emma' ]      ✓ [p1] › tune Dune+Emma › lend
pick got sqlite                  ✓ [p1] › pick sqlite › copy
pick got pg                      ✓ [p1] › pick pg › copy
first got [ 'two' ]              ✓ [p1] › two uses › first
second got [ 'two' ]             ✓ [p1] › two uses › second
project got [ 'proj1' ]          ✓ [p1] › project value
… the same seven under [p2], with project got [ 'proj2' ]
14 passed
```

- TUNE: an option fixture is declared as a tuple with `{ option: true }` ([test-parameterize-js.md L69-L81](https://github.com/microsoft/playwright/blob/v1.65.2/docs/src/test-parameterize-js.md?plain=1#L69-L81)) [A].
- `test.use` "can be called either in the global scope or inside `test.describe`. It is an error to call it within `beforeEach` or `beforeAll`" ([class-test.md L1950-L1969](https://github.com/microsoft/playwright/blob/v1.65.2/docs/src/test-api/class-test.md?plain=1#L1950-L1969)) [A]. So a TUNE per case needs one `describe` per case (PW1) [A].
- PICK: "It is also possible to override a fixture by providing a function" (class-test.md L1971) [A]. PW1 picked `pgDb` that way, per `describe` [A].
- (b) Two `test.use` in one `describe`: both tests got `['two']` (PW1) [A]. Playwright pushes each `test.use` onto the suite's list and builds one pool per suite ([testType.ts L274-L279](https://github.com/microsoft/playwright/blob/v1.65.2/packages/playwright/src/common/testType.ts#L274-L279), [poolBuilder.ts L62-L64](https://github.com/microsoft/playwright/blob/v1.65.2/packages/playwright/src/common/poolBuilder.ts#L62-L64)) [A]. A user reported the same in [#27138](https://github.com/microsoft/playwright/issues/27138#issuecomment-1740324944) [A].
- (c) FAN OUT exists only by project ([test-parameterize-js.md L5-L7, L69-L73](https://github.com/microsoft/playwright/blob/v1.65.2/docs/src/test-parameterize-js.md?plain=1#L69-L73)) [A]. 7 tests × 2 projects ran 14 times. A `test.use` in a `describe` beat the project's value (PW1) [A].
- Case lists are a plain `forEach` loop ([test-parameterize-js.md L9-L22](https://github.com/microsoft/playwright/blob/v1.65.2/docs/src/test-parameterize-js.md?plain=1#L9-L22)) [A]. The team declined `test.each` ([#7036](https://github.com/microsoft/playwright/issues/7036#issuecomment-2173954919)) [A].

```text
// PW2: test.use({ nobooks: ['x'] }) in a describe (with @ts-expect-error), run by Playwright
unknown got []
  ✓  1 a/unknown.spec.ts:5:3 › unknown key › lend
// PW3: tsc --noEmit --strict on test.use({ books: 3 }); test.use({ nobooks: ['x'] }); const n: number = stocked
types.check.ts(3,14): error TS2322: Type 'number' is not assignable to type '[TestFixtureValue<string[], …
types.check.ts(4,14): error TS2561: Object literal may only specify known properties, but 'nobooks' does not exist in type 'Fixtures<…
types.check.ts(5,41): error TS2322: Type 'string[]' is not assignable to type 'number'.
```

- Playwright runs an unknown key with no error (PW2) [A]. The source registers a key with no previous registration as a new test-scoped fixture ([fixtures.ts L137-L156](https://github.com/microsoft/playwright/blob/v1.65.2/packages/playwright/src/common/fixtures.ts#L137-L156)) [A]. tsc refuses it (PW3) [A].
- `test.use` of a worker-scoped fixture inside a `describe` is a load error: "Cannot use({ … }) in a describe group, because it forces a new worker" ([fixtures.ts L161-L164](https://github.com/microsoft/playwright/blob/v1.65.2/packages/playwright/src/common/fixtures.ts#L162-L164)) [A, not probed].

## 7. JUnit Jupiter 6.1.3, GoogleTest and Jest

### 7a. JUnit Jupiter 6.1.3

OpenJDK 21.0.13.1 from `nix-shell -p jdk`. `junit-platform-console-standalone-6.1.3.jar` from Maven Central; its SHA-1 matched the published `.sha1`. JUnit's fixture is a `ParameterResolver` extension (judgment: the closest equivalent).

```java
// J1 (CollideA.java), in part; Db is a ParameterResolver for every String parameter
@ExtendWith(Db.class)
class CollideA {
    @ParameterizedTest @ValueSource(strings = {"case value"})
    void shadow(String db) { … }

    @ParameterizedTest @ValueSource(ints = {1, 2})
    void mixed(int n, String db) { … }
}

// J2 (FanOut.java), in part
@ParameterizedClass
@ValueSource(strings = {"sqlite", "pg"})
class FanOut {
    @Parameter String db;
    @Test void plain() { … }
    @ParameterizedTest @ValueSource(ints = {1, 2, 3})
    void product(int n) { … }
}
```

```text
===== CollideA
│     ├─ shadow(String) ✔
│     │  └─ [1] db = "case value" ✘ Discovered multiple competing ParameterResolvers for parameter [java.lang.String db] in method [void probe.CollideA.shadow(java.lang.String)]: probe.Db@60a2630a, org.junit.jupiter.params.ParameterizedTestMethodParameterResolver@2bd2b28e
│     └─ mixed(int, String) ✔
│        ├─ [1] n = 1 ✔        (mixed got 1 resolver value)
│        └─ [2] n = 2 ✔
[         2 tests successful      ]
[         1 tests failed          ]
===== FanOut
│     ├─ [1] db = "sqlite" ✔
│     │  ├─ product(int) ✔  [1] n = 1 ✔  [2] n = 2 ✔  [3] n = 3 ✔
│     │  └─ plain() ✔
│     └─ [2] db = "pg" ✔
│        ├─ product(int) ✔  …
│        └─ plain() ✔
[         8 tests successful      ]
```

- (a) A case value and a resolver for one parameter fail that invocation, at run time (J1) [A]. The message comes from [ParameterResolutionUtils.java L143-L152](https://github.com/junit-team/junit-framework/blob/r6.1.3/junit-jupiter-engine/src/main/java/org/junit/jupiter/engine/execution/ParameterResolutionUtils.java#L143-L152) [A].
- The rule is positional: indexed parameters first, then aggregators, then "arguments supplied by a `ParameterResolver` must be declared last" ([parameterized-classes-and-tests.adoc L78-L89](https://github.com/junit-team/junit-framework/blob/r6.1.3/documentation/modules/ROOT/pages/writing-tests/parameterized-classes-and-tests.adoc?plain=1#L78-L89)) [A]. J1's `mixed` shows the split [A].
- PICK: a case cannot name a resolver. A `@TestTemplate` provider can give each invocation "a list of additional extensions that will only be used for the next invocation" ([providing-invocation-contexts-for-test-templates.adoc L1-L7](https://github.com/junit-team/junit-framework/blob/r6.1.3/documentation/modules/ROOT/pages/extensions/providing-invocation-contexts-for-test-templates.adoc?plain=1#L1-L7)) [B]. That is an extension's code, not a case's line (judgment).
- TUNE: a resolver can read an annotation on the parameter; `@TempDir` has a `cleanup` attribute ([built-in-extensions.adoc L95](https://github.com/junit-team/junit-framework/blob/r6.1.3/documentation/modules/ROOT/pages/writing-tests/built-in-extensions.adoc?plain=1#L95)) [B]. That tunes per test, not per case. A request for a case's arguments in the set-up methods was closed not planned ([#944](https://github.com/junit-team/junit-framework/issues/944)) [A].
- FAN OUT: `@ParameterizedClass` runs "_all_ tests in a test class … multiple times with different arguments". It is "currently an _experimental_ feature" ([parameterized-classes-and-tests.adoc L6-L13](https://github.com/junit-team/junit-framework/blob/r6.1.3/documentation/modules/ROOT/pages/writing-tests/parameterized-classes-and-tests.adoc?plain=1#L6-L13)) [A]. J2 ran it [A].
- (c) A parameterized class with 2 cases and a parameterized test with 3 cases gave 2 × 3 invocations, and `plain` ran twice (J2) [A].
- Types: `resolveParameter` returns `Object` ([ParameterResolver.java L113](https://github.com/junit-team/junit-framework/blob/r6.1.3/junit-jupiter-api/src/main/java/org/junit/jupiter/api/extension/ParameterResolver.java#L113)) [A]. javac cannot check what a resolver gives (judgment).

### 7b. GoogleTest 1.18.0 (docs only, no probe)

- FAN OUT is the documented shape. "First you should define a fixture class. It must be derived from both `testing::Test` and `testing::WithParamInterface<T>`" ([advanced.md L1069-L1078](https://github.com/google/googletest/blob/v1.18.0/docs/advanced.md?plain=1#L1069-L1078)) [B].
- Each test names the fixture class with `TEST_P(FooTest, DoesBlah)`; the `_P` marks it parameterized (L1103-L1111) [B]. So the test's line shows that the fixture has cases (judgment).
- The cases sit elsewhere, in `INSTANTIATE_TEST_SUITE_P(MeenyMinyMoe, FooTest, testing::Values(...))` (L1125-L1136) [B].
- I found no PICK or TUNE form [C]. No collision was probed.

### 7c. Jest 30.5.2 (docs only)

- Jest has no fixture API. Its [GlobalAPI.md at v30.5.2](https://github.com/jestjs/jest/blob/v30.5.2/docs/GlobalAPI.md) has no occurrence of "fixture" or "extend" (`grep -c -i 'fixture\|extend'` → 0) [A].
- Jest has `beforeEach`, `afterEach` and `test.each` (same file) [A]. A request for fixtures, [#13209](https://github.com/jestjs/jest/issues/13209), was closed by the stale bot [A].

## 8. Complaints in detail

- pytest's PICK request, [#349](https://github.com/pytest-dev/pytest/issues/349), is the most reacted item found here: 703 reactions, 124 comments, open since 2013 [A].
- pytest keeps a proposal page for it, `fixture_request`. The page is `:orphan:`, outside the docs index, and states no decision ([parametrize_with_fixtures.rst L1-L10](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/proposals/parametrize_with_fixtures.rst?plain=1#L1-L10)) [A]. It only says "This document outlines a proposal around using fixtures as input of parametrized tests or fixtures".
- A maintainer names the obstacle: a picked fixture that has params of its own. "external implementation currently break down the moment one of the fixtures we depend on is actually parameterized" ([comment](https://github.com/pytest-dev/pytest/issues/349#issuecomment-2775508768)) [A]. The same fault was reported against pytest-lazy-fixtures ([dev-petrov#5](https://github.com/dev-petrov/pytest-lazy-fixtures/issues/5)) [A].
- The plugins depend on pytest's private internals, and two broke on a pytest release:
  - pytest-lazy-fixture 0.6.3 fails on pytest 8 with `'CallSpec2' object has no attribute 'funcargs'` ([TvoroG#65](https://github.com/TvoroG/pytest-lazy-fixture/issues/65)) [A]. It still had 355,629 downloads in the last month [A].
  - pytest-cases 3.10.1 fails on pytest 9.1 and 9.2 (P0, [smarie#385](https://github.com/smarie/python-pytest-cases/issues/385)) [A].
- Downloads in the last month (pypistats, fetched 2026-12-04): pytest-lazy-fixtures 2,259,806; pytest-cases 901,729; pytest-lazy-fixture 355,629 [A]. pytest-cases does more than PICK, so its count is not all PICK demand (judgment).
- For TUNE, pytest users call `indirect` confusing ([#8109](https://github.com/pytest-dev/pytest/issues/8109), 59 reactions) [A].
- rstest's maintainer says both PICK by fixture name and FAN OUT cannot be built in a procedural macro, because the macro sees one function at a time ([#29](https://github.com/la10736/rstest/issues/29#issuecomment-1234478263), [#172](https://github.com/la10736/rstest/issues/172#issuecomment-1357410818)) [A]. Both issues have few reactions: 8 and 2 [A].
- vitest closed both of its requests by adding a feature: `test.for` for fixtures in cases ([#4642](https://github.com/vitest-dev/vitest/issues/4642)) and `test.scoped`, now `test.override`, for TUNE ([#6226](https://github.com/vitest-dev/vitest/issues/6226)) [A].
- Playwright declined both a TUNE per test ([#27138](https://github.com/microsoft/playwright/issues/27138), not planned) and `test.each` ([#7036](https://github.com/microsoft/playwright/issues/7036)) [A].
- JUnit's FAN OUT request, [#878](https://github.com/junit-team/junit-framework/issues/878), waited from 2017-06-09 to 2025-02-28, with 148 reactions [A].

## 9. What I could not establish, and what rests on judgment

- **Type checkers.** Only mypy 2.4.1 ran on the Python probes, and only tsc 7.0.2 on the TypeScript probes. pyright and ty did not run. ward's signatures went through no type checker.
- **Unmeasured cells.** The pytest-cases TUNE form, the GoogleTest rows, JUnit's test-template PICK and its annotation TUNE, and the types of a project's `use` (Playwright) or `provide` (vitest). In PW1 the config cast `use` with `as any`, so it says nothing about those types.
- **(c) in pytest-cases**: not probed.
- **The rstest docs.** "No mention of `::get(`" rests on a grep of two files at the tag.
- **Complaint search.** The issues came from `gh api search/issues` sorted by reactions, plus the plugin trackers. An issue with an unusual title may be missing. pytest's Discussions were not searched. Each number in the complaints table was re-read with `gh api repos/…/issues/<n>` on 2026-12-04.
- **What counts as a fixture in JUnit.** I treated a `ParameterResolver` as JUnit's fixture. A `@BeforeEach` field is another reading. Under it, JUnit has no PICK and no TUNE at all.
- **Judgment.** That an editor can follow `fixture_ref(fn)` or ward's `each(fn)` to the fixture. That an accidental case-name collision in pytest is "the documented override, met by accident".

## Appendix A. Commands

`$R` is `/tmp/purba-research-1424`. Every probe has its own directory under `$R/<runner>/`. Each package was installed into its own new directory or venv. Each source was cloned with `git clone --depth 1 --branch <tag>` into `$R/src/`.

| keys | command |
|---|---|
| P0 | `uv venv --python 3.13 $R/venvs/cases`; `uv pip install pytest-cases pytest` (pytest 9.2.0); a one-line test; then `uv pip install pytest==9.0.2` and the same test passed |
| P1-P8 | `uv venv --python 3.13 $R/venvs/pytest`; `uv pip install pytest pytest-lazy-fixtures mypy`; in `$R/pytest/<dir>/`: `$P -I -m pytest -p no:cacheprovider -v -s` (P4 and P5 add `-W error`; P5 adds `-rA`); P1 also `--setup-plan -q`; P1 and P2 also `$P -I -m mypy --strict <file>`. Dirs: P1 `pick`, P2 `types`, P3 `tune`, P4 `fanout`, P5 `collide_a`, P6 `collide_b`, P7 `collide_b2`, P8 `collide_b3` (P6 with `test_two`'s value changed to `("Zed",)`) |
| P9, P10 | `$R/venvs/cases/bin/python -I -m pytest -p no:cacheprovider -v -s` in `$R/pytest/cases/`; P10 in `$R/pytest/cases_types/`, also `-I -m mypy --strict` |
| R1-R7 | `cargo new --lib probe`; `cargo add --dev rstest`; `CARGO_TARGET_DIR=$R/rstest/target cargo test -q --test <name> -- --nocapture` for `pick`, `tune`, `fanout`, `collide_a`, `collide_b`, `collide_b2`, `types` |
| W1 | `uv venv --python 3.12 $R/venvs/ward`; `uv pip install ward==0.68.0b0`; `NO_COLOR=1 TERM=dumb COLUMNS=110 $R/venvs/ward/bin/python -I -m ward --progress-style none --path test_ward.py --no-capture-output` |
| V1-V4 | `npm install --ignore-scripts vitest typescript` in `$R/vitest/`; `node node_modules/vitest/vitest.mjs run --root . --reporter=verbose --no-color` in `$R/vitest` (V1), `$R/vitest2` (V2), `$R/vitest3` (V4); V3: `node node_modules/typescript/bin/tsc --noEmit --strict --skipLibCheck --module nodenext --moduleResolution nodenext --target es2022 types.check.ts` |
| PW1-PW3 | `PLAYWRIGHT_SKIP_BROWSER_DOWNLOAD=1 npm install --ignore-scripts @playwright/test typescript` in `$R/playwright/`; `node node_modules/@playwright/test/cli.js test --reporter=list` (PW1), with `-c a/playwright.config.ts` (PW2); PW3: tsc as in V3 |
| J1, J2 | `curl` of `junit-platform-console-standalone-6.1.3.jar` and its `.sha1` from Maven Central; `nix-shell -p jdk --run "bash run.sh"`: `javac -parameters -cp console.jar -d classes src/probe/*.java`, then `java -jar console.jar execute -cp classes --disable-banner --disable-ansi-colors --details=tree --select-class probe.<Class>` |
| docs only | `gh api repos/jestjs/jest/contents/docs/GlobalAPI.md?ref=v30.5.2`; `gh api repos/google/googletest/contents/docs/advanced.md?ref=v1.18.0` |
| complaints | `gh api repos/<owner>/<repo>/issues/<n> --jq '[.state, .state_reason, .created_at, .closed_at, .reactions.total_count, .reactions["+1"], .comments, .title]'`; quotes from `gh api repos/<owner>/<repo>/issues/<n>/comments`; `curl https://pypistats.org/api/packages/<name>/recent`; `curl https://pypi.org/pypi/<name>/json` |

## Appendix B. Versions

| tool | source read | version run |
|---|---|---|
| pytest | tag `9.2.0`, commit `ae1d0ff57b8bd4252da9ade7353523ac0ac73281` | 9.2.0 (P1-P8), 9.0.2 (P9, P10); CPython 3.13.13; mypy 2.4.1 |
| pytest-lazy-fixtures | tag `1.4.1`, commit `de9b74942e57450d6d2c29b0d2bdc715ef8e22f3` | 1.4.1 |
| pytest-cases | tag `3.10.1`, commit `d495c03c1beffd03dfa893acad70c6af6d5bf906` | 3.10.1 |
| rstest | tag `v0.29.1`, commit `1ba1fd96029848ebf640c474aaf6969beee923e3` | 0.29.1; cargo and rustc 1.99.0 |
| ward | tag `release/0.68.0b0`, commit `f41c6164f3923660e3b03c3797913fab23496699` | 0.68.0b0; CPython 3.12.15 |
| vitest | tag `v5.1.2`, commit `a718e12109d7b98bac10c9f376dfeb6fe1ec309f` | 5.1.2; node v24.21.0; TypeScript 7.0.2 |
| Playwright Test | tag `v1.65.2`, commit `be480cb5adbb37990e8c7042025ae2dedfdc330a` | 1.65.2; node v24.21.0; TypeScript 7.0.2; no browser |
| JUnit | tag `r6.1.3`, commit `f59f60d2cebdf2224235d81f781b1f310cbc8138` | Jupiter 6.1.3 (console 6.1.3); OpenJDK 21.0.13.1 |
| GoogleTest | tag `v1.18.0`, `docs/advanced.md` | not run |
| Jest | tag `v30.5.2`, `docs/GlobalAPI.md` | not run |

## Appendix C. Liveness

Measured on 2026-12-04 with `gh api repos/<owner>/<repo>` and the PyPI JSON API.

| project | latest release | date | state |
|---|---|---|---|
| TvoroG/pytest-lazy-fixture | 0.6.3 on PyPI | 2020-02-01 | not archived; last push 2023-10-02; fails on pytest 8 |
| dev-petrov/pytest-lazy-fixtures | 1.4.1 | 2026-08-12 | active |
| smarie/python-pytest-cases | 3.10.1 | 2026-03-02 | not archived; fails on pytest 9.1 and later (P0) |
| darrenburns/ward | 0.68.0b0 on PyPI | 2023-12-18 | **archived** |
| la10736/rstest | 0.29.1 | 2026-11-29 | active |
