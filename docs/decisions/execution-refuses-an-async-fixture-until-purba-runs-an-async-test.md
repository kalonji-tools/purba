# Execution refuses an async fixture until purba runs an async test

## Context and Problem Statement

A [test](../../CONTEXT.md#test) names the fixture of each [input](../../CONTEXT.md#input) in `use(…)`, as [a test with no `case(…)` names the fixture of each input](a-test-names-the-fixture-of-each-input.md#decision-outcome) says.
No record says whether purba builds an async fixture.

| fact | source |
|---|---|
| the 1015 runner never runs the body of an async fixture; it catches the coroutine that the fixture gives only through the type that the test declares, and passes an input with no type or the type `object` | [the probe, 1](https://github.com/kalonji-tools/purba/issues/1482#issuecomment-7660310004) |
| pyright 1.1.414 flags each input that the probe types as `int` or `None`, passes an input of the type `object`, and flags an input with no type only because it has no type | [the probe, 2](https://github.com/kalonji-tools/purba/issues/1482#issuecomment-7660310004) |
| a value that a loop built fails in a test's own `asyncio.run`, whether that loop closed or stayed open | [the probe on three CPython builds](https://github.com/kalonji-tools/purba/pull/1497#issuecomment-7670976587) |
| selection imports no test file, so it cannot learn which fixture a `use(…)` names | [the record of a test that returns nothing, L112](https://github.com/kalonji-tools/purba/blob/f2d35b47/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L112) |
| selection refuses an `async def` test, because purba cannot run one yet | [the record of a test that returns nothing, L76](https://github.com/kalonji-tools/purba/blob/f2d35b47/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L76) |
| which loop runs which test belongs to the design of execution | [the record of an invariant, L60](https://github.com/kalonji-tools/purba/blob/f2d35b47/docs/decisions/an-invariant-needs-no-design-of-its-own.md?plain=1#L60) |

## Considered Options

- **Build an async fixture on a loop of its own, which closes after the build.** A value bound to that loop fails in a test that runs its own loop. The build also breaks the invariant that an async fixture stays on its loop.
- **Build an async fixture on a loop that opens with the case and stays open.** The test's own `asyncio.run` makes a new loop, and the value fails on it. No design of execution picks that loop yet.
- **Selection refuses an `async def` fixture of the test's module.** Selection imports no test file, so it cannot learn which fixture a `use(…)` names.
- **Execution checks the fixture alone.** A sync fixture that gives a coroutine passes, when the input has no type or the type `object`.
- **Execution checks the value alone.** Fixtures builds the inputs of the async fixture first, so it builds a stock that the fixture names for a case that execution then refuses.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** fixtures, execution

**Execution refuses an async fixture until purba runs an async test.**
No loop and no task run an async fixture yet.
When the design of execution says how purba runs an async test, it picks them, and lifts this refusal.

```python
async def pool() -> Pool:
    return await connect(DSN)

def lazy() -> Pool:
    return pool()                                   # gives a coroutine

def test_query(db: Pool = use(pool)) -> None: ...   # refused before any input builds
def test_lazy(db: Pool = use(lazy)) -> None: ...    # refused after lazy returns
```

- **Before fixtures builds the first input of a case, execution checks each fixture that the case reaches.** It refuses the case when one is a coroutine function or an async generator function. So fixtures builds no input for a case that execution refuses by its fixture.
- **After fixtures calls a fixture, execution refuses the case when the value is a coroutine or an async generator.** A sync fixture that gives one passes the first check.
- **The case is a [project error](../../CONTEXT.md#project-error).** purba cannot build such a case, so its refusal has no name and no bracket.
- **The line names the fixture, the file and line of its `def`, and its input.** It names the input as the line of [a fixture that yields](execution-refuses-a-fixture-whose-function-yields.md#decision-outcome) does. Fixtures closes a coroutine, so Python warns of no coroutine that nobody awaited. The person picked these words after [a blind rating](https://github.com/kalonji-tools/purba/issues/1558#issuecomment-7751349626).

```text
tests/test_db.py::test_query project error: pool at tests/test_db.py:1, the fixture of db, is async, and purba runs no async fixture yet: make pool a sync function
tests/test_db.py::test_lazy project error: lazy at tests/test_db.py:4, the fixture of db, gave a coroutine, and purba runs no async fixture yet: make lazy return the value
```

**Downside:**

- **A test that names an async fixture does not run until purba runs an async test.** The tester writes the fixture as a sync one.
- **Execution finds an async fixture in the process of a case, and not before the run.** purba prints the refusal for each case of the test.
- **Fixtures builds the inputs of a sync fixture that gives a coroutine, and calls it, before execution refuses its value.**
- **A decorated fixture names the line of its first decorator,** as [the probe of post pass 1](https://github.com/kalonji-tools/purba/pull/1567#issuecomment-7752324332) shows.
- **A fixture with no code of its own, such as a `functools.partial`, names no location.**

## Confirmation

`mise run test:wheel` checks in `tests/use_refused.bats` that execution refuses an async fixture and an async generator function before any fixture runs.
It checks that execution refuses a fixture that gives a coroutine or an async generator, and undoes the stock built before it.
It checks that Python prints no warning of the coroutine.
It checks that each line names the line of the fixture's `def`, and that a `functools.partial` names none.

[purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) refuses a stock whose method is an `async def`. purba lifts that refusal when it lifts the refusal of an async fixture.
[A test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome) refuses an `async def` test.
