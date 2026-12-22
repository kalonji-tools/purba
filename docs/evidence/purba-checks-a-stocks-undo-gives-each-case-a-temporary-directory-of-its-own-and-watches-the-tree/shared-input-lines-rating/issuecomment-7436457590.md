## Resolved

**Raters who know nothing of the design score the form's lines highest on both new rows: a shared file with an undo 5.00, two leaks 4.33.** pytest scores 4.00 and 3.00, oxitest 2.00 and 2.00. Two raters rank the form first overall; one ranks pytest first by a hair, and the form first when the two rows count twice.

The rating is [`proto/case-and-fixtures` at `b003f0d2`](https://github.com/kalonji-tools/purba/tree/b003f0d244250f6454c66b518cc36b6d68ebb78f/prototypes/1015-form/rating-1438), from `88626b73`. It is never merged. [Its README](https://github.com/kalonji-tools/purba/blob/b003f0d244250f6454c66b518cc36b6d68ebb78f/prototypes/1015-form/rating-1438/README.md) holds the report. The originals are loguru's `test_add_option_format.py` and a cut of dogpile.cache's `test_dbm_backend.py`, whose files every class shares. Three raters in fresh contexts, with shuffled letters ([KEY](https://github.com/kalonji-tools/purba/blob/b003f0d244250f6454c66b518cc36b6d68ebb78f/prototypes/1015-form/rating-1438/ratings/KEY.txt)).

| criterion | pytest | oxitest | form |
|---|--:|--:|--:|
| 8, a shared file with an undo | 4.00 (4 · 4 · 4) | 2.00 (2 · 2 · 2) | **5.00** (5 · 5 · 5) |
| 9, two leaks | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | **4.33** (4 · 5 · 4) |

What decided it ([README L18-L24](https://github.com/kalonji-tools/purba/blob/b003f0d244250f6454c66b518cc36b6d68ebb78f/prototypes/1015-form/rating-1438/README.md#L18-L24)):

- **form**: the case that overwrote `seed` fails and names `restore`'s line; the cases after it on that stock are blocked; a leftover file fails its case, named and kept; a `Checkpoints` stock with no `Fingerprints` is refused before the run. Exit 1 each time.
- **pytest** checks the undo only where the tester writes the check, and says nothing of a leftover file (exit 0).
- **oxitest** turns the tester's undo check into a notice after the summary (exit 0). Under the overwrite, the run exits 1 only because a later test fails. A leftover file is silent.

A fresh probe re-ran each of these claims, with a `TMPDIR` of its own ([redteam.txt](https://github.com/kalonji-tools/purba/blob/b003f0d244250f6454c66b518cc36b6d68ebb78f/prototypes/1015-form/rating-1438/ratings/redteam.txt)). All hold.

Each rater found the same two gaps in the form's lines ([README L26-L29](https://github.com/kalonji-tools/purba/blob/b003f0d244250f6454c66b518cc36b6d68ebb78f/prototypes/1015-form/rating-1438/README.md#L26-L29)):

- a changed stock does not say what changed (the key `seed`);
- a leftover file names the case, not the fixture that wrote it, nor its line.

The form pays in complexity for the tester (2.00 against pytest's 4.00) and in fidelity (3.67 against oxitest's 4.67): its port moved the dbm file to the temporary directory and dropped `setup_class` ([README L31-L51](https://github.com/kalonji-tools/purba/blob/b003f0d244250f6454c66b518cc36b6d68ebb78f/prototypes/1015-form/rating-1438/README.md#L31-L51)).

`FORM.md` gains the rules of #1437's runner in this commit: the `Fingerprints` a `Checkpoints` stock needs, the block, a `TMPDIR` per case and the watched folder.

Unmeasured, and faults of this kit ([README L53-L63](https://github.com/kalonji-tools/purba/blob/b003f0d244250f6454c66b518cc36b6d68ebb78f/prototypes/1015-form/rating-1438/README.md#L53-L63)): the form's port kept its dbm file in the shared system `/tmp`, so the raters' runs could reach one file; the probes above ran isolated. The form has no step at the end of a run, so a seeded file stays. A stock's dirty mark lasts one run. Rows 1 to 7 were not re-probed.
