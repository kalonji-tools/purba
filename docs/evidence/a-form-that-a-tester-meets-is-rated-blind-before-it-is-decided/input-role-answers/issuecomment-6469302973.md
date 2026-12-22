This replaces [the spec of 2026-10-28](https://github.com/kalonji-tools/purba/issues/700#issuecomment-6467823726). That spec chose an alias of the reagent, `src: SourceTx`. It was wrong: the [second round of the prototype](https://github.com/kalonji-tools/purba/blob/30147b4/proto-700/RATING.md) rated eight ways on seven tests, and three blind readers ranked the alias last in 20 of their 21 rankings. Each had to hop from the alias to a `NewType`, then to the fixture that returns it.

## Answered, on 2026-10-28

| | question | answer |
|---|---|---|
| C1 | what a tester writes to name an input | the fixture of the input, in a typed default: `src: Tx[Database] = use(tx, source)` |

```python
@fixture
def source() -> Database: ...

@fixture
def tx[D: Database](db: D) -> Tx[D]: ...

def test_copy(src: Tx[Database] = use(tx, source), dst: Tx[Database] = use(tx, target)) -> None: ...
```

`use(source)` names a fixture with no input. `use(tx, source)` names the fixture that draws a reagent, and the stock it draws from. `use` and `@fixture` are sketches. purba has no public surface for them yet.

**Not settled:**

- ✋ **Every input names its fixture.** A parameter with no default is then a breach, as one with no type is today. The prototype rated only this form, with no input named by type. I recommend it.
- ✋ **Two inputs that name one fixture.** They get one value twice, as two inputs of one type do today. I recommend that execution refuses them, for the reason that #689 refuses two inputs of one type.
- ✋ **The record of #690.** Its answer, two roles of one type, is gone: two fixtures name two values. I recommend a rewrite of that record, renamed *A test names two values of one type by two fixtures*, and no new record.
- ✋ **`Role` in `CONTEXT.md`.** No record uses it after the rewrite. I recommend that it goes.

## Spec

One pull request, with no code. No runner executes the change, so the implementation plan follows the implementation.

1. **Rewrite [a test names its inputs by type and returns nothing](https://github.com/kalonji-tools/purba/blob/0484ef3/docs/decisions/a-test-names-its-inputs-by-type-and-returns-nothing.md)**, renamed *A test names the fixture of each input and returns nothing*.
   - The table: a test names each input by the fixture in its default. The breaches: a parameter with no default (selection), two inputs that name one fixture (execution), and an input whose fixture builds a stock (execution).
   - A parameter with any other default, `*args` and `**kwargs` are not inputs.
   - Within one test, fixtures builds each `use(…)` once. A fixture that names the same `use(…)` as the test gets the value that the test gets.
   - The rows of Context, Considered Options and Downside below.
2. **Rewrite [a test names two values of one type by two roles](https://github.com/kalonji-tools/purba/blob/0484ef3/docs/decisions/a-test-names-two-values-of-one-type-by-two-roles.md)**, renamed ✋. A test names two values of one type by two fixtures. Its roles, its `NewType` rules, and its refusal of a fixture that names a type in place of its role go. A fixture names its own inputs by fixture, so it can no longer get a third value.
3. **`CONTEXT.md`.** *Input* becomes a value that a test or a fixture names by the fixture in a parameter's default. *Role* goes ✋.
4. **[A failure's kind is what the part that first sees it observes](https://github.com/kalonji-tools/purba/blob/0484ef3/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md)**: "two inputs of one type" becomes "two inputs that name one fixture", and its two links follow the renames.

**Context, rows added:**

| fact | source |
|---|---|
| of the ways that every type checker accepts, three blind readers ranked `= use(tx, source)` first in 12 of their 21 rankings, and gave it the best mean rank; they ranked the alias last in 20 of 21, and `src: Tx[SourceDb]` near last | [the prototype](https://github.com/kalonji-tools/purba/blob/30147b4/proto-700/RATING.md) |
| with a fixture of the wrong type in `use(tx, …)`, mypy 2.4.0, pyright 1.1.414 and ty 0.0.93 each reported it; in `@using`, `= use_any(…)`, `Annotated[…, From(…)]` and a pytest fixture found by name, none did | the same |
| mypy, pyright and ty each refused a fixture as the bare default, `= source`, 21 times in seven tests | the same |
| only `use(tx, source)` says on the line how a `Database` becomes the `Tx` that the test takes | the same |

**Considered Options, rows added:**

| option | trace | verdict |
|---|---|---|
| `src: Tx[SourceDb]` | the issue: "or keep the syntax of #690" | rejected: the readers ranked it near last |
| `src: SourceTx`, an alias | your first pick, on 2026-10-28 | rejected: the readers ranked it last |
| a fixture found by parameter name, as in pytest | your words: "maybe pytest also" | rejected: a fixture of the wrong type passed every type checker |
| `@using(src=source)` | your words: "from w8-w12" | rejected: a fixture of the wrong type passed every type checker |
| `= source` | the same | rejected: every type checker refuses it |
| `= use_any(source)` | the same | rejected: a fixture of the wrong type passed every type checker |
| `Annotated[Tx[Database], From(source)]` | the same | rejected: a fixture of the wrong type passed every type checker |
| `= use(tx, source)` | the same; your pick | chosen: the readers gave it the best mean rank of the ways that a type checker accepts, and a type checker sees a fixture of the wrong type |

**Downside, added:**

- **A tester writes each input's name twice:** once for the parameter, and once for its fixture.
- **The five inputs of one test take 159 characters,** so the line wraps.
- **A test reads like a function with defaults.** Called by hand, it gets the markers, not the values.

Assisted-by: Claude:claude-opus-5-5
