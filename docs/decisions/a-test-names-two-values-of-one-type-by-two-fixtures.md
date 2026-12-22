# A test names two values of one type by two fixtures

## Context and Problem Statement

Two inputs that name one fixture get one value, as [a test with no `case(…)` names the fixture of each input](a-test-names-the-fixture-of-each-input.md#decision-outcome) decides.
A test of a copy needs two databases: the one that it copies from, and the one that it copies to.

| fact | source |
|---|---|
| with one value for each type, a copy that copies nothing passed its test | [RESULTS.md at 010dda45](../evidence/a-test-names-two-values-of-one-type-by-two-fixtures/ways-for-two-inputs/RESULTS.md) |
| each way that gave the test two objects failed that copy | the same |
| where a fixture built `Database`, a fixture that named it, in a test that named only `NewType`s of it, got a third database, and the broken copy passed | the same |
| mypy 2.4.0, pyright 1.1.414 and ty 0.0.93 passed that fixture | the same |
| one fixture, `def tx[D: Database](db: D) -> Tx[D]`, built both reagents in the sketch | the same |
| a type that held both databases hid them from purba, and its fixture built each database itself, not through the fixture of `Database` | the same |
| in `src: Tx[SourceDb]`, no agent that read blind named the fixture of `src` from the test's line alone; in `= use(tx, source)`, two of three did | [readers at 30147b4e](../evidence/a-test-names-two-values-of-one-type-by-two-fixtures/blind-reader-rankings/) |
| the experiment shape has no `use(tx, source)` and no `@fixture` | [issuecomment-6884183158.md L41, L45](../evidence/a-test-names-two-values-of-one-type-by-two-fixtures/experiment-meets-skeleton/issuecomment-6884183158.md) |

The rows of the first prototype that do not name a type checker come from a sketch of the rules, so each is a simulation.

## Considered Options

- **Two fixtures under `@fixture` build the two values, and one generic fixture `tx` draws a reagent from each, `use(tx, source)`.** The experiment shape has neither.
- **The refusal of two inputs that name one fixture stays, and the tester writes a type that holds both values.** The type hides its values from purba. Its fixture also skips the fixture of `Database`.
- **Two `NewType`s of the type, each with a fixture of its own, and one generic fixture draws a reagent for each.** A reader of `src: Tx[SourceDb]` finds its fixture only through another file.
- **A `NewType` sits on the input that the test names.** For a stock, a test reached it through a reagent, so each reagent needed a `NewType` too.
- **Fixtures builds a `NewType` through the fixture of its type.** A fixture that names the type then gets a third value. Only a refusal of execution stops it.
- **Execution refuses a fixture that names one stock twice.** Both names reach one shared stock.

## Decision Outcome

**Reach:** `crates/**` `tests/**` `/CONTEXT.md` `/LANDSCAPE.md`

**Area:** fixtures

**A [test](../../CONTEXT.md#test) names two values of one type by two fixtures.**
The line of the test, or of each of its cases, names where each value comes from.

```python
def source() -> Database: ...

def target() -> Database: ...

def test_copy(src: Database = use(source), dst: Database = use(target)) -> None: ...
```

- **A test names two values of any other type by two fixtures too.** `alice: User = use(alice)` and `bob: User = use(bob)` name two users.

**Downside:**

- **A tester writes a fixture for each value of one type.**

## Confirmation

`mise run test:wheel` checks in `tests/use.bats` that two fixtures of one type give a test two values.
[A test with no `case(…)` names the fixture of each input](a-test-names-the-fixture-of-each-input.md#decision-outcome) says how a test names its inputs.

## Evidence

- **[ways-for-two-inputs](../evidence/a-test-names-two-values-of-one-type-by-two-fixtures/ways-for-two-inputs/).** The results of a prototype on ways that a test names two inputs of one type. Each way ran one test against a real copy and a planted bug, on Python 3.12 and 3.14. The type checkers mypy, pyright and ty then checked every module.
- **[blind-reader-rankings](../evidence/a-test-names-two-values-of-one-type-by-two-fixtures/blind-reader-rankings/).** The answers and rankings of three blind readers over eight ways to write seven tests, with their brief and key. Three fresh agents read the eight ways shuffled under the letters A to H, each with a different shuffle. The brief forbade running any file, and asked for a ranking of the ways in each test module.
- **[experiment-meets-skeleton](../evidence/a-test-names-two-values-of-one-type-by-two-fixtures/experiment-meets-skeleton/).** The agent's resolution of [How does the experiment shape meet the walking skeleton?](https://github.com/kalonji-tools/purba/issues/968), as it read on 2026-11-14. It decides that the experiment shape is the one form of a test, and that assertion stays.
