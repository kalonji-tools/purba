# The blind rating of the four lines that refuse a tag, or a term of a tag. Never merge.

Three raters, each in a fresh context, scored the four lines of purba beside pytest and oxitest: a tag whose import is gone, a tag from a name, the same tag twice, and a query of a misspelled tag.
Each rater ran each version, ported from loguru's `test_add_option_format.py` and dateutil's `test_YMD_could_be_day`, and did each task of [the prompt](ratings/RATER_PROMPT.md).

**A round compares only with itself.**

## The four lines

5 is best. Each cell is the mean of the three raters, then each rater's score.

| line | the task | pytest | oxitest | purba |
|---|---|--:|--:|--:|
| a tag whose import is gone | delete the import, run all, fix it from the line; once for each way of the import | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | **5.00** (5 · 5 · 5) |
| a tag from a name | `SMOKE = "smoke"`, the tag from `SMOKE`, run by the tag, then all | 5.00 (5 · 5 · 5) | 1.00 (1 · 1 · 1) | **3.00** (3 · 3 · 3) |
| the same tag twice | the tag a second time under the first, run all | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | **3.33** (3 · 3 · 4) |
| a query of a misspelled tag | run by `smkoe`, fix the command from the line | 2.00 (2 · 2 · 2) | 1.00 (1 · 1 · 1) | wording 1: **4.33** (5 · 4 · 4)<br>wording 2: **5.00** (5 · 5 · 5) |

The lines of purba, as the raters met them ([`ratings/probes/forms.txt`](ratings/probes/forms.txt)):

```text
tests/test_internals.py::… project error: [foreign-decorator] the decorator purba.tag is not purba's; the file does not import purba
tests/test_internals.py::… project error: [foreign-decorator] the decorator tag is not purba's; the file does not import it from purba
tests/test_internals.py::… project error: purba cannot read the tag SMOKE; a tag is one string, such as @purba.tag("slow")
tests/test_internals.py::… project error: the tag "smoke" stands twice on the test
1  purba: invocation error: tag(smkoe) names no tag of [tool.purba.tags]; the nearest is smoke
2  purba: invocation error: [tool.purba.tags] holds no tag "smkoe"; did you mean "smoke"?
```

Raters 2 and 3 scored wording 2 higher, under either letter. Rater 1 scored both 5, and would pick wording 1 by a small margin, since it matches purba's other query errors ([`ratings/KEY.txt`](ratings/KEY.txt)).

