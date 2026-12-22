## Test critique

**Head read:** `6cbb66a3`, the push of the tests alone. It changes `tests/fork.bats` and `tests/fork/refuse-fork.c`.

**Run read:** [run 45230031907](https://github.com/kalonji-tools/purba/actions/runs/45230031907) on `6cbb66a3`. Each of the six cases of `tests/fork.bats` is `ok` in each run of bats in each `wheel` job. No job has a `not ok` line.

| `wheel` job | result | `fork.bats` |
|---|---|---|
| ubuntu py3.12 | pass | 6 of 6 ok (213 of 213 in the run) |
| ubuntu py3.13 | pass | 6 of 6 ok |
| ubuntu py3.14 | pass | 6 of 6 ok |
| ubuntu py3.14t | pass | 6 of 6 ok |
| macos py3.13+3.14 | pass | 6 of 6 ok in each of the two runs |
| macos py3.12+3.14t | pass | 6 of 6 ok in each of the two runs |

The case numbers are `ok 18` to `ok 23`. This command gave the lines for each job:

```
gh api --allow-escape-sequences repos/kalonji-tools/purba/actions/jobs/<id>/logs \
  | grep -aE 'ok [0-9]+ (a refused|a raise decides|the library refuses)|not ok'
```

I also built the wheel of `6cbb66a3` on Linux (CPython 3.12) and ran `tests/fork.bats` on it: `ok 1` to `ok 6`. The probes below ran on that wheel, from copies of the cases in my scratchpad. I changed no tracked file.

### Records

`mise run list:records` on `6cbb66a3` prints:

**On every pull request:** [A change is specified before it is built](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-change-is-specified-before-it-is-built.md), [A claim links what decides it](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-claim-links-what-decides-it.md), [A commit message outlives its review](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-commit-outlives-its-review.md), [A form that a tester meets is rated blind before it is decided](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md), [A gate owns the mechanical standard](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-gate-owns-the-mechanical.md), [A location inherits its readers](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-location-inherits-its-readers.md), [A record names every location where it applies](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-record-names-every-location-where-it-applies.md), [A register belongs to one location](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-register-belongs-to-one-location.md), [A test critique reads a change's tests before its code is pushed](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md), [An artifact holds the minimum that conveys its point](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/an-artifact-holds-the-minimum-that-conveys-its-point.md), [An artifact is rewritten until its direction is agreed](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/an-artifact-is-rewritten-until-its-direction-is-agreed.md), [An implementation follows test-driven development](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/an-implementation-follows-test-driven-development.md), [An outside contribution is applied, not merged](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/an-outside-contribution-is-applied-not-merged.md), [An unpublished comment carries what no other location carries](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/an-unpublished-comment-carries-what-no-other-location-carries.md), [Liability is recorded from the act that makes it true](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/liability-is-recorded-from-the-act-that-makes-it-true.md), [One pull request answers one issue](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/one-pull-request-answers-one-issue.md), [purba meets the next trait solver before it stabilizes](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/purba-meets-the-next-trait-solver-before-it-stabilizes.md), [purba supports a Python that has two years left](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/purba-supports-a-python-with-two-years-left.md), [The agent that marks a pull request ready watches it](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/the-agent-that-marks-a-pull-request-ready-watches-it.md), [The glossary stays open, and a gate rewrites each word it avoids](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/the-glossary-stays-open-and-a-gate-rewrites-each-word-it-avoids.md)

**Named by this change:**
- [A blocked test has no outcome](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-blocked-test-has-no-outcome.md)
- [A case of each kind checks that no failure prints as another kind](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md)
- [A case of each strict check shows its refusal and its departure](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-case-of-each-strict-check-shows-its-refusal-and-its-departure.md)
- [A KeyboardInterrupt that no signal caused is the test's own raise](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-keyboardinterrupt-that-no-signal-caused-is-the-tests-own-raise.md)
- [A line names its kind in the glossary's words](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-line-names-its-kind-in-the-glossarys-words.md)
- [A process that a test forks has the signal handlers it has without purba](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-process-that-a-test-forks-has-the-signal-handlers-it-has-without-purba.md)
- [A suppression is an outcome and not a switch](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md)
- [A test carries only purba's own decorators](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-test-carries-only-purbas-own-decorators.md)
- [A test causes an internal error through a switch that only a test build carries](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries.md)
- [A test names the fixture of each input](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-test-names-the-fixture-of-each-input.md)
- [A test names two values of one type by two fixtures](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-test-names-two-values-of-one-type-by-two-fixtures.md)
- [A test returns nothing, and the first part that sees a breach of a test refuses it](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md)
- [A test that selection refuses prints before any test runs](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-test-that-selection-refuses-prints-before-any-test-runs.md)
- [A tuple assert keeps CPython's warning, and selection refuses a test that ends with one](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/a-tuple-assert-keeps-cpythons-warning-and-counts-as-no-assert.md)
- [An interrupt puts back no more than a normal end does](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/an-interrupt-puts-back-no-more-than-a-normal-end-does.md)
- [An interrupt stops the run, and a second one exits at once](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md)
- [An interrupted run prints its count, and dies by the signal](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/an-interrupted-run-prints-its-count-and-dies-by-the-signal.md)
- [bats tests the installed wheel from outside purba](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md)
- [Of the exceptions CPython ignores, only a thread's is a project error](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error.md)
- [Parsing hands on no tree that ruff recovered](https://github.com/kalonji-tools/purba/blob/6cbb66a3146cb05249a7d729478e0660d0d458cc/docs/decisions/parsing-hands-on-no-tree-that-ruff-recovered.md)

### A behaviour that no test checks

**1. A process that outlives purba is not killed, and the 30-second bound does not apply to it.**
The issue says: "A run of purba that does not end in 30 seconds fails its case, and leaves no process behind."
`refusing` kills the session only when `child.wait(timeout=30)` times out ([`tests/fork.bats` L40-L46](https://github.com/kalonji-tools/purba/blob/6cbb66a3/tests/fork.bats#L40-L46)).
When purba's main process ends first, a child of it stays alive. That child holds stdout, so `run` waits for it, and no bound stops the wait.
No case checks "no process behind". Step 3 of the plan checks it by hand, once, on Linux.

Probe: a stand-in for purba runs `sleep 35 &` and exits 4. `output=$(refusing)` with the body of `refusing` unchanged:

```
status=4 seconds=35
```

The case gets exit 4 after 35 seconds, not 124 after 30. With a child that never ends, the case never ends.
The same probe, with `os.killpg(child.pid, signal.SIGKILL)` after each wait (a `ProcessLookupError` ignored), and the exit code kept:

```
status=4 seconds=0
```

and no `sleep 35` stays alive. This is measured on Linux only. macOS is unmeasured.
The author adds the kill after each wait, or writes under "What you must decide" that no case checks "no process behind".

**2. Case ① says "each test", and its module holds one test.**
[L55-L57](https://github.com/kalonji-tools/purba/blob/6cbb66a3/tests/fork.bats#L55-L57): the title is "blocks each test of the module", and `test_arm.py` holds only `test_one`.
A mutant that blocks only the first test of the module passes case ①.
Probe: the module of ① with a second test, `def test_two(): assert 1 == 1`:

```
status=4
test_arm.py project error: purba cannot fork: Resource temporarily unavailable (os error 11)
test_arm.py::test_one blocked: test_arm.py did not load
test_arm.py::test_two blocked: test_arm.py did not load
2 cases: 2 blocked; 1 project error
```

The author adds a second test to the module of ①, or changes the title to name one test.

**3. No case reads stderr.**
Each case runs `run -N --separate-stderr refusing`, and never reads `${stderr}` ([L60](https://github.com/kalonji-tools/purba/blob/6cbb66a3/tests/fork.bats#L60), [L72](https://github.com/kalonji-tools/purba/blob/6cbb66a3/tests/fork.bats#L72), [L85](https://github.com/kalonji-tools/purba/blob/6cbb66a3/tests/fork.bats#L85), [L99](https://github.com/kalonji-tools/purba/blob/6cbb66a3/tests/fork.bats#L99), [L112](https://github.com/kalonji-tools/purba/blob/6cbb66a3/tests/fork.bats#L112), [L123](https://github.com/kalonji-tools/purba/blob/6cbb66a3/tests/fork.bats#L123)).
A refusal that also prints a traceback or a panic on stderr passes each case.
[The record of kinds, L34-L35](https://github.com/kalonji-tools/purba/blob/6cbb66a3/docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md?plain=1#L34-L35) says that no case of a kind uses a stream that the records do not give it. Its project-error case ends with `[[ -z "${stderr}" ]]` ([`tests/kinds.bats` L74-L80](https://github.com/kalonji-tools/purba/blob/6cbb66a3/tests/kinds.bats#L74-L80)). This is an edge case that I name; the spec does not name stderr.
Probe: stderr is empty in each of the six cases on Linux:

```
# stderr[1]=<> status=4
# stderr[2]=<> status=4
# stderr[3]=<> status=4
# stderr[4]=<> status=4
# stderr[5]=<> status=4
# stderr[6]=<> status=0
```

macOS is unmeasured. A `[[ -z "${stderr}" ]]` must come after `check`, or end with `|| false`, because of the bash 3.2 rule at [L5-L6](https://github.com/kalonji-tools/purba/blob/6cbb66a3/tests/fork.bats#L5-L6).

### A repeat

None. No other file under `tests/` reaches a refused fork. The other checks of a refused fork are in another layer, so they are not repeats: the fakes of `run_on` in [`zygote.rs` L1963-L2074](https://github.com/kalonji-tools/purba/blob/6cbb66a3/crates/execution/src/zygote.rs#L1963-L2074), the rows of a fork in [`order.rs` L677-L730](https://github.com/kalonji-tools/purba/blob/6cbb66a3/crates/execution/src/order.rs#L677-L729), and [`crates/assertion/tests/load.rs` L695](https://github.com/kalonji-tools/purba/blob/6cbb66a3/crates/assertion/tests/load.rs#L695).

### A wrong layer

None. The issue asks for the installed wheel, and [bats tests the installed wheel from outside purba, L28](https://github.com/kalonji-tools/purba/blob/6cbb66a3/docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md?plain=1#L28) puts such a test in bats. The cases run on the wheel without `fault`, as [the record of the switch](https://github.com/kalonji-tools/purba/blob/6cbb66a3/docs/decisions/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries.md#decision-outcome) asks.

### A wrong reason

**4. The control reaches two of the four places, and its title says "no fork".**
The plan says that the control "shows that the library refuses no fork until the file `refuse` exists". The title is "the library refuses no fork while the file refuse is absent" ([L119-L128](https://github.com/kalonji-tools/purba/blob/6cbb66a3/tests/fork.bats#L119-L128)).
Its test holds one expectation. A test's process forks a reader only for an expectation after the first ([`load.rs` L653](https://github.com/kalonji-tools/purba/blob/6cbb66a3/crates/assertion/src/load.rs#L653)), and the zygote forks a replay only for such an expectation ([`zygote.rs` L875](https://github.com/kalonji-tools/purba/blob/6cbb66a3/crates/execution/src/zygote.rs#L875)). So the control reaches ① and ②, and not ③ or ④.
The author narrows the reason and the title to the forks that it reaches, or gives the control the forks of ③ and ④.

**5. The resolution's reason for `assert 1 == 2` in ③ does not hold. The case itself is correct.**
[The resolution](https://github.com/kalonji-tools/purba/issues/1154#issuecomment-7108457009), decision 2, says: "A case of ③ shows the refusal only when an expectation that did not hold comes first."
Probe: the module of ③ with `assert 1 == 1` in place of `assert 1 == 2`:

```
status=4
test_arm.py::test_one project error: purba cannot fork to read an expectation alone: Resource temporarily unavailable (os error 11)
1 case: 1 blocked; 1 project error
```

The order puts a refused fork (step 5) before `passed` (step 8) ([`order.rs` L239-L244](https://github.com/kalonji-tools/purba/blob/6cbb66a3/crates/execution/src/order.rs#L239-L244)). The unit test [`zygote.rs` L1983-L2006](https://github.com/kalonji-tools/purba/blob/6cbb66a3/crates/execution/src/zygote.rs#L1983-L2006) checks the same: "a case that would pass gives the refusal as a project error".
`assert 1 == 2` ([L83](https://github.com/kalonji-tools/purba/blob/6cbb66a3/tests/fork.bats#L83)) still has a reason: the case then checks that a refused fork beats an expectation that did not hold (step 5 before step 6).
The test list states no reason for it. Step 4 drafts the record from the resolution, so the record must not copy the claim "only when". The author writes the reason of step 5 before step 6 in the row of ③, or in the record.

### P1: the test decides its own verdict

None. `run -N` checks each exit code, and `check` is the last command of each case, so the status of `diff -u` decides it ([L51-L53](https://github.com/kalonji-tools/purba/blob/6cbb66a3/tests/fork.bats#L51-L53)). A library that does not load prints `passed` lines, and cases ① to ④ go red.

### P2: the test gives the same result on the same code

None. Each case makes `refuse` at a fixed point. The thread of ③ waits on an `Event` that nothing sets, so it is alive at each expectation ([L82](https://github.com/kalonji-tools/purba/blob/6cbb66a3/tests/fork.bats#L82)). The six cases passed in each of the eight runs of bats that the jobs above made, and in my run. Finding 1 is a run with no bound, and not a changed result.

### P3: the test does not depend on another test

None. Each case writes `test_arm.py` and `refuse` in its own `BATS_TEST_TMPDIR`. `setup_file` only compiles the library and reads `EAGAIN`.

### P14: nobody switches a test off

None. `grep -c skip tests/fork.bats` prints `0`.

Assisted-by: Claude:claude-opus-5-5
