## Resolved

**Every surveyed runner says what a test is through its shape, and none requires a test to name everything that affects it.**
Rust and Go refuse a wrong shape before any test runs. JUnit finds it at discovery, logs a warning, does not run the method, and exits 0.
pytest, `unittest`, Ward, Jest and Vitest mostly find it at the call.
Three runners pass a test whose body never ran: `unittest`, Ward and Vitest. pytest did too, before 4.4.0.
Only JUnit gives a test its inputs by type. Only Rust gives a returned value a meaning of its own.

The findings, with a source or a measurement for each claim: [`research/test-interface.md`](https://github.com/kalonji-tools/purba/blob/d69fba8fd2c6a8705829aecd9af2a19ad52695ba/research/test-interface.md) on the `research/test-interface` branch, which is never merged.

| question | answer | tier |
|---|---|---|
| 1. the unit | a function or a method, or a `test()` call in Jest and Vitest. Each case of a parametrized test gets its own line in pytest, Ward, JUnit, Jest and Vitest, and in Go through subtests. `cargo test` has no parametrization, and a passing `unittest` subtest gets no line | [A] |
| 2. what a test takes | by type: JUnit's `ParameterResolver` alone · one typed context: Go's `*testing.T` · by name: pytest, Vitest · by default value: Ward · nothing: Rust, `unittest` | [A] |
| 3. what a test returns | a meaning: Rust alone, `Err` or a failing `ExitCode` fails the test · a promise is awaited: Jest, Vitest · refused: Go, for the whole package · not run, with a warning: JUnit · passes, with a warning: pytest, `unittest` · ignored: Ward, Vitest | [A] |
| 4. async and generator | async without a plugin fails in pytest, and passes unrun in `unittest`. A generator stops the whole pytest session, passes unrun in `unittest`, Ward and Vitest, runs through `co` in Jest when it is not async, and does not compile in Rust | [A] |
| 5. what changes around a test | every runner has setup that applies to a test the test does not name. Rust comes closest to none: it has no hooks, but tests in one process share statics | [A] |
| 6. how misuse is reported | the stage decides how much a refusal costs: Go fails the package, pytest's generator error the session, Jest's `test()` with no function the file. A function that just misses the naming or marking rule is silently not collected in all seven runners that collect by name or marker | [A] |
| 7. definitions | *xUnit Test Patterns*: a test is "A procedure … that can be used to verify that the system under test (SUT) is behaving as expected", and a fixture is "the preconditions of the test". JUnit's guide alone defines a test in one sentence | [A], [C] for nextest and for any rule on what a test returns |

### Facts that bear on [What is a test's interface: what it takes, what it returns, and what may change around it?](https://github.com/kalonji-tools/purba/issues/689)

- **"A test names its inputs by type" has one precedent, JUnit.** Its guide says that a resolver may also go by name or by annotation.
- **"Nothing affects a test unless the test names it" has no precedent.** *xUnit Test Patterns* names the cost of the opposite: implicit setup "can however lead to Obscure Tests … caused by a Mystery Guest".
- **A test that passes without its body is a known failure of runners.** pytest closed it for `async def` in 4.4.0. purba today prints `unknown` for an `async` test or a generator test, and never `passed`.
- **A meaning for a returned value is rare and contested.** pytest 8.4.0 failed a test that returned a value, and 8.4.1 brought back the warning, because 8.4.0 had removed it "by accident". With the wheel from `main` at `d369fee`, a test that asserts and then returns `False` prints `passed`.
- **The earlier the stage, the more a refusal stops.** Go and pytest stop a whole package or session for one wrong test. JUnit refuses one method, and exits 0. Neither shape is what [an error stops only the work that depends on it](https://github.com/kalonji-tools/purba/blob/d369fee/docs/decisions/an-error-stops-only-the-work-that-depends-on-it.md#decision-outcome) decides for purba.
- **A name rule silently leaves out a function that just misses it.** purba collects `def test*`, so `def check_x()` is never a test, and nothing says so.

### Checked again before posting

From fresh fixtures, outside any checkout of purba:

- `unittest` on CPython 3.13.15: an `async def` method, a generator method, and a method that returns `False` each print `ok`. The two marker files that the first two bodies write are absent. The generator and the return print a `DeprecationWarning`.
- pytest 9.1.1: a test that returns `False` passes with `PytestReturnNotNoneWarning`; an `async def` fails with "async def functions are not natively supported"; a generator test gives "'yield' keyword is allowed in fixtures, but not in tests", and "Interrupted: 1 error during collection" stops the other file.
- go1.26.8: `func TestRet(t *testing.T) int` gives "wrong signature for TestRet" and `FAIL rt [setup failed]`; `testLower` never runs, and the package passes without it.

Against the saved runs and sources:

- JUnit, `M19-returns-stderr.txt`: each non-void `@Test` method "must not return a value. It will not be executed.", and the run exits 0.
- Vitest, `v04_generator`: both generator tests print `✓` with `RAN=[]`, and the run exits 0.
- pytest's changelog at 9.1.1: the 4.4.0 entry ("Previously ``async`` functions would not execute at all but still be marked as "passed"."), and the 8.4.0 and 8.4.1 entries on a returned value.

### Corrections to the file

- **purba's row is [A], and not [B].** The file relays it from this issue. A run of the wheel from `main` at `d369fee` printed `passed` for a test that asserts and then returns `False`.

Assisted-by: Claude:claude-opus-5-5
