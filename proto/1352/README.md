# The blind rating of the line of a misspelled `# purba:` prefix, and of a registered tag that no test carries. Never merge.

Three raters, each in a fresh context, scored two lines of purba, each in two wordings, beside pytest and oxitest: a tag whose `# purba:` prefix is misspelled, and a tag that `[tool.purba.tags]` registers and that no test carries.
Each rater ran each version, ported from loguru's `test_add_option_format.py` and dateutil's `test_YMD_could_be_day`, and did each task of [the prompt](ratings/RATER_PROMPT.md).

**A round compares only with itself.**

## The two lines

5 is best. Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).

| line | the task | pytest | oxitest | purba |
|---|---|--:|--:|--:|
| a misspelled prefix | swap two letters of the runner's name before the tag, run all, then by the tag; fix it from the line | 4.33 (4 · 4 · 5) | 2.33 (2 · 2 · 3) | wording 1: **3.00** (3 · 3 · 3)<br>wording 2: **3.00** (3 · 3 · 3) |
| a registered tag that no test carries | remove the tag from each test, run all, then one file; fix it from the line | 2.00 (2 · 2 · 2) | 1.33 (1 · 1 · 2) | wording 1: **4.67** (5 · 5 · 4)<br>wording 2: **4.67** (5 · 5 · 4) |

The lines of purba, as the raters met them ([`ratings/probes/tasks.txt`](ratings/probes/tasks.txt)):

```text
1  tests/test_internals.py::test_YMD_could_be_day_with_month project error: line 7 starts # pruba:, and a tag reads # purba: tag[<word>]
2  tests/test_internals.py::test_YMD_could_be_day_with_month project error: line 7 starts # pruba:; did you mean # purba: tag[smoke]?
1  pyproject.toml project error: smoke under [tool.purba.tags] is a tag that no test carries
2  pyproject.toml project error: no test carries the tag "smoke" of [tool.purba.tags]
```

Each rater scored the two wordings the same on both lines. On the line of a prefix, raters 1 and 2 call wording 2 the ready or the more direct fix, and rater 3 says that wording 1 "gives the template, not the exact text".

What decided each score, as the raters wrote it. A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.txt`](ratings/redteam.txt), [`ratings/probes/tasks.txt`](ratings/probes/tasks.txt)).

- **A misspelled prefix.** purba blocks only that test, 23 run, exit 4, and the line was enough in both wordings (3 of 3) ✓. Each rater held purba at 3 because `purba 'tag(smoke)'` then prints `3 cases: 3 passed` and exits 0, so the test drops out of a run by its tag with no line (3 of 3) ✓. pytest stops the whole run on a `NameError`, under `-m smoke` too, exit 2 (3 of 3) ✓. oxitest stops the whole run on a `NameError`, exit 3, and `-E 'mark(smoke)'` collects 0 items and exits 0 (3 of 3) ✓.
- **A registered tag that no test carries.** purba prints the line, runs every test, and exits 4; a run of one file prints nothing, as the rules say (3 of 3) ✓. Each rater fixed it from the line alone, in both wordings (3 of 3). pytest and oxitest print nothing and exit 0 (3 of 3) ✓.

## What the round found that no line decides

- **A run by a tag drops a test whose tag comment has a fault, and exits 0** (3 of 3) ✓. Each rater named this as the weak point of purba's criterion 8.
- **`purba 'tag(smoke)'`, with `smoke` on no test, exits 4, where `QUERY.md` says that a term that names nothing exits 3** (3 of 3, and the porter) ✓. `smoke` is registered, so the term names a tag; the 4 comes from the line of the table. A query that reaches one file leaves the table unjudged, and gives `0 cases`, exit 2 ✓. The rules sheet does not say this.
- **The port's `pyproject.toml`, copied into a new project, turned a passing run into exit 4** (rater 2), since the new project carried no `smoke`.

## The rest of the round

The seven criteria of the 1231 rating, word for word, as context. For both complexity rows, 5 is simplest.

| criterion | pytest | oxitest | purba |
|---|--:|--:|--:|
| readability | 4.00 | 3.33 | 3.00 |
| clarity | 3.67 | 4.33 | 3.33 |
| ease of use | 4.67 | 4.00 | 2.67 |
| complexity for the tester | 3.00 | 2.00 | 3.00 |
| complexity of the implementation | 2.33 | 1.67 | 3.33 |
| smallest test | 5.00 | 4.00 | 4.00 |
| fidelity | reference | 5.00 | 4.00 |

Each rater's own ranking, by its own weighting: rater 1 pytest 3.59, purba 3.53, oxitest 2.82; rater 2 pytest 3.71, purba 3.45, oxitest 3.08; rater 3 pytest 3.95, oxitest 3.70, purba 3.15.
Raters 1 and 2 ranked purba above oxitest, and rater 3 below it.

## Faults of this wheel and this kit, not of a form

No fresh probe checked these.

- A failed check of a regex prints `expected  is not None (NoneType)`, and not the message that it searched (3 of 3).
- A failed assert shows no line number, and `purba --help` reads `--help` as a query (rater 2).
- The ⚠ line of a private name does not show a read inside a helper (rater 3, and the porter).
- purba captures no output, so loguru's default line printed in each smallest test (raters 1 and 3).
- The porter split the dateutil test into 4, so `tag(smoke)` picks 4 cases where pytest's `-m smoke` picks 1 (3 of 3).
- oxitest's `NOTES.md`, from the 1341 rating, says that pyright is clean, and pyright reports 2 errors in `test_internals.py` (3 of 3).
- The rules sheets hold no suppression, so no rater met the line of a misspelled prefix of a suppression.
- Rater 3 wrote one file outside its folder, and removed it.

## How it ran

| what | where |
|---|---|
| purba | `46dda577` on this branch: the prototype of the comment at `68d1a47d`, with the two lines and `PURBA_WORDS=1\|2`; `maturin build` on a clean checkout, a debug build |
| the venv | CPython 3.12.15, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0, python-dateutil at `a78cbd81`; ty 0.0.113 |
| purba's rules | [`rules/`](rules): `TESTS.md` and `QUERY.md` of the 1347 rating, and `TAGS.md`, the comment's sheet of the 1347 rating with the two rules of these lines |
| the ports | [`benchmark/purba/`](benchmark/purba), by a fresh context that read only `rules/` and the originals ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md)); it passes 24 cases, and `tag(smoke)` picks 4 |
| pytest and oxitest | [`benchmark/pytest/`](benchmark/pytest), [`benchmark/oxitest/`](benchmark/oxitest), unchanged from the 1347 rating |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
| the probes | [`ratings/probes/tasks.txt`](ratings/probes/tasks.txt), each version under criteria 8 and 9 before the raters ran; [`ratings/redteam.sh`](ratings/redteam.sh) after |
