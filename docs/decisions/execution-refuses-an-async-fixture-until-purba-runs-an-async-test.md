# Execution refuses an async fixture in a sync test

## Context and Problem Statement

A [test](../../CONTEXT.md#test) names the fixture of each [input](../../CONTEXT.md#input) in `use(…)`, as [a test with no `case(…)` names the fixture of each input](a-test-names-the-fixture-of-each-input.md#decision-outcome) says.
No record says whether purba builds an async fixture.

| fact | source |
|---|---|
| the runner of the form prototype never runs the body of an async fixture; it catches the coroutine that the fixture gives only through the type that the test declares, and passes an input with no type or the type `object` | [issuecomment-7660310004.md L123](../evidence/execution-refuses-an-async-fixture-until-purba-runs-an-async-test/async-fixture-probe/issuecomment-7660310004.md) |
| pyright 1.1.414 flags each input that the probe types as `int` or `None`, passes an input of the type `object`, and flags an input with no type only because it has no type | [issuecomment-7660310004.md L129-L137, L140](../evidence/execution-refuses-an-async-fixture-until-purba-runs-an-async-test/async-fixture-probe/issuecomment-7660310004.md) |
| a value that a loop built fails in a test's own `asyncio.run`, whether that loop closed or stayed open | [issuecomment-7670976587.md L22](../evidence/execution-refuses-an-async-fixture-until-purba-runs-an-async-test/async-run-probe/issuecomment-7670976587.md) |
| selection imports no test file, so it cannot learn which fixture a `use(…)` names | [the record of a test that returns nothing, L112](https://github.com/kalonji-tools/purba/blob/f2d35b47/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L112) |
| selection refuses an `async def` test, because purba cannot run one yet | [the record of a test that returns nothing, L76](https://github.com/kalonji-tools/purba/blob/f2d35b47/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L76) |
| which loop runs which test belongs to the design of execution | [the record of an invariant, L60](https://github.com/kalonji-tools/purba/blob/f2d35b47/docs/decisions/an-invariant-needs-no-design-of-its-own.md?plain=1#L60) |

## Considered Options

- **Build an async fixture on a loop of its own, which closes after the build.** A value bound to that loop fails in a test that runs its own loop. The build also breaks the invariant that an async fixture stays on its loop.
- **Build an async fixture on a loop that opens with the case and stays open.** The test's own `asyncio.run` makes a new loop, and the value fails on it.
- **Selection refuses an `async def` fixture of the test's module.** Selection imports no test file, so it cannot learn which fixture a `use(…)` names.
- **Execution checks the fixture alone.** A sync fixture that gives a coroutine passes, when the input has no type or the type `object`.
- **Execution checks the value alone.** Fixtures builds the inputs of the async fixture first, so it builds a stock that the fixture names for a case that execution then refuses.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** fixtures, execution

**Execution refuses an async fixture in a sync test.**
A sync test has no loop of purba's, and the value of an async fixture fails in the test's own `asyncio.run`.
In an async test, [purba runs an async case on a loop of its own, in one task from its first input to its last undo](purba-runs-an-async-case-on-a-loop-of-its-own-in-one-task-from-its-first-input-to-its-last-undo.md#decision-outcome) says which loop and which task run the fixture.

```python
async def pool() -> Pool:
    return await connect(DSN)

def lazy() -> Pool:
    return pool()                                   # gives a coroutine

async def test_rows(db: Pool = use(pool)) -> None: ...    # runs
def test_query(db: Pool = use(pool)) -> None: ...         # refused before any input builds
async def test_lazy(db: Pool = use(lazy)) -> None: ...    # refused after lazy returns
```

- **Before fixtures builds the first input of a case, execution checks each fixture that the case reaches.** It refuses a sync case when one is a coroutine function, and each case when one is an async generator function. So fixtures builds no input for a case that execution refuses by its fixture.
- **After fixtures calls a sync fixture, execution refuses the case when the value is a coroutine or an async generator.** Such a fixture passes the first check. The refusal holds in an async test too, because a tester who forgets an `async` there gets a coroutine in place of the value.
- **An async generator fixture gets the line of [a fixture that yields](execution-refuses-a-fixture-whose-function-yields.md#decision-outcome).** purba runs nothing after a `yield`, in an async test too.
- **The case is a [project error](../../CONTEXT.md#project-error).** purba cannot build such a case, so its refusal has no name and no bracket.
- **The line names the fixture, the file and line of its `def`, and its input.** It names the input as the line of [a fixture that yields](execution-refuses-a-fixture-whose-function-yields.md#decision-outcome) does. Fixtures closes a coroutine, so Python warns of no coroutine that nobody awaited. [The record of an async case](purba-runs-an-async-case-on-a-loop-of-its-own-in-one-task-from-its-first-input-to-its-last-undo.md#decision-outcome) holds these words and their blind rating.

```text
tests/test_db.py::test_query project error: pool at tests/test_db.py:1, the fixture of db, is async, and test_query is not: make test_query async
tests/test_db.py::test_lazy project error: lazy at tests/test_db.py:4, the fixture of db, gave a coroutine: make lazy async, and await the coroutine
```

**Downside:**

- **A sync test cannot name an async fixture, so the tester makes the test async.**
- **Execution finds an async fixture in the process of a case, and not before the run.** purba prints the refusal for each case of the test.
- **Fixtures builds the inputs of a sync fixture that gives a coroutine, and calls it, before execution refuses its value.**
- **A decorated fixture names the line of its first decorator,** as the probe of post pass 1 shows, in [issuecomment-7752324332.md L9, L56, L63](../evidence/execution-refuses-an-async-fixture-until-purba-runs-an-async-test/picked-words-post-pass/issuecomment-7752324332.md).
- **A fixture with no code of its own, such as a `functools.partial`, names no location.**

## Confirmation

`mise run test:wheel` checks in `tests/use_refused.bats` that execution refuses an async fixture of a sync test, and an async generator function, before any fixture runs.
It checks that execution refuses a fixture that gives a coroutine or an async generator, and undoes the stock built before it.
It checks that an async test gets the same refusal of such a fixture.
It checks that Python prints no warning of the coroutine.
It checks that each line names the line of the fixture's `def`, and that a `functools.partial` names none.
In `tests/async_case.bats`, it checks that an async test runs its async fixtures.

[purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) says when execution refuses a stock whose method is an `async def`.

## Evidence

- **[async-fixture-probe](../evidence/execution-refuses-an-async-fixture-until-purba-runs-an-async-test/async-fixture-probe/).** The agent's probe on [Does purba refuse an async fixture until the design of execution runs an async test?](https://github.com/kalonji-tools/purba/issues/1482), as it read on 2026-12-12. It runs async fixtures through the runner of the form prototype at `7d7d4d03` and through pyright 1.1.414.
- **[async-run-probe](../evidence/execution-refuses-an-async-fixture-until-purba-runs-an-async-test/async-run-probe/).** The agent's probe on the pull request [docs(decisions): record that execution refuses an async fixture](https://github.com/kalonji-tools/purba/pull/1497), as it read on 2026-12-13. It runs the script of an earlier probe, with no change, on CPython 3.13.13, 3.14.4 and a free-threaded 3.14.10.
- **[async-fixture-lines-rating](../evidence/execution-refuses-an-async-fixture-until-purba-runs-an-async-test/async-fixture-lines-rating/).** The agent's resolution of [Rate blind the lines of an async fixture, of a coroutine that a fixture or a stock's method gives, of a key that a fixture does not take, of `stock-parameter-set`, of a deeper fixture that yields, and of a value by position in another file](https://github.com/kalonji-tools/purba/issues/1558), as it read on 2026-12-16. It gives the lines that the person picked, with the lines of an async fixture and of a fixture that gives a coroutine. A mark at its start says that, by breach C4 of post pass 1, a sentence on `open` and `checkpoint` is false.
- **[picked-words-post-pass](../evidence/execution-refuses-an-async-fixture-until-purba-runs-an-async-test/picked-words-post-pass/).** The agent's post pass 1 on the pull request [feat(fixtures): print the picked words of the async, key and stock lines](https://github.com/kalonji-tools/purba/pull/1567), as it read on 2026-12-15. Its probe of breach R2 runs the wheel of `fd147570`, and shows that a decorated fixture names the line of its first decorator. Only this pass holds that output.