What decided each score, as the raters wrote it. A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.txt`](ratings/redteam.txt), [`ratings/probes/`](ratings/probes)).

- **A tag whose import is gone.** purba blocks only the 4 tagged tests, 20 pass, exit 4, and the line was enough in both ways of the import (3 of 3) ✓. pytest and oxitest stop the whole run on a `NameError` (3 of 3) ✓. oxitest's `oxi` is an alias that its line does not give (raters 2 and 3). With `from oxitest import mark`, the run passes and `mark(smoke)` picks 0 tests, exit 0 (3 of 3) ✓.
- **A tag from a name.** purba's line was enough to fix it (3 of 3) ✓. Each rater scored it 3, because `purba 'tag(smoke)'` then prints `0 cases`, exit 2, and no reason (3 of 3) ✓, and because purba takes only a literal (rater 1). pytest runs `@getattr(pytest.mark, SMOKE)` and picks it (3 of 3) ✓. oxitest drops the mark in silence, exit 0 (3 of 3) ✓.
- **The same tag twice.** purba's line was enough to fix it (3 of 3) ✓. Raters 1 and 2 scored it under the silent runners, and rater 3 level with them, since a harmless repeat blocks the tests (3 of 3). The line holds no line number (rater 2).
- **A query of a misspelled tag.** purba names the nearest tag and exits 3 (3 of 3) ✓. Wording 2 quotes both words and reads as a fix; wording 1 does not quote `smoke` (raters 2 and 3). pytest exits 5 with `0 selected` and no hint (3 of 3) ✓. oxitest runs nothing and exits 0 (3 of 3) ✓.

## What the round found that no line decides

- **A run by a tag whose tests are refused names nothing.** With the tag from a name, or with its import gone, `purba 'tag(smoke)'` prints `0 cases`, exit 2 (3 of 3) ✓. The line that names the fault prints only in a run that picks the test.
- **Each wording names a tag that is far from the query's.** With `smoke` alone registered, `tag(xyzzy)` gives `the nearest is smoke` and `did you mean "smoke"?` (rater 1) ✓.
- **A query with two misspelled tags names only the first** (rater 1) ✓.
- **"the decorator purba.tag is not purba's" reads as a contradiction** (3 of 3), unscored.

## The rest of the round

The seven criteria of the 1231 rating, word for word, as context. For both complexity rows, 5 is simplest.

| criterion | pytest | oxitest | purba |
|---|--:|--:|--:|
| readability | 4.00 | 3.00 | 3.00 |
| clarity | 3.67 | 4.67 | 4.00 |
| ease of use | 4.67 | 4.00 | 3.00 |
| complexity for the tester | 3.00 | 2.00 | 3.33 |
| complexity of the implementation | 2.00 | 1.33 | 3.00 |
| smallest test | 5.00 | 4.00 | 4.33 |
| fidelity | reference | 5.00 | 4.00 |

Each rater's own ranking, by its own weighting: rater 1 pytest 3.82, purba 3.70, oxitest 3.20; rater 2 pytest 3.59, purba 3.54, oxitest 2.82; rater 3 pytest 3.82, purba 3.69, oxitest 3.20.
Rater 1 adds that purba would come first if the tag criteria weighed more.
All three raters counted purba's port long, 244 lines, with one function for each case and a try/except in place of `pytest.raises`, since purba has no parametrize and no way to expect a raise yet.

## Faults of this wheel and this kit, not of the lines

- The prompt says that loguru's file holds 9 tests. It holds 8 functions and 20 items (rater 3) ✓. The count came from the 1231 rating.
- The wheel ships no type stub, so ty and pyright report `purba.tag` as unknown (3 of 3).
- purba does not capture output, so loguru's default line printed in each smallest test (3 of 3).
- A passing run of one file deletes `.purba/failed.q` while 4 tests of another file stay blocked, and `purba @.purba/failed.q` then exits 3 (rater 1) ✓. This branch does not change `failed.q`.
- The `NOTES.md` of the oxitest port says that ty and pyright are clean. pyright reports 2 errors in `tests/test_internals.py`, as it does on the original (raters 1 and 2).
- The `RUN.md` of purba's port names `PURBA_WORDS`, so a rater could tell which runner prints two wordings.

## How it ran

| what | where |
|---|---|
| purba | `7cd27d33` on this branch: `main` at `191493ef`, with the tag of the 1333 rating and the four lines; `mise run build` on a clean detached checkout, a debug build |
| the venv | CPython 3.12.15, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0, python-dateutil at `a78cbd81` |
| purba's rules | [`rules/`](rules/): `TESTS.md` (not rated), `QUERY.md` (not rated), `TAGS.md`; the row of a raised case in `TESTS.md` was fixed to exit 4 before the porter read it |
| the port | [`benchmark/purba/`](benchmark/purba), by a fresh context that read only `rules/` and the originals ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md)); 24 cases pass, `tag(smoke)` picks 4; its `NOTES.md` lists 8 gaps of the rules, which stay unfixed |
| pytest and oxitest | [`benchmark/pytest/`](benchmark/pytest), [`benchmark/oxitest/`](benchmark/oxitest), unchanged from the 1333 rating at `f37c73c4` |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
| the probes | [`ratings/probes/`](ratings/probes): each line of purba, and what pytest and oxitest print for the same tasks, before the raters ran; [`ratings/redteam.sh`](ratings/redteam.sh) after |
