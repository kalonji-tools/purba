# A test with no `case(…)` names the fixture of each input

## Context and Problem Statement

A test names the inputs that fixtures build for it.
With `src: Tx[SourceDb]`, a reader found the fixture of `src` only through another file.

| fact | source |
|---|---|
| a reader of `src: Tx[SourceDb]` "took me a moment to realize that src and dst were correlated with tx target and source" | the review of the record of two values of one type, as [the question of the syntax](https://github.com/kalonji-tools/purba/issues/700) quotes it |
| of the four forms below, three agents that read blind ranked `= use(tx, source)` first in 12 of their 21 rankings | [the readers' answers](https://github.com/kalonji-tools/purba/tree/30147b4/proto-700/runs/readers) |
| with a fixture of the wrong type in `use(tx, …)`, mypy 2.4.0, pyright 1.1.414 and ty 0.0.93 each reported it; in `@using`, in `= use_any(…)` and in `Annotated[…, From(…)]`, none did | [the type checkers](https://github.com/kalonji-tools/purba/blob/30147b4/proto-700/runs/cases_checkers.txt) |
| over the eight forms of the prototype, the mean rank of `= use(tx, source)` was 2.38, and of `= use_any(source)` 2.90 | [the readers' answers](https://github.com/kalonji-tools/purba/tree/30147b4/proto-700/runs/readers) |
| over the seven cases in `score.json`, the mean rank of `@using` was 3.53, and of `Annotated[…, From(…)]` 4.76 | [the scores](https://github.com/kalonji-tools/purba/blob/30147b4/proto-700/runs/score.json) |
| the five inputs of one test took 159 characters in `= use(…)` | [the measures of each line](https://github.com/kalonji-tools/purba/blob/30147b4/proto-700/runs/cases_measure.jsonl) |
| the experiment shape names each fixture by `use(…)`, and drops the catalyst and the reagent | [How does the experiment shape meet the walking skeleton?](https://github.com/kalonji-tools/purba/issues/968#issuecomment-6884183158) |
| in the 1015 form, each parameter of a fixture has a default: a fixture, or a value that a case may set | [the form, L113](https://github.com/kalonji-tools/purba/blob/1c7c6f3e/prototypes/1015-form/FORM.md?plain=1#L113) |
| purba's stub, `purba.pyi`, declares `skip_if` alone | [`purba.pyi` at `f53dd719`](https://github.com/kalonji-tools/purba/blob/f53dd719/purba.pyi) |

## Considered Options

- **A fixture draws a reagent from a stock, and a test names both, `use(tx, source)`.** The experiment shape has no reagent.
- **A test names the fixture of each input in a decorator, `@using(src=source)`.** A fixture of the wrong type passed every type checker.
- **A test names the fixture of each input in a default typed `Any`, `= use_any(source)`.** A fixture of the wrong type passed every type checker.
- **A test names the fixture of each input in `Annotated[Tx[Database], From(source)]`.** A fixture of the wrong type passed every type checker.

## Decision Outcome

**Reach:** `crates/**` `tests/**` `/CONTEXT.md` `/LANDSCAPE.md`

**Area:** fixtures

**A [test](../../CONTEXT.md#test) with no `case(…)` names the fixture of each of its [inputs](../../CONTEXT.md#input) in a typed default.**
The readers gave the typed default a better mean rank than `@using`, `use_any` and `Annotated`.
A type checker sees a fixture of the wrong type.
[A test with cases has no default and no duplicate case](a-test-with-cases-has-no-default-and-no-duplicate-case.md#decision-outcome) says that a test with cases names each input in each case.

```python
def stocked(books: tuple[str, ...] = ("Dune", "Emma")) -> Library: ...

def cat(library: Library = use(stocked)) -> Member: ...

def test_lend(member: Member = use(cat), library: Library = use(stocked)) -> None: ...
```

`use` is a sketch.
purba has no public surface for it yet.

- **Each parameter of a fixture has a default: a `use(…)`, or a value.** So fixtures can call each fixture with no value from the test.
- **Within one case, fixtures calls each fixture once.** Each test and fixture that names it gets that one value, unless [a case picks another fixture in its place](a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md#decision-outcome). Two inputs of one test that name one fixture get that one value too.
- **A parameter with any other default, `*args` and `**kwargs` are not inputs.** purba passes nothing for them, unless [a case sets a fixture's parameter with such a default](a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md#decision-outcome).

**Downside:**

- **A test that compares two inputs of one fixture compares one object with itself.**
- **A tester writes two names for each input, where pytest takes one.** One names the parameter, and one names its fixture.
- **A test with many inputs wraps its line.**
- **A test reads like a function with defaults.** A call by hand gets the markers of `use`, not the values.

## Confirmation

`mise run test:rust` checks that selection refuses a parameter with no default.
The designs in depth of fixtures and execution, which [the landscape](../../LANDSCAPE.md#the-order-of-design) ranks, build the rest.
[A test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome) says which part refuses a test that breaks this record.
[A test names two values of one type by two fixtures](a-test-names-two-values-of-one-type-by-two-fixtures.md#decision-outcome) says how a test names two values of one type.
