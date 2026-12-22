## Question

**Which criteria, scale and weighting does a blind rating score with, and which file on `main` holds them?**

```text
 ON main                           ON proto/* ONLY (28 prompts)
 ┌───────────────────────────┐     ┌──────────────────────────────┐
 │ when a rating is owed   ✓ │     │ the seven criteria     28/28 │
 │ the steps of a rating   ✓ │     │ 1 to 5, 5 as best      28/28 │
 │ what the answer reports ✓ │     │ each rater's weighting 28/28 │
 │ criteria                ✗ │     │ criteria 8 to 12 added 20/28 │
 │ scale                   ✗ │     └──────────────────────────────┘
 │ weighting               ✗ │
 └───────────────────────────┘
```

## Facts

- [The record of a blind rating, L40-L56](https://github.com/kalonji-tools/purba/blob/dacb290c/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L40-L56) says the steps of a rating and what its answer reports. It names no criterion, no scale and no weighting. It asks only for a link to "the exact prompt".
- No `RATER_PROMPT` file is on `main`. Each rating writes its prompt on a `proto/*` branch. [The prompt of #967's round 5, L3](https://github.com/kalonji-tools/purba/blob/63e77357/prototypes/967-python-form-4/benchmark/ratings/RATER_PROMPT.md?plain=1#L3) says that it is word for word the prompt of rounds 2, 3 and 4.
- Each of the 28 `RATER_PROMPT` files on the `proto/*` branches names the same seven criteria, scores each from 1 to 5 with 5 as best, and asks each rater to state its own weighting. 20 of the 28 add one to five criteria of their own, numbered 8 to 12. No rule says what an added criterion must meet. The probe is below.
- [The rating of #1347](https://github.com/kalonji-tools/purba/issues/1347#issuecomment-7292644881) added criterion 12, "what a type checker sees". Only the decorator can score on it, and purba refuses what the type checkers flagged before any test runs. With criterion 12, the decorator led each rater's sum of criteria 8 to 12. Without it, the comment led for two raters, and the third rater scored a tie.
- `docs/agents/` holds the steps of [the test critique](https://github.com/kalonji-tools/purba/blob/dacb290c/docs/agents/test-critique.md) and of [the post pass](https://github.com/kalonji-tools/purba/blob/dacb290c/docs/agents/post-pass.md), and of no rating.

<details><summary>The probe</summary>

Run on 2026-12-11 in a checkout of `main` at `dacb290c`, after `git fetch origin`. The script reads each `RATER_PROMPT` path once, from the first `proto/*` branch that holds it.

```bash
seven='^[1-7]\. \*\*(Readability|Clarity|Ease of use|Complexity for the tester|Complexity of the implementation|Minimum working test|Fidelity)\*\*'
for b in $(git branch -r --format='%(refname:short)' | grep '^origin/proto/'); do
  git ls-tree -r --name-only "$b" | grep RATER_PROMPT | sed "s|^|$b:|" || true
done | sort -t: -k2,2 -u | while read -r p; do
  c=$(git show "$p")
  printf '%s seven · %s numbered · %s scale · %s weighting · %s\n' \
    "$(grep -cE "$seven" <<<"$c" || true)" \
    "$(grep -cE '^[0-9]+\. \*\*' <<<"$c" || true)" \
    "$(grep -c '1–5 (5 = best' <<<"$c" || true)" \
    "$(grep -c 'weighting stated' <<<"$c" || true)" \
    "${p#origin/}"
done
```

```text
7 seven · 10 numbered · 1 scale · 1 weighting · proto/1231-rating:proto/1231/ratings/RATER_PROMPT.md
7 seven · 10 numbered · 1 scale · 1 weighting · proto/rating-root-and-test-files:proto/1245/ratings/RATER_PROMPT.md
7 seven · 9 numbered · 1 scale · 1 weighting · proto/rating-rerun-and-platform:proto/1293/ratings/RATER_PROMPT.md
7 seven · 8 numbered · 1 scale · 1 weighting · proto/rating-rerun-count-words:proto/1297/ratings/RATER_PROMPT.md
7 seven · 8 numbered · 1 scale · 1 weighting · proto/1300-wait-never-invents:proto/1300/ratings/RATER_PROMPT.md
7 seven · 8 numbered · 1 scale · 1 weighting · proto/rating-unnamed-path:proto/1306/ratings/RATER_PROMPT.md
7 seven · 10 numbered · 1 scale · 1 weighting · proto/rating-registered-tags:proto/1333/ratings/RATER_PROMPT.md
7 seven · 11 numbered · 1 scale · 1 weighting · proto/rating-tag-refusals:proto/1341/ratings/RATER_PROMPT.md
7 seven · 8 numbered · 1 scale · 1 weighting · proto/1346-rating:proto/1346/ratings/RATER_PROMPT.md
7 seven · 12 numbered · 1 scale · 1 weighting · proto/rating-tag-comment:proto/1347/ratings/RATER_PROMPT.md
7 seven · 9 numbered · 1 scale · 1 weighting · proto/rating-prefix-and-unused-tag:proto/1352/ratings/RATER_PROMPT.md
7 seven · 9 numbered · 1 scale · 1 weighting · proto/rating-unused-suppression-line:proto/1374/ratings/RATER_PROMPT.md
7 seven · 12 numbered · 1 scale · 1 weighting · proto/rating-known-failure-comment:proto/1383/ratings/RATER_PROMPT.md
7 seven · 10 numbered · 1 scale · 1 weighting · proto/rating-skip-if-refusals:proto/1386/ratings/RATER_PROMPT.md
7 seven · 9 numbered · 1 scale · 1 weighting · proto/rating-skip-if-reason:proto/1391/ratings/RATER_PROMPT.md
7 seven · 9 numbered · 1 scale · 1 weighting · proto/rating-skip-if-beside-known-failure:proto/1397/ratings/RATER_PROMPT.md
7 seven · 8 numbered · 1 scale · 1 weighting · proto/rating-module-no-test-line:proto/1426/ratings/RATER_PROMPT.md
7 seven · 8 numbered · 1 scale · 1 weighting · proto/rating-bare-name-line:proto/1432/ratings/RATER_PROMPT.md
7 seven · 7 numbered · 1 scale · 1 weighting · proto/1010-form:prototypes/1010-form/benchmark/ratings/RATER_PROMPT_flaskr.md
7 seven · 7 numbered · 1 scale · 1 weighting · proto/1015-form:prototypes/1015-form/benchmark/ratings/RATER_PROMPT_flaskr2.md
7 seven · 7 numbered · 1 scale · 1 weighting · proto/1015-form:prototypes/1015-form/benchmark/ratings/RATER_PROMPT_flaskr.md
7 seven · 7 numbered · 1 scale · 1 weighting · proto/1015-form:prototypes/1015-form/benchmark/ratings/RATER_PROMPT_loguru.md
7 seven · 9 numbered · 1 scale · 1 weighting · proto/case-and-fixtures:prototypes/1015-form/rating-1430/ratings/RATER_PROMPT.md
7 seven · 9 numbered · 1 scale · 1 weighting · proto/case-and-fixtures:prototypes/1015-form/rating-1438/ratings/RATER_PROMPT.md
7 seven · 7 numbered · 1 scale · 1 weighting · proto/1025-iterable-checks:prototypes/1025-form/benchmark/ratings/RATER_PROMPT_toolz.md
7 seven · 7 numbered · 1 scale · 1 weighting · proto/967-python-form-2:prototypes/967-python-form-2/benchmark/ratings/RATER_PROMPT.md
7 seven · 7 numbered · 1 scale · 1 weighting · proto/967-python-form-3:prototypes/967-python-form-3/benchmark/ratings/RATER_PROMPT.md
7 seven · 7 numbered · 1 scale · 1 weighting · proto/1010-a-fork-tree:prototypes/967-python-form-4/benchmark/ratings/RATER_PROMPT.md
```

</details>

## Decide

1. Whether `main` fixes the criteria, the scale and the weighting, or each rating keeps writing its own prompt.
2. Which of the seven criteria stay, and how each reads.
3. What a criterion that a rating adds must meet before raters score it.
4. Whether each rater states its own weighting, or the rating fixes one.
5. Which file holds them: the record of a blind rating, a new record, or a file of steps under `docs/agents/`.

## Out of scope

- When a rating is owed, and its steps. [#1055](https://github.com/kalonji-tools/purba/issues/1055) decided them.
- Who decides. The person decides, and the rating does not.

Assisted-by: Claude:claude-opus-5-5
