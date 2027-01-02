# A prototype of the line for a file that changed side by side

The branch `proto/1974-changed-beside` prints the line that [side by side, purba charges no case with a changed file](https://github.com/kalonji-tools/purba/blob/ff5cb56e/docs/decisions/side-by-side-purba-charges-no-case-with-a-changed-file.md?plain=1#L50-L60) decides.
It answers [Side by side, purba charges no case with a changed file](https://github.com/kalonji-tools/purba/issues/1974).
The code is in `crates/execution/src/run.rs` and `run/tree.rs`, on `main` at `ff5cb56e`. Nobody reviewed it, and it has no test of its own.

Its states:

- `fa8b6e7a` prints one line for each file, with the cases that ran at the file's last change, as the record says.
- The commit after it prints one line for the files that the same cases ran beside. A file that was made names the cases that ran as it was made, and a file with no such case names those of its last change. `PROTO_1974_EACH=1` printed one line for each file there. Later commits read `PROTO_1974_FORM=each` instead, or `deed` for one line for each of made, changed and removed. The commit after `9b66e6cb` adds `folder`: one line for each folder and each of made, changed and removed. There, the files of a folder that the cases made or removed whole share the line of that folder, with those of each folder below it. That commit also changes the words of a line for several files, in each shape: `delete the files`, `put the files back` and `which tests`.
- `7b64cba0` prints the shape `folder` when `PROTO_1974_FORM` is not set. The person picked that shape after the second rating.

`PROTO_1974_CLOCKS=1` prints, for each file, whom its birth time and each way to read a start name.

| file in `raw/` | state | command | what it shows |
|---|---|---|---|
| `scenarios-linux`, `scenarios-linux-2` | `fa8b6e7a` | `scenarios.py` | the screen of each scenario |
| `macos` | `fa8b6e7a` | both scripts, in [a run on macOS 26.7.3](https://github.com/kalonji-tools/purba/actions/runs/53296591007) | the same on a Mac, and the writer named in 1,040 of 1,040 runs |
| `whom-linux`, `whom-linux-2` | `fa8b6e7a`, the commit after it | `whom.py` | the writer named in 120 of 120 and 160 of 160 runs |
| `grouped`, `each` | the commit after `fa8b6e7a` | `scenarios.py` | the two shapes, on the same modules |
| `suite`, `suite-again` | `fa8b6e7a` | `suite.sh` | the bats suite of `main`: 1,344 of 1,347 pass at a load of 60 to 90, and the other 3 pass three times of three alone |
| `rust` | the commit after `fa8b6e7a` | `mise run test:rust` | 888 Rust tests pass |
| `folder` | `7b64cba0` | `scenarios.py` | the screen of each scenario, with five about folders |
| `macos-folder` | `7b64cba0` | `scenarios.py`, `whom.py` and the five seeds, in [a run on macOS 26.7.3](https://github.com/kalonji-tools/purba/actions/runs/53301575613) | the same on a Mac, and the writer named in 920 of 920 runs |
| `suite-folder` | `7b64cba0` | `suite.sh` | the bats suite of `main`: 1,347 of 1,347 pass |
| `rust-folder` | `7b64cba0` | `mise run test:rust` | 888 Rust tests pass |
| `bench` | `7b64cba0`, and `main` at `ff5cb56e` | `bench.py` | what the line costs |
| `edges`, `edges-folder` | the code of `9b66e6cb`, `7b64cba0` | `edges.sh` | cases with names, a file that a later test replaces, a program outside the run |
| `interrupts` | `7b64cba0` | `interrupts.py` | the line after one Ctrl-C, and none after two |
| `failed-query` | `86367836` | a loop over the seeds | what `.purba/failed.q` holds after a run at 4 and at 1 |

Linux is 7.3.9 on ext4 with CPython 3.14.4. macOS ran CPython 3.13.

## The blind rating, round 1

Three raters in fresh contexts each scored five screens, 1 to 5, on criterion 8, what the line tells. The code is that of this commit: a wheel built from it is byte for byte the one that the raters ran. `rating/RATER_PROMPT.md` is the prompt, `rating/KEY.txt` says which letter is which shape, and `rating/ratings/rater<n>.md` is each report, word for word. `rating/means.sh` prints `rating/means.txt`, the mean of each shape on each file and the three scores behind it.

| | invoices | labels | stock | each rater's own test |
|---|---|---|---|---|
| `deed`: a line for each of made, changed, removed | 4.00 (4 4 4) | 3.67 (4 3 4) | 4.00 (4 4 4) | 2.33 (2 2 3) |
| `tests`: a line for each set of tests | 3.00 (3 3 3) | 3.00 (3 3 3) | 4.00 (4 4 4) | 3.00 (3 3 3) |
| `each`: a line for each file | 2.00 (2 2 2) | 3.67 (3 4 4) | 3.00 (3 3 3) | 3.33 (3 3 4) |
| oxitest | 2.00 (2 2 2) | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| pytest | 2.00 (2 2 2) | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) |

A round compares only with itself. Its limits:

- The screens of the three shapes print `purba`, and the one of pytest prints `pytest`. Rater 2 says that notes in its context name purba as the user's project.
- The tests that a line names depend on timing. Raters 2 and 3 ran the seeds of the three shapes six and four times. Rater 1 ran those of `deed` and `tests` four times, and those of `each` once.
- No seed of loguru, or of another project, is in it. I wrote the three seeds.

## The blind rating, round 2

Round 1 scored `tests` under `deed`, and `deed` low where it hid a folder. So `86367836` adds `folder`, and three raters in new contexts scored six screens on the same criterion. The wheel was built from that commit. Two files are new. `site` has three folders, which suits `folder`. I made `packages` against `folder`: one test writes a file into each of eight folders that exist already. The prompt, the key, the reports and the means are in `rating/round-2/`. Each rater read the prompt from a file in its own folder.

| | invoices | labels | stock | site | packages | each rater's own test |
|---|---|---|---|---|---|---|
| `folder`: a line for each folder | 4.00 (4 4 4) | 4.00 (4 4 4) | 4.00 (4 4 4) | 4.00 (4 4 4) | 2.67 (3 3 2) | 3.33 (4 3 3) |
| `deed`: a line for each of made, changed, removed | 4.00 (4 4 4) | 4.00 (4 4 4) | 4.00 (4 4 4) | 2.00 (2 2 2) | 4.00 (4 4 4) | 2.67 (3 3 2) |
| `tests`: a line for each set of tests | 3.00 (3 3 3) | 3.00 (3 3 3) | 4.00 (4 4 4) | 2.00 (2 2 2) | 3.00 (3 3 3) | 2.33 (3 2 2) |
| `each`: a line for each file | 2.00 (2 2 2) | 3.33 (3 4 3) | 3.00 (3 3 3) | 2.67 (3 3 2) | 2.67 (3 3 2) | 2.33 (3 2 2) |
| oxitest | 2.00 (2 2 2) | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.33 (1 2 1) |
| pytest | 2.00 (2 2 2) | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.00 (1 1 1) | 1.33 (1 2 1) |

A round compares only with itself. Its limits:

- The screens print `purba` and `pytest`. Raters 2 and 3 say that notes in their context name purba and this issue, and state no preference.
- I wrote the five files, after I had read round 1.
- No rater scored the words apart from the shape. All four shapes of purba have the same words.
- Rater 1 of each round says that `.purba/failed.q` holds only the tests at fault. That is so after a run of one case at a time. After a run of four at once, it holds the module: `raw/failed-query.txt`.
