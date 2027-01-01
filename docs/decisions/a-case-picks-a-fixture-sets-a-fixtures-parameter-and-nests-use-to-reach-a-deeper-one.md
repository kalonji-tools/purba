# A case picks a fixture, sets a fixture's parameter, and nests `use` to reach a deeper one

## Context and Problem Statement

The signature of a test with no `case(…)` names the fixture of each input, as [a test with no `case(…)` names the fixture of each input](a-test-names-the-fixture-of-each-input.md#decision-outcome) decides.
No other record gives a case a form to take another fixture, or another value for a parameter of a fixture.

| fact | source |
|---|---|
| no runner that the research surveyed gives all three behaviours in a form that a type checker checks and that the test's own line shows: to pick a fixture, to set a parameter of a fixture, and to make a case of the test for each value of a fixture; rstest comes nearest, with no case for each value of a fixture | [case-and-fixtures.md L20-L21 at 504ca730](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/case-fixture-survey/case-and-fixtures.md#answer) |
| in pytest, a value that a case gives under a fixture's name replaces the fixture in silence | [case-and-fixtures.md L28 at 504ca730](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/case-fixture-survey/case-and-fixtures.md#answer) |
| the answer of how fixtures meet the cases and the chains of an experiment said "No cell of a case flows into a fixture"; a case reaches an earlier state only through the acts that make it, and a state that no act reaches is a stock of its own, with a fixture of its own | [issuecomment-6865928954.md L3, L22-L24](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/fixtures-meet-cases/issuecomment-6865928954.md) |
| a case may set a parameter of a plain fixture, and never of a stock's fixture, because the state of a stock comes from acts | [issuecomment-7420252506.md L18](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/case-form-grilling/issuecomment-7420252506.md) |
| when each value of a fixture makes a case of the test, the test's line hides that the test runs once for each value | [issue-1427.md L5-L11](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/case-form-grilling/issue-1427.md) |
| the runner of the prototype builds each of the prototype's seven items; pyright 1.1.414 and ty 1.1.0 flag each line that the prototype's probe of the checkers marks, and neither flags `case(stocked, …)`, as `stocked` is callable | [issuecomment-7423054887.md L3, L5, L7-L15](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/case-form-build-probe/issuecomment-7423054887.md) |
| of the three mistakes of the nested form, pyright and ty flag each; of the six of `tune=[…]`, they flag two; the runner of the prototype passes the case of `use(uid, value="0")` | [rating-1430_types.txt at 921bc132](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/type-checker-mistake-probe/rating-1430_types.txt) |
| with 5 as best, raters scored `tune=[…]` 5.00 and the nested form 4.00 where a case sets a parameter of a fixture that the test does not name, and the nested form 5.00 and `tune=[…]` 4.67 on two mistakes in a case | [issuecomment-7424718533.md L14-L19](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/case-form-rating/issuecomment-7424718533.md) |
| in the rating, the `case(…)` that sets `uid` through `dirs` took 119 characters | [rater3_scores.md L50 at 921bc132](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/fixture-input-blind-rating/rater3_scores.md#rater-3s-report) |
| a nested `use` needs no code of its own; `tune` takes `Sequence[object]`, and sits before `*args: P.args` for the type checkers; the person weighed the type checkers above the scores of the rating; the runner of the prototype passes a case with `value="0"`, because `dirs` formats the value into a path | [issuecomment-7425214375.md L29-L30, L33, L35, L47](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/case-form-grilling/issuecomment-7425214375.md) |
| purba's stub, `purba.pyi`, declares `skip_if` alone | [`purba.pyi` at `f53dd719`](https://github.com/kalonji-tools/purba/blob/f53dd719/purba.pyi) |
| selection imports no test file, so it cannot learn the value of a name | [the record of the seam, L43](https://github.com/kalonji-tools/purba/blob/f53dd719/docs/decisions/the-rust-python-seam-is-a-kit-of-pieces-that-a-test-imports-and-that-fit-together.md?plain=1#L43) |
| `difflib.get_close_matches` keeps each name whose ratio to the word is at least its cutoff of 0.6, and puts the highest first; in a tie, it puts first the name that sorts last | [`difflib.py` L666](https://github.com/python/cpython/blob/v3.12.14/Lib/difflib.py#L666) and [L706-L710 at `v3.12.14`](https://github.com/python/cpython/blob/v3.12.14/Lib/difflib.py#L706-L710) |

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
pos   = case(test_lend, use(cat), use(stocked))                                     # refused: value-by-position
emma  = case(test_member, member=use(cat, library=use(stocked, ("Emma",))))         # refused: value-by-position
```

The stub of `case`:

```python
@overload
def case[**P](test: Callable[P, None], /, *args: P.args, **kwargs: P.kwargs) -> object: ...
@overload
def case[**P](test: Callable[P, Coroutine[Any, Any, None]], /, *args: P.args, **kwargs: P.kwargs) -> object: ...
```

- **`case(…)` sits at the module's level, bound to a name.** Python builds its object as the module loads, an object of a frozen class with no state that changes. Outside a run, `case(…)` returns that object and runs nothing.
- **The stub takes a test that returns `None`, `async` or not, and returns `object`.** pyright and ty then flag a case of a fixture that returns a value, and of a test that returns one.
- **Selection reads only the text of a `case(…)`.** It reads the name of the case's test, the name that binds the `case(…)`, each key, and the syntax tree of each value.
- **Each mark of a test covers each of its cases:** `skip_if`, a [known failure](../../CONTEXT.md#known-failure), a [tag](../../CONTEXT.md#tag), a [`timeout`](a-case-may-run-for-60-s-by-default.md#decision-outcome) and a [suppression](../../CONTEXT.md#suppression). To mark one case alone, the tester gives the case a test of its own, as [a case under a condition](an-id-spells-a-case-by-the-name-that-binds-it.md#decision-outcome) does.
- **An input that the test compares to is an expected value, and each case gives it as a literal.** An [`approx`](a-test-compares-a-computed-float-by-an-approx.md#decision-outcome) of a literal counts as one. [A test returns nothing, and the first part that sees a breach of a test refuses it](a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome) holds the line of `computed-expected`. An input in `match=` is one exception, and [a test expects a raise by raises and a warning by warns](a-test-expects-a-raise-by-raises-and-a-warning-by-warns.md#decision-outcome) refuses it. An input that an `isinstance` takes as its type is the other exception: each case gives it a class by its name, as [`isinstance` takes a class by its name, and `startswith` and `endswith` take an expected value](isinstance-takes-a-class-by-its-name-and-startswith-and-endswith-take-an-expected-value.md#decision-outcome) says.
- **`case(…)` fits each other piece, adds no kind of outcome, takes no name that the tester invents, and reaches no dial.** A query names a case by its id, so `case(…)` needs no term of its own.
- **The code of `case` keeps each value by position, and a case gives one only under a suppression of `value-by-position`.** Fixtures gives each value to the parameter at its place. purba refuses each breach that the table below lists.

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
| gives each value by its key | a value by position in `case(…)` | selection | `value-by-position` |
| gives each value by its key | a value by position in a `use(…)` that the case reaches | execution | `value-by-position` |
| names each input | an input that `*` or `**` unpacks | selection | none, and no bracket |
| names only inputs of its test | a key that the test does not take | selection | none, and no bracket |

The line of a value by position names each key to write, as the person picked after a blind rating, in [issuecomment-7694619751.md L3, L24](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/value-by-position-rating/issuecomment-7694619751.md).
The words after the bracket are the rated ones.
[The refusal of a check in the practice tier says where a test suppresses it](the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it.md#decision-outcome) gives the line under each such refusal.
[Its Confirmation](the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it.md#confirmation) says what builds that line.

```text
tests/test_library.py::test_lend::pos project error: [value-by-position] pos passes 2 inputs by position: name each: member=…, library=…
    a test can suppress it above its def: # purba: suppress[value-by-position] <reason>
tests/test_library.py::test_member::emma project error: [value-by-position] use(stocked, …) gives 1 value by position; name it: books=… (line 15)
    a test can suppress it above its def: # purba: suppress[value-by-position] <reason>
```

For a `use(…)` in a file other than the test's, the line writes `(shelves.py:8)` in place of `(line 8)`.
The line of `stock-parameter-set` ends with what to change.
The person kept the form of a `use(…)` in another file, and picked the words of `stock-parameter-set`, after a blind rating, in [issuecomment-7751349626.md L5, L15, L18](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/stock-parameter-set-rating/issuecomment-7751349626.md).

```text
tests/test_db.py::test_join project error: [stock-parameter-set] use(Users, …) sets size, a parameter of the stock Users (line 14): give each value a stock of its own, as a subclass of Users
    a test can suppress it above its def: # purba: suppress[stock-parameter-set] <reason>
```

The faults of one case that selection sees show on one line, joined by `; `, in the order of the rows of the table.
Those that execution sees show on one line, joined by `; `, in the order that fixtures walks them.
On that line, the fault of a value by position in a `use(…)` comes before the `stock-parameter-set` of that `use(…)`.

A fault that stops the walk shows alone, and the line drops each fault before it.
A parameter with no default, a cycle and a fixture that is not callable stop the walk.
So do a broken stock, and two `use(…)` that set one fixture.
A broken stock shows each of its own faults on that line.

Selection cannot read each input of a case that unpacks by `*` or `**`.
So such a case gets no line for an input that it leaves out.
A case that unpacks by `**` gets no line for a key either.

Each of the lines below names the line of its case, and says what to change, as the person picked after a blind rating. That rating is in [issuecomment-7746954313.md L7, L12-L16](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/case-lines-rating/issuecomment-7746954313.md).
The line of a case is the line where its `case(…)` starts, as the person picked, in [issuecomment-7750587195.md L7, L9](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/case-lines-rating/issuecomment-7750587195.md).

The refused line of a key names each input near it, as [purba names every name the fewest edits from an unknown word](purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query.md#decision-outcome) decides.
Where no input is near, the line names each input of the test.
Where two inputs tie, the line names each, in the order of the test's inputs, which is the order that the tester reads.

```text
tests/test_library.py::test_lend::few project error: few (line 12) gives no library, an input of test_lend with no default: give library=… in few
tests/test_library.py::test_lend::wide project error: wide (line 15) unpacks its inputs with **: name each input, as case(test_lend, member=…, library=…)
tests/test_library.py::test_lend::typo project error: typo (line 17) gives no member, an input of test_lend with no default: give member=… in typo; typo (line 17) gives membr, which is no input of test_lend: did you mean member?
tests/test_library.py::test_lend::far project error: far (line 18) gives shelf, which is no input of test_lend: test_lend takes member, library
```

A key of a test that takes no input gets the words that the person picked after a blind rating, in [issuecomment-7766458585.md L3, L21, L33](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/key-with-no-input-rating/issuecomment-7766458585.md).
Its refusal says to add the input to the test, or to drop the key from the case.
It adds the note that the `**kwargs` of the test, or else its `*args`, takes no key of a case.

```text
tests/flaskr/test_factory.py::test_config::testing_on project error: testing_on (line 52) gives TESTING, which is no input of test_config: add the input TESTING to test_config, or drop TESTING from testing_on; **config takes no key of a case
```

A case that unpacks its inputs, of a test that takes no input, gets the words that the person picked after a blind rating. That rating is in [issuecomment-7767693185.md L3, L38](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/unpack-with-no-input/issuecomment-7767693185.md).
Its refusal says to add each input to the test, or to drop what the case unpacks.
It names each value that the case unpacks by its star and the text of the value, on one line.
It drops the parentheses around a value and a space after its star, as a probe shows, in [issuecomment-7768664223.md L49](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/unpack-way-out-probe/issuecomment-7768664223.md).
It adds that the `**kwargs` of the test, or else its `*args`, takes no key of a case.

```text
tests/flaskr/test_factory.py::test_config::testing_on project error: testing_on (line 53) unpacks its inputs with **: add each input to test_config, or drop **settings from testing_on; **config takes no key of a case
```

A case reaches another state of a stock through acts, or through the fixture of another stock.
Selection refuses each of its breaches as it reads the parse of the module.
Execution refuses each of its own in the process of the case, before it calls any fixture of the case.
Selection imports no test file, so it cannot learn which fixture a `use(…)` names.

A suppression of `stock-parameter-set` lets each case of its test run with the value that the case sets. It does so for no `Shared` stock, as [the cases of a run can share one stock](the-cases-of-a-run-can-share-one-stock.md#decision-outcome) says.
[A suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) holds the tier of each name.
[A test with cases has no default and no duplicate case](a-test-with-cases-has-no-default-and-no-duplicate-case.md#decision-outcome) says what selection refuses of a test with cases.
[A case sits in the module of its test](a-case-sits-in-the-module-of-its-test.md#decision-outcome) says how selection tells a case of a fixture from a case of a test of another module.

**Downside:**

- **A nested line is long.** It names each fixture between the test and the fixture whose parameter it sets.
- **purba does not check the type of a value that a case sets.** A type checker flags `use(uid, value="0")`. The runner of the prototype passes a case with that `use`, because `dirs` formats the value into a path.
- **One name has two parts that see it.** Selection sees `value-by-position` in `case(…)`, and execution sees it in `use(…)`.
- **A mark for one case copies the test's body into a test of its own.** The two copies can drift.
- **A type checker passes a value by position, and only the run refuses it.**
- **Under a suppression of `value-by-position`, a key that names the input that a value by position fills keeps its own value.** CPython 3.12.14 raises a `TypeError` for that call, as a probe shows, in [issuecomment-7715377248.md L25, L27](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/value-by-position-key-probe/issuecomment-7715377248.md).
- **A `**kwargs` of a test takes no key of a case.** Fixtures passes it nothing, so selection refuses each key that only it would take.
- **A test that takes an input and `**kwargs` gets no note.** The refusal of its key names the near input or each input, and does not say that `**kwargs` takes no key of a case. The blind rating names this weak point, in [README.md L67 at 9ccdac84](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/key-refusal-blind-rating/README.md#the-strong-and-the-weak-points-of-each-version).
- **Two faults of one case can repeat the note.** The refusal of each key carries it, and so does the refusal of an unpack by `*`, as a probe shows, in [issuecomment-7771294076.md L26, L35-L36](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/note-twice-probe/issuecomment-7771294076.md).
- **A tester cannot build cases from a table with `**`.**
- **No line names a key that a case unpacks.** Selection reads the text of the case, not the dict that it unpacks.
- **"add each input" leads to a second refusal.** After the tester adds an input to the test, the case still unpacks, and its refusal names each input to write. A probe shows it, in [issuecomment-7768664223.md L48](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/unpack-way-out-probe/issuecomment-7768664223.md).
- **"drop" in two cases of one test gives them the same inputs.** The later case then gets `same-inputs`, whose line says to give it inputs of its own, or remove it, as a probe shows, in [issuecomment-7767204058.md L54-L55, L71, L79](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/unpack-with-no-input/issuecomment-7767204058.md).
- **A case that gives no input, of a test that takes no input, passes.** No line says that the case gives the test nothing, as the same probe shows, in [issuecomment-7767204058.md L52, L72, L79](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/unpack-with-no-input/issuecomment-7767204058.md).
- **One misspelled key gives two faults.** `typo` above gives no `member`, and gives `membr`, which is no input.
- **The line of a case is the line where its `case(…)` starts.** It is neither the line of a key on a later line of the case, nor the line of the dict that the case unpacks.
- **Python builds the values of each case as the module loads, whether the run picks the case or not.**
- **The hover of a case's name shows `object`.**

## Confirmation

`mise run test:wheel` checks in `tests/case.bats` that a case picks a fixture, sets a fixture's parameter, and nests `use`.
It checks that a replay of a case gets the inputs that the case gives.
It checks that two `use(…)` that set one fixture's parameters are a project error of the case.
It checks that each case carries the `skip_if` and the tag of its test.
It checks in `tests/case_refused.bats` each refusal of selection in the table.
It checks that a suppression of `value-by-position` runs each case with its values by position.

`tests/case_refused.bats` checks the refusal of a case that leaves out an input, unpacks its inputs, or gives a key that its test does not take.
It checks that each names the line where its `case(…)` starts, also in a case over several lines, and says what to change.
It checks the refusal of a case that unpacks by `*`, by `**` or by both, of a test that takes no input.
It checks the refusal of such a case of a test that takes only `**kwargs`, only `*args`, or both.
It checks the refusal of a case that unpacks a value over several lines, or two values by `**`.
It checks the refusal of a case of a test that takes an input and `**kwargs`.

`tests/case_refused.bats` checks the refusal of a key that a case gives to a test that takes no input.
It checks such a key of a test that takes only `**kwargs`, only `*args`, or both, and two such keys of one case.
It checks such a key beside an unpack by `*`.

`mise run test:wheel` checks in `tests/case_refused.bats` that a line names each input near a key.
It checks that a tie names each tied input.

`mise run test:wheel` checks in `tests/use_refused.bats` that execution refuses a value by position in a `use(…)` that a case reaches, and `stock-parameter-set`.
It checks that a suppression of each lets each case run, with a warning under each case.

## Evidence

- **[case-fixture-survey](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/case-fixture-survey/).** A survey of how runners let a case pick a fixture or set its input, and what users complain about. It probed pytest and its plugins, rstest, ward, vitest, Playwright and JUnit. GoogleTest and Jest rest on their docs alone.
- **[type-checker-mistake-probe](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/type-checker-mistake-probe/).** What pyright, ty and the form's runner say of mistakes in a nested `use` and in `tune=[…]`. A script ran pyright in strict mode, then ty, then the runner, on one probe file for each form.
- **[fixture-input-blind-rating](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/fixture-input-blind-rating/).** Rater 3's scores of two forms of a case that sets a fixture's input, beside pytest and oxitest. Three raters, each in a fresh context, ran the ports and scored each version on nine criteria.
- **[key-refusal-blind-rating](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/key-refusal-blind-rating/).** The report of a blind rating of five refusal lines for a case's key that its test does not take. Three raters, each in a fresh context, seeded three faults one at a time, and scored each version.
- **[fixtures-meet-cases](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/fixtures-meet-cases/).** The agent's resolution of [How do fixtures meet the cases and the chains of an experiment?](https://github.com/kalonji-tools/purba/issues/966), as it read on 2026-12-04. The agent posted it on 2026-11-13, and last edited it on 2026-12-04.
- **[case-form-grilling](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/case-form-grilling/).** The agent's question of [What form does a case take to pick a fixture or set a fixture's input?](https://github.com/kalonji-tools/purba/issues/1427), and the answers and the resolution of its grilling, as they read on 2026-12-04. Its answers come from the grilling of 2026-12-04.
- **[case-form-build-probe](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/case-form-build-probe/).** The agent's resolution of [Can the 1015 runner and a type checker build each form of a case that picks a fixture or sets its input?](https://github.com/kalonji-tools/purba/issues/1429), as it read on 2026-12-04. It runs each form through the runner of the prototype, pyright and ty.
- **[case-form-rating](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/case-form-rating/).** The agent's resolution of [How do raters who know nothing of the design score the forms of a case that picks a fixture or sets its input?](https://github.com/kalonji-tools/purba/issues/1430), as it read on 2026-12-04. Three raters scored two forms of a case blind, `tune` and a nested `use`.
- **[value-by-position-rating](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/value-by-position-rating/).** The agent's resolution of [How do raters who know nothing of the design score the name and the line of a value by position in use(…) and case(…)?](https://github.com/kalonji-tools/purba/issues/1526), as it read on 2026-12-14. Three raters scored the names and the lines blind. The person picked a name and a line on 2026-12-14.
- **[stock-parameter-set-rating](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/stock-parameter-set-rating/).** The agent's resolution of [Rate blind the lines of an async fixture, of a coroutine that a fixture or a stock's method gives, of a key that a fixture does not take, of `stock-parameter-set`, of a deeper fixture that yields, and of a value by position in another file](https://github.com/kalonji-tools/purba/issues/1558), as it read on 2026-12-16. The agent posted it on 2026-12-15. Three raters scored each line blind.
- **[case-lines-rating](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/case-lines-rating/).** The agent's resolution of [Rate blind the lines of a case that leaves out an input, unpacks its inputs, gives a key that its test does not take, or gives an expected value that is no literal, of a case of another module, and of a case that a default blocks](https://github.com/kalonji-tools/purba/issues/1554), and its replacement of two sentences, as they read on 2026-12-15. Three raters scored each line blind.
- **[key-with-no-input-rating](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/key-with-no-input-rating/).** The agent's resolution of [How do raters who know nothing of the design score a way out that also says to drop the key, and a line that says that `**kwargs` takes no input of a case?](https://github.com/kalonji-tools/purba/issues/1569), as it read on 2026-12-16. Three raters scored five versions of the line blind.
- **[unpack-with-no-input](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/unpack-with-no-input/).** The agent's probe and its resolution on [The line of a case that unpacks its inputs ends `as case(<test>, )` when its test takes no input](https://github.com/kalonji-tools/purba/issues/1568), as they read on 2026-12-16. The probe runs a release wheel of `main`. Three raters scored three versions of the line blind.
- **[unpack-way-out-probe](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/unpack-way-out-probe/).** The agent's probe on the pull request [feat(selection): give the rated way out of an unpack of a test with no input](https://github.com/kalonji-tools/purba/pull/1573), as it read on 2026-12-16. It runs the wheel built at `824b2866`.
- **[value-by-position-key-probe](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/value-by-position-key-probe/).** The agent's probe on the pull request [feat(selection): refuse each breach of a case that it sees](https://github.com/kalonji-tools/purba/pull/1555), as it read on 2026-12-14. It runs the wheel built from `a41c4b72` on two modules, and two calls on the Python of that wheel.
- **[note-twice-probe](../evidence/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one/note-twice-probe/).** The agent's probe on the pull request [feat(selection): say add or drop for a key of a test with no input](https://github.com/kalonji-tools/purba/pull/1577), as it read on 2026-12-16. It runs purba built from the clean tree at `9da11873`.
