# The blind rating of the registered tags. Never merge.

Three raters, each in a fresh context, scored three forms of purba beside pytest and oxitest: the table that registers each tag with its meaning, the line of a tag that the table does not hold, and the line of a tag with no meaning.
Each rater ran each version, ported from loguru's `test_add_option_format.py` and dateutil's `test_YMD_could_be_day`, and did each task of [the prompt](ratings/RATER_PROMPT.md).

**A round compares only with itself.**

## The three forms

5 is best. Each cell is the mean of the three raters, then each rater's score.

| form | the task | pytest | oxitest | purba |
|---|---|--:|--:|--:|
| the table that registers a tag | register `slow` with its meaning, tag a test, run by the tag, seed a failure | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | **4.00** (4 · 4 · 4) |
| the line of a tag that the table does not hold | misspell the tag `slwo`, run all, fix it from the line | 2.33 (2 · 3 · 2) | 2.67 (3 · 2 · 3) | wording 1: **4.00** (4 · 4 · 4)<br>wording 2: **5.00** (5 · 5 · 5) |
| the line of a tag with no meaning | empty the meaning, run all, fix it from the line | 1.00 (1 · 1 · 1) | 2.67 (3 · 2 · 3) | **5.00** (5 · 5 · 5) |

The two wordings of purba's line, as the raters met them:

```text
1  tests/test_add_option_format.py::test_progressive_format project error: the tag "slwo" is not in [tool.purba.tags]; the nearest is "slow"
2  tests/test_add_option_format.py::test_progressive_format project error: [tool.purba.tags] holds no tag "slwo"; did you mean "slow"?
```

Each rater scored wording 2 higher, under either letter: rater 1 met it as K, and raters 2 and 3 as M ([`ratings/KEY.txt`](ratings/KEY.txt)).

What decided each score, as the raters wrote it. A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.txt`](ratings/redteam.txt), [`ratings/probes/`](ratings/probes)).

- **The table.** pytest takes two edits, and `-m slow` selects 1 test (3 of 3). purba takes a third edit, `import purba`. Without it, `purba 'tag(slow)'` runs 0 cases, exit 2, and names no cause (raters 1 and 2) ✓. ty and pyright report `purba.tag` as unknown (3 of 3). oxitest's `-vv` prints a dot, not the name of the test (3 of 3).
- **The line of a tag that the table does not hold.** purba blocks only that test, names `slow`, and exits 4 (3 of 3) ✓. "did you mean" names the fix, and "the nearest is" leaves the reader to infer it (3 of 3). oxitest aborts the run, exit 3, and its hint `markers = ["slwo: <description>"]` registers the misspelling (3 of 3) ✓. pytest warns, runs the test, and exits 0 (3 of 3) ✓.
- **The line of a tag with no meaning.** purba names the file, the table and the tag, and refuses a meaning of spaces too (3 of 3) ✓. oxitest aborts for `"slow"`, but `"slow:"` and `"slow:   "` pass in silence, exit 0 (3 of 3) ✓. pytest prints nothing (3 of 3) ✓.

## What the round found that no form decides

- **A misspelled tag is unseen by a run that does not pick its test.** With `slwo` on the test, `purba 'tag(slow)'` runs 0 cases, exit 2, and names nothing (rater 3) ✓. oxitest's `-E 'mark(slow)'` runs nothing and exits 0 (raters 1 and 3) ✓.
- **A tag in a file with no `import purba`** gives the same silent `0 cases` by tag (raters 1 and 2) ✓. Rater 1 met `[foreign-decorator] the decorator purba.tag is not purba's` for it, and the probe's full run blocks each other test of the file, `did not load` ✓.

## The rest of the round

The seven criteria of the 1231 rating, word for word, as context. For both complexity rows, 5 is simplest.

| criterion | pytest | oxitest | purba |
|---|--:|--:|--:|
| readability | 4.00 | 3.00 | 3.33 |
| clarity | 4.00 | 5.00 | 3.00 |
| ease of use | 4.33 | 4.00 | 3.00 |
| complexity for the tester | 3.33 | 2.00 | 3.00 |
| complexity of the implementation | 2.00 | 1.67 | 3.00 |
| smallest test | 5.00 | 4.00 | 4.67 |
| fidelity | reference | 4.67 | 3.67 |

Each rater's own ranking, by its own weighting: rater 1 oxitest 3.57, pytest 3.50, purba 3.46; rater 2 pytest 4.10, purba 3.70, oxitest 3.55; rater 3 oxitest 3.73, purba 3.58, pytest 3.42.
Rater 1 adds that purba would come first if criteria 8 to 10 counted twice.
Against purba's port, all three raters counted one test for each case and a helper in place of `pytest.raises`, since purba has no parametrize and no way to expect a raise yet. A raise that stops reads as a `[second-path]` project error in 6 of the 9 tests of a raise (raters 1 and 2).

## Faults of this wheel and this kit, not of the forms

- The wheel ships no type stub, so ty and pyright report `purba.tag` as unknown (3 of 3).
- [`rules/TESTS.md`](rules/TESTS.md) says that a raised case exits 1. The wheel exits 4 ✓, as [a failed line quotes the last assert that did not hold](https://github.com/kalonji-tools/purba/blob/dfef8bf6/docs/decisions/a-failed-line-quotes-the-last-assert-that-did-not-hold-without-its-comments.md?plain=1#L16) says (rater 1). The sheet came from the 1231 rating.
- The port's `NOTES.md` lists three gaps of the rules, items 2, 3 and 5, that were fixed in `rules/TESTS.md` before the raters read it. It names two files of output that sit in [`ratings/porter/`](ratings/porter), not in a rater's folder (raters 1 and 2).
- The `RUN.md` of purba's port names `PURBA_WORDS`, so a rater could tell which runner prints two wordings.
- purba does not capture output, so loguru's default line printed in each smallest test (3 of 3).
- Rater 2 wrote that a full run of a file with no `import purba` exits 3. The probe exits 4.

## How it ran

| what | where |
|---|---|
| purba | `7971e447a537b5dd85ca2945000f8e3070058a9c` on this branch: `main` at `dfef8bf6`, with `@purba.tag`, the query term `tag(…)`, `[tool.purba.tags]` and its two project errors; `mise run build` on a clean detached checkout, a debug build |
| the venv | CPython 3.12.15, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0, python-dateutil at `a78cbd81` |
| purba's rules | [`rules/`](rules/): `TESTS.md` (not rated), `QUERY.md` (not rated), `TAGS.md` |
| the port | [`benchmark/purba/`](benchmark/purba), by a fresh context that read only `rules/` and the originals ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md)); 24 cases pass, `tag(smoke)` picks 4 |
| pytest and oxitest | [`benchmark/pytest/`](benchmark/pytest), [`benchmark/oxitest/`](benchmark/oxitest), unchanged from the 1231 rating at `6266c8a1`; dateutil registers `smoke` with no meaning, among 14 marks |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md.gz`](ratings/rater1_scores.md.gz) (gzipped, since it quotes two misspellings that the typos hook rewrites), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
| the probes | [`ratings/probes/`](ratings/probes): each line of the forms, and what pytest and oxitest print for the same tasks, before the raters ran; [`ratings/redteam.sh`](ratings/redteam.sh) after |
