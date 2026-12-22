## Resolved

**Yes: the 1015 runner can check a stock's undo, give each case a temporary directory of its own, and watch the tree.** All 8 items hold, so no candidate of #692 reopens. A walk of a built tree costs most.

The prototype is [`proto/case-and-fixtures` at `88626b73`](https://github.com/kalonji-tools/purba/tree/88626b737a90108511faeb6eab284b6e0c768f98/prototypes/1015-form), from `a112c624`. It is never merged. [Its README](https://github.com/kalonji-tools/purba/blob/88626b737a90108511faeb6eab284b6e0c768f98/prototypes/1015-form/README.md#L38-L74) holds the command. Runs: CPython 3.12.15.

| # | item | result |
|---|---|---|
| 1 | `Checkpoints` with no `Fingerprints` | Refused before the run: `offers Checkpoints and no Fingerprints, so nothing can tell whether its restore restored it` ([run L5](https://github.com/kalonji-tools/purba/blob/88626b737a90108511faeb6eab284b6e0c768f98/prototypes/1015-form/runs/probes-1437.txt#L5)) |
| 2 | a restore that leaves the stock changed | Fails the case: `test_renames_a_row (test_undo.py:42) left the stock LeakyDb changed: after its restore (library.py:67) …` ([run L11](https://github.com/kalonji-tools/purba/blob/88626b737a90108511faeb6eab284b6e0c768f98/prototypes/1015-form/runs/probes-1437.txt#L11)) |
| 3 | a later case on that stock | Blocked, naming `test_renames_a_row`, also through a fixture's default. A case on another stock passes ([run L15-L19](https://github.com/kalonji-tools/purba/blob/88626b737a90108511faeb6eab284b6e0c768f98/prototypes/1015-form/runs/probes-1437.txt#L15-L19)) |
| 4 | a `Samples` stock | Two cases on a discard that removes nothing both pass ([run L21-L22](https://github.com/kalonji-tools/purba/blob/88626b737a90108511faeb6eab284b6e0c768f98/prototypes/1015-form/runs/probes-1437.txt#L21-L22)) |
| 5 | `temp_db` in the case's own `TMPDIR` | Three cases logged three folders, and none is left but item 6's ([verify L15-L16](https://github.com/kalonji-tools/purba/blob/88626b737a90108511faeb6eab284b6e0c768f98/prototypes/1015-form/runs/probes-1437_verify.txt#L15-L16)) |
| 6 | a `TMPDIR` that cannot be removed | Fails its case: `could not be removed, and is kept: PermissionError` ([run L36](https://github.com/kalonji-tools/purba/blob/88626b737a90108511faeb6eab284b6e0c768f98/prototypes/1015-form/runs/probes-1437.txt#L36)) |
| 7 | a file made or changed in the tree | Fails its case, named and kept; the case after it passes ([run L41-L51](https://github.com/kalonji-tools/purba/blob/88626b737a90108511faeb6eab284b6e0c768f98/prototypes/1015-form/runs/probes-1437.txt#L41-L51), [verify L17-L18](https://github.com/kalonji-tools/purba/blob/88626b737a90108511faeb6eab284b6e0c768f98/prototypes/1015-form/runs/probes-1437_verify.txt#L17-L18)) |
| 8 | cost | Below ([run](https://github.com/kalonji-tools/purba/blob/88626b737a90108511faeb6eab284b6e0c768f98/prototypes/1015-form/runs/probes-1437_cost.txt)) |

Median of 5, warm cache. A case walks the tree twice.

| what | size | once |
|---|---|---|
| walk, purba's tree with no build | 1 214 files | 6.5 ms |
| walk, a purba checkout with its build | 60 848 files: 31 039 in `.git`, 29 265 in `target/`, 520 tracked | 269 ms |
| SQLite fingerprint, file bytes | 0.3 / 2.9 / 28.8 MiB | 0.5 / 2.8 / 25 ms |
| SQLite fingerprint, rows (`iterdump`) | the same files | 8 / 90 / 514 ms |

A fingerprint of a SQLite file's bytes fails a restore that restored every row ([run L25](https://github.com/kalonji-tools/purba/blob/88626b737a90108511faeb6eab284b6e0c768f98/prototypes/1015-form/runs/probes-1437.txt#L25)): each commit changes the file's header. A fingerprint of the rows holds, and costs 16 to 32 times more.

Each probe can fail. The runner at `a112c624` passes `test_renames_a_row`, fails the two cases after it that read the stock, fails `temp_db`, whose file lands in the shared `TMPDIR`, and leaves four database files and the locked folder in `TMPDIR` ([run](https://github.com/kalonji-tools/purba/blob/88626b737a90108511faeb6eab284b6e0c768f98/prototypes/1015-form/runs/probes-1437_old-runner.txt)). `runall.sh` gives every earlier case the same outcome, `chains` included.

Unmeasured: a chain's later stages fork inside the first case's process, so that case owns a file they leave in the tree. A server, or a file at an absolute path outside the tree, is not seen. A stage's temporary directory that cannot be removed fails no case. `FORM.md` is unchanged, because the rating #1438 writes what its porters read.
