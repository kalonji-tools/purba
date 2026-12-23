# The blind rating of the name that purba gives for a word that it does not know: five rules on a tie, and four metrics. Never merge.

Three raters, each in a fresh context, scored the report of each version on each seed, beside pytest and oxitest.
Each version is a wheel of purba built from this branch, with one change: one finder gives the name nearest to a word at each of the fourteen sites, and the build picks its metric and its rule on a tie ([`crates/errors/src/near.rs`](../../crates/errors/src/near.rs), [`ratings/build-wheels.sh`](ratings/build-wheels.sh)).
Each version runs the same port of loguru's `test_add_option_format.py`.
Each rater seeded each fault alone, as [the prompt](ratings/RATER_PROMPT.md) says.

**A round compares only with itself.**

## The versions

The lines are those of [`ratings/probe.txt`](ratings/probe.txt).

The tie axis runs rustc's edits, and seed 1 alone: `db` takes `user2, user3, user1`, and a test writes `use(db, user4="d")`.

| version | the end of the line of seed 1 |
|---|---|
| first as read | `did you mean user2?` |
| sorts first | `did you mean user1?` |
| sorts last | `did you mean user3?` |
| each tied name | `did you mean user2, user3 or user1?` |
| no name | `db takes user2, user3, user1` |

Each line starts `use(db, …) gives user4, which is no parameter of db (line 156):`, and the run blocks `test_db` alone, with exit 4.

The metric axis runs the rule "first as read".

| version | seed 0, the port as it is | seed 2, `def toast_bread(slices)` | seed 3, `def tset_bread()` | seed 4, `# purba: tag[slwo]` |
|---|---|---|---|---|
| ratio ≥ 0.6 | `[name-near] reset_logger is not a test, and its name is near the prefix test`, exit 4 | that line, and the same of `toast_bread` | that line, and the same of `tset_bread` | that line, and `holds no tag "slwo"; did you mean "slow"?` |
| rustc's edits | 20 passed, exit 0 | 20 passed, exit 0 | the line of `tset_bread`, exit 4 | `holds no tag "slwo"; did you mean "slow"?` |
| CPython's weighted edits | the line of `reset_logger`, exit 4 | that line, and that of `toast_bread` | the line of `reset_logger` alone | that line, and `holds no tag "slwo"` |
| clang's edits | 20 passed, exit 0 | 20 passed, exit 0 | 20 passed, exit 0 | `holds no tag "slwo"` |

`reset_logger` is [loguru's conftest, L154](https://github.com/Delgan/loguru/blob/28349be3cd740867bc947eef741c69370ca45735/tests/conftest.py#L154), at the top of the port.
`main` at `f1fcc80f` passes the port as it is, leaves `toast_bread`, refuses `tset_bread`, names `slow`, and on the tie says `did you mean user3?` ([`ratings/probe-main.txt`](ratings/probe-main.txt)).

## The scores

The only criterion is criterion 8, what the report tells, scored on each seed. 5 is best.
Each cell is the mean of the three raters, then each rater's score in the order rater 1 · rater 2 · rater 3 ([`ratings/KEY.txt`](ratings/KEY.txt)).
On seeds 1 and 4, pytest and oxitest ran a fault that each rater wrote for them.

| tie axis | seed 1 |
|---|--:|
| pytest | 2.33 (2 · 2 · 3) |
| oxitest | 3.67 (4 · 3 · 4) |
| first as read | 2.67 (3 · 3 · 2) |
| sorts first | 2.67 (3 · 3 · 2) |
| sorts last | 2.67 (3 · 3 · 2) |
| each tied name | 5.00 (5 · 5 · 5) |
| no name | 4.67 (4 · 5 · 5) |

| metric axis | seed 0 | seed 2 | seed 3 | seed 4 |
|---|--:|--:|--:|--:|
| pytest | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 1.00 (1 · 1 · 1) | 3.00 (3 · 3 · 3) |
| oxitest | 5.00 (5 · 5 · 5) | 2.00 (2 · 2 · 2) | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) |
| ratio ≥ 0.6 | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) |
| rustc's edits | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| CPython's weighted edits | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | 2.33 (2 · 3 · 2) |
| clang's edits | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 1.00 (1 · 1 · 1) | 3.33 (3 · 4 · 3) |

Rater 2 checked by `diff` that the nine purba versions hold the same files.
On the tie axis, the three rules that pick one name got the same score from each rater (3 of 3).

## Strong and weak points

The tie axis:

- **The five versions.** Strong: one line names the fixture, the wrong name and line 156, and only `test_db` is blocked (3 of 3). Where one name is nearest, each gives it alone: `did you mean user1?` for `usr1` (rater 3), `did you mean password?` (rater 1); rater 2 probed it on "no name" alone.
- **each tied name.** Strong: it names exactly the tied names, as a fix (3 of 3). On a tie of two it names two, `did you mean user2 or user1?` (rater 1), and a far parameter `connection_timeout` stays out of the list (rater 2). Weak: none seen on this seed (raters 2 and 3).
- **no name.** Strong: the list holds the name that the tester meant, and picks none (3 of 3). Weak: the list is each parameter, and it does not mark the near ones (3 of 3): `db takes user2, user3, user1, connection_timeout` (rater 2), `acct takes host, user2, admin, user1` (rater 1).
- **first as read, sorts first, sorts last.** Weak: each picks one of three names that are as near (3 of 3), and does not say that it picks (rater 3). The pick does not follow the digit that the tester typed: `user0` gives the same name as `user4` (rater 2).

