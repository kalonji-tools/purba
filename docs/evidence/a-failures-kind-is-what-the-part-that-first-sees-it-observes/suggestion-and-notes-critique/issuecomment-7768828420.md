**Test critique of the tests of #1572**

**Head read:** `46daa5af`, with base `05ba4aef`. This push changes nothing under `crates/`, so each `crates/` link below shows the code of `05ba4aef`.

The tests cover six of the seven places, and every case checks its exit code, its whole stdout and its stderr. Two defects need action before the code is pushed. First, one raise line that the spec names has no case: a stock's undo that raises. The first row of the test list says the build case reaches it, but that case never does. Second, case 7 stays red on Python 3.12 after the planned code lands, because Python 3.12's `traceback` itself raises for that case's exception. The other findings are smaller gaps and edge cases.

**Records**, as `mise run list:records` prints them on `46daa5af`:

<details><summary>the records on every pull request, and the records that this change names</summary>

Base `05ba4aef`, head `46daa5af`.

**On every pull request:** [A blind rating shows each form's strong and weak points on the criteria its spec names, and ranks no form](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form.md), [A change is specified before it is built](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-change-is-specified-before-it-is-built.md), [A claim links what decides it](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-claim-links-what-decides-it.md), [A commit message outlives its review](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-commit-outlives-its-review.md), [A form that a tester meets is rated blind before it is decided](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md), [A gate owns the mechanical standard](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-gate-owns-the-mechanical.md), [A location inherits its readers](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-location-inherits-its-readers.md), [A record names every location where it applies](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-record-names-every-location-where-it-applies.md), [A register belongs to one location](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-register-belongs-to-one-location.md), [A test critique reads a change's tests before its code is pushed](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md), [An artifact holds the minimum that conveys its point](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/an-artifact-holds-the-minimum-that-conveys-its-point.md), [An artifact is rewritten until its direction is agreed](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/an-artifact-is-rewritten-until-its-direction-is-agreed.md), [An implementation follows test-driven development](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/an-implementation-follows-test-driven-development.md), [An outside contribution is applied, not merged](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/an-outside-contribution-is-applied-not-merged.md), [An unpublished comment carries what no other location carries](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/an-unpublished-comment-carries-what-no-other-location-carries.md), [Liability is recorded from the act that makes it true](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/liability-is-recorded-from-the-act-that-makes-it-true.md), [One pull request answers one issue](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/one-pull-request-answers-one-issue.md), [purba meets the next trait solver before it stabilizes](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/purba-meets-the-next-trait-solver-before-it-stabilizes.md), [purba supports a Python that has two years left](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/purba-supports-a-python-with-two-years-left.md), [The agent that marks a pull request ready watches it](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/the-agent-that-marks-a-pull-request-ready-watches-it.md), [The glossary stays open, and a gate rewrites each word it avoids](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/the-glossary-stays-open-and-a-gate-rewrites-each-word-it-avoids.md)

