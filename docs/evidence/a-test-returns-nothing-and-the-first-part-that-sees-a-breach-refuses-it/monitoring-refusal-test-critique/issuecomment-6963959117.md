## Test critique

**Head read:** [`9886b4cd`](https://github.com/kalonji-tools/purba/commit/9886b4cd5a73068d51e6c2ccd867fbc4144cd507), one commit on `main` at `8d3e66d1`. It adds two `@test`s at the end of `tests/rules.bats`.

The tests check the three items of the spec, and each red run fails for the reason that the test list gives. Two clauses of the spec have no check that can fail: "the module does not run" under held ids, and "puts the events back". Two boundary cases of the tool ids have no test and no line in the spec. The run of the red head never reached `test_held.py` or `test_three.py` on any arm, so their red and their pass stand on a hand run on two versions only.

### Records

As `mise run list:records` prints them on `9886b4cd`:

Base `8d3e66d1`, head `9886b4cd`.

**On every pull request:** [A change is specified before it is built](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-change-is-specified-before-it-is-built.md), [A claim links what decides it](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-claim-links-what-decides-it.md), [A commit message outlives its review](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-commit-outlives-its-review.md), [A form that a tester meets is rated blind before it is decided](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md), [A gate owns the mechanical standard](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-gate-owns-the-mechanical.md), [A location inherits its readers](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-location-inherits-its-readers.md), [A record names every location where it applies](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-record-names-every-location-where-it-applies.md), [A register belongs to one location](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-register-belongs-to-one-location.md), [A test critique reads a change's tests before its code is pushed](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md), [An artifact holds the minimum that conveys its point](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/an-artifact-holds-the-minimum-that-conveys-its-point.md), [An artifact is rewritten until its direction is agreed](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/an-artifact-is-rewritten-until-its-direction-is-agreed.md), [An implementation follows test-driven development](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/an-implementation-follows-test-driven-development.md), [An outside contribution is applied, not merged](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/an-outside-contribution-is-applied-not-merged.md), [An unpublished comment carries what no other location carries](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/an-unpublished-comment-carries-what-no-other-location-carries.md), [Liability is recorded from the act that makes it true](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/liability-is-recorded-from-the-act-that-makes-it-true.md), [One pull request answers one issue](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/one-pull-request-answers-one-issue.md), [purba meets the next trait solver before it stabilizes](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/purba-meets-the-next-trait-solver-before-it-stabilizes.md), [purba supports a Python that has two years left](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/purba-supports-a-python-with-two-years-left.md), [The agent that marks a pull request ready watches it](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/the-agent-that-marks-a-pull-request-ready-watches-it.md), [The glossary stays open, and a gate rewrites each word it avoids](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/the-glossary-stays-open-and-a-gate-rewrites-each-word-it-avoids.md)

**Named by this change:**
- [A blocked test has no outcome](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-blocked-test-has-no-outcome.md)
- [A case of each kind checks that no failure prints as another kind](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md)
- [A case of each strict check shows its refusal and its departure](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-case-of-each-strict-check-shows-its-refusal-and-its-departure.md)
- [A failed line quotes each expectation that did not hold, or else the last assert that did not hold, without its comments](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-failed-line-quotes-the-last-assert-that-did-not-hold-without-its-comments.md)
- [A KeyboardInterrupt that no signal caused is the test's own raise](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-keyboardinterrupt-that-no-signal-caused-is-the-tests-own-raise.md)
- [A line names its kind in the glossary's words](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-line-names-its-kind-in-the-glossarys-words.md)
- [A process that a test forks has the signal handlers it has without purba](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-process-that-a-test-forks-has-the-signal-handlers-it-has-without-purba.md)
- [A suppression is an outcome and not a switch](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md)
- [A test carries only purba's own decorators](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-test-carries-only-purbas-own-decorators.md)
- [A test causes an internal error through a switch that only a test build carries](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries.md)
- [A test names the fixture of each input](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-test-names-the-fixture-of-each-input.md)
- [A test names two values of one type by two fixtures](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-test-names-two-values-of-one-type-by-two-fixtures.md)
- [A test returns nothing, and the first part that sees a breach of a test refuses it](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md)
- [A test that expects a raise names more than its type, so selection refuses an except that only passes](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-test-that-expects-a-raise-names-more-than-its-type.md)
- [A test that selection refuses prints before any test runs](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-test-that-selection-refuses-prints-before-any-test-runs.md)
- [A tuple assert keeps CPython's warning, and selection refuses a test that ends with one](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-tuple-assert-keeps-cpythons-warning-and-counts-as-no-assert.md)
- [An interrupt puts back no more than a normal end does](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/an-interrupt-puts-back-no-more-than-a-normal-end-does.md)
- [An interrupt stops the run, and a second one exits at once](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md)
- [An interrupted run prints its count, and dies by the signal](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/an-interrupted-run-prints-its-count-and-dies-by-the-signal.md)
- [bats tests the installed wheel from outside purba](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md)
- [Of the exceptions CPython ignores, only a thread's is a project error](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error.md)
- [Parsing hands on no tree that ruff recovered](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/parsing-hands-on-no-tree-that-ruff-recovered.md)

<details><summary>May hold a stale sentence</summary>

**May hold a stale sentence:** ([A decision record is rewritten, not amended](https://github.com/kalonji-tools/purba/blob/9886b4cd5a73068d51e6c2ccd867fbc4144cd507/docs/decisions/a-record-is-rewritten-not-amended.md))
- `docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md:13` names `tests/`
- `docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md:35` names `tests/`
- `docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md:36` names `tests/`
- `docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md:39` names `tests/`
- `docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md:44` names `tests/`
- `docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md:45` names `tests/`
- `docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md:46` names `tests/`
- `docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md:47` names `tests/`
- `docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md:48` names `tests/`
- `docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md:52` names `tests/`
- `docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md:54` names `tests/`
- `docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md:63` names `tests/`
- `docs/decisions/a-case-of-each-strict-check-shows-its-refusal-and-its-departure.md:13` names `tests/`
- `docs/decisions/a-case-of-each-strict-check-shows-its-refusal-and-its-departure.md:27` names `tests/`
- `docs/decisions/a-case-of-each-strict-check-shows-its-refusal-and-its-departure.md:34` names `tests/`
- `docs/decisions/a-case-of-each-strict-check-shows-its-refusal-and-its-departure.md:37` names `tests/`
- `docs/decisions/a-case-of-each-strict-check-shows-its-refusal-and-its-departure.md:49` names `tests/`
- `docs/decisions/a-case-of-each-strict-check-shows-its-refusal-and-its-departure.md:55` names `tests/`
- `docs/decisions/a-command-test-checks-only-commands-rules.md:41` names `tests/`
- `docs/decisions/a-failed-expectation-shows-its-expected-value-and-its-reading.md:98` names `tests/`
- `docs/decisions/a-gate-refuses-each-invariant-a-tool-can-see.md:73` names `tests/`
- `docs/decisions/a-panic-inside-a-test-gives-that-test-an-internal-error.md:83` names `tests/`
- `docs/decisions/a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md:105` names `tests/`
- `docs/decisions/a-stand-in-enters-a-test-as-an-argument.md:70` names `tests/`
- `docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md:83` names `tests/`
- `docs/decisions/a-test-carries-only-purbas-own-decorators.md:70` names `tests/`
- `docs/decisions/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries.md:42` names `tests/`
- `docs/decisions/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries.md:43` names `tests/`
- `docs/decisions/a-test-module-imports-no-other-test-framework.md:63` names `tests/`
- `docs/decisions/a-test-module-keeps-its-asserts-under-o.md:47` names `tests/`
- `docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md:148` names `rules.bats`
- `docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md:148` names `tests/`
- `docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md:149` names `tests/`
- `docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md:151` names `tests/`
- `docs/decisions/a-test-that-expects-a-raise-names-more-than-its-type.md:70` names `tests/`
- `docs/decisions/a-test-that-expects-a-raise-names-more-than-its-type.md:73` names `rules.bats`
- `docs/decisions/a-test-that-expects-a-raise-names-more-than-its-type.md:73` names `tests/`
- `docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md:66` names `tests/`
- `docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md:67` names `tests/`
- `docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md:71` names `tests/`
- `docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md:94` names `tests/`
- `docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md:105` names `tests/`
- `docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md:33` names `tests/`
- `docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md:34` names `tests/`
- `docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md:35` names `tests/`
- `docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md:37` names `tests/`
- `docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md:46` names `tests/`
- `docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md:60` names `tests/`
- `docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md:61` names `tests/`
- `docs/decisions/ci-runs-a-lane-of-the-lint-only-when-a-path-it-reads-changes.md:76` names `tests/`
- `docs/decisions/command-hands-reporting-each-line-from-before-dispatch-takes-the-module.md:12` names `tests/`
- `docs/decisions/command-hands-reporting-each-line-from-before-dispatch-takes-the-module.md:41` names `tests/`
- `docs/decisions/command-hands-reporting-each-line-from-before-dispatch-takes-the-module.md:42` names `tests/`
- `docs/decisions/the-report-names-only-the-free-threaded-flag.md:50` names `tests/`
- `docs/decisions/the-report-names-only-the-free-threaded-flag.md:51` names `tests/`
- `docs/decisions/the-report-names-only-the-free-threaded-flag.md:52` names `tests/`
- `docs/decisions/the-report-names-only-the-free-threaded-flag.md:53` names `tests/`

</details>

The Confirmation lines that bear on these tests:

- [a test returns nothing … L148](https://github.com/kalonji-tools/purba/blob/9886b4cd/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L148): `tests/rules.bats` checks each rule that execution sees. The new tests sit there.
- [a case of each strict check … L30](https://github.com/kalonji-tools/purba/blob/9886b4cd/docs/decisions/a-case-of-each-strict-check-shows-its-refusal-and-its-departure.md?plain=1#L30): one test for each check in `tests/strictness.bats`. The change adds no check name, and `[hook-replaced]` has its case at [`strictness.bats` L398](https://github.com/kalonji-tools/purba/blob/9886b4cd/tests/strictness.bats?plain=1#L398). Nothing is owed there.
- [bats tests the installed wheel … L44](https://github.com/kalonji-tools/purba/blob/9886b4cd/docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md?plain=1#L44): a sentinel file proves that a module was not imported. Finding 1 below uses it.

### What I measured

- **The run of the red head:** [CI run 44197515750](https://github.com/kalonji-tools/purba/actions/runs/44197515750) ended `failure`. On each of the 8 interpreters of the 6 `wheel` jobs, exactly two tests failed: `not ok 98` at `run -4 … purba test_ids.py` and `not ok 99` at `run -4 … purba test_events.py`, each with `expected exit code 4, got 0` and `test_one_way passed`. Example: [wheel ubuntu-latest py3.13](https://github.com/kalonji-tools/purba/actions/runs/44197515750/job/134442791731). The `Commits` run failed on a missing `Signed-off-by` trailer, not on a test.
- **A hand run** of `test_held.py` and `test_three.py`, as the new `@test` writes them, on wheels of `main` at `75df252c` with CPython 3.12.14 and 3.14.4: `test_held.py::test_one_way passed`, exit 0; `test_three.py` gave exactly the screen of [L369-L372](https://github.com/kalonji-tools/purba/blob/9886b4cd/tests/rules.bats?plain=1#L369-L372), exit 4.
- **`bats -f 'tool id|events that execution' tests/rules.bats`** on the same two wheels: the same two failures as CI.
- **Edge probes a to e**, on the same two wheels. The script and its output are at the end. Both versions gave the same output.

### Judgement: a behaviour that no test checks

1. **"The module does not run" under held ids has no check.** The spec says execution "refuses the load, and the module does not run". `test_held.py` has no side effect, so [L355-L363](https://github.com/kalonji-tools/purba/blob/9886b4cd/tests/rules.bats?plain=1#L355-L363) reads the same whether the module ran or not. An implementation that loads the module and then names the holders passes it. Probe c shows that the module runs today: its load writes `loaded.txt`. The fix: the module writes a sentinel as it loads, and the run checks that the file is absent, as [the bats record L44](https://github.com/kalonji-tools/purba/blob/9886b4cd/docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md?plain=1#L44) does for `test_b.py`.
2. **"Puts the events back" has no check, and the bats screen cannot show it.** A fault of the form ends `decide` before any fault of the paths, at [`lib.rs` L782](https://github.com/kalonji-tools/purba/blob/9886b4cd/crates/execution/src/lib.rs?plain=1#L782). So the line of [L388-L390](https://github.com/kalonji-tools/purba/blob/9886b4cd/tests/rules.bats?plain=1#L388-L390) is the same with the events put back or not. The case runs in a process of its own ([record L33](https://github.com/kalonji-tools/purba/blob/9886b4cd/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L33)), so nothing after the case sees the events either. Judgement: a test reads the events after line 11 inside the case, or the spec drops the clause. A Rust test in `crates/execution/tests/run.rs` can read `sys.monitoring.get_local_events` after `worker.run`, because `attach` runs the case in the test's own interpreter ([`lib.rs` L245-L248](https://github.com/kalonji-tools/purba/blob/9886b4cd/crates/execution/src/lib.rs?plain=1#L245-L248)).
3. **Edge case, a boundary (judgement): one id held before the load.** The spec and the tests cover "both held before the load" and "both taken at the load". They do not cover the mixed shapes.
   - Probe a: a `sitecustomize` holds 3, and the module takes 4 as it loads. Today it prints `passed` and exits 0. Under step 3 of the plan, `arm` finds no free id after the load, so the line would read "the module took the tool ids 3 and 4", and the module took only 4. The spec gives no line for this shape.
   - Probe b: a `sitecustomize` holds 3 alone. Today execution watches with 4 and prints `[second-path]`. An implementation that refuses the load when any id is held would refuse it, and pass every new test.
4. **Edge case, a boundary (judgement): a call that leaves the events as they were.** Probe d sets the events of tool 3 on `pick` to their own value. Today it prints `[second-path]`, and the change must keep that. An implementation that refuses every call of `set_local_events` passes [L384-L391](https://github.com/kalonji-tools/purba/blob/9886b4cd/tests/rules.bats?plain=1#L384-L391) and refuses probe d. Hooks have the same boundary tested, at [L134](https://github.com/kalonji-tools/purba/blob/9886b4cd/tests/rules.bats?plain=1#L134): a helper that replaces a hook and puts it back inside one call is free.

None for the rest of the spec:

- "A module that takes the tool id 3 alone still runs, and execution watches with 4": `test_three.py`, [L365-L374](https://github.com/kalonji-tools/purba/blob/9886b4cd/tests/rules.bats?plain=1#L365-L374).
- "No suppression reaches it": the new line pins the name `[hook-replaced]`, and `hook-replaced` is in the never-suppressed tier ([suppression record L45](https://github.com/kalonji-tools/purba/blob/9886b4cd/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L45)). [`strictness.bats` L398](https://github.com/kalonji-tools/purba/blob/9886b4cd/tests/strictness.bats?plain=1#L398) and [`run.rs` L884](https://github.com/kalonji-tools/purba/blob/9886b4cd/crates/execution/tests/run.rs?plain=1#L884) already check that name against a suppression. Judgement: a twin for the events adds no check.
- "Each case of the module is blocked", with many cases: judgement, not owed. A module that did not load blocks each case by one path, which [L149](https://github.com/kalonji-tools/purba/blob/9886b4cd/tests/rules.bats?plain=1#L149) already runs.

### Judgement: a repeat

None. `test_three.py` prints the same `[second-path]` shape as [L95](https://github.com/kalonji-tools/purba/blob/9886b4cd/tests/rules.bats?plain=1#L95) and [L202](https://github.com/kalonji-tools/purba/blob/9886b4cd/tests/rules.bats?plain=1#L202), but its input differs: the module holds the tool id 3.

### Judgement: a wrong layer

None by a record. [The Confirmation at L148](https://github.com/kalonji-tools/purba/blob/9886b4cd/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md?plain=1#L148) names `tests/rules.bats` for each rule that execution sees.

Judgement: bats is the right layer for items 1 and 2. Execution takes its tool once for each process ([`paths.rs` L39](https://github.com/kalonji-tools/purba/blob/9886b4cd/crates/execution/src/paths.rs?plain=1#L39), [L424](https://github.com/kalonji-tools/purba/blob/9886b4cd/crates/execution/src/paths.rs?plain=1#L424)). The Rust tests share one interpreter, so a Rust test that takes 3 and 4 would change every later test of its binary. Only the check of finding 2 fits the Rust layer better.

### Judgement: a wrong reason

1. **The red of `test_held.py` and the pass of `test_three.py` show in no CI log.** bats stops a test at its first failure, so every arm stopped at [L345](https://github.com/kalonji-tools/purba/blob/9886b4cd/tests/rules.bats?plain=1#L345). Their reasons stand on the hand run, on 3.12.14 and 3.14.4 only. On 3.13, 3.14t and macOS they are unmeasured. [The critique record L81](https://github.com/kalonji-tools/purba/blob/9886b4cd/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md?plain=1#L81) asks for the passed run of a characterization test, and `test_three.py` is one. Judgement: put each of the three runs in an `@test` of its own, so that the red run shows each reason on each arm.
2. **`test_held.py` can pass after the change for a wrong reason:** finding 1 above.
3. **`test_events.py` can pass after the change without the put-back** (finding 2), **or with a refusal of every call** (finding 4).

None for `test_ids.py` and `test_events.py` before the change: CI shows each fails because purba prints `passed` and exits 0, as the test list says. None for `test_ids.py` after the change: an implementation that takes the tool before the load makes the module's `use_tool_id` raise, which gives another line.

### Practice P1: the test decides its own verdict

None. Each run checks its exit code with `run -N`, the whole stdout with `diff -u`, and an empty stderr.

### Practice P2: the test gives the same result on the same code

1. **Judgement: the new tests need both ids 3 and 4 free on the runner.** The existing tests of the paths need only one of them. A tool that holds the id 3 on a runner turns the line of [L349](https://github.com/kalonji-tools/purba/blob/9886b4cd/tests/rules.bats?plain=1#L349) into the line of L359. Which tools take 3 or 4 is unmeasured, as the spec says.
2. **The line numbers of `test_three.py` on 3.13, 3.14t and macOS are unmeasured**, for the reason in wrong reason 1.

`PYTHONPATH`: [L355](https://github.com/kalonji-tools/purba/blob/9886b4cd/tests/rules.bats?plain=1#L355) sets it with `env`, so a value from the runner does not reach the run. Probe e shows that the `sitecustomize` reaches the case's process on both local wheels. In CI the run never got there, so CI is unmeasured.

### Practice P3: the test does not depend on another test

None. Each `@test` writes into its own `BATS_TEST_TMPDIR`. The three runs of the first `@test` are three processes, and only the run with `PYTHONPATH` reads `site/`. The hand run of `test_three.py`, with `site/` in its folder, gave the expected screen.

### Practice P14: nobody switches a test off

None. No `skip`.

<details><summary>Probes a to e: the script</summary>

```bash
#!/usr/bin/env bash
# critprobe.sh <purba> <empty dir>: edge cases of #1084 that no new @test runs.
cd "$2" || exit 1
pick=('' '' 'def pick(x):' '    if x > 0:' '        return "pos"' '    return "neg"'
  '' '' 'def test_one_way():' '    got = pick(1)' '    assert got == "pos"')
mkdir -p site3 site34
printf '%s\n' 'import sys' 'sys.monitoring.use_tool_id(3, "coverage")' >site3/sitecustomize.py
printf '%s\n' 'import sys' 'sys.monitoring.use_tool_id(3, "coverage")' \
  'sys.monitoring.use_tool_id(4, "profiler")' >site34/sitecustomize.py
# a: the sitecustomize holds 3, the module takes 4 as it loads
printf '%s\n' 'import sys' '' 'sys.monitoring.use_tool_id(4, "other")' "${pick[@]}" >test_mixed.py
# b: the sitecustomize holds 3 alone
printf '%s\n' "${pick[@]}" >test_site3.py
# c: under both ids held, does the module run? It writes a sentinel as it loads.
printf '%s\n' 'open("loaded.txt", "w").close()' "${pick[@]}" >test_sentinel.py
# d: a test that sets the same events again
printf '%s\n' 'import sys' '' '' 'def pick(x):' '    if x > 0:' '        return "pos"' \
  '    return "neg"' '' '' 'def test_one_way():' \
  '    sys.monitoring.set_local_events(3, pick.__code__, sys.monitoring.get_local_events(3, pick.__code__))' \
  '    got = pick(1)' '    assert got == "pos"' >test_same.py
# e: the sitecustomize ran inside the case's process
printf '%s\n' 'import sys' '' '' 'def test_tools():' \
  '    got = (sys.monitoring.get_tool(3), sys.monitoring.get_tool(4))' \
  '    assert got == ("x", "y")' >test_tools.py

echo "### a: site holds 3, module takes 4"; PYTHONPATH="$PWD/site3" "$1" test_mixed.py; echo "exit $?"
echo "### b: site holds 3 alone"; PYTHONPATH="$PWD/site3" "$1" test_site3.py; echo "exit $?"
echo "### c: site holds 3 and 4, module writes a sentinel"; PYTHONPATH="$PWD/site34" "$1" test_sentinel.py; echo "exit $?"
[[ -e loaded.txt ]] && echo "loaded.txt exists" || echo "loaded.txt absent"
echo "### d: same events set again"; "$1" test_same.py; echo "exit $?"
echo "### e: tools seen by the case under site34"; PYTHONPATH="$PWD/site34" "$1" test_tools.py; echo "exit $?"
```

Command: `bash critprobe.sh <venv>/bin/purba <empty dir>`, once with a wheel of `main` at `75df252c` on CPython 3.12.14, and once on 3.14.4.

</details>

<details><summary>Probes a to e: the output, the same on 3.12.14 and 3.14.4</summary>

```text
### a: site holds 3, module takes 4
test_mixed.py::test_one_way passed
1 case: 1 passed
exit 0
### b: site holds 3 alone
test_site3.py::test_one_way project error: [second-path] line 10 reaches line 4 of pick, which went one way only, and the lines before the first expectation take one path; [second-path] line 10 reaches line 6 of pick, which did not run, and the lines before the first expectation take one path
1 case: 1 blocked; 1 project error
exit 4
### c: site holds 3 and 4, module writes a sentinel
test_sentinel.py::test_one_way passed
1 case: 1 passed
exit 0
loaded.txt exists
### d: same events set again
test_same.py::test_one_way project error: [second-path] line 12 reaches line 5 of pick, which went one way only, and the lines before the first expectation take one path; [second-path] line 12 reaches line 7 of pick, which did not run, and the lines before the first expectation take one path
1 case: 1 blocked; 1 project error
exit 4
### e: tools seen by the case under site34
test_tools.py::test_tools failed
    assert got == ("x", "y")
      expected  ('x', 'y')
      reading   ('coverage', 'profiler')
1 case: 1 failed
exit 1
```

</details>

Assisted-by: Claude:claude-opus-5-5
