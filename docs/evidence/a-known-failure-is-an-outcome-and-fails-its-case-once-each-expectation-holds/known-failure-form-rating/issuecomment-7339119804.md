## Resolved

The rating is on [`proto/rating-known-failure-comment` at `60c7489b`](https://github.com/kalonji-tools/purba/tree/60c7489ba93b75c835a83ee2538cbe5b79b0945b/proto/1383), which is never merged. It was built from `main` at `1d64c3a7`. [`README.md`](https://github.com/kalonji-tools/purba/blob/60c7489ba93b75c835a83ee2538cbe5b79b0945b/proto/1383/README.md) holds the report.

**A round compares only with itself.**

5 is best. Each cell is the mean of three raters, then each rater's score.

| criterion | pytest | oxitest | decorator | comment |
|---|--:|--:|--:|--:|
| 8. mark a known failure | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 4.33 (5 · 4 · 4) | **5.00** (5 · 5 · 5) |
| 9. the bug is fixed | 3.33 (3 · 3 · 4) | 2.00 (2 · 2 · 2) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 10. a misspelled form | 3.67 (4 · 3 · 4) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | **5.00** (5 · 5 · 5) |
| 11. a known failure and a skip | 2.67 (2 · 3 · 3) | 1.67 (1 · 2 · 2) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 12. what a type checker sees, apart from the sum | 3.67 (4 · 3 · 4) | 1.00 (1 · 1 · 1) | **5.00** (5 · 5 · 5) | 1.67 (2 · 1 · 2) |

```text
decorator  @purba.known_failure("parser #487")
comment    # purba: known_failure[parser #487]
```

- **The sum of criteria 8 to 11, per rater:** the decorator 19 · 18 · 18, the comment 20 · 20 · 20. With criterion 12, the decorator 24 · 23 · 23, the comment 22 · 21 · 22.
- **Criterion 12 is apart from the sum, since only a call can score on it.** ty and pyright flag `@purba.known_failure(1)` against the stub, and see no comment: `# purba: known_failure[1]` runs as `known failure: 1` ([`ratings/probes/tasks.txt`](https://github.com/kalonji-tools/purba/blob/60c7489ba93b75c835a83ee2538cbe5b79b0945b/proto/1383/ratings/probes/tasks.txt)).
- **Mark a known failure.** The decorator needs `import purba` too (3 of 3). Without it, each test of the file is blocked: `21 cases: 1 known failure, 20 blocked`.
- **A misspelled form.** The comment's line names the right form, `a known failure # purba: known_failure[<reason>]`, and a misspelled prefix gets `did you mean # purba: known_failure[…]?`. The decorator's line, `the decorator purba.known_fialure is not purba's`, names no fix.
- **The bug is fixed, and a skip beside it.** Both forms print `failed: a known failure passed, so remove its mark` and `the test carries skip_if and known_failure, and a test takes one switch` (3 of 3).
- **The rest of the round.** Both ports of purba share one port of loguru's file, and the two ports of the dateutil test differ only in the mark. So criteria 1 to 7 differ by the form alone: readability, clarity, ease of use and the smallest test tie.

**The person chose:** the comment, `# purba: known_failure[<reason>]`, the top score of criteria 8 to 11.

**Found, not rated:**
- A blank line between a known failure comment and its `def` blocks each test of the file, as a tag comment does.
- With the comment, a test's two switches take two forms: a comment for a known failure, and `import purba` with a decorator for `skip_if`.

| what | link |
|---|---|
| the exact prompt | [`ratings/RATER_PROMPT.md`](https://github.com/kalonji-tools/purba/blob/60c7489ba93b75c835a83ee2538cbe5b79b0945b/proto/1383/ratings/RATER_PROMPT.md), with each change from the prompt of the 1347 rating |
| each rater's scores | [rater 1](https://github.com/kalonji-tools/purba/blob/60c7489ba93b75c835a83ee2538cbe5b79b0945b/proto/1383/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/60c7489ba93b75c835a83ee2538cbe5b79b0945b/proto/1383/ratings/rater2_scores.md), [rater 3](https://github.com/kalonji-tools/purba/blob/60c7489ba93b75c835a83ee2538cbe5b79b0945b/proto/1383/ratings/rater3_scores.md) |
| the letters | [`ratings/KEY.txt`](https://github.com/kalonji-tools/purba/blob/60c7489ba93b75c835a83ee2538cbe5b79b0945b/proto/1383/ratings/KEY.txt), a Latin square |
| the ported tests | [`benchmark/`](https://github.com/kalonji-tools/purba/tree/60c7489ba93b75c835a83ee2538cbe5b79b0945b/proto/1383/benchmark): `purba-decorator/` and `purba-comment/`, the dateutil test by two fresh porters ([`ratings/PORTER_PROMPT.md`](https://github.com/kalonji-tools/purba/blob/60c7489ba93b75c835a83ee2538cbe5b79b0945b/proto/1383/ratings/PORTER_PROMPT.md)); `oxitest/` and `pytest/` |
| the rules | [`rules/`](https://github.com/kalonji-tools/purba/tree/60c7489ba93b75c835a83ee2538cbe5b79b0945b/proto/1383/rules), with a `SWITCHES.md` for each form |
| the wheel | [`a23020a1`](https://github.com/kalonji-tools/purba/commit/a23020a198cb205fc5e062af952a8bddbdbcf9c9): `1d64c3a7`, with both forms of a known failure and `skip_if` |
| the red team | [`ratings/redteam.txt`](https://github.com/kalonji-tools/purba/blob/60c7489ba93b75c835a83ee2538cbe5b79b0945b/proto/1383/ratings/redteam.txt) |

**Changes to the scope:**
- The prompt asks each rater to break a test of loguru's file and mark it, since dateutil's parser cannot be fixed in the venv. "Fixes the bug" makes the dateutil assert hold.
- The port of the dateutil test to oxitest is the author's, not a fresh porter's.
- The wheel reads both forms, so each port's rules sheet alone set its form.

The person decides, and the rating does not.

Assisted-by: Claude:claude-opus-5-5