**Named by this change:**
- [A blocked test has no outcome](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-blocked-test-has-no-outcome.md)
- [A case of each kind checks that no failure prints as another kind](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md)
- [A case of each strict check shows its refusal and its departure](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-case-of-each-strict-check-shows-its-refusal-and-its-departure.md)
- [A case picks a fixture, sets a fixture's parameter, and nests `use` to reach a deeper one](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md)
- [A case sits in the module of its test](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-case-sits-in-the-module-of-its-test.md)
- [A gate refuses each invariant a tool can see, from the first code it reads](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-gate-refuses-each-invariant-a-tool-can-see.md)
- [A KeyboardInterrupt that no signal caused is the test's own raise](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-keyboardinterrupt-that-no-signal-caused-is-the-tests-own-raise.md)
- [A known failure is an outcome, and fails its case once each expectation holds](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds.md)
- [A line names its kind in the glossary's words](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-line-names-its-kind-in-the-glossarys-words.md)
- [A load that raised names the top-level line where it stopped, and the frame that raised](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised.md)
- [A module resets at its top, and purba has no `@before` and neither calls nor refuses `setup_module` or `setup_function`](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-module-resets-at-its-top-and-purba-has-no-before-and-neither-calls-nor-refuses-setup-module-or-setup-function.md)
- [A process that a test forks has the signal handlers it has without purba](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-process-that-a-test-forks-has-the-signal-handlers-it-has-without-purba.md)
- [A replay runs to the end of its test and undoes each stock, and what it leaves is a breach of its case](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-replay-runs-to-the-end-of-its-test-and-undoes-each-stock-and-what-it-leaves-is-a-breach-of-its-case.md)
- [A suppression is an outcome and not a switch](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md)
- [A test carries only purba's own decorators](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-test-carries-only-purbas-own-decorators.md)
- [A test causes an internal error through a switch that only a test build carries](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries.md)
- [A test with no `case(…)` names the fixture of each input](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-test-names-the-fixture-of-each-input.md)
- [A test names two values of one type by two fixtures](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-test-names-two-values-of-one-type-by-two-fixtures.md)
- [A test returns nothing, and the first part that sees a breach of a test refuses it](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md)
- [A test that selection refuses prints before any test runs](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-test-that-selection-refuses-prints-before-any-test-runs.md)
- [A test with cases has no default and no duplicate case](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-test-with-cases-has-no-default-and-no-duplicate-case.md)
- [A tuple assert keeps CPython's warning, and selection refuses a test that ends with one](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/a-tuple-assert-keeps-cpythons-warning-and-counts-as-no-assert.md)
- [An id spells a case by the name that binds it](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/an-id-spells-a-case-by-the-name-that-binds-it.md)
- [An interrupt puts back no more than a normal end does](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/an-interrupt-puts-back-no-more-than-a-normal-end-does.md)
- [An interrupt stops the run, and a second one exits at once](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md)
- [An interrupted run prints its count, and dies by the signal](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/an-interrupted-run-prints-its-count-and-dies-by-the-signal.md)
- [bats tests the installed wheel from outside purba](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md)
- [Execution refuses a fixture whose function yields](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/execution-refuses-a-fixture-whose-function-yields.md)
- [Execution refuses an async fixture until purba runs an async test](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/execution-refuses-an-async-fixture-until-purba-runs-an-async-test.md)
- [Fixtures undoes only a stock, even after a first interrupt](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/fixtures-undoes-only-a-stock-even-after-a-first-interrupt.md)
- [Fixtures undoes stocks in reverse order, and a stock's method that raises is a project error](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md)
- [Of the exceptions CPython ignores, only a thread's is a project error](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error.md)
- [Parsing hands on no tree that ruff recovered](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/parsing-hands-on-no-tree-that-ruff-recovered.md)
- [purba checks a stock's undo, gives each case a temporary directory of its own, and watches the tree](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md)
- [purba ends each child that the process of a case leaves alive](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/purba-ends-each-child-that-the-process-of-a-case-leaves-alive.md)
- [purba picks a test by its name, and the tests of a run by one query](https://github.com/kalonji-tools/purba/blob/46daa5af5cd38928f9d4be11e3efa90113458997/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md)

</details>

## A behaviour that no test checks

**A stock's undo that raises: no case reaches it.** The first fact of the spec names this line at [`fixtures` L1298](https://github.com/kalonji-tools/purba/blob/46daa5af/crates/fixtures/src/lib.rs#L1298). `Undone::call` builds the line, and fixtures calls it only for `discard`, `restore` and the fingerprint after `restore` ([L1222](https://github.com/kalonji-tools/purba/blob/46daa5af/crates/fixtures/src/lib.rs#L1222), [L1226](https://github.com/kalonji-tools/purba/blob/46daa5af/crates/fixtures/src/lib.rs#L1226), [L1231](https://github.com/kalonji-tools/purba/blob/46daa5af/crates/fixtures/src/lib.rs#L1231)). No module of this change has a method of those three that raises (probe A). The build case raises in `sample`. That call goes through `raised` ([L1170-L1172](https://github.com/kalonji-tools/purba/blob/46daa5af/crates/fixtures/src/lib.rs#L1170-L1172)) and returns at [L1183](https://github.com/kalonji-tools/purba/blob/46daa5af/crates/fixtures/src/lib.rs#L1183), before fixtures keeps the stock at [L1191](https://github.com/kalonji-tools/purba/blob/46daa5af/crates/fixtures/src/lib.rs#L1191). So nothing undoes it.
- Mutant: keep `err.to_string()` at L1298. All seven cases pass.
- This line has two shapes that no other case shows:
  - Words follow the exception: `" after restore"` ([L1230-L1231](https://github.com/kalonji-tools/purba/blob/46daa5af/crates/fixtures/src/lib.rs#L1230-L1231)).
  - The line prints nested under the case's own line, with its frame 8 spaces in ([record L71-L78](https://github.com/kalonji-tools/purba/blob/46daa5af/docs/decisions/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md?plain=1#L71-L78)).

  No case pins where the suggestion goes relative to `after restore`, or how far in the notes go.

**A `with` whose cleanup raised.** The first fact names "entry or undo". [`test_with.py` L5-L13](https://github.com/kalonji-tools/purba/blob/46daa5af/tests/exception_words/test_with.py#L5-L13) raises only in `__enter__`, and its `__exit__` returns `False`. The cleanup goes through the same `With::keep` as the entry ([`load.rs` L849-L850](https://github.com/kalonji-tools/purba/blob/46daa5af/crates/assertion/src/load.rs#L849-L850), [L877](https://github.com/kalonji-tools/purba/blob/46daa5af/crates/assertion/src/load.rs#L877)). So its risk is lower than the undo of a stock. That is a judgement.

**No note at a refused input, or at a method that `inspect` cannot read.** Under the [narrowing comment](https://github.com/kalonji-tools/purba/issues/1572#issuecomment-7768214368), only the five lines of the first fact print notes. The exceptions of [`test_annotation.py` L8](https://github.com/kalonji-tools/purba/blob/46daa5af/tests/exception_words/test_annotation.py#L8) and [`test_stock_class.py` L5-L6](https://github.com/kalonji-tools/purba/blob/46daa5af/tests/exception_words/test_stock_class.py#L5-L6) carry no note.
- Mutant: print the notes at [`fixtures` L53](https://github.com/kalonji-tools/purba/blob/46daa5af/crates/fixtures/src/lib.rs#L53) or [`kit` L383](https://github.com/kalonji-tools/purba/blob/46daa5af/crates/kit/src/lib.rs#L383). Both cases pass.
- The plan's own path is this mutant: step 2 makes `told` give the notes, and step 3 prints `told` at L53.
- The thread case shows the check that is missing here. It adds a note, checks that stderr holds it, and checks that stdout does not ([`exception_words.bats` L81-L91](https://github.com/kalonji-tools/purba/blob/46daa5af/tests/exception_words.bats#L81-L91)).

**Edge cases (each one is a judgement):**
- **Empty note, and a note that ends in a newline.** Python's traceback splits a note on `\n`. `add_note("")` prints one empty line, and `add_note("a\n")` prints `a` and then an empty line (probe B). Rust's `str::lines()` gives no line for the first note and one line for the second. The only note with two lines ([`test_build.py` L23](https://github.com/kalonji-tools/purba/blob/46daa5af/tests/exception_words/test_build.py#L23)) has no empty part. Mutant: split the notes with `lines()`. It passes.
- **A `SyntaxError` with a note.** Plan step 2 gives a `SyntaxError` no suggestion. [`skeleton.bats` L609](https://github.com/kalonji-tools/purba/blob/46daa5af/tests/skeleton.bats#L609) pins its words at a load, but no `SyntaxError` in any case carries a note. Mutant: return `{err}` early for a `SyntaxError`. It drops the notes and passes.

These rules of the spec already have cases, so they are not findings:
- **The type name stays without its module.** [`interrupt.bats` L143-L151](https://github.com/kalonji-tools/purba/blob/46daa5af/tests/interrupt.bats#L143-L151) expects `Slow: slow` for a class of the test module. Python's traceback prints `test_str.Slow: slow` (probe B).
- **An exception with no message keeps `main`'s words.** These lines expect `KeyboardInterrupt:`: [`use.bats` L72](https://github.com/kalonji-tools/purba/blob/46daa5af/tests/use.bats#L72) (a build), [`interrupt.bats` L514](https://github.com/kalonji-tools/purba/blob/46daa5af/tests/interrupt.bats#L514) (a test that raised) and [`stock.bats` L469](https://github.com/kalonji-tools/purba/blob/46daa5af/tests/stock.bats#L469) (an undo). Python prints `KeyboardInterrupt` with no colon (probe B).

## A repeat

None.

## A wrong layer

None. No record holds a layer rule for these lines.

Judgement: the bats layer fits the seven cases. The places sit in four crates, and per plan step 4 the notes cross the frame from the test's process. Only the wheel reaches all of them. The edge cases above test `told` alone. They would fit `crates/kit/tests`, which already runs Python ([`skipped.rs` L21-L23](https://github.com/kalonji-tools/purba/blob/46daa5af/crates/kit/tests/skipped.rs#L21-L23)).

## A wrong reason

**Case 7 stays red on Python 3.12 after the planned code lands.** Its row says the case fails because `Broken::Unread` prints no suggestion.
- On 3.12.15, `traceback.TracebackException.from_exception` raises for this case's exception (probe C).
- The cause: for a `NameError`, 3.12 calls `hasattr(self, wrong_name)` with no `try`. Then [`Odd.__getattr__`](https://github.com/kalonji-tools/purba/blob/46daa5af/tests/exception_words/test_stock_class.py#L5-L6) raises `NameError` again. 3.13.13 wraps that call in `try` (probe C).
- Plan step 2 then keeps `{err}`. So on 3.12 the line has no suggestion, and the case fails on the right code.
- The `wheel` job runs `bats tests` on 3.12, on Linux and on macOS ([`ci.yml` L310](https://github.com/kalonji-tools/purba/blob/46daa5af/.github/workflows/ci.yml#L310), [L314](https://github.com/kalonji-tools/purba/blob/46daa5af/.github/workflows/ci.yml#L314), [L406](https://github.com/kalonji-tools/purba/blob/46daa5af/.github/workflows/ci.yml#L406)).
- What the code prints after the change is unmeasured, because that code does not exist yet.

Three shapes remove the defect. The first two give the suggestion on 3.12 and on 3.14 (probe D).
- **Rename the first parameter:** `def __getattr__(this, name): return names`. Then 3.12 does no check on `self`.
- **Raise for every other name:** `if name != "_is_coroutine_marker": raise AttributeError(name)`. This depends on a private name of `inspect`.
- **Expect `{err}` on 3.12:** the 3.12 line drops `. Did you mean: 'name'?`. The case then checks the fallback of step 2, which no case checks now.

**The first row links L1298, and its case does not reach that line.** The row gives "the words of a stock's method" at L1298 as a reason that the build case fails. The case fails only at `raised` ([L346-L348](https://github.com/kalonji-tools/purba/blob/46daa5af/crates/fixtures/src/lib.rs#L346-L348)). See the first finding under "A behaviour that no test checks".

## Practices

- **P1:** none. Each case checks the exit code with `run -N`, the whole stdout with `diff -u`, and stderr ([`exception_words.bats` L21-L38](https://github.com/kalonji-tools/purba/blob/46daa5af/tests/exception_words.bats#L21-L38), and the same for each later case).
- **P2:** none. The annotation case picks its lines by the version of the Python beside `purba` ([L101-L108](https://github.com/kalonji-tools/purba/blob/46daa5af/tests/exception_words.bats#L101-L108)). The same code on the same Python gives the same lines.
- **P3:** none. `setup` copies the modules into each case's own `BATS_TEST_TMPDIR` ([L16-L19](https://github.com/kalonji-tools/purba/blob/46daa5af/tests/exception_words.bats#L16-L19)).
- **P14:** none. No case skips. On a Python before 3.14, the annotation case changes its expected lines and does not skip.

<details><summary>Probes. They run Python's <code>traceback</code>, not purba, on the modules at <code>46daa5af</code>. The Pythons are uv's CPython 3.12.15, 3.13.13, 3.14.4 and 3.14.10 free-threaded.</summary>

**A. Which undo methods fixtures calls, and the undo methods of the modules**

```console
$ git grep -n 'undone.call(' 46daa5af -- crates/fixtures/src/lib.rs
46daa5af:crates/fixtures/src/lib.rs:1222:                let _ = undone.call(stock, "discard", (value,), "", root, undoing);
46daa5af:crates/fixtures/src/lib.rs:1226:            let _ = undone.call(stock, "restore", restore, "", root, undoing);
46daa5af:crates/fixtures/src/lib.rs:1231:            let taken = undone.call(stock, "fingerprint", (value,), after, root, undoing);
$ git grep -n -A1 'def discard\|def restore\|def fingerprint\|def __exit__' 46daa5af -- tests/exception_words/
46daa5af:tests/exception_words/test_build.py:26:    def discard(self, value: int, /) -> None:
46daa5af:tests/exception_words/test_build.py-27-        pass
--
46daa5af:tests/exception_words/test_build.py:29:    def fingerprint(self, value: int, /) -> object:
46daa5af:tests/exception_words/test_build.py-30-        return value
--
46daa5af:tests/exception_words/test_stock_class.py:12:    def discard(self, value: int, /) -> None:
46daa5af:tests/exception_words/test_stock_class.py-13-        pass
--
46daa5af:tests/exception_words/test_stock_class.py:15:    def fingerprint(self, value: int, /) -> object:
46daa5af:tests/exception_words/test_stock_class.py-16-        return value
--
46daa5af:tests/exception_words/test_with.py:12:    def __exit__(self, *raised: object) -> bool:
46daa5af:tests/exception_words/test_with.py-13-        return False
```

**B. Python's words for empty and trailing-newline notes, a class of a test module, and an empty message (3.12.15)**

```console
$ python3.12 -I -c 'import traceback; e = ValueError("x"); e.add_note(""); e.add_note("a\n"); print(repr("".join(traceback.format_exception_only(e))))'
'ValueError: x\n\na\n\n'
$ printf 'class Slow(Exception):\n    def __str__(self):\n        return "slow"\n' > slow/test_str.py
$ python3.12 -B -I -c 'import sys, traceback; sys.path.insert(0, "slow"); import test_str; print(repr("".join(traceback.format_exception_only(test_str.Slow()))))'
'test_str.Slow: slow\n'
$ python3.12 -I -c 'import traceback; print(repr("".join(traceback.format_exception_only(KeyboardInterrupt()))))'
'KeyboardInterrupt\n'
```

**C. Each case's exception, through `TracebackException.from_exception`**

```python
# probe.py
import importlib, inspect, sys, threading, traceback, types, typing

T = typing.TypeVar("T")
stub = types.ModuleType("purba")  # stands in for the 3 names the modules import
stub.Samples = types.new_class("Samples", (typing.Generic[T],))
stub.Fingerprints = types.new_class("Fingerprints", (typing.Generic[T],))
stub.use = lambda *args, **kwargs: None
sys.modules["purba"] = stub
sys.path.insert(0, sys.argv[1])


def show(label, exc):
    try:
        text = "".join(traceback.TracebackException.from_exception(exc).format_exception_only())
    except Exception as again:
        where = traceback.extract_tb(again.__traceback__)[-2]
        print(f"{label}: from_exception raised {again!r} at {where.name}: {where.line}")
    else:
        print(f"{label}: {text!r}")


def attempt(label, call):
    try:
        call()
    except Exception as exc:
        show(label, exc)


def module(name):
    return importlib.import_module(name)


print(sys.version.split()[0], sys._is_gil_enabled() if hasattr(sys, "_is_gil_enabled") else True)
attempt("1 size", lambda: module("test_build").size())
attempt("1 Rack.sample", lambda: module("test_build").Rack().sample())
attempt("2 load", lambda: module("test_load"))
attempt("3 test_count", lambda: module("test_act").test_count())
attempt("3 test_stack", lambda: module("test_act").test_stack())
attempt("4 with entry", lambda: module("test_with").Door().__enter__())
caught = []
threading.excepthook = lambda args: caught.append(args.exc_value)
module("test_thread").test_thread()
show("5 thread", caught[0])
attempt("6 annotation", lambda: inspect.signature(module("test_annotation").size))
attempt("7 inspect", lambda: inspect.iscoroutinefunction(module("test_stock_class").Rack.sample))
```

```console
$ git archive 46daa5af tests/exception_words | tar -x -C modules
$ for py in python3.12 python3.13 python3.14 python3.14t; do $py -B -I probe.py modules/tests/exception_words; done
3.12.15 True
1 size: "AttributeError: 'Shelf' object has no attribute 'counts'. Did you mean: 'count'?\na shelf keeps its count\n"
1 Rack.sample: "AttributeError: 'Shelf' object has no attribute 'counts'. Did you mean: 'count'?\na rack holds one shelf\na shelf holds ten books\nand no more\n"
2 load: "NameError: name 'counts' is not defined. Did you mean: 'count'?\nthe module keeps a count\n"
3 test_count: "NameError: name 'counts' is not defined. Did you mean: 'count'?\n"
3 test_stack: 'ValueError: no shelf\na shelf holds ten books\n'
4 with entry: "AttributeError: 'Door' object has no attribute 'counts'. Did you mean: 'count'?\na door keeps a count\n"
5 thread: "NameError: name 'counts' is not defined. Did you mean: 'count'?\na thread keeps its own count\n"
6 annotation: "NameError: name 'Counts' is not defined. Did you mean: 'Count'?\n"
7 inspect: from_exception raised NameError("name 'names' is not defined") at _compute_suggestion_error: if hasattr(self, wrong_name):
3.13.13 True
1 size: "AttributeError: 'Shelf' object has no attribute 'counts'. Did you mean: 'count'?\na shelf keeps its count\n"
1 Rack.sample: "AttributeError: 'Shelf' object has no attribute 'counts'. Did you mean: 'count'?\na rack holds one shelf\na shelf holds ten books\nand no more\n"
2 load: "NameError: name 'counts' is not defined. Did you mean: 'count'?\nthe module keeps a count\n"
3 test_count: "NameError: name 'counts' is not defined. Did you mean: 'count'?\n"
3 test_stack: 'ValueError: no shelf\na shelf holds ten books\n'
4 with entry: "AttributeError: 'Door' object has no attribute 'counts'. Did you mean: 'count'?\na door keeps a count\n"
5 thread: "NameError: name 'counts' is not defined. Did you mean: 'count'?\na thread keeps its own count\n"
6 annotation: "NameError: name 'Counts' is not defined. Did you mean: 'Count'?\n"
7 inspect: "NameError: name 'names' is not defined. Did you mean: 'name'?\n"
3.14.4 True
1 size: "AttributeError: 'Shelf' object has no attribute 'counts'. Did you mean: 'count'?\na shelf keeps its count\n"
1 Rack.sample: "AttributeError: 'Shelf' object has no attribute 'counts'. Did you mean: 'count'?\na rack holds one shelf\na shelf holds ten books\nand no more\n"
2 load: "NameError: name 'counts' is not defined. Did you mean: 'count'?\nthe module keeps a count\n"
3 test_count: "NameError: name 'counts' is not defined. Did you mean: 'count'?\n"
3 test_stack: 'ValueError: no shelf\na shelf holds ten books\n'
4 with entry: "AttributeError: 'Door' object has no attribute 'counts'. Did you mean: 'count'?\na door keeps a count\n"
5 thread: "NameError: name 'counts' is not defined. Did you mean: 'count'?\na thread keeps its own count\n"
6 annotation: "NameError: name 'Counts' is not defined. Did you mean: 'Count'?\n"
7 inspect: "NameError: name 'names' is not defined. Did you mean: 'name'?\n"
3.14.10 False
1 size: "AttributeError: 'Shelf' object has no attribute 'counts'. Did you mean: 'count'?\na shelf keeps its count\n"
1 Rack.sample: "AttributeError: 'Shelf' object has no attribute 'counts'. Did you mean: 'count'?\na rack holds one shelf\na shelf holds ten books\nand no more\n"
2 load: "NameError: name 'counts' is not defined. Did you mean: 'count'?\nthe module keeps a count\n"
3 test_count: "NameError: name 'counts' is not defined. Did you mean: 'count'?\n"
3 test_stack: 'ValueError: no shelf\na shelf holds ten books\n'
4 with entry: "AttributeError: 'Door' object has no attribute 'counts'. Did you mean: 'count'?\na door keeps a count\n"
5 thread: "NameError: name 'counts' is not defined. Did you mean: 'count'?\na thread keeps its own count\n"
6 annotation: "NameError: name 'Counts' is not defined. Did you mean: 'Count'?\n"
7 inspect: "NameError: name 'names' is not defined. Did you mean: 'name'?\n"
$ grep -n -A3 "if 'self' in frame.f_locals:" python3.12/traceback.py python3.13/traceback.py
python3.13/traceback.py:1540:        if 'self' in frame.f_locals:
python3.13/traceback.py-1541-            self = frame.f_locals['self']
python3.13/traceback.py-1542-            try:
python3.13/traceback.py-1543-                has_wrong_name = hasattr(self, wrong_name)
python3.12/traceback.py:1098:        if 'self' in frame.f_locals:
python3.12/traceback.py-1099-            self = frame.f_locals['self']
python3.12/traceback.py-1100-            if hasattr(self, wrong_name):
python3.12/traceback.py-1101-                return f"self.{wrong_name}"
```

On all four Pythons, every expected suggestion and note of cases 1 to 6 matches these lines. Case 7 differs only on 3.12.

**D. Two shapes of `Odd`**

```python
# routes.py
import inspect, sys, traceback

class Renamed:
    def __getattr__(this, name):
        return names

class Marker:
    def __getattr__(self, name):
        if name == "_is_coroutine_marker":
            return names
        raise AttributeError(name)

print(sys.version)
for odd in (Renamed(), Marker()):
    try:
        inspect.iscoroutinefunction(odd)
    except NameError as exc:
        lines = traceback.TracebackException.from_exception(exc).format_exception_only()
        print(type(odd).__name__, repr("".join(lines)))
```

```console
$ python3.12 -B -I routes.py; python3.14 -B -I routes.py
3.12.15 (main, Oct 14 2026, 01:05:27) [Clang 23.1.3 ]
Renamed "NameError: name 'names' is not defined. Did you mean: 'name'?\n"
Marker "NameError: name 'names' is not defined. Did you mean: 'name'?\n"
3.14.4 (main, Apr 14 2026, 14:26:14) [Clang 22.1.3 ]
Renamed "NameError: name 'names' is not defined. Did you mean: 'name'?\n"
Marker "NameError: name 'names' is not defined. Did you mean: 'name'?\n"
```

</details>

Assisted-by: Claude:claude-opus-5-5
