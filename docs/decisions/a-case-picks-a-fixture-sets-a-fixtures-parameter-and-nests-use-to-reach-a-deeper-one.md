# A case picks a fixture, sets a fixture's parameter, and nests `use` to reach a deeper one

## Context and Problem Statement

The signature of a test with no `case(…)` names the fixture of each input, as [a test with no `case(…)` names the fixture of each input](a-test-names-the-fixture-of-each-input.md#decision-outcome) decides.
No other record gives a case a form to take another fixture, or another value for a parameter of a fixture.

| fact | source |
|---|---|
| no runner that the research surveyed gives all three behaviours in a form that a type checker checks and that the test's own line shows: to pick a fixture, to set a parameter of a fixture, and to make a case of the test for each value of a fixture; rstest comes nearest, with no case for each value of a fixture | [the research of a case and its fixtures, L20-L21](https://github.com/kalonji-tools/purba/blob/504ca730/research/case-and-fixtures.md?plain=1#L20-L21) |
| in pytest, a value that a case gives under a fixture's name replaces the fixture in silence | [the research of a case and its fixtures, L28](https://github.com/kalonji-tools/purba/blob/504ca730/research/case-and-fixtures.md?plain=1#L28) |
| the answer of how fixtures meet the cases and the chains of an experiment said "No cell of a case flows into a fixture"; a case reaches an earlier state only through the acts that make it, and a state that no act reaches is a stock of its own, with a fixture of its own | [Decide 1](https://github.com/kalonji-tools/purba/issues/966#issuecomment-6865928954) |
| a case may set a parameter of a plain fixture, and never of a stock's fixture, because the state of a stock comes from acts | [candidate 3](https://github.com/kalonji-tools/purba/issues/1427#issuecomment-7420252506) |
| when each value of a fixture makes a case of the test, the test's line hides that the test runs once for each value | [the question of the form of a case](https://github.com/kalonji-tools/purba/issues/1427) |
| the runner of the prototype builds each of the prototype's seven items; pyright 1.1.414 and ty 1.1.0 flag each line that the prototype's probe of the checkers marks, and neither flags `case(stocked, …)`, as `stocked` is callable | [the prototype](https://github.com/kalonji-tools/purba/issues/1429#issuecomment-7423054887) |
| of the three mistakes of the nested form, pyright and ty flag each; of the six of `tune=[…]`, they flag two; the runner of the prototype passes the case of `use(uid, value="0")` | [the run of the type checkers](https://github.com/kalonji-tools/purba/blob/921bc13267bd35d7c3a75b082cf68a13017f662e/prototypes/1015-form/runs/rating-1430_types.txt) |
| with 5 as best, raters scored `tune=[…]` 5.00 and the nested form 4.00 where a case sets a parameter of a fixture that the test does not name, and the nested form 5.00 and `tune=[…]` 4.67 on two mistakes in a case | [the blind rating](https://github.com/kalonji-tools/purba/issues/1430#issuecomment-7424718533) |
| in the rating, the `case(…)` that sets `uid` through `dirs` took 119 characters | [rater 3, L50](https://github.com/kalonji-tools/purba/blob/921bc132/prototypes/1015-form/rating-1430/ratings/rater3_scores.md?plain=1#L50) |
| a nested `use` needs no code of its own; `tune` takes `Sequence[object]`, and sits before `*args: P.args` for the type checkers; the person weighed the type checkers above the scores of the rating; the runner of the prototype passes a case with `value="0"`, because `dirs` formats the value into a path | [the answer of the form of a case](https://github.com/kalonji-tools/purba/issues/1427#issuecomment-7425214375) |
| purba's stub, `purba.pyi`, declares `skip_if` alone | [`purba.pyi` at `f53dd719`](https://github.com/kalonji-tools/purba/blob/f53dd719/purba.pyi) |
| selection imports no test file, so it cannot learn the value of a name | [the record of the seam, L43](https://github.com/kalonji-tools/purba/blob/f53dd719/docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md?plain=1#L43) |

## Considered Options

- **A case lists each fixture whose parameters it sets in `tune=[…]`.** Most mistakes in `tune=[…]` pass pyright and ty, because `tune` takes `Sequence[object]` and sits before `*args`.
- **Each value of a fixture makes a case of the test.** The test's line hides that the test runs more than once.
- **No value of a case reaches a fixture.** Each value of `books` would need a fixture of its own. That reason is a judgement.

## Decision Outcome

**Reach:** `crates/**` `tests/**` `/LANDSCAPE.md`

**Area:** fixtures

**A [case](../../CONTEXT.md#case) picks a fixture, sets a fixture's parameter, and reaches a deeper fixture through a nested `use`, all inside its own `case(…)`.**
Each of the three forms is a `use(…)`.
A type checker sees a fixture or a value of the wrong type in a `use(…)`.
A type checker misses most mistakes in `tune=[…]`.
The person weighed the type checker above the raters' scores.

```python
def stocked(books: tuple[str, ...] = ("Dune", "Emma")) -> Library: ...

def empty() -> Library: ...

def cat(library: Library = use(stocked)) -> Member: ...

def test_lend(member: Member, library: Library) -> None: ...

def test_member(member: Member) -> None: ...

other = case(test_lend, member=use(cat), library=use(empty))                        # picks a fixture
few   = case(test_lend, member=use(cat), library=use(stocked, books=("Dune",)))     # sets a parameter
deep  = case(test_member, member=use(cat, library=use(stocked, books=("Dune",))))  # nests use
```

`case` is a sketch, as `use` is.
purba has no public surface for either yet.

- **A case picks a fixture for one input only.** In `other`, `cat` keeps `use(stocked)`. purba never matches a fixture by type.
- **A case may set a fixture's parameter whose default is a value, such as `books`.** Otherwise purba passes nothing for such a parameter, as [a test with no `case(…)` names the fixture of each input](a-test-names-the-fixture-of-each-input.md#decision-outcome) says.
- **A value that a case sets holds for the whole case.** Each `use(stocked)` of `few` gets it, so the test and `cat` share one library.
- **A value that a case sets may be any expression.** A nested `use` is such a value, so the nested form needs no code of its own.
- **Two fixtures of one type in a case get no warning.** A test may need both, as [a test names two values of one type by two fixtures](a-test-names-two-values-of-one-type-by-two-fixtures.md#decision-outcome) shows.

| a case | the breach | the part that sees it | its name |
|---|---|---|---|
| names a test | `case(stocked, …)`, which names a fixture; the refusal shows how to set the fixture's parameter | selection | none, and no bracket |
| sits in the module of its test | a test of another module | selection | `case-of-another-module` |
| sets the parameters of one fixture once | two `use(…)` that set the parameters of one fixture; the refusal names both lines | execution | none, and no bracket |
| sets no parameter of the fixture of a [stock](../../CONTEXT.md#stock) | a value for a parameter of the fixture of a stock | execution | `stock-parameter-set` |
| names each input of its test | an input with no default that it leaves out | selection | none, and no bracket |
| gives inputs of its own | the inputs of an earlier case of its test, by their text | selection | `same-inputs` |
| has [a name of its own](an-id-spells-a-case-by-the-name-that-binds-it.md#decision-outcome) | a `case(…)` with no name of its own, such as one that a comprehension builds | selection | none, and no bracket |

A case reaches another state of a stock through acts, or through the fixture of another stock.
Selection refuses each of its breaches as it reads the parse of the module.
Execution refuses each of its own as the module loads, before any case runs.
Selection imports no test file, so it cannot learn which fixture a `use(…)` names.

A suppression of `stock-parameter-set` lets each case of its test run with the value that the case sets.
[A suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) holds the tier of each name.
[A test with cases has no default and no duplicate case](a-test-with-cases-has-no-default-and-no-duplicate-case.md#decision-outcome) says what selection refuses of a test with cases.
[A case sits in the module of its test](a-case-sits-in-the-module-of-its-test.md#decision-outcome) says how selection tells a case of a fixture from a case of a test of another module.

**Downside:**

- **A nested line is long.** It names each fixture between the test and the fixture whose parameter it sets.
- **purba does not check the type of a value that a case sets.** A type checker flags `use(uid, value="0")`. The runner of the prototype passes a case with that `use`, because `dirs` formats the value into a path.

## Confirmation

No command checks this record yet.
[Wayfinder: fixtures, the part that builds each input a test names](https://github.com/kalonji-tools/purba/issues/1435) carries `case` and `use` as pieces of the kit.
Each piece joins the kit through an issue of its own.
