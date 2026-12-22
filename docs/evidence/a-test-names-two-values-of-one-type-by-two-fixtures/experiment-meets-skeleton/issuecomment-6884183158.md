## Resolved

**The experiment shape is the one form of a test.** A test written in today's form runs as a case when it fits the shape, and purba refuses it as a project error when it does not.
**Assertion stays.** It rewrites each expectation into a reading that purba compares, and keeps its mark on every other assert, so the run sees an assert in the act.
**The shape keeps every part, and grows six of them.** Two terms and the `unknown` outcome retire, fifteen records are rewritten, and one goes.

```text
 purba t.py ─▶ parsing ─▶ selection ─▶ assertion ─▶ dispatch ─▶ execution ─▶ reporting
               as today   + rules read  expectation  zygote,     + rules seen  a line per case,
                          from code     → a reading; fork per    at run time;  a count of cases;
                                        marks stay   case, and   compares the  no expectation
                                                     per later   readings      → project error
                                                     expectation
 fixtures: use(factory) and a stock's samples, checkpoints and fingerprints, with the names that a milestone adds
```

### Decide

1. **Which terms, records and parts the shape replaces, and which it keeps.**

   Every part stays. Command and parsing do not change, and fixtures grows only when `use` joins the public surface with a milestone.

   | part | what it gains |
   |---|---|
   | selection | the rules read from code: one comparison, a literal expected value, no decorator, a value the act cannot change, a literal for an expected input, public names |
   | assertion | each expectation becomes a reading; every other assert keeps its mark |
   | dispatch | a zygote that forks each case, and each expectation after the first alone |
   | execution | the rules seen at run time, and the comparison of each reading |
   | fixtures | `use(factory)`, and a stock's samples, checkpoints and fingerprints |
   | reporting | a line for each case, a count of cases, and `no expectation stated` as a project error |

   | term | |
   |---|---|
   | goes | catalyst, reagent, and `unknown` as an outcome |
   | changes | test, input, stock, outcome, count; a blocked and an unreached test become a blocked and an unreached case |
   | joins | case, act, expectation, setup, fixture, product, each with the record that first uses it |
   | does not join | experiment, since every test is one; assay, since expectation replaces it; check, which already names a GitHub check in [gate](https://github.com/kalonji-tools/purba/blob/2ff59b9/CONTEXT.md#gate); chain, until `case()` joins |

   `unknown` stays as the verdict of a strict check that cannot guarantee clean, as [purba is always strict](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/purba-is-always-strict.md#decision-outcome) holds. No strict check of the shape gives it yet.

   | record | |
   |---|---|
   | [a test returns nothing, and the first part that sees a breach refuses it](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md#decision-outcome) | rewritten: no catalyst and no reagent, and a test takes a stock |
   | [a test names the fixture of each input](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/a-test-names-the-fixture-of-each-input.md#decision-outcome) | rewritten: `use(factory)` |
   | [a test names two values of one type by two fixtures](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/a-test-names-two-values-of-one-type-by-two-fixtures.md#decision-outcome) | rewritten: no `use(tx, source)` and no `@fixture` |
   | [a failed line quotes the last assert that did not hold](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/a-failed-line-quotes-the-last-assert-that-did-not-hold-without-its-comments.md#decision-outcome) | rewritten: every expectation that did not hold prints |
   | [a tuple assert keeps CPython's warning and counts as no assert](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/a-tuple-assert-keeps-cpythons-warning-and-counts-as-no-assert.md#decision-outcome) | goes: a tuple is not one comparison, and a rule read from code refuses it |
   | [assertion's rewrite crosses each part whole](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/assertions-rewrite-crosses-each-part-whole-and-only-assertion-opens-it.md#decision-outcome) | rewritten: the rewrite holds expectations and marks |
   | [each test runs in a process of its own](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/each-test-runs-in-a-process-of-its-own.md#decision-outcome) | rewritten: the zygote is built; a case, and each later expectation, forks |
   | [execution calls a test by its function's name](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/execution-calls-a-test-by-its-functions-name.md#decision-outcome) | rewritten: a case by its name |
   | [a tester reads one line for each test](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md#decision-outcome) | rewritten: a line for each case, and no `unknown` line |
   | [a run exits 0 only when it checked something](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md#decision-outcome) | rewritten: no expectation exits 4, and 2 is left to a run in which no case ran |
   | [a line names its kind in the glossary's words](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/a-line-names-its-kind-in-the-glossarys-words.md#decision-outcome) | rewritten: the count's columns lose `unknown` and name cases |
   | [a failure's kind is what the part that first sees it observes](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome) | rewritten: its figure's outcomes |
   | [an interrupted run prints its count](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome) | rewritten: `interrupted` no longer follows `unknown` |
   | [the skeleton crosses the seam in execution and assertion](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/the-skeleton-crosses-the-seam-in-execution-and-assertion.md#decision-outcome) | rewritten: assertion hands a reading |
   | [purba is always strict](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/purba-is-always-strict.md#confirmation) | rewritten: the explicit scenario prints a project error |
   | [bats tests the installed wheel](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md#decision-outcome) | rewritten: `test_three` is not `unknown` |
   | [every part of the skeleton is Rust](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/every-part-of-the-skeleton-is-rust-inside-the-extension-module.md#decision-outcome) | open: the issue of the rules seen at run time decides whether the watch needs a Python file |

   The table covers the records of product design and of each part and concern. Every other of those keeps its decision, and a record that only uses a term that changes takes the new word. The records come after this issue closes, as the map's Notes say.

2. **What happens to the assertion part.** It stays, and stays the one part that reads the asserts. An expectation becomes a reading that execution compares. Every other assert keeps today's mark, and a mark that runs before the first expectation is refused.

3. **What purba does with a test written in today's form.** There is one form. A test with no inputs, one path and its asserts at its end is a case of the shape, and runs under its own name. Any other test is refused as a project error, which names the rule and the line:

   ```text
   $ purba test_m.py
   test_m.py::test_sum passed
   test_m.py::test_each project error: an expected value is computed, at line 7
   2 cases: 1 passed, 1 blocked; 1 project error
   ```

   An act that raises when the case expects no raise gives `raised`, as on `main`.

**The first slice.** The zygote, a fork for each case, the expectations read in order and each later one alone, `no expectation stated`, the outcomes, and a line for each case. Then one issue for the rules read from code, and one for the rules seen at run time.

### Considered

| question | weighed | chosen | from |
|---|---|---|---|
| a test that states no expectation | `unknown`, exit 2 | a project error, exit 4 | [a tester reads one line for each test](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md#decision-outcome), [a run exits 0 only when it checked something](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md#decision-outcome) |
| `unknown` | an outcome and a verdict | a verdict only | the map's Not yet specified |
| what a failed line quotes | the last assert that did not hold | every expectation that did not hold | [a failed line quotes the last assert](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/a-failed-line-quotes-the-last-assert-that-did-not-hold-without-its-comments.md#decision-outcome) |
| the tests of a module | one interpreter until the zygote | the zygote comes with the first slice | [each test runs in a process of its own](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/each-test-runs-in-a-process-of-its-own.md#decision-outcome) |
| what a test returns | the act's value is the product | nothing, until `case()` joins for a chain | this issue's Facts |
| what the count counts | tests | cases | [a line names its kind](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/a-line-names-its-kind-in-the-glossarys-words.md#decision-outcome) |
| the word for an assert at a test's end | check, as the prototypes write | expectation, as [the landscape's explicit scenario](https://github.com/kalonji-tools/purba/blob/2ff59b9/LANDSCAPE.md#L29) writes | [prototype 980's form](https://github.com/kalonji-tools/purba/blob/9a9fa1592bcab1fd465a968c449d9e99bcbcbe1a/prototypes/980-rules-at-run-time/FORM.md); check already names a GitHub check |
| an act that raises when no raise is expected | failed, as prototype 980's runner gives | `raised`, as on `main` | [prototype 980's runner](https://github.com/kalonji-tools/purba/blob/9a9fa1592bcab1fd465a968c449d9e99bcbcbe1a/prototypes/980-rules-at-run-time/run.py#L1252) |

A project error is already what [the glossary](https://github.com/kalonji-tools/purba/blob/2ff59b9/CONTEXT.md#project-error) calls a test that purba refuses to call, so a refusal needs no new outcome.
A raise and a wrong value are two faults, and `raised` keeps them apart.

### Measured

A check over many items, on prototype 980's runner, with CPython 3.12.14, where `add(2, 2)` gives 99:

```python
def test_all():
    ok = all(add(x, x) == 2 * x for x in [1, 2, 3])
    assert ok == True

def test_list():
    sums = [add(x, x) for x in [1, 2, 3]]
    assert sums == [2, 4, 6]

def test_double(x: int, doubled: int):
    got = add(x, x)
    assert got == doubled

one = case(test_double, x=1, doubled=2)
two = case(test_double, x=2, doubled=4)
three = case(test_double, x=3, doubled=6)
```

```text
   ✗ test_all › ok == True
       expected  True (bool)
       reading   False (bool)
   ✗ test_list › sums == [2, 4, 6]
       expected  [2, 4, 6] (list)
       reading   [2, 99, 6] (list)
   ✗ two › got == doubled
       expected  4 (int)
       reading   99 (int)
       inputs    x=2 doubled=4
```

The runner accepts `all()`, and its line loses the item. A list names no index. A case for each item names it.

### What it leaves

- **`all()` and `any()` reduce many items to one `bool`, and the line loses the item.** purba may need an interface for iteration on its public surface. It joins the map's Not yet specified, beside "A rule as an assay".
- **How macOS starts a case.** [Python's documentation](https://docs.python.org/3/library/multiprocessing.html#contexts-and-start-methods) calls a fork on macOS unsafe, since system libraries may start threads. A macOS job of CI probes it first.
- **Whether the watch needs a Python file**, against [every part of the skeleton is Rust](https://github.com/kalonji-tools/purba/blob/2ff59b9/docs/decisions/every-part-of-the-skeleton-is-rust-inside-the-extension-module.md#decision-outcome).
- **A list that fails names no index.**

Assisted-by: Claude:claude-opus-5-5