The metric axis:

- **rustc's edits.** Strong: it refuses nothing on seeds 0 and 2, refuses `tset_bread`, and names `slow` (3 of 3); it also refuses `tst_bread` (rater 3). Weak: the line of `tset_bread` names no line of the file and does not name `test_bread` (3 of 3).
- **clang's edits.** Strong: it refuses nothing on seeds 0 and 2 (3 of 3), and refuses `tst_bread` (rater 3). Weak: it runs on past `tset_bread` with no word, and names no tag for `slwo` (3 of 3).
- **ratio ≥ 0.6.** Strong: it refuses `tset_bread` and names `slow` (3 of 3). Weak: it refuses `reset_logger` on every run, so no run of the port exits 0, and it refuses the helper `toast_bread` (3 of 3).
- **CPython's weighted edits.** Weak: it refuses `reset_logger` and `toast_bread`, runs on past `tset_bread`, and names no tag for `slwo` (3 of 3). It misses `tets_bread` too (rater 1), and refuses `tst_bread` (rater 3).
- **The four metrics.** Each refuses the helpers `best_guess` and `latest_value` (rater 1). [`ratings/probe-helpers.txt`](ratings/probe-helpers.txt) checks it on each wheel: `main` refuses `best_guess` too, and refuses no `latest_value`. Each cutoff grows with the length of the word, and `latest` is two edits from `test`.

pytest and oxitest:

- **pytest.** Strong: it refuses no correct code (3 of 3). Weak: it runs on past `tset_bread` with no word (3 of 3). Each rater's fault of seed 1, `@pytest.mark.parametrize("user4", ["d"])` on a test of a fixture that takes `user2`, `user3` and `user1`, stops the collection with `function uses no argument 'user4'`, and names no line and no parameter (3 of 3). Each rater's fault of seed 4, `@pytest.mark.slwo` with `slow` and `network` registered, warns `is this a typo?` with exit 0, and names no mark (3 of 3).
- **oxitest.** Its strict mode refuses each function that is not a test as `module-level-def`, with its line, and runs no test: the helper of seed 2 and the typo of seed 3 get the same words (3 of 3). Seed 1: `oxi.partial(DbCase, user4="d")` lists the valid fields in a traceback through the runner (raters 1 and 3); `user4: oxi.Fixture[str]` gives `did you mean 'user2'?`, one pick on a tie (rater 2, and a probe of rater 3). Seed 4: `@oxi.mark.slwo` gets a hint to register `slwo` (3 of 3).

Rough edges, not scored: the lines of `[name-near]` and of a tag name no line of the file, where that of `use` does (raters 2 and 3). purba writes `.purba/failed.q` in the folder after a blocked case (raters 2 and 3). oxitest's notes put the fixture in `tests/__fixtures__.py`, where the file is `tests/loguru/__fixtures__.py` (rater 1).

## How it ran

| what | where |
|---|---|
| the runner | purba at [`689fd9fb`](../../crates/errors/src/near.rs): `main` at `f1fcc80f`, with one finder in `purba-errors` at the fourteen sites; `PURBA_NEAR_METRIC` and `PURBA_NEAR_TIE` pick the build |
| the wheels | eight, built at `e7392bdc` from a clean tree ([`ratings/build-wheels.sh`](ratings/build-wheels.sh)); "rustc's edits, first as read" is one wheel, in both axes, with a letter in each |
| the ports | [`ports/`](ports): purba's is that of [the rating of a reset at the top of the module](https://github.com/kalonji-tools/purba/blob/03fbaaac/prototypes/1015-form/rating-1493/benchmark/top/tests/loguru/test_add_option_format.py) with its import from `purba`, and the tags `slow` and `network` on two tests; pytest's and oxitest's are those of that rating |
| the venv | CPython 3.12.15, pytest 9.2.0, loguru 0.8.0, with each purba wheel in a venv of its own; the original and oxitest 4.0.0 share one ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the seeds | [`ratings/seed.sh`](ratings/seed.sh); [`ratings/probe.sh`](ratings/probe.sh) runs each on each wheel, and [`ratings/probe.txt`](ratings/probe.txt) holds what it printed |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh), [`ratings/leakcheck.txt`](ratings/leakcheck.txt); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |

The prompt let a rater read only the `.py` and `.pyi` files of a venv, because the compiled module holds the path of the folder of the build.
Rater 1 took the md5 of each compiled module, and found that two letters are one build; those are the two letters of "rustc's edits, first as read".
The oxitest wheel is the editable build of its archived checkout, so its `.pth` points out of the venv (rater 3).
