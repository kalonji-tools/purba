## Resolved

**Yes. Execution refuses an async fixture until purba runs an async test, and the risk that an async fixture leaves its loop or its task lands on execution.** The person decided this on 2026-12-12, in two rounds on this issue.

```python
async def pool() -> Pool:
    return await connect(DSN)

def test_query(db: Pool = use(pool)) -> None: ...   # a project error: purba cannot build an async fixture yet
```

1. **purba refuses an async fixture, and execution refuses it.** Before fixtures builds the inputs of a fixture, execution refuses a fixture that is an `async def` or an async generator function. After it calls a fixture, execution refuses a value that is a coroutine or an async generator. The case is a project error with no bracket, `purba cannot build an async fixture yet`, as for each input that fixtures cannot build.
   The person picked this over a build on a loop of its own, over a build on a loop of the case, and over a refusal in selection, which misses a fixture that the module imports. The person picked both checks over the check of the fixture alone, which passes a sync fixture that gives a coroutine, and over the check of the value alone, which builds a stock for a case that execution then refuses.
2. **No loop and no task run an async fixture yet.** The design of execution picks them when it designs how purba runs an async test, and lifts the refusal. Nothing on `main` says whether the first release runs an async test. The refusal holds either way, because a later design relaxes it.
3. **`LANDSCAPE.md` L174 lands on execution, with a new Given:** "Given an async test that names an async fixture, when its case runs, then the fixture's value sits on a loop or a task other than the test's. Lands on execution; probability medium, impact high." The old Given is false twice: no fixture serves two tests, and a fixture that is not a stock runs nothing after its case. The order of design does not change.
   The person picked this over a line that stays on fixtures, which keeps fixtures in the order of design, and over a line that leaves with the design of fixtures, which execution never meets.
4. **One new record holds 1, as [a new question gets a new record](https://github.com/kalonji-tools/purba/blob/f61de8eb/docs/decisions/a-new-question-gets-a-new-record.md?plain=1#L46) asks.** No title on `main` answers the question. The same pull request makes the edits of 3.

| fact that the person weighed | source |
|---|---|
| the body of an async fixture never runs in the 1015 runner; it catches the coroutine only through the type that the test declares, and passes an input with no type or the type `object` | [the probe, 1](https://github.com/kalonji-tools/purba/issues/1482#issuecomment-7660310004) |
| pyright 1.1.414 flags each typed input, passes `object`, and flags an untyped input only for its missing type | [the probe, 2](https://github.com/kalonji-tools/purba/issues/1482#issuecomment-7660310004) |
| a value that a loop built fails in a test's own `asyncio.run`, whether that loop closed or stayed open | [the probe, 3](https://github.com/kalonji-tools/purba/issues/1482#issuecomment-7660310004) |
| the order of design is the same with the risk on execution | [the probe, 4](https://github.com/kalonji-tools/purba/issues/1482#issuecomment-7660310004) |
| a test of the 1015 form imports its fixtures from another test module | [`examples/tests/test_loans.py` L8 at `7d7d4d03`](https://github.com/kalonji-tools/purba/blob/7d7d4d03/prototypes/1015-form/examples/tests/test_loans.py#L8) |
| within one case, fixtures calls each fixture once | [the record of a test's fixtures, L50](https://github.com/kalonji-tools/purba/blob/f61de8eb/docs/decisions/a-test-names-the-fixture-of-each-input.md?plain=1#L50) |
| selection refuses an `async def` test, because purba cannot run one yet | [the record of a test that returns nothing, L76](https://github.com/kalonji-tools/purba/blob/f61de8eb/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L76) |
| which loop runs which test belongs to the design of execution | [the record of an invariant, L60](https://github.com/kalonji-tools/purba/blob/f61de8eb/docs/decisions/an-invariant-needs-no-design-of-its-own.md?plain=1#L60) |
| no candidate is pinned, so nothing says what the first release holds | [the record of a pinned candidate, L68](https://github.com/kalonji-tools/purba/blob/f61de8eb/docs/decisions/a-pinned-candidate-decides-when-a-milestone-is-done.md?plain=1#L68) |

The costs that the person accepted:

- A test that names an async fixture does not run until purba runs an async test.
- Execution finds an async fixture in the process of a case, and not before the run.
- A sync fixture that gives a coroutine runs, and its inputs are built, before execution refuses its value.
- A stock whose method is an `async def` is not covered.

Not checked:

- ty and mypy, a real pool library, and macOS.
- Why the 1015 runner shows no "never awaited" warning for an input with no type.

## What comes next

- [Write the record that execution refuses an async fixture until purba runs an async test](https://github.com/kalonji-tools/purba/issues/1490) writes 1 to 4.
- The issue of the bases of a stock as pieces of the kit, still in the fog of [the map of fixtures](https://github.com/kalonji-tools/purba/issues/1435), asks whether a base refuses a stock whose method is an `async def`.
- An async fixture that purba builds is out of scope for that map. The design of execution picks its loop and its task.

Assisted-by: Claude:claude-opus-5-5
