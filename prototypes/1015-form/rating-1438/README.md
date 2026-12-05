# The blind rating of the lines that name a case that changed a shared input. Never merge.

Three raters, each in a fresh context, scored the form beside pytest and oxitest.
The form's runner is the one of #1437: it checks a stock's undo, gives each case a temporary directory of its own, and watches the folder the run starts in.
Each rater ran each version, ported from loguru's `test_add_option_format.py` and dogpile.cache's `test_dbm_backend.py`, and did each task of [the prompt](ratings/RATER_PROMPT.md).

**A round compares only with itself.**

## The two rows that rate the change

5 is best. Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).

| criterion | the task | pytest | oxitest | form |
|---|---|--:|--:|--:|
| 8, a shared file with an undo | seed the dbm file, undo each added key, check the undo; then remove what lets the version check it | 4.00 (4 · 4 · 4) | 2.00 (2 · 2 · 2) | **5.00** (5 · 5 · 5) |
| 9, two leaks | (a) a test overwrites `seed`, which the undo does not put back; (b) a fixture leaves `leftover.txt` | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | **4.33** (4 · 5 · 4) |

What decided each score, as the raters wrote it. A ✓ marks a claim that a fresh probe confirmed, in a copy of rater 3's work with a `TMPDIR` of its own ([`ratings/redteam.txt`](ratings/redteam.txt), [`ratings/redteam.sh`](ratings/redteam.sh)).

- **form, leak (a)**: `test_overwrite_seed (tests/test_dbm_backend.py:141) left the stock DbmFile changed: after its restore (tests/test_dbm_backend.py:57) …`, and `⊘ test_seed_is_one  blocked: the stock DbmFile is dirty since test_overwrite_seed …`, exit 1 ✓ (3 of 3).
- **form, leak (b)**: `the case made or changed leftover.txt, which is kept`, exit 1 ✓ (3 of 3).
- **form, no `Fingerprints`**: every case of the stock is refused before the run: `offers Checkpoints and no Fingerprints, so nothing can tell whether its restore restored it` ✓ (3 of 3).
- **pytest** checks the undo only where the tester writes the check: `ERROR at teardown of test_overwrite_seed`, exit 1 ✓. Without it, the run is silent (3 of 3). Leak (b) is silent, exit 0 ✓ (3 of 3).
- **oxitest** turns the same check into a notice after the summary, and exits 0 ✓ (3 of 3). Under leak (a), the run exits 1 only because the later test fails; the culprit is named in the notice ✓. Leak (b) is silent, exit 0 ✓ (3 of 3).

Each rater found the same two gaps in the form's lines, and no row scored them apart:

- **A changed stock does not say what changed**: the line names the case and `restore`'s line, not the key `seed` ✓ (3 of 3).
- **A leftover file names the case, not the fixture that wrote it**, nor its line ✓ (3 of 3).

## The rest of the round

Criteria 1 to 7 of the 1430 rating, word for word. For both complexity rows, 5 is simplest.

| criterion | pytest | oxitest | form |
|---|--:|--:|--:|
| readability | 4.00 | 3.00 | 4.00 |
| clarity | 3.33 | 4.33 | 4.33 |
| ease of use | 4.00 | 3.00 | 4.00 |
| complexity for the tester | 4.00 | 2.67 | 2.00 |
| complexity of the implementation | 3.00 | 2.00 | 2.00 |
| smallest test | 5.00 | 4.00 | 5.00 |
| fidelity | reference | 4.67 | 3.67 |

Each rater's own ranking, by its own weighting:

- rater 1: form 3.88, pytest 3.68, oxitest 2.95 (rows 8 and 9 weigh 12.5 % each); "if you weigh shared state lightly, the original wins"
- rater 2: form 4.09, pytest 3.70, oxitest 2.91 (rows 8 and 9 count twice)
- rater 3: pytest 3.88, form 3.78, oxitest 3.22 (equal weights); with rows 8 and 9 counted twice, form 4.27, pytest 3.6, oxitest 2.91

The form loses fidelity (3.67) where its port moved the dbm file from the working folder to the temporary directory, dropped `setup_class`, and added `match=` to a `raises` (3 of 3).

## Faults of this runner and this kit, not of a form

No fresh probe checked these, unless marked.

- The form's port reads `tempfile.gettempdir()` at import, so its dbm file sits in the system temporary directory: three raters' runs could reach one file (raters 1, 2 and 3). Rater 1 ran with a `TMPDIR` of its own; the probes above did too.
- The form has no step at the end of a run, so a file a stock seeds stays after it (raters 1, 2 and 3; the form's porter). `FORM.md` says nothing of code at import, nor of where a stock's file may live (rater 2; the porter).
- The dirty mark of a stock lasts one run: the next run checkpoints the changed file and is not blocked (the porter).
- pytest 9 never calls dogpile's nose-style module `teardown()`, so the original leaves `test_<hexversion>.db.db` and its lock in the working folder (raters 1, 2 and 3; the oxitest porter) ✓ when the kit was cut.
- oxitest collects no test that a class inherits, and says `collected 0 items`, exit 0 (the oxitest porter); a `FrozenProxy` of a `str` fails `os.path.normpath` (the oxitest porter, raters 1, 2 and 3).
- `cases.py` still carries the switch between the two variants of the 1430 rating; this rating ran the variant `nest`, as `FORM.md` describes.
- The loguru file's oxitest port comes from the 1430 rating; the form's porter ported both files fresh.

## How it ran

| what | where |
|---|---|
| the form | `run.py`, `cases.py` and `FORM.md` of this folder's parent at this commit; `FORM.md` gained the rules of #1437's runner in this commit |
| the venv | CPython 3.12.15, pytest 9.2.0, pytest-mock 3.17.0, oxitest 4.0.0, loguru 0.8.0, dogpile.cache 1.5.1 at `dc9f4233`; pyright and ty through `uvx` |
| the originals | [`benchmark/pytest/`](benchmark/pytest): loguru's file at `28349be3`, and dogpile.cache's `tests/cache/test_dbm_backend.py` L1-L81 and L120-L123 with `dogpile/testing/fixtures.py` L29-L50, L93-L99 and L113-L124 inlined, at `dc9f4233` |
| the ports | [`benchmark/form/`](benchmark/form), by one fresh context that read only the form's rules ([`ratings/PORTER_PROMPT_form.md`](ratings/PORTER_PROMPT_form.md)); [`benchmark/oxitest/`](benchmark/oxitest), loguru's port from the 1430 rating, and dogpile's by a fresh context ([`ratings/PORTER_PROMPT_oxitest.md`](ratings/PORTER_PROMPT_oxitest.md)); each passes 28 |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
| the probes | [`ratings/redteam.sh`](ratings/redteam.sh) after the raters, in fresh copies of rater 3's work ([`ratings/redteam.txt`](ratings/redteam.txt)) |
