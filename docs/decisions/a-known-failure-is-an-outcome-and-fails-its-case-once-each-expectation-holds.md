# A known failure is an outcome, and fails its case once each expectation holds

## Context and Problem Statement

A tester marks a test whose code under test has a known bug, so that the run stays green until a fix lands.
The answer to [How does a tester switch a test off with its reason, and what does the run show for it?](https://github.com/kalonji-tools/purba/issues/1019) chose what the run shows for such a test, in [issuecomment-6917084829.md L25](../evidence/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds/switch-off-decision/issuecomment-6917084829.md).
No record held that choice.
pytest calls the mark `xfail`, and uses it for "a feature not yet implemented, or a bug not yet fixed" ([`skipping.rst` L17-L18](https://github.com/pytest-dev/pytest/blob/9.2.0/doc/en/how-to/skipping.rst?plain=1#L17-L18)).

| fact | source |
|---|---|
| pytest 9.2.0 passes a lax `xfail` whose bug is fixed, and fails a strict one | [issuecomment-6917084829.md L50-L55](../evidence/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds/switch-off-decision/issuecomment-6917084829.md) |
| the 9 pinned suites hold 22 `xfail`, and none is strict; 3 hold a condition, and 2 name `raises=` | [issuecomment-6917084829.md L48, L72-L73](../evidence/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds/switch-off-decision/issuecomment-6917084829.md) |
| the person chose a comment over a decorator, after a blind rating of both | [issuecomment-7339119804.md L9, L29](../evidence/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds/known-failure-form-rating/issuecomment-7339119804.md) |
| each rater scored the comment higher on the tasks of the mark, and the decorator higher where a type checker reads it | [issuecomment-7339119804.md L15, L22](../evidence/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds/known-failure-form-rating/issuecomment-7339119804.md) |
| the person asked for a name clearer than `xfail` | [issuecomment-6917084829.md L65](../evidence/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds/switch-off-decision/issuecomment-6917084829.md) |
| two `skip_if` on one test fit, and the first condition that is true gives its reason | [issuecomment-7344092400.md L29](../evidence/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds/skip-if-lines-rating/issuecomment-7344092400.md) |
| a porter of the rating read the reason of a known failure, and not what its case read | [NOTES.md L21 at 60c7489b](../evidence/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds/known-failure-port-notes/NOTES.md#what-surprised-me) |
| three blind raters scored a refusal of `skip_if` beside a known failure below pytest, where the skip holds and where it does not | [issuecomment-7375691074.md L5-L12](../evidence/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds/skip-if-refusal-rating/issuecomment-7375691074.md) |

## Considered Options

- **A decorator, `@purba.known_failure("reason")`.** The raters scored the comment higher on each task of the mark. A decorator also makes a test import purba for a mark that purba's Rust alone reads.
- **A lax mark, which a case that passes does not fail.** A fixed bug then goes unseen while the mark stays.
- **The name `xfail`, or an expected failure.** "Expected failure" reads as an [expectation](../../CONTEXT.md#expectation) that failed. The person asked for a clearer name.
- **Only an expectation that did not hold turns into a known failure.** A known bug that a `with` shows then fails the run.
- **The first of two known failures fits, as the first true condition of two `skip_if` does.** The line shows one reason, so the second never shows.
- **`skip_if` and a known failure do not [fit](../../CONTEXT.md#fit), so the pair is a project error.** `skip_if` acts before a case runs, and a known failure acts after it. The raters scored the project error below pytest.

## Decision Outcome

**Reach:** `crates/**` `tests/**` `/CONTEXT.md`

**Area:** strictness, execution

**A test that carries a [known failure](../../CONTEXT.md#known-failure) gives the outcome `known failure` when its case fails, and fails when each expectation holds.**
pytest's strict `xfail` also fails a case that passes.
purba departs from it in three ways.
The mark takes no condition.
The mark has no lax form.
A raise stays `raised`.

- **A known failure is a comment, `# purba: known_failure[<reason>]`, on its own line directly above the test's first decorator, or above its `def` when it has none.** No blank line separates them. It stands among the test's suppressions and tags. purba's Rust alone reads it, as [a test carries a # purba: comment for what purba alone reads, and a piece for what Python runs](a-test-carries-a-purba-comment-for-what-purba-alone-reads-and-a-piece-for-what-python-runs.md#decision-outcome) says. No comment marks every test of a module at once.
- **The reason is the text between the brackets, without the white space at its ends.** Nothing follows the last bracket. A reason of white space alone is no reason. [A suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) holds each fault of the comment.
- **A case that fails gives `known failure`, whatever made it fail.** An expectation that did not hold gives it, and so does a `try` of one path that did not raise. A marked assert gives it, and so does a `with` whose entry or cleanup raised. Its line is `<test> known failure: <reason>`.
- **A case in which each expectation holds fails.** Its line is `<test> failed: a known failure passed, so remove its mark`. It counts as failed, and the rerun takes it.
- **A known failure covers each case of its test,** as [the record of a case's forms](a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md#decision-outcome) says of each mark.
- **Each other line keeps its place in [the order of a failure's kinds](a-failures-kind-is-what-the-part-that-first-sees-it-observes.md#decision-outcome).** A raise stays `raised`, a project error stays, and `interrupted` and `timed out` win over the mark.
- **A known failure never fails a run, and counts as a case that ran.** A run whose every case is a known failure exits 0. The count names the column `known failure`, after `raised`.
- **Execution turns the outcome, once the order decides it.** Selection hands the reason through command, as it hands a suppression.
- **A test takes one known failure.** Two are a project error of the test: `a known failure stands twice on the test`.
- **A known failure fits beside `skip_if`.** `skip_if` decides whether a case runs, and a known failure reads the outcome of a case that ran. A case that `skip_if` switches off stays `skipped` under the mark.

**Downside:**

- **The line of a known failure shows its reason alone, and not what its case read.** A tester who wants the reading removes the mark.
- **A known gap that shows on one platform has no strict mark.** A tester skips the test there, so a fix there goes unseen.
- **A known failure whose code raises stays `raised`, and fails the run.**

## Confirmation

These tests check each line above:

| test | what it checks |
|---|---|
| `crates/selection/tests/known_failure.rs` | the comment, its reason, each of its faults, and the comment beside `skip_if` |
| `crates/execution/tests/hand.rs` | each kind of failed case, a case that passed, and a raise, under the mark |
| `crates/execution/src/outcome.rs` | the outcomes that the mark turns, and those it leaves |
| `crates/execution/tests/interrupt_term.rs` | an interrupt that wins over the mark |
| `crates/reporting/src/lib.rs` | the lines, the count, the exit code and the rerun |
| `tests/known_failure.bats` | each line on the installed wheel, and the comment beside `skip_if` |

This record answers [A test carries a known failure in a # purba: known_failure[…] comment](https://github.com/kalonji-tools/purba/issues/1388).

## Evidence

- **[known-failure-port-notes](../evidence/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds/known-failure-port-notes/).** A porter's notes on a dateutil test ported to purba, with its known failure in a comment. A porter in a fresh context wrote them, and read only purba's rules, the comment form's sheet and the original.
- **[switch-off-decision](../evidence/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds/switch-off-decision/).** The agent's resolution of [How does a tester switch a test off with its reason, and what does the run show for it?](https://github.com/kalonji-tools/purba/issues/1019), as it read on 2026-11-16. It runs pytest 9.2.0 on a lax and a strict `xfail`, and counts the 22 `xfail` of the 9 pinned suites.
- **[known-failure-form-rating](../evidence/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds/known-failure-form-rating/).** The agent's resolution of [How do raters who know nothing of the design score a known failure written in a comment beside a known failure written as a decorator?](https://github.com/kalonji-tools/purba/issues/1383), as it read on 2026-12-02. Three raters scored the comment and the decorator blind. The person chose the comment.
- **[skip-if-lines-rating](../evidence/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds/skip-if-lines-rating/).** The agent's resolution of [How do raters who know nothing of the design score the three lines that refuse a skip_if?](https://github.com/kalonji-tools/purba/issues/1386), as it read on 2026-12-02. Three raters scored the three lines blind. The person let `skip_if` stand twice on a test.
- **[skip-if-refusal-rating](../evidence/a-known-failure-is-an-outcome-and-fails-its-case-once-each-expectation-holds/skip-if-refusal-rating/).** The agent's resolution of [How do raters who know nothing of the design score the line that refuses skip_if beside a known failure?](https://github.com/kalonji-tools/purba/issues/1397), as it read on 2026-12-03. Three raters scored the refusal blind. The person then let `skip_if` and a known failure fit on one test.
