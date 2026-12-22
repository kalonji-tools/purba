## Resolved

The rating is on [`proto/rating-tag-comment` at `f3c6769a`](https://github.com/kalonji-tools/purba/tree/f3c6769ac5e0b0673be2611eacbccef3e87e0c99/proto/1347), which is never merged. It was built from `6e220ffb` of [the pull request of the tag](https://github.com/kalonji-tools/purba/pull/1345). [`README.md`](https://github.com/kalonji-tools/purba/blob/f3c6769ac5e0b0673be2611eacbccef3e87e0c99/proto/1347/README.md) holds the report.

**A round compares only with itself.**

5 is best. Each cell is the mean of three raters, then each rater's score.

| criterion | pytest | oxitest | decorator | comment |
|---|--:|--:|--:|--:|
| 8. put a tag on a test | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | **4.00** (4 · 4 · 4) |
| 9. two tags on one test | 5.00 (5 · 5 · 5) | 3.33 (3 · 4 · 3) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |
| 10. a misspelled tag | 2.67 (3 · 3 · 2) | 2.67 (3 · 2 · 3) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 11. a misspelled form | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 4.00 (5 · 4 · 3) |
| 12. what a type checker sees | 2.67 (3 · 3 · 2) | 2.67 (3 · 3 · 2) | **4.00** (4 · 4 · 4) | 1.00 (1 · 1 · 1) |

```text
decorator  @purba.tag("smoke")
comment    # purba: tag[smoke]
```

- **The sum of criteria 8 to 12, per rater:** the decorator 20 · 20 · 20, the comment 19 · 18 · 17. Without criterion 12, the decorator 16 · 16 · 16, the comment 18 · 17 · 16.
- **Criterion 12 is one that only the decorator can score on.** ty and pyright flag `@purba.tag(1)` and `purba.tga`, and purba refuses both before any test runs ([`ratings/probes/tasks.txt`](https://github.com/kalonji-tools/purba/blob/f3c6769ac5e0b0673be2611eacbccef3e87e0c99/proto/1347/ratings/probes/tasks.txt)). A checker adds only that it warns in the editor, before a run. The person asked why it is a criterion.
- **Put a tag on a test.** The decorator needs `import purba` too (3 of 3). Without it, each test of the file is blocked, since the module does not load.
- **A misspelled form.** The comment's line names the right form, `a tag reads # purba: tag[<word>]`, and blocks only that test. A misspelled prefix, such as `# pruba: tag[smoke]`, drops the tag in silence: each test passes, and `tag(smoke)` picks 3 of 4 (3 of 3).
- **The rest of the round.** Each rater ranked the comment above the decorator overall. Readability and clarity carry that lead, and they differ by porter: the two ports of purba come from two porters.

**The person chose:** the comment, `# purba: tag[<word>]`.

**Found, not rated:**
- A blank line between a tag comment and its `def` blocks each test of the file, as a suppression above no test does.
- A malformed `# purba:` comment blocks its test in a run of all, and not in a run by the tag.
- A new tag before the table holds it gets `did you mean "smoke"?`, and no word on the table.
- A check of a misspelled `# purba:` prefix, as `name-near` checks a name near `test`, would close the silent drop. No one rated it, and the spec of the rebuild decides it.

| what | link |
|---|---|
| the exact prompt | [`ratings/RATER_PROMPT.md`](https://github.com/kalonji-tools/purba/blob/f3c6769ac5e0b0673be2611eacbccef3e87e0c99/proto/1347/ratings/RATER_PROMPT.md), with each change from the prompt of the 1341 rating |
| each rater's scores | [rater 1](https://github.com/kalonji-tools/purba/blob/f3c6769ac5e0b0673be2611eacbccef3e87e0c99/proto/1347/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/f3c6769ac5e0b0673be2611eacbccef3e87e0c99/proto/1347/ratings/rater2_scores.md), [rater 3](https://github.com/kalonji-tools/purba/blob/f3c6769ac5e0b0673be2611eacbccef3e87e0c99/proto/1347/ratings/rater3_scores.md) |
| the letters | [`ratings/KEY.txt`](https://github.com/kalonji-tools/purba/blob/f3c6769ac5e0b0673be2611eacbccef3e87e0c99/proto/1347/ratings/KEY.txt), a Latin square |
| the ported tests | [`benchmark/`](https://github.com/kalonji-tools/purba/tree/f3c6769ac5e0b0673be2611eacbccef3e87e0c99/proto/1347/benchmark): `purba-decorator/`, the port of the 1341 rating; `purba-comment/`, by a fresh porter; `oxitest/` and `pytest/` |
| the rules | [`rules/`](https://github.com/kalonji-tools/purba/tree/f3c6769ac5e0b0673be2611eacbccef3e87e0c99/proto/1347/rules), with a `TAGS.md` for each form |
| the wheel | [`68d1a47d`](https://github.com/kalonji-tools/purba/commit/68d1a47dea461a2b06085e6c60a3e08b0674017a): `6e220ffb`, and the comment `# purba: tag[<word>]` |
| the red team | [`ratings/redteam.txt`](https://github.com/kalonji-tools/purba/blob/f3c6769ac5e0b0673be2611eacbccef3e87e0c99/proto/1347/ratings/redteam.txt) |

**Changes to the scope:**
- Criterion 11, a misspelled form of the tag, joins the tasks that the scope named.
- The prompt names ty 0.0.113 by its path, since the `ty` on the PATH was 0.0.99.
- The wheel reads both forms, so each port's rules sheet alone set its form. Rater 2 noticed.

The person decides, and the rating does not.

Assisted-by: Claude:claude-opus-5-5
