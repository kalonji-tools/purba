# A test with no `case(…)` names the fixture of each input

## Context and Problem Statement

A test names the inputs that fixtures build for it.
With `src: Tx[SourceDb]`, a reader found the fixture of `src` only through another file.

| fact | source |
|---|---|
| a reader of `src: Tx[SourceDb]` "took me a moment to realize that src and dst were correlated with tx target and source" | the review of the record of two values of one type, as [issue-700.md L5, L25](../evidence/a-test-names-the-fixture-of-each-input/input-naming-question/issue-700.md) quotes it |
| of the four forms below, three agents that read blind ranked `= use(tx, source)` first in 12 of their 21 rankings | [readers at 30147b4e](../evidence/a-test-names-the-fixture-of-each-input/blind-reader-rankings/) |
| with a fixture of the wrong type in `use(tx, …)`, mypy 2.4.0, pyright 1.1.414 and ty 0.0.93 each reported it; in `@using`, in `= use_any(…)` and in `Annotated[…, From(…)]`, none did | [cases_checkers.txt at 30147b4e](../evidence/a-test-names-the-fixture-of-each-input/scores-of-eight-ways/cases_checkers.txt) |
| over the eight forms of the prototype, the mean rank of `= use(tx, source)` was 2.38, and of `= use_any(source)` 2.90 | [readers at 30147b4e](../evidence/a-test-names-the-fixture-of-each-input/blind-reader-rankings/) |
| over the seven cases in `score.json`, the mean rank of `@using` was 3.53, and of `Annotated[…, From(…)]` 4.76 | [score.json at 30147b4e](../evidence/a-test-names-the-fixture-of-each-input/scores-of-eight-ways/score.json) |
| the five inputs of one test took 159 characters in `= use(…)` | [cases_measure.jsonl at 30147b4e](../evidence/a-test-names-the-fixture-of-each-input/scores-of-eight-ways/cases_measure.jsonl) |
| the experiment shape names each fixture by `use(…)`, and drops the catalyst and the reagent | [issuecomment-6884183158.md L32, L34, L41, L44](../evidence/a-test-names-the-fixture-of-each-input/experiment-meets-skeleton/issuecomment-6884183158.md) |
| in the form prototype, each parameter of a fixture has a default: a fixture, or a value that a case may set | [FORM.md L113 at 1c7c6f3e](../evidence/a-test-names-the-fixture-of-each-input/rules-of-the-form/FORM.md#fixtures-a-shared-setup) |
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

The stub of `use`:

```python
@overload
def use[**P, T](fixture: Callable[P, Samples[T]], /, *args: P.args, **kwargs: P.kwargs) -> T: ...
@overload
def use[**P, T, M](fixture: Callable[P, Checkpoints[T, M]], /, *args: P.args, **kwargs: P.kwargs) -> T: ...
@overload
def use[**P, T](fixture: Callable[P, Shared[T]], /, *args: P.args, **kwargs: P.kwargs) -> T: ...
@overload
def use[**P, T](fixture: Callable[P, Coroutine[Any, Any, T]], /, *args: P.args, **kwargs: P.kwargs) -> T: ...
@overload
def use[**P, T](fixture: Callable[P, T], /, *args: P.args, **kwargs: P.kwargs) -> T: ...
```

The first three overloads take the class of a [stock](../../CONTEXT.md#stock), and give the stock's value. The fourth takes an `async` fixture, and gives what it returns.
[purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md#decision-outcome) holds the bases of a stock.

- **Each parameter of a fixture has a default: a `use(…)`, or a value.** So fixtures can call each fixture with no value from the test.
- **Within one case, fixtures calls each fixture once.** Each test and fixture that names it gets that one value, unless [a case picks another fixture in its place](a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md#decision-outcome). Two inputs of one test that name one fixture get that one value too.
- **A parameter with any other default, `*args` and `**kwargs` are not inputs.** purba passes nothing for them, unless a `use(…)` sets such a parameter, in a case or in a typed default. It sets one by a key, or by a value by position under a suppression of `value-by-position`. The key sets it for the whole case, as [a case sets a fixture's parameter](a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md#decision-outcome).
- **`use(…)` sits in a typed default of a test or a fixture, or as a value of `case(…)` or of another `use(…)`.** It returns an object of a frozen class, which holds no state that changes. The object takes its source line from `sys._getframe` as Python calls `use`.
- **Execution refuses a value by position in `use(…)`, under `value-by-position`, in the [practice tier](../../CONTEXT.md#practice-tier).** pyright and ty pass it. Its line names the key to write, as [the record of a case's forms](a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md#decision-outcome) shows.
- **A key that the fixture does not take is an input that fixtures cannot build.** It is a [project error](../../CONTEXT.md#project-error) with no name and no bracket. A type checker flags it, and a value of the wrong type. Execution refuses it before fixtures calls any fixture of the case. A fixture with `**kwargs` takes each key.

  The line ends with each parameter near the key, as `did you mean library?`, which [purba names every name the fewest edits from an unknown word](purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query.md#decision-outcome) finds, or else with each parameter, as `use(cat, …) gives membr, which is no parameter of cat (line 15): cat takes library`, or with `cat takes no parameter`. The person picked these words after a blind rating, in [issuecomment-7751349626.md L5, L14](../evidence/a-test-names-the-fixture-of-each-input/fixture-lines-rating/issuecomment-7751349626.md).
- **A case that `skip_if` switched off builds no input.** So a fixture that raises cannot hide the skip.
- **A `use(…)` in the body of a test gets no check.** It returns its marker, and fixtures builds no input for it.
- **A case that passes shows no `use`.** `use` fits each other piece, and adds no kind of outcome. It takes no name that the tester invents, gives a query no term, and reaches no dial.
- **The code of `use` takes a fixture or the class of a stock.** It keeps each key, each value by position, and its source line. Under a suppression of `value-by-position`, fixtures gives each value to the parameter at its place. A key keeps its value over a value by position.

**Downside:**

- **A test that compares two inputs of one fixture compares one object with itself.**
- **A tester writes two names for each input, where pytest takes one.** One names the parameter, and one names its fixture.
- **A test with many inputs wraps its line.**
- **A test reads like a function with defaults.** A call by hand gets the markers of `use`, not the values.
- **A `use(…)` in the body of a test gets the marker, and no line says why.**
- **A type checker passes a value by position, and only the run refuses it.**

## Confirmation

`mise run test:rust` checks that selection refuses a parameter with no default.
`mise run test:wheel` checks in `tests/use.bats` that a test gets the value of each fixture it names, one value for each fixture in a case.
It checks that a replay builds the inputs again, and that a case that `skip_if` switched off builds no input.
It checks that fixtures builds no input for a `use(…)` in the body of a test.
It checks in `tests/case.bats` that a key in a typed default sets the parameter of its fixture for the whole case.
It checks in `tests/stock.bats` that a type checker reads the two overloads of `use` that take the class of a stock.

`mise run test:wheel` checks in `tests/use_refused.bats` that execution refuses a value by position in a `use(…)` before any fixture runs.
It checks the same of a key that the fixture does not take.
It checks that the line of such a key ends with the near parameter, or else with each parameter.
It checks that a fixture with `**kwargs` takes a key, and that under a suppression of `value-by-position` the fixture takes each value at its place.

[A test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome) says which part refuses a test that breaks this record.
[A test names two values of one type by two fixtures](a-test-names-two-values-of-one-type-by-two-fixtures.md#decision-outcome) says how a test names two values of one type.

## Evidence

- **[blind-reader-rankings](../evidence/a-test-names-the-fixture-of-each-input/blind-reader-rankings/).** The answers and rankings of three blind readers over eight ways to write seven tests, with their brief and key. Three fresh agents read the eight ways shuffled under the letters A to H, each with a different shuffle. The brief forbade running any file, and asked for a ranking of the ways in each test module.
- **[scores-of-eight-ways](../evidence/a-test-names-the-fixture-of-each-input/scores-of-eight-ways/).** The scores of eight ways to name a test's fixtures over seven tests, with the checks and measures behind them. A script ran mypy, pyright and ty on each way, then again with a fixture of the wrong type. Another measured the line of each test, and a third scored each way from these and the blind readers' answers.
- **[rules-of-the-form](../evidence/a-test-names-the-fixture-of-each-input/rules-of-the-form/).** The rules sheet of a throwaway prototype of the test form, which a blind porter reads alone. It began as the rules of an earlier form, with eight changes that an API strategy agreed. Later prototypes and ratings added rules to it.
- **[input-naming-question](../evidence/a-test-names-the-fixture-of-each-input/input-naming-question/).** The agent's question [What does a tester write to name an input and its role, so that a test's signature reads at a glance?](https://github.com/kalonji-tools/purba/issues/700), as it read on 2026-10-28. Its facts quote the person's review of the first syntax.
- **[experiment-meets-skeleton](../evidence/a-test-names-the-fixture-of-each-input/experiment-meets-skeleton/).** The agent's resolution of [How does the experiment shape meet the walking skeleton?](https://github.com/kalonji-tools/purba/issues/968), as it read on 2026-11-14. It decides that the experiment shape is the one form of a test, and that assertion stays.
- **[fixture-lines-rating](../evidence/a-test-names-the-fixture-of-each-input/fixture-lines-rating/).** The agent's resolution of [Rate blind the lines of an async fixture, of a coroutine that a fixture or a stock's method gives, of a key that a fixture does not take, of `stock-parameter-set`, of a deeper fixture that yields, and of a value by position in another file](https://github.com/kalonji-tools/purba/issues/1558), as it read on 2026-12-16. It gives the lines that the person picked. It opens with a mark of a breach that a post pass found.
