# The refusal of a check in the practice tier says where a test suppresses it

## Context and Problem Statement

A [suppression](../../CONTEXT.md#suppression) turns the violation of a check in the [practice tier](../../CONTEXT.md#practice-tier) into a warning, so that the test runs.
On `main`, the [refusal](../../CONTEXT.md#refusal) of such a check names the check in brackets.
No line says that a test can suppress the check, or how.

| fact | source |
|---|---|
| on `main`, the refusal of `test_add::pos` names two checks, and no line under it says that a test can suppress either, or how; that refusal is the first line of the example below, and no wheel prints the lines under it yet | [`tests/case_refused.bats` L251-L257 at `305b1aaf`](https://github.com/kalonji-tools/purba/blob/305b1aaf/tests/case_refused.bats#L251-L257), [issuecomment-7776945547.md L1, L9-L10, L16](../evidence/the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it/three-examples-probe/issuecomment-7776945547.md) |
| on criterion 9, that a tester can let a case run on purpose, with 5 as best: the words on a line under the line of the check 4.00, the words at the end of that line 4.00, the words once in a run 3.33, no words 2.33, as pytest does | [issuecomment-7700645764.md L3, L9, L11, L13](../evidence/the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it/suppression-lines-rating/issuecomment-7700645764.md) |
| with no words, each rater wrote the comment from the rules of the form (3 of 3); with the words at the end of the line, the line of the first seed is 214 characters long (3 of 3); with the words once in a run, the tester fills in the name, and the line names no test (3 of 3) | [issuecomment-7700645764.md L1, L21-L23](../evidence/the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it/suppression-lines-rating/issuecomment-7700645764.md) |
| on criterion 9, the name in a suppression, with 5 as best: `above its first decorator` 5.00, `above line <top>` 5.00, `above its def` 3.00, oxitest 2.00, pytest 1.33 | [issuecomment-7701774604.md L3, L9, L11, L13](../evidence/the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it/suppression-place-rating/issuecomment-7701774604.md) |
| at a test with a decorator, each rater followed `above its def` and put the comment between the decorator and the `def` (3 of 3); the number of `above line <top>` is right only for the file as it was (3 of 3, unprobed) | [issuecomment-7701774604.md L1, L22, L27](../evidence/the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it/suppression-place-rating/issuecomment-7701774604.md) |
| on `main`, a test starts at its first decorator, and a suppression between the decorator and the `def` is a fault of the module, `line <n> suppresses above no test` | [`purba_comment.rs` L466](https://github.com/kalonji-tools/purba/blob/305b1aaf/crates/selection/src/purba_comment.rs#L466) and [L682-L690 at `305b1aaf`](https://github.com/kalonji-tools/purba/blob/305b1aaf/crates/selection/src/purba_comment.rs#L682-L690), [issue-1544.md L5-L39](../evidence/the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it/decorator-placement-task/issue-1544.md) |
| for a file left in the tree, the words offer a suppression where the fix is to write the file under the case's temporary directory (2 of 3); each refused or failed case gets one more line (3 of 3) | [issuecomment-7700645764.md L1, L20, L24](../evidence/the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it/suppression-lines-rating/issuecomment-7700645764.md) |
| the person kept, as a cost with no issue of its own, that the fault of a suppression above no test does not say where the suppression goes | [issuecomment-7702241589.md L25, L27](../evidence/the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it/suppression-hint-decision/issuecomment-7702241589.md) |

## Considered Options

- **No words, as on `main`.** Each rater wrote the comment from the rules of the form.
- **The words at the end of the line of the check, after `; `.** Its line runs long, as each rater said.
- **The words once in a run, under the count line.** The tester fills in the name of the check. The line names no test.
- **The words `above its def` for every test.** At a test with a decorator, each rater put the comment between the decorator and the `def`, where `main` refuses it.
- **The words `above line <top>`, with the line where the test starts.** The number is right only for the file as it was. No probe measured this.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** strictness, reporting

**Under the refusal of a check in the practice tier, a line says where a test suppresses the check, and how.**
Its place and its words each shared the top mean of their rating.

```text
test_same.py::test_add::pos project error: [same-inputs] pos gives the inputs of first (line 9): give it inputs of its own, or remove it; [value-by-position] pos passes 1 input by position: name it: n=…
    a test can suppress it above its def: # purba: suppress[same-inputs] <reason>
    a test can suppress it above its def: # purba: suppress[value-by-position] <reason>
```

- **The line reads `a test can suppress it above its first decorator: # purba: suppress[<check>] <reason>`.** It reads `above its def` when the test has no decorator. Both name the site where [a suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) puts a test's suppression.
- **Reporting indents the line by four spaces,** as it indents the line under a `raised` line in [a tester reads a line for each case](a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md#decision-outcome).
- **A refusal that names several checks of the practice tier gets one line for each, in the order of the refusal.** A check that the refusal names twice gets one line. One suppression covers both, as [a suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) says.
- **Only a check of the practice tier gets a line.** A check outside that tier, a name in no tier such as `[unnamed-path]`, and a reason of the refusal with no name each get none.
- **Under the line of a file that changed while cases ran side by side, no line says where a test suppresses the check.** purba cannot say above which test the suppression goes, as [Side by side, purba charges no case with a changed file](side-by-side-purba-charges-no-case-with-a-changed-file.md#decision-outcome) says.
- **The lines sit directly under the refusal, above each warning of a suppressed verdict.**

**Downside:**

- **The fault of a suppression above no test does not say where the suppression goes.** It blocks each test of the module.
- **The words name only a test's site.** They never name a module's `# purba: suppress-module[<check>] <reason>`.
- **For a file left in the tree, the words offer a suppression where the fix is to write the file under the case's temporary directory.**
- **Each refusal gets one more line for each check of the practice tier that it names.**
- **A suppression that a line offers does not always let the test run.** A refusal can also name a check outside the practice tier, or give a reason with no name. Only the next run then shows the tester that purba still refuses the test.

## Confirmation

No command checks this record yet.
Reporting's design in depth, which [the landscape](../../LANDSCAPE.md#the-order-of-design) ranks, builds it.

[A suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) says where a test's suppression sits, and which checks sit in the practice tier.

## Evidence

- **[three-examples-probe](../evidence/the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it/three-examples-probe/).** The agent's probe on the pull request [docs: record that a refusal says where a test suppresses it](https://github.com/kalonji-tools/purba/pull/1582), as it read on 2026-12-16. It runs `git grep` at `305b1aaf`, for three test names under `docs` and for the words `can suppress it`. No file under `crates/` or `tests/` holds those words.
- **[suppression-lines-rating](../evidence/the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it/suppression-lines-rating/).** The agent's resolution of [How do raters who know nothing of the design score the lines that tell a tester how to suppress a check?](https://github.com/kalonji-tools/purba/issues/1541), as it read on 2026-12-14. Three raters scored four forms of the words on criteria 9 and 8, beside pytest and oxitest. A fresh probe confirmed some of their claims.
- **[suppression-place-rating](../evidence/the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it/suppression-place-rating/).** The agent's resolution of [How do raters who know nothing of the design score the words that tell a tester where a suppression goes?](https://github.com/kalonji-tools/purba/issues/1543), as it read on 2026-12-14. Three raters scored three forms of the words, beside pytest and oxitest. It also counts the runs that each rater took to let a seed run.
- **[decorator-placement-task](../evidence/the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it/decorator-placement-task/).** The agent's report of the defect [The record of a suppression lets a test's suppression sit between its decorator and its def, where main refuses it](https://github.com/kalonji-tools/purba/issues/1544), as it read on 2026-12-14. Its probe runs a Rust test at `10a428fc`, with the suppression between a decorator and its `def`, then above the decorator. Only the first gives a fault of the module.
- **[suppression-hint-decision](../evidence/the-refusal-of-a-check-in-the-practice-tier-says-where-a-test-suppresses-it/suppression-hint-decision/).** The agent's resolution of [Does the refused line of a check in the practice tier say that a test can suppress it, and how?](https://github.com/kalonji-tools/purba/issues/1471), as it read on 2026-12-14. The person decided it in three rounds on that issue, after two blind ratings. It lists the options that the person rejected, and the costs that the person accepted.
