# A blind rating shows each form's strong and weak points on the criteria its spec names, and ranks no form

## Context and Problem Statement

The record of when an answer owes a rating says how a rating runs, and not what the raters score.

| fact | source |
|---|---|
| the record of when an answer owes a rating names no criterion, no scale and no weighting | [its steps and its report](https://github.com/kalonji-tools/purba/blob/dacb290c/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L40-L56) |
| no record on `main` asks a rating for the strong and the weak points of each form | `git grep -n -i -E -e 'strong and (the )?weak' -e strongest -e weakest dacb290c -- docs/decisions` finds only [`a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md` L68](https://github.com/kalonji-tools/purba/blob/dacb290c/docs/decisions/a-test-critique-reads-a-changes-tests-before-its-code-is-pushed.md?plain=1#L68) and [`only-github-runs-what-lives-under-github.md` L50](https://github.com/kalonji-tools/purba/blob/dacb290c/docs/decisions/only-github-runs-what-lives-under-github.md?plain=1#L50), and neither is a rule of a rating |
| each file of steps under `docs/agents/` links a rule that a record holds, and never states it | [`post-pass.md`, L62](https://github.com/kalonji-tools/purba/blob/dacb290c/docs/agents/post-pass.md?plain=1#L62), [`test-critique.md`, L35](https://github.com/kalonji-tools/purba/blob/dacb290c/docs/agents/test-critique.md?plain=1#L35) |
| each of 28 prompts on the `proto/*` branches names the same seven criteria, asks for scores from 1 to 5, and asks each rater for its own weighting | [issue-1455.md L21, L25-L75](../evidence/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form/criteria-in-the-prompts/issue-1455.md) |
| 20 of the 28 prompts add criteria of their own, numbered 8 to 12 | the same |
| in the rating of the forms of a case, the raters gave the two forms the same score on criteria 1 to 7 | [issuecomment-7424718533.md L23](../evidence/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form/case-form-rating/issuecomment-7424718533.md) |
| in that rating, two raters gave criterion 8 a weight of 10, the third gave it 15, and the weighted scores of one rater tied the two forms | [rater1_scores.md L89-L99 at 2c321a56](../evidence/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form/fixture-input-blind-rating/rater1_scores.md), [rater3_scores.md L69 at 2c321a56](../evidence/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form/fixture-input-blind-rating/rater3_scores.md#rater-3s-report), [rater2_scores.md L75 at 2c321a56](../evidence/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form/fixture-input-blind-rating/rater2_scores.md#rater-2s-report), [rater1_scores.md L103-L110 at 2c321a56](../evidence/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form/fixture-input-blind-rating/rater1_scores.md) |
| in that rating, the person picked the form below the top score on criterion 8, and weighed the type checker above the raters' scores | [issuecomment-7424718533.md L16-L18](../evidence/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form/case-form-rating/issuecomment-7424718533.md), [the record of a case, L35-L39](https://github.com/kalonji-tools/purba/blob/dacb290c/docs/decisions/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md?plain=1#L35-L39) |
| in the rating of a tag, a criterion that only the decorator could score on decided the sum of the added criteria | [issuecomment-7292644881.md L15, L22-L23](../evidence/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form/tag-placement-rating/issuecomment-7292644881.md) |
| criteria 3 and 6 of the 28 prompts name a task on the ported test, so they hold three wordings, for loguru, flaskr and toolz | [issuecomment-7625490683.md L7, L9-L12, L16-L19, L22](../evidence/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form/review-of-the-record/issuecomment-7625490683.md) |

## Considered Options

- **No criteria on `main`, and each rating copies its prompt, as now.** No record then asks a rating for the strong and the weak points of each form.
- **Each rater ranks the forms with a weighting of its own, as now.** A rank hides the score on each criterion. In the rating of the forms of a case, the weighted scores of one rater tied the two forms.
- **The rating fixes one weighting.** It still sums the scores into one rank. Only the person weighs the scores.
- **A rating adds criteria with no rule, as now.** In the rating of a tag, only one form could score on one of the added criteria. That criterion decided the sum.
- **The seven criteria apply in every rating, as now.** Where the ported files are the same, the raters give each form the same score on the seven.
- **An answer that picks a form below the top score says why, as now.** With no rank, no form has one top score.
- **The record of when an answer owes a rating holds the rule.** Its title says when a form is rated, and not what a rating shows.
- **A file of steps under `docs/agents/` holds the rule.** The files of steps there link a rule that a record holds, and never state it.

## Decision Outcome

**Reach:** [design spec](../../CONTEXT.md#design-spec) `/AGENTS.md`

**Area:** workflow

**A [blind rating](../../CONTEXT.md#blind-rating) shows the score of each [form](../../CONTEXT.md#form) on each criterion, and ranks no form.**
The person picks the form.
A score on each criterion shows where each form is strong or weak.
[A form that a tester meets is rated blind before it is decided](a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md#decision-outcome) says when an answer owes a rating, and how a rating runs.

**The criteria:**

- **The seven criteria apply only where the ported test files of the forms of the choice differ.** The table says what the rater judges on each.
- **Where the seven apply, the spec names the case of criterion 3 and the behaviour of criterion 6.** The rater adds that case, and tests that behaviour. Each ported test file needs its own case and behaviour.
- **The spec names each criterion that a rating adds, before the raters run.** Each form of the choice must be able to reach a score of 5 on it. The person checks that when they agree to the spec.
- **The spec puts exactly one criterion first.** It is one of the criteria of the rating.
- **pytest and oxitest get a score on each criterion of the rating.** The table reads them as forms. For pytest, the ported test files are the original test files. pytest gets no score for fidelity, because the original is the reference.

| criterion | what the rater judges |
|---|---|
| 1. readability | how easily a Python developer who is new to the form scans each ported test file and follows it |
| 2. clarity | how clearly the code alone shows the intent of each test: what it puts in, what it checks and expects, and what a failure on the screen means |
| 3. ease of use | how easily the rater adds the spec's case and a test that the rater picks, what the type checkers report, and how much the framework's errors help |
| 4. complexity for the tester | the concepts, the rules and the special names that a tester must learn to write the ported test files |
| 5. complexity of the implementation | what the framework must hold: its runner code where the folder holds it, else what its published API demands and what the port works around |
| 6. minimum working test | the non-blank lines, the imports, and the names that a tester must know, of the smallest test that passes in each form |
| 7. fidelity | how much each port still tests what each original test tests, and what it checks less, more or in another way |

The table keeps the meaning of [RATER_PROMPT.md L15-L22 at 63e77357](../evidence/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form/round-five-rater-prompt/RATER_PROMPT.md#the-prompt-each-rater-got-round-5).

**The scale:**

- Each score runs from 1 to 5, with 5 as best. On criteria 4 and 5, a score of 5 marks the simplest form.
- Each score carries its evidence: a `file:line`, a quoted line, a measured number or real output.

**What each rater reports:**

- The score of each form on each criterion, with its evidence.
- The strong and the weak points of each form, with evidence.
- No sum, no ranking and no weighting.

**What the answer reports:**

- The mean of the three raters' scores for each form on each criterion, with the score of each rater beside it.
- The strong and the weak points that the raters name for each form.
- The sentence "A round compares only with itself."

**An answer that picks a form below the top mean on the criterion that the spec puts first says why.**
The top mean covers each form that the rating scores, pytest and oxitest among them.
A pick below the top mean on another criterion owes no reason.

**Downside:**

- **No command checks the criteria of a spec.** Only the person judges whether each form of the choice can reach a score of 5 on each criterion that the rating adds.
- **When two criteria matter to a design, the spec puts only one first.** A pick below the top mean on the other owes no reason.
- **A rating of forms with the same files gives no score to the files.** The raters score the forms only on the criteria that the rating adds.
- **No command checks a prompt against the table.** A prompt can give a criterion a meaning other than the table's.

## Confirmation

No command checks this rule.
The person judges each spec of a rating, and each answer that picks a form.

[Which criteria, scale and weighting does a blind rating score with, and which file on main holds them?](https://github.com/kalonji-tools/purba/issues/1455) decided the rule.

## Evidence

- **[fixture-input-blind-rating](../evidence/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form/fixture-input-blind-rating/).** Three raters' scores of two forms of a case that sets a fixture's input, beside pytest and oxitest. Each rater, in a fresh context, ran the ports and scored each version on nine criteria. Each rater then ranked the versions by a weighting of its own.
- **[round-five-rater-prompt](../evidence/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form/round-five-rater-prompt/).** The prompt each of three raters got to score a loguru test and its two ports, blind, on seven criteria. The fifth round reused the prompt of rounds two to four word for word, with only the paths changed.
- **[criteria-in-the-prompts](../evidence/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form/criteria-in-the-prompts/).** The agent's question of [Which criteria, scale and weighting does a blind rating score with, and which file on main holds them?](https://github.com/kalonji-tools/purba/issues/1455), as it read on 2026-12-11. Its probe reads the 28 `RATER_PROMPT` files on the `proto/*` branches.
- **[case-form-rating](../evidence/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form/case-form-rating/).** The agent's resolution of [How do raters who know nothing of the design score the forms of a case that picks a fixture or sets its input?](https://github.com/kalonji-tools/purba/issues/1430), as it read on 2026-12-04. Three raters scored two forms of a case blind, `tune` and a nested `use`.
- **[tag-placement-rating](../evidence/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form/tag-placement-rating/).** The agent's resolution of [How do raters who know nothing of the design score a tag written in a comment beside a tag written as a decorator?](https://github.com/kalonji-tools/purba/issues/1347), as it read on 2026-11-30. Three raters scored the two forms of the tag blind.
- **[review-of-the-record](../evidence/a-blind-rating-shows-each-forms-strong-and-weak-points-on-the-criteria-its-spec-names-and-ranks-no-form/review-of-the-record/).** The agent's probe on the pull request [docs(decisions): record what a blind rating shows](https://github.com/kalonji-tools/purba/pull/1459), as it read on 2026-12-11. It counts the wordings of criteria 3, 5 and 6 in the 28 prompts.
