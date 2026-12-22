**Test critique of the tests of [#1551](https://github.com/kalonji-tools/purba/issues/1551), at head `0799eca8`.**

The tests check each line that the person picked, in `tests/stock.bats`, and each red run fails for the reason that the plan gives. Seven behaviours have no test. F1 is the most important: three tests in other files still expect `main`'s words for the lines that this change rewrites. Their new words would follow the code. F2 is a line that the spec names and that no stock reaches. F3 to F7 are edge cases, and each is a judgement. The critique finds no repeat, no wrong layer and no wrong reason, and no test breaks P1, P2, P3 or P14.

## The head

The critique read `0799eca8`. Its parent, `8139b2b2`, is `main`. The diff changes only `tests/stock.bats` and `tests/stock/test_broken.py`.

It read the spec, [the Resolved comment that holds the pick](https://github.com/kalonji-tools/purba/issues/1551#issuecomment-7734639349), step 1 of [the plan](https://github.com/kalonji-tools/purba/pull/1564), and [the probe of the red run](https://github.com/kalonji-tools/purba/pull/1564#issuecomment-7734794185). It read the tests in each layer where a test can check these lines: `tests/stock.bats` and `tests/stock/*.py`, the tests of a stock in `tests/interrupt.bats` and `tests/strictness.bats`, the tests of a fixture that yields in `tests/use_refused.bats`, and the Rust tests of `crates/reporting/src/lib.rs`. No Rust test of `crates/kit` or `crates/fixtures` names a stock on this head: `git grep -c '#\[test\]' 0799eca8 -- crates/kit crates/fixtures` prints only `crates/kit/tests/skipped.rs:1`. No tool ran on the tests. One probe ran CPython, for F7.

## The records

`mise run list:records` on `0799eca8` printed these two parts:

Base `8139b2b2`, head `0799eca8`.

**On every pull request:** [A blind rating shows each form's strong and weak points on the criteria its spec names, and ranks no form](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md), [A change is specified before it is built](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-change-is-specified-before-it-is-built.md), [A claim links what decides it](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-claim-links-what-decides-it.md), [A commit message outlives its review](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-commit-outlives-its-review.md), [A form that a tester meets is rated blind before it is decided](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md), [A gate owns the mechanical standard](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-gate-owns-the-mechanical.md), [A location inherits its readers](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-location-inherits-its-readers.md), [A record names every location where it applies](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-record-names-every-location-where-it-applies.md), [A register belongs to one location](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-register-belongs-to-one-location.md), [A test critique reads a change's tests before its code is pushed](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md), [An artifact holds the minimum that conveys its point](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/an-artifact-holds-the-minimum-that-conveys-its-point.md), [An artifact is rewritten until its direction is agreed](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/an-artifact-is-rewritten-until-its-direction-is-agreed.md), [An implementation follows test-driven development](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/an-implementation-follows-test-driven-development.md), [An outside contribution is applied, not merged](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/an-outside-contribution-is-applied-not-merged.md), [An unpublished comment carries what no other location carries](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/an-unpublished-comment-carries-what-no-other-location-carries.md), [Liability is recorded from the act that makes it true](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/liability-is-recorded-from-the-act-that-makes-it-true.md), [One pull request answers one issue](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/one-pull-request-answers-one-issue.md), [purba meets the next trait solver before it stabilizes](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/purba-meets-the-next-trait-solver-before-it-stabilizes.md), [purba supports a Python that has two years left](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/purba-supports-a-python-with-two-years-left.md), [The agent that marks a pull request ready watches it](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/the-agent-that-marks-a-pull-request-ready-watches-it.md), [The glossary stays open, and a gate rewrites each word it avoids](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/the-glossary-stays-open-and-a-gate-rewrites-each-word-it-avoids.md)

<details><summary><b>Named by this change:</b> 36 records</summary>

- [A blocked test has no outcome](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-blocked-test-has-no-outcome.md)
- [A case of each kind checks that no failure prints as another kind](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md)
- [A case of each strict check shows its refusal and its departure](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-case-of-each-strict-check-shows-its-refusal-and-its-departure.md)
- [A case picks a fixture, sets a fixture's parameter, and nests `use` to reach a deeper one](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md)
- [A case sits in the module of its test](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-case-sits-in-the-module-of-its-test.md)
- [A gate refuses each invariant a tool can see, from the first code it reads](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-gate-refuses-each-invariant-a-tool-can-see.md)
- [A KeyboardInterrupt that no signal caused is the test's own raise](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-keyboardinterrupt-that-no-signal-caused-is-the-tests-own-raise.md)
- [A known failure is an outcome, and fails its case once each expectation holds](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds.md)
- [A line names its kind in the glossary's words](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-line-names-its-kind-in-the-glossarys-words.md)
- [A load that raised names the top-level line where it stopped, and the frame that raised](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised.md)
- [A module resets at its top, and purba has no `@before` and neither calls nor refuses `setup_module` or `setup_function`](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-module-resets-at-its-top-and-purba-has-no-before-and-neither-calls-nor-refuses-setup-module-or-setup-function.md)
- [A process that a test forks has the signal handlers it has without purba](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-process-that-a-test-forks-has-the-signal-handlers-it-has-without-purba.md)
- [A replay runs to the end of its test and undoes each stock, and what it leaves is a breach of its case](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md)
- [A suppression is an outcome and not a switch](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md)
- [A test carries only purba's own decorators](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-test-carries-only-purbas-own-decorators.md)
- [A test causes an internal error through a switch that only a test build carries](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries.md)
- [A test with no `case(…)` names the fixture of each input](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-test-names-the-fixture-of-each-input.md)
- [A test names two values of one type by two fixtures](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-test-names-two-values-of-one-type-by-two-fixtures.md)
- [A test returns nothing, and the first part that sees a breach of a test refuses it](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md)
- [A test that selection refuses prints before any test runs](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-test-that-selection-refuses-prints-before-any-test-runs.md)
- [A test with cases has no default and no duplicate case](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-test-with-cases-has-no-default-and-no-duplicate-case.md)
- [A tuple assert keeps CPython's warning, and selection refuses a test that ends with one](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/a-tuple-assert-keeps-cpythons-warning-and-counts-as-no-assert.md)
- [An id spells a case by the name that binds it](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/an-id-spells-a-case-by-the-name-that-binds-it.md)
- [An interrupt puts back no more than a normal end does](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/an-interrupt-puts-back-no-more-than-a-normal-end-does.md)
- [An interrupt stops the run, and a second one exits at once](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md)
- [An interrupted run prints its count, and dies by the signal](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/an-interrupted-run-prints-its-count-and-dies-by-the-signal.md)
- [bats tests the installed wheel from outside purba](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md)
- [Execution refuses a fixture whose function yields](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/execution-refuses-a-fixture-whose-function-yields.md)
- [Execution refuses an async fixture until purba runs an async test](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md)
- [Fixtures undoes only a stock, even after a first interrupt](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md)
- [Fixtures undoes stocks in reverse order, and a stock's method that raises is a project error](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md)
- [Of the exceptions CPython ignores, only a thread's is a project error](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error.md)
- [Parsing hands on no tree that ruff recovered](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/parsing-hands-on-no-tree-that-ruff-recovered.md)
- [purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md)
- [purba ends each child that the process of a case leaves alive](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md)
- [purba picks a test by its name, and the tests of a run by one query](https://github.com/kalonji-tools/purba/blob/0799eca8dbc81743f07d202fb558ae0a45e8d33b/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md)

</details>

The critique read the Decision Outcome and the Confirmation of [the test critique](https://github.com/kalonji-tools/purba/blob/0799eca8/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md?plain=1#L52-L66), of TDD, of a claim, of the record of a stock's undo, of `bats` on the wheel, and of a case of each strict check. It read the Confirmation of each other record named by this change. Each other record on every pull request rules the workflow or the prose, and holds no line on a test of a stock. The critique did not read those other records line by line.

## The judgements

### A behaviour that no test checks

[The row of this judgement](https://github.com/kalonji-tools/purba/blob/0799eca8/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md?plain=1#L56) measures it against the spec, the Confirmation lines of the records, and the edge cases that the critique names.

**F1. Three tests in other files still expect `main`'s words for the lines that this change rewrites.**

- [`tests/interrupt.bats` L318](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/interrupt.bats#L318) expects the line of `stock-left-changed` with `['a'] != []` on it, under an `interrupted` line.
- [`tests/strictness.bats` L576](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/strictness.bats#L576) expects `[stock-without-fingerprints] Rows subclasses Checkpoints and no Fingerprints`, with no location and no way out.
- [`tests/strictness.bats` L601-L602](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/strictness.bats#L601-L602) expects the line of `stock-left-changed` with `[1] != []` on it.

[The record of an undo after an interrupt, L69-L70](https://github.com/kalonji-tools/purba/blob/0799eca8/docs/decisions/fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md?plain=1#L69-L70) says that `tests/interrupt.bats` checks the comparison of the two fingerprints.
[The record of a stock's undo, L190](https://github.com/kalonji-tools/purba/blob/0799eca8/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L190) says that `tests/strictness.bats` checks both names.
[The record of a case of each strict check, L44](https://github.com/kalonji-tools/purba/blob/0799eca8/docs/decisions/a-case-of-each-strict-check-shows-its-refusal-and-its-departure.md?plain=1#L44) says: "The author who changes the words of its line edits both files."
Step 1 of the plan names none of the three tests, and the probe ran only `tests/stock.bats`.
On this head, each of the three expects `main`'s words. Each matches the whole stdout, so it fails once the code prints the picked words. Its new words then follow the code.
[TDD, L47-L50](https://github.com/kalonji-tools/purba/blob/0799eca8/docs/decisions/an-implementation-follows-test-driven-development.md?plain=1#L47-L50) and [the test critique, L94](https://github.com/kalonji-tools/purba/blob/0799eca8/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md?plain=1#L94) ask that a test fail before the code follows.
Also, `tests/stock.bats` checks the picked words of `stock-without-fingerprints` only for `BareSamples`, a `Samples` stock ([L105-L106](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/stock.bats#L105-L106)). Only `tests/strictness.bats` has a `Checkpoints` stock with no `Fingerprints`.
The Rust test of reporting at [`crates/reporting/src/lib.rs` L822-L852](https://github.com/kalonji-tools/purba/blob/0799eca8/crates/reporting/src/lib.rs#L822-L852) gives reporting the old words, with `['a'] != []`, as its input. That input does not come from fixtures, so the change of fixtures does not make the test fail. No run shows that fixtures no longer gives such words.

The probe, in the clean tree at `0799eca8`. The matcher finds a line in `main`'s words, and none of the picked lines of `tests/stock.bats`:

```console
$ git grep -n -E -e "after restore( at [^ ]+:[0-9]+)?: " -e "after restore at [^ ]+:[0-9]+:'" -e 'subclasses (Samples|Checkpoints) and no Fingerprints' 0799eca8 -- tests crates
0799eca8:crates/reporting/src/lib.rs:832:                &project("[stock-left-changed] Leaky after restore: ['a'] != []"),
0799eca8:crates/reporting/src/lib.rs:845:             test_a.py::test_one project error: [stock-left-changed] Leaky after restore: \
0799eca8:tests/interrupt.bats:318:  local changed="[stock-left-changed] Leaky after restore at stocks.py:61: ['a'] != []"
0799eca8:tests/strictness.bats:576:  local refused='[stock-without-fingerprints] Rows subclasses Checkpoints and no Fingerprints'
0799eca8:tests/strictness.bats:601:  local refused='[stock-left-changed] Rows after restore at test_stock_left_changed.py:12:'
```

**F2. No test checks the words of an `open` that is an `async` generator function.**
Row ⑩ of [the spec](https://github.com/kalonji-tools/purba/issues/1551) reads: "the line reads `App.sample is async and yields: make sample a plain def that returns the value`; for a method other than `sample` and `open`, `…: make <method> a plain def`".
So an `open` that is an `async` generator function gets the way out of `sample`: `make open a plain def that returns the value`.
The two `async` generator functions of the tests are `AsyncGen.discard` ([`test_broken.py` L146-L147](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/stock/test_broken.py#L146-L147)) and `AsyncGenSample.sample` ([L206-L208](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/stock/test_broken.py#L206-L208)).
`AsyncOpen.open` is `async` and returns ([L74-L76](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/stock/test_broken.py#L74-L76)). `GenOpen.open` yields, and is not `async` ([L192-L194](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/stock/test_broken.py#L192-L194)).
Step 1 of the plan names only "a `sample` that is one".
So code that tells an `async` generator `open` to `make open a plain def` passes each test.

**F3. The tests check the way out of a lacked method for two of the six methods.**
Row ⑦ of the spec ends "`…: add def discard(self, value, /)`, the method's own signature from the bases". Seed 5 of the rating made `App` lack `discard`.
`Lacking` lacks `restore` ([`test_broken.py` L120](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/stock/test_broken.py#L120)), and `NoPrint` lacks `fingerprint` ([L63](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/stock/test_broken.py#L63)).
No stock lacks `sample`, `discard`, `open` or `checkpoint`.
So code that gives a wrong signature for one of those four methods passes each test.
This is a judgement: the edge case is "many".

**F4. No test checks the location of a broken stock that another file defines.**
Each broken stock sits in the module of the test that takes it. `test_broken.py` imports only from `collections.abc`, `pathlib` and `purba` ([L1-L4](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/stock/test_broken.py#L1-L4)). `Rows` sits in the module of its test too ([`test_stock_without_fingerprints.py` L4](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/strictness/test_stock_without_fingerprints.py#L4)).
Step 3 of the plan words each broken stock "with its location, from the path that the line shows".
So code that names the file of the case's module, with the line of the class, passes each test.
The test of a fixture that yields checks a fixture in another file, `kept.py:28` ([`tests/use_refused.bats` L34](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/use_refused.bats#L34)). The test of a changed stock checks `stocks.py:61` ([`tests/stock.bats` L48](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/stock.bats#L48)).
A test can take a broken stock from `stocks.py`, or from a module in a folder below the root.
This is a judgement: the edge case is a boundary.

**F5. No test checks a fingerprint whose `repr` holds a line break.**
[The record of a stock's undo, L113](https://github.com/kalonji-tools/purba/blob/0799eca8/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L113) says that the breach shows the two fingerprints "as a failed `==` shows its two values".
A failed `==` prints each value on one line: reporting passes each value through `one_line` ([`crates/reporting/src/lib.rs` L258-L259](https://github.com/kalonji-tools/purba/blob/0799eca8/crates/reporting/src/lib.rs#L258-L259)). Its Rust test prints the reading `[\n  -1,\n]` as `[ -1, ]` ([L1384-L1409](https://github.com/kalonji-tools/purba/blob/0799eca8/crates/reporting/src/lib.rs#L1384-L1409)).
Under "What you must decide", the plan proposes to carry the two fingerprints in the field that holds the frame of a raise. Step 3 makes reporting write "each line under a project error, indented by four spaces".
So code that breaks a fingerprint at its own line break, and prints a third line under the error, passes each test.
Each fingerprint of the tests of a stock gives a `Path`, an `int`, a `str` or a list, or raises. No class there defines `__repr__`. So no fingerprint `repr` holds a line break.
A test can give a `Checkpoints` stock a fingerprint whose `repr` spans two lines, in `tests/stock.bats`, or beside the Rust test of reporting at L1384.
This is a judgement: the edge case is a boundary.

<details><summary>The probe of the fingerprints, in the clean tree at <code>0799eca8</code></summary>

```console
$ git grep -n '__repr__' 0799eca8 -- tests/stock tests/strictness; echo "exit $?"
exit 1
$ git grep -n -A3 'def fingerprint' 0799eca8 -- 'tests/stock/*.py' 'tests/strictness/test_stock_left_changed*.py' | grep -E 'return|raise|yield' | grep -v 'test_broken.py'
0799eca8:tests/stock/stocks.py-23-        return value
0799eca8:tests/stock/stocks.py-47-        return value.read_text().splitlines()
0799eca8:tests/stock/stocks.py-65-        return value.read_text().splitlines()
0799eca8:tests/stock/stocks.py-85-        return value.read_text().splitlines()
0799eca8:tests/stock/stocks.py-99-        return value
0799eca8:tests/stock/stocks.py-122-            raise KeyError("rows")
0799eca8:tests/stock/stocks.py-143-        return value.read_text().splitlines()
0799eca8:tests/stock/stocks.py-167-            raise KeyError("rows")
0799eca8:tests/stock/test_early.py-24-        return value
0799eca8:tests/stock/test_replay_undo.py-29-        return value.read_text().splitlines()
0799eca8:tests/stock/test_stopped_discard.py-20-        return value
0799eca8:tests/stock/test_stopped_undo.py-24-        return value
0799eca8:tests/stock/test_through.py-21-        return value.read_text().splitlines()
0799eca8:tests/stock/test_twin.py-23-        return value.read_text().splitlines()
0799eca8:tests/stock/test_undo_ctrl.py-18-        return value
0799eca8:tests/stock/test_undo_ctrl.py-42-            raise KeyboardInterrupt
0799eca8:tests/stock/test_undo_frame.py-24-        return value.read_text().splitlines()
0799eca8:tests/stock/test_undo_frame.py-36-        return value.name
0799eca8:tests/strictness/test_stock_left_changed.py-16-        return list(value)
0799eca8:tests/strictness/test_stock_left_changed_suppressed.py-16-        return list(value)
```

</details>

**F6. No test tells the first `yield` of a method from the line after its `def`.**
Each method that yields in `test_broken.py` holds its `yield` on the first line of its body: [L160-L161](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/stock/test_broken.py#L160-L161), [L171-L172](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/stock/test_broken.py#L171-L172), [L182-L183](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/stock/test_broken.py#L182-L183) and [L193-L194](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/stock/test_broken.py#L193-L194).
So code that names the line after the `def` passes each test.
The test of a fixture that yields checks a `yield` in a branch that never runs ([`test_yield.py` L28-L31](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/use_refused/test_yield.py#L28-L31)). It also checks a first `yield` below the `yield` of a nested function ([`kept.py` L22-L28](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/use_refused/kept.py#L22-L28)).
This is a judgement: the edge case is a boundary.

**F7. No test checks the line that a refusal names for a decorated class or a decorated method.**
The spec names "the line of the `class`" and "the line of the `def`".
On CPython 3.12, 3.13 and 3.14, `co_firstlineno` of a decorated `def` gives the line of its decorator. So do `__firstlineno__` and `inspect.getsourcelines` of a decorated class. The probe below shows it.
The line of `stock-left-changed` already names `co_firstlineno` of `restore` ([`crates/fixtures/src/lib.rs` L1022-L1031](https://github.com/kalonji-tools/purba/blob/0799eca8/crates/fixtures/src/lib.rs#L1022-L1031)).
No class or method of `test_broken.py` carries a decorator: `git grep -n -E '^\s*@' 0799eca8 -- tests/stock/test_broken.py` prints nothing, and exits 1.
So the tests do not decide whether a method under `@override` names its `def` or its decorator.
This is a judgement: the edge case is a boundary.

<details><summary>The probe of CPython</summary>

```python
import inspect, sys, sysconfig


def deco(f):
    return f


@deco
class C:
    @deco
    async def sample(self):
        return 1


print(sys.version.split()[0], repr(sysconfig.get_config_var("ABIFLAGS")),
      "| class at line 9, its decorator at 8 | def at line 11, its decorator at 10 |",
      "co_firstlineno", C.sample.__code__.co_firstlineno,
      "__firstlineno__", getattr(C, "__firstlineno__", None),
      "getsourcelines", inspect.getsourcelines(C)[1])
```

```text
3.12.14 '' | class at line 9, its decorator at 8 | def at line 11, its decorator at 10 | co_firstlineno 10 __firstlineno__ None getsourcelines 8
3.13.13 '' | class at line 9, its decorator at 8 | def at line 11, its decorator at 10 | co_firstlineno 10 __firstlineno__ 8 getsourcelines 8
3.14.7 't' | class at line 9, its decorator at 8 | def at line 11, its decorator at 10 | co_firstlineno 10 __firstlineno__ 8 getsourcelines 8
```

3.12.14 and 3.14.7 (free-threaded, ABI flag `t`) ran under `mise exec python@<version> -- python -I`. 3.13.13 (with the GIL) ran from `uv python find 3.13`.

</details>

### A repeat

None. Tests 2, 3 and 7 check the same layout on three inputs: a case that passed, a case that failed, and a case whose `restore` raised. Step 1 of the plan names each of them. Each new stock reaches a different way out.

### A wrong layer

None. No record holds a layer rule for the words of a line. `tests/stock.bats` checks the words on the installed wheel, as the "Done when" of the spec asks. F5 names the Rust tests of reporting as a second place for its edge case.

### A wrong reason

None. [The probe](https://github.com/kalonji-tools/purba/pull/1564#issuecomment-7734794185) shows that tests 2, 3, 4 and 7 fail, and that the other 13 pass. Each diff shows `main` print the two fingerprints on the line as `reading != expected`, and each refusal of a stock with no location and no way out. It shows `is async` for both `async` generator functions. Step 1 of the plan gives these reasons. The 13 tests that pass are tests that this push does not change.

## The practices

### P1: the test decides its own verdict

None. Each test that runs purba matches the exit code with `run -N`, and the whole stdout with `diff -u`. Each `[[ ]]` before the last line of a test ends with `|| false` ([`tests/stock.bats` L148](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/stock.bats#L148)).

### P2: the test gives the same result on the same code

None. Each expected line is a fixed string. Each line number in it names a fixed line of `test_broken.py` or `stocks.py`. The new stocks read no clock, no random value and no signal.

### P3: the test does not depend on another test

None. Each test copies `tests/stock` into its own `BATS_TEST_TMPDIR` ([`tests/stock.bats` L17-L21](https://github.com/kalonji-tools/purba/blob/0799eca8/tests/stock.bats#L17-L21)).

### P14: nobody switches a test off

None. No test carries a skip: `git grep -n -w skip 0799eca8 -- tests/stock.bats` prints nothing, and exits 1.

Assisted-by: Claude:claude-opus-5-5
