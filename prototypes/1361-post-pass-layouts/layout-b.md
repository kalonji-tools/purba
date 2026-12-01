> **PROTOTYPE B of 3** for #1361, a re-layout of [the pass on #1353](https://github.com/kalonji-tools/purba/pull/1353#issuecomment-7306272159). It is not a pass.

## Post pass of `79a5482e`: 2 breaches, both fixed
<a id="b-index"></a>

**Head** [`79a5482e`](https://github.com/kalonji-tools/purba/commit/79a5482eff355e91a76e2a4b71023cec02806d13) · base `e8d78d67` · adds three cases to `tests/kinds.bats`, and changes no other file.

| | Part | Result | Detail |
|---|---|---|---|
| ❌ | Breaches | 2, both fixed in the body edit of 09:08:09Z | [↓ breaches](#user-content-b-breaches) |
| ✅ | Records (step 3) | no breach · 3 held by ⚖ judgement | [↓ records](#user-content-b-records) |
| ✅ | Prose (step 4) | no line to judge | this row |
| ❌ | Claims (step 5) | the 2 breaches · 1 held by ⚖ judgement | [↓ claims](#user-content-b-claims) |
| ✅ | Remove or improve | nothing to remove · 2 to improve | [↓ improve](#user-content-b-improve) |
| ⚪ | Lists of records | 20 on every PR · 23 named · 91 may hold a stale sentence | [↓ lists](#user-content-b-lists) |
| ⚪ | Coverage | what the pass read · 1 unmeasured · 3 not judged | [↓ coverage](#user-content-b-coverage) |

<a id="b-breaches"></a>

### Breaches

1. **The body counts two cases, and the head adds three.** "What you must decide" says "Whether the two cases are enough" and "Neither changes what purba does". The head adds cases at [L416](https://github.com/kalonji-tools/purba/blob/79a5482e/tests/kinds.bats?plain=1#L416), [L438](https://github.com/kalonji-tools/purba/blob/79a5482e/tests/kinds.bats?plain=1#L438) and [L654](https://github.com/kalonji-tools/purba/blob/79a5482e/tests/kinds.bats?plain=1#L654). This breaks [a claim links what decides it](https://github.com/kalonji-tools/purba/blob/79a5482e/docs/decisions/a-claim-links-what-decides-it.md?plain=1#L70): the body is not frozen, so the author rewrites it. The fix is "the three cases" and "None changes". Fixed in the body edit of 09:08:09Z.
2. **"a draft cannot open without a diff" states a behaviour of GitHub, with no probe.** It does not say that it is unmeasured or a judgement. This breaks [the rule's L66](https://github.com/kalonji-tools/purba/blob/79a5482e/docs/decisions/a-claim-links-what-decides-it.md?plain=1#L66). The fix is a link to GitHub's refusal, or the word "unmeasured". Fixed in the body edit of 09:08:09Z, which removes the reason.

<details><summary><a id="b-records"></a><b>Records (step 3): no breach · 3 ⚖</b></summary>

- **No line on the third list is stale.** Judgement. No line cites #1351. Two lines say "one case of each kind": [the record of the kinds, L35](https://github.com/kalonji-tools/purba/blob/79a5482e/docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md?plain=1#L35) and [the record of the exit codes, L105](https://github.com/kalonji-tools/purba/blob/79a5482e/docs/decisions/a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md?plain=1#L105). The file held more than one case of a project error before this change. Probe: `git show e8d78d67:tests/kinds.bats | grep -c '^@test .*project error'` prints 7, and on `79a5482e` it prints 9. So this change does not make either line false. Each reads as "at least one".
- **The commit messages follow [the commit record, L68-L73](https://github.com/kalonji-tools/purba/blob/79a5482e/docs/decisions/a-commit-outlives-its-review.md?plain=1#L68-L73).** Each subject is lower case, imperative, at most 67 characters, and ends with `(#1351)`. Neither has a body. Judgement: no sentence must outlive the review, so no body is owed ([L87-L89](https://github.com/kalonji-tools/purba/blob/79a5482e/docs/decisions/a-commit-outlives-its-review.md?plain=1#L87-L89)). Each carries `Assisted-by: Claude:claude-opus-5-5`.
- **The third case fixes the words of a replay that a module's wait took,** "a wait in the module", for a library's hook ([L674](https://github.com/kalonji-tools/purba/blob/79a5482e/tests/kinds.bats?plain=1#L674)). [Row L22 of the record of a failure's kind](https://github.com/kalonji-tools/purba/blob/79a5482e/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L22) says a library's hook gets that line, and [L110](https://github.com/kalonji-tools/purba/blob/79a5482e/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L110) names it as a cost. So it characterizes a known cost. A change that names a library must change this case too, as it must change case 1.

[↑ index](#user-content-b-index)

</details>

<details><summary><a id="b-claims"></a><b>Claims (step 5): the 2 breaches · 1 ⚖</b></summary>

- The spec says "Two cases". It is frozen, and the third case comes from a finding, which [the critique record, L88](https://github.com/kalonji-tools/purba/blob/79a5482e/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md?plain=1#L88) allows. Judgement: this is not a breach of the spec.

[↑ index](#user-content-b-index)

</details>

<details><summary><a id="b-improve"></a><b>Remove or improve: nothing to remove · 2 to improve</b></summary>

- **Nothing to remove.** Judgement. The third case repeats most of the case at [L627-L652](https://github.com/kalonji-tools/purba/blob/79a5482e/tests/kinds.bats?plain=1#L627-L652). Its input differs: the hook is in an imported file. So it is not a repeat by [the critique record, L57](https://github.com/kalonji-tools/purba/blob/79a5482e/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md?plain=1#L57).
- **Optional:** the third case has no comment that says why it uses `PYTHONPATH`. Case 1 says why at [L418-L419](https://github.com/kalonji-tools/purba/blob/79a5482e/tests/kinds.bats?plain=1#L418-L419). Judgement: one reader of the file meets case 1 first, so the comment can stay where it is.
- **The body can link the run of step 1.** "so the first run passes" is now measured, by [run 46611266212](https://github.com/kalonji-tools/purba/actions/runs/46611266212).

[↑ index](#user-content-b-index)

</details>

<details><summary><a id="b-lists"></a><b>Lists of records: 20 · 23 named · 91</b></summary>

**On every pull request:** 20 records. `mise run list:records` prints them again from the head.

**Named by this change:** 23 records.

- [A blocked test has no outcome](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/a-blocked-test-has-no-outcome.md)
- [A case of each kind checks that no failure prints as another kind](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/a-case-of-each-kind-checks-that-no-failure-prints-as-another-kind.md)
- [A case of each strict check shows its refusal and its departure](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/a-case-of-each-strict-check-shows-its-refusal-and-its-departure.md)
- [A failed expectation shows its expected value and its reading](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/a-failed-expectation-shows-its-expected-value-and-its-reading.md)
- [A failed line quotes each expectation that did not hold, or else the last assert that did not hold, without its comments](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/a-failed-line-quotes-the-last-assert-that-did-not-hold-without-its-comments.md)
- [A KeyboardInterrupt that no signal caused is the test's own raise](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/a-keyboardinterrupt-that-no-signal-caused-is-the-tests-own-raise.md)
- [A line names its kind in the glossary's words](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/a-line-names-its-kind-in-the-glossarys-words.md)
- [A process that a test forks has the signal handlers it has without purba](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/a-process-that-a-test-forks-has-the-signal-handlers-it-has-without-purba.md)
- [A suppression is an outcome and not a switch](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md)
- [A test carries only purba's own decorators](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/a-test-carries-only-purbas-own-decorators.md)
- [A test causes an internal error through a switch that only a test build carries](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/a-test-causes-an-internal-error-through-a-switch-that-only-a-test-build-carries.md)
- [A test names the fixture of each input](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/a-test-names-the-fixture-of-each-input.md)
- [A test names two values of one type by two fixtures](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/a-test-names-two-values-of-one-type-by-two-fixtures.md)
- [A test returns nothing, and the first part that sees a breach of a test refuses it](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/a-test-returns-nothing-and-the-first-part-that-sees-a-breach-refuses-it.md)
- [A test that selection refuses prints before any test runs](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/a-test-that-selection-refuses-prints-before-any-test-runs.md)
- [A tuple assert keeps CPython's warning, and selection refuses a test that ends with one](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/a-tuple-assert-keeps-cpythons-warning-and-counts-as-no-assert.md)
- [An interrupt puts back no more than a normal end does](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/an-interrupt-puts-back-no-more-than-a-normal-end-does.md)
- [An interrupt stops the run, and a second one exits at once](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md)
- [An interrupted run prints its count, and dies by the signal](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/an-interrupted-run-prints-its-count-and-dies-by-the-signal.md)
- [bats tests the installed wheel from outside purba](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/bats-tests-the-installed-wheel-from-outside-purba.md)
- [Of the exceptions CPython ignores, only a thread's is a project error](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error.md)
- [Parsing hands on no tree that ruff recovered](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/parsing-hands-on-no-tree-that-ruff-recovered.md)
- [purba picks a test by its name, and the tests of a run by one query](https://github.com/kalonji-tools/purba/blob/79a5482eff355e91a76e2a4b71023cec02806d13/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md)

**May hold a stale sentence:** 91 lines. `mise run list:records` prints them again from the head.

[↑ index](#user-content-b-index)

</details>

<details><summary><a id="b-coverage"></a><b>Coverage: 1 unmeasured · 3 not judged</b></summary>

**Read:** the two commits, the diff, the pull request body, the issue body, [the spec](https://github.com/kalonji-tools/purba/issues/1351#issuecomment-7305705150), [the run of the mutant](https://github.com/kalonji-tools/purba/pull/1353#issuecomment-7305997486), [the test critique](https://github.com/kalonji-tools/purba/pull/1353#issuecomment-7306049910), and `gh pr checks 1353`. I ran no probe of purba, and I built no wheel.

**Unmeasured:** that the third case passes on CI. At this pass the `wheel` arms of [run 46612701918](https://github.com/kalonji-tools/purba/actions/runs/46612701918) on `79a5482e` were in progress. The two first cases passed on every arm of [run 46611266212](https://github.com/kalonji-tools/purba/actions/runs/46611266212) on `11773793`.

I did not judge the issue body or the two other comments. [The claim record, L88](https://github.com/kalonji-tools/purba/blob/79a5482e/docs/decisions/a-claim-links-what-decides-it.md?plain=1#L88) leaves the issue body and the critique to the reviewer. [L38](https://github.com/kalonji-tools/purba/blob/79a5482e/docs/decisions/a-claim-links-what-decides-it.md?plain=1#L38) does not name the comment of the mutant's run.

[↑ index](#user-content-b-index)

</details>

Assisted-by: Claude:claude-opus-5-5
