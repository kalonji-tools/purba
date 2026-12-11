# The test form with the changes of #1015's strategy: throwaway prototype

This folder is a copy of `../1010-form/`, with eight changes that [the API strategy](https://github.com/kalonji-tools/purba/issues/1015#issuecomment-6911718208) agreed. It is never merged.
A blind porter reads `FORM.md` alone, and ports tests into the form; blind raters then score the ports. [`benchmark/README.md`](benchmark/README.md) holds the rating.

## #1429: a case picks a fixture or sets its input

On the branch `proto/case-and-fixtures`, from `proto/1015-form` at `107b09a6`, never merged.
It builds the candidates of [#1427](https://github.com/kalonji-tools/purba/issues/1427#issuecomment-7420252506):
`use(factory, key=…)` sets an input of a fixture for the whole case, nesting reaches a fixture the test does not name, and the runner refuses the rest before the run.
`FORM.md` is unchanged: the porter's text belongs to the rating.

| # | the issue asks | result | output |
|---|---|---|---|
| 1 | pyright and ty read `use(stocked, books=…)`: a wrong key and a wrong type refused, a bare `use(stocked)` passes | holds: both checkers flag the 7 lines marked `# ✗` and no other; both reveal `Library` | `runs/probes-1429_checkers.txt` |
| 2 | the same, nested | holds: the reveal is `Member`; `use(cat, library=use(pg_db))` and a wrong key one level down are refused | same |
| 3 | one `stocked` for the whole case, read by the test and `cat` | holds: `deep` tunes through `cat`, and the test's bare `use(stocked)`, built first, gets the tuned library | `runs/probes-1429.txt` |
| 4 | `case(stocked, …)` refused, with a hint to TUNE | holds; no checker refuses it, as `stocked` is callable | same |
| 5 | two TUNEs of one factory in a case refused, naming both lines | holds: `sets the inputs of stocked twice, at test_refused.py:35 and test_refused.py:44` | same |
| 6 | a TUNE of a stock refused | holds; both checkers also refuse it, as `LogDir()` takes no `prefix` | same |
| 7 | a tunable parameter with no default refused | holds, also when the case tunes it | same |

Each answer can say no:

- the 1015 runner refuses each TUNE file at import, `use() got an unexpected keyword argument 'books'`, and already runs a PICK (`runs/probes-1429_old-runner.txt`);
- with the `cases.py` of `107b09a6`, pyright refuses every TUNE line (`runs/probes-1429_checkers_old-cases.txt`);
- a mutant runner whose TUNE holds only where it is written fails `deep` and `once`: whichever input asks first builds `stocked` (`runs/probes-1429_mutant.txt`).

Also changed: a plain default of a fixture's parameter is now an input a case may set, so `probes/test_composed.py::test_parameter_with_a_plain_default` passes, and its refusal line names a missing default. `arm` claimed the monitoring tool twice when the first file held no test code; it now asks `sys.monitoring` first.

A stage inside a TUNE, `use(badge, signed=use(quiet))`, or as a fixture's default, is a stage of the case: `stages_of` walks the fixtures as `build` does, so it orders, forks and blocks the case, and a stage that returns nothing is refused (`probes-1429/test_tune_stage.py`). A mutant walk that reads a default the TUNE replaces blocks `replaced`.

Not probed: a TUNE inside a fixture's default that a case's TUNE replaces, which still counts as a TUNE (the `shortcut:` in `tunes_in`).

```sh
bash runall.sh             # the runtime probes, as probes-1429*
bash probes-1429/check.sh  # pyright 1.1.414 and ty 1.1.0 through uvx, the 1015 runner, the mutant
```

## #1437: a stock's undo is checked, each case has a temporary directory, the tree is watched

On `proto/case-and-fixtures`, from `a112c624`, never merged.
It builds the candidates of [#692](https://github.com/kalonji-tools/purba/issues/692#issuecomment-7427071869).
`FORM.md` is unchanged.

| # | the issue asks | result | output |
|---|---|---|---|
| 1 | a `Checkpoints` stock with no `Fingerprints` refused before the run | holds | `runs/probes-1437.txt` |
| 2 | a restore that leaves the stock changed fails the case, naming the case's line and `restore`'s | holds: `test_renames_a_row (test_undo.py:42) left the stock LeakyDb changed: after its restore (library.py:67) …` | same |
| 3 | a later case that takes the stock is blocked, naming that case; a case that does not take it runs | holds, also through a fixture's default; `UsersDb` still passes | same |
| 4 | a `Samples` stock never compared, never blocking | holds: two cases on a discard that removes nothing both pass | same |
| 5 | `temp_db` lands in the case's own `TMPDIR`; nothing left after the run | holds: three cases, three folders, none left but item 6's | `runs/probes-1437_verify.txt` |
| 6 | a `TMPDIR` that will not go fails its case | holds: `could not be removed, and is kept: PermissionError` | `runs/probes-1437.txt` |
| 7 | a file a case makes or changes in the tree fails it, is named and kept; later cases run | holds | same, and `_verify` |
| 8 | the cost of a walk, and of a SQLite fingerprint | below | `runs/probes-1437_cost.txt` |

Cost, median of 5, warm cache. A case walks twice.

| what | size | once |
|---|---|---|
| walk, purba's tree with no build | 1 214 files | 6.5 ms |
| walk, a purba checkout with its build | 60 848 files (31 039 in `.git`, 29 265 in `target/`, 520 tracked) | 269–387 ms over two runs |
| SQLite fingerprint, file bytes | 0.3 / 2.9 / 28.8 MiB | 0.5 / 2.8 / 25 ms |
| SQLite fingerprint, rows (`iterdump`) | same | 8 / 90 / 514 ms |

Found on the way: a fingerprint of a SQLite file's bytes fails a restore that did restore every row (`test_bytes_as_the_fingerprint`), because each commit changes the file's header. The probes fingerprint the rows, which costs 16 to 32 times more.

Each answer can say no: the runner of `a112c624` passes `test_renames_a_row`, then fails the two innocent cases after it, and leaves four database files and the locked folder in the run's `TMPDIR` (`runs/probes-1437_old-runner.txt`).
`runall.sh` gives the same outcome for every case it ran before, `chains` included.

Not probed: the later stages of a chain fork inside the root case's process, so the root case owns a file they leave in the tree (the `shortcut:` in `run_case`). A server, or a file at an absolute path outside the tree, is not seen. A stage's temporary directory goes after its later stages, and one that will not go fails no case.

```sh
bash probes-1437/check.sh  # the probes, the runner of a112c624 on them, and the costs
```

## #1456: a test with cases that keeps no default

On `proto/case-and-fixtures`, from `1c7c6f3e`, never merged.
`FORM_DEFAULTS=none` picks the form in which each case names each input; `stay`, the default, keeps the form before it.
`probes-1456/to_none.py` derives each port's `form-none/` from its `form/`, so the two differ only by the form.

| # | the issue asks | result | output |
|---|---|---|---|
| 1 | under `none`, a test with cases that keeps a default is refused before its cases run, naming the test, the parameter and the cases | holds: `test_login_required has cases, so each case names each input: drop the default of client, = use(client); give client=use(client) in login_required_create (line 93), …`; under `stay` the same file passes | `runs/probes-1456.txt`, `runs/probes-1456_ports.txt` |
| 2 | pyright and ty flag a case that leaves out a parameter with no default, and not one with a default | holds: both flag the 2 lines marked `# ✗` and no other; both forms of both ports check alike | `runs/probes-1456_checkers.txt` |
| 3 | the ports in which each case names each input give each case the same outcome | holds: loguru 20 of 20, flaskr 12 of 12, on one seed | `runs/probes-1456_ports.txt` |
| 4 | lines, longest `case(…)`, defaults no case uses, the cost of one new shared input | below | `runs/probes-1456_counts.txt`, `runs/probes-1456_diffs.txt` |
| 5 | the first case of a test; a default that is a value | the first case: `stay` adds the case line, `none` also rewrites the signature and names `member` in the case. A value default may be left out under both: `tries_left_out` passes with `tries=3` | `runs/probes-1456_diffs.txt`, `runs/probes-1456.txt` |
| 6 | `FORM.md` states each form | holds: one rule under Cases | `FORM.md` |
| 7 | can selection on `main` see `name = case(test, …)` without importing the file | yes, though no code reads `case` yet: it parses the module, walks each assignment at its level ([`lib.rs` L651](https://github.com/kalonji-tools/purba/blob/dacb290c/crates/selection/src/lib.rs#L651)), resolves a name through the module's imports ([`lookup.rs` L1-L28](https://github.com/kalonji-tools/purba/blob/dacb290c/crates/selection/src/lookup.rs#L1-L28)), and refuses each parameter with no default ([`lib.rs` L763-L766](https://github.com/kalonji-tools/purba/blob/dacb290c/crates/selection/src/lib.rs#L763-L766)) | |

| port | form | lines | `case(…)` lines | longest `case(…)`, on one line | defaults no case uses |
|---|---|---|---|---|---|
| loguru, 16 cases | stay | 165 | 28 | 127 characters | 0 |
| | none | 176 | 42 | 147 characters | 0 |
| flaskr, 7 cases | stay | 180 | 7 | 83 characters | 0 |
| | none | 184 | 15 | 121 characters | 0 |

One new input that every case of a test shares, `clock: Clock = use(clock)`, in lines added and removed:

| test | cases | stay | none |
|---|---|---|---|
| `test_format` | 6 | +1 −0 | +14 −3 |
| `test_invalid_format` | 3 | +3 −1 | +6 −4 |
| `test_invalid_markups` | 5 | +3 −1 | +16 −6 |
| `test_markup_in_field` | 2 | +3 −1 | +7 −3 |
| `test_login_required` | 3 | +3 −1 | +10 −4 |
| `test_exists_required` | 2 | +4 −1 | +3 −3 |
| `test_create_update_validate` | 2 | +4 −1 | +13 −3 |

The changed statements are formatted as if written fresh (ruff, line length 100, no magic trailing comma). A wide line wraps one argument per line, which costs the most.

Not probed: `runall.sh`, whose code path `stay` leaves as it was. Selection's reading of `case` is a read of the code, not a build.

```sh
bash probes-1456/check.sh  # pyright 1.1.414 and ty 1.4.0 through uvx; RUFF names ruff 0.17.4
```

## #1457: the blind rating of a test with cases that keeps no default

[`rating-1457/README.md`](rating-1457/README.md) holds the rating. For it, `none` refuses a default that is a value too (`runs/probes-1457.txt`).

## #1458: two cases of one test that give the same inputs

The runner runs each case of a pair below, and refuses none. `compare.py` asks of each pair whether the later case is the same as the earlier one by text, as selection could see it, and by value, as execution could see it. Text is the syntax tree of each keyword, in any order. Value is `==` on each input, and a `use(…)` is the same when its factory and its arguments are.

| later ≡ earlier | the inputs | text | value | the run |
|---|---|---|---|---|
| `two_again` ≡ `two` | `expected=2` twice | same | same | both pass |
| `two_sum` ≡ `two` | `1 + 1`, then `2` | other | same | both pass |
| `up_again` ≡ `up` | two lambdas of one text | same | other | both pass |
| `draw_again` ≡ `draw` | `top=6` twice | same | same | seed 2: `draw` fails, drew 6; `draw_again` passes, drew 2 |
| `second_n` ≡ `first_n` | `x=n`, with `n` bound again between | same | other | `first_n` reads 2, `second_n` reads 4 |
| `grid_again` ≡ `grid` | `np.array([1, 2])` twice | same | `==` raises `ValueError` | both pass |

`random` is seeded from the run's seed and the case's name, so two cases with the same inputs can draw other values.

```sh
bash probes-1458/check.sh > runs/probes-1458.txt 2>&1  # CPython 3.13 and numpy 2.5.5 through uv
```

## #1467: the lines that refuse a default on a test with cases, and a case with the inputs of an earlier case

The runner reads the six names of the checks of stocks and files, and a suppression, from `proto/1461-check-names` at `6b502469`. It adds two checks in the practice tier. `default-with-cases` refuses a test with cases that keeps a default, under `FORM_DEFAULTS=none`. `same-inputs` refuses the later of two cases of a test whose inputs have the same syntax tree, an input by position counted as the parameter it fills. `FORM_LINES` picks the words of both: `nested` under the test, or `flat`, one line that names the test, as a project error.

| case of `probes-1467/test_lines.py` | `nested` | `flat` |
|---|---|---|
| `keep_left_out`, under a test that keeps `keep = 2` | `! refused: [default-with-cases] …` | `…::test_keep project error: [default-with-cases] …` |
| `four_again`: `four`'s inputs, in another order and spacing | `! four_again refused` `[same-inputs]` | `…::test_count project error: [same-inputs] …` |
| `four_spelled`: `four`'s value, in other text | passes | passes |
| `four_third`: a third copy | names `four` | names `four` |
| a suppression of each check | both run, `⚠ suppressed` | both run, `⚠ suppressed` |
| a suppression of `same-inputs` that suppresses nothing | project error | project error |

```sh
bash probes-1467/check.sh > runs/probes-1467.txt 2>&1  # CPython 3.13 through uv
```

## What changed since the form of #1010

1. A check may also be `assert not x`, `assert isinstance(x, T)`, or `assert x.startswith(…)` / `endswith(…)`, each with its own failure line (`probes/test_1015_checks.py`).
2. A `try` with one statement and one `except SomeError:` replaces `handling`; the case fails when the statement does not raise (`probes/test_1015_try.py`).
3. `@skip(reason)` and `@skip_if(condition, reason)`; a skipped case is `○`, and a reason that is no string literal, or is empty, is refused (`probes/test_1015_skip.py`).
4. A `raises` or `warns` that checks the type alone is refused, unless a check reads `caught.value` (`probes/test_1015_by_type.py`).
5. A private name in a test's body is reported with `⚠`, never refused (`probes/test_1015_private.py`).
6. A public module name that the act replaced is reported with `⚠`, never refused (`probes/test_1015_replaced.py`).
7. `random` is seeded in each case from the run's seed; `--seed N` repeats a run (`probes/test_1015_seed.py`, `runs/seed_compare.txt`).
8. A case of 1 s or more shows its time, and the summary names the slowest case (`probes/test_1015_time.py`).

The runner also binds its own `json.dumps` and `json.loads` at import, so a test that patches `json` does not reach how the runner writes.

The rest of this file describes the form of #1010, which this one builds on.

The runner is the stage-as-input prototype's (`../1010-d-use-stage/`, at 89315ce), with the fork tree of the fork-tree prototype (`1010-a-fork-tree/` on `proto/1010-a-fork-tree`, at 48aaede) ported in, and every decision of #1010's "Resolved" comment applied.

## Run it

```sh
uv venv -p 3.12 .venv && uv pip install -p .venv/bin/python flask==3.1.2 loguru==0.8.0
bash runall.sh          # probes, examples and regression targets → runs/
cd examples/tests && PYTHONPATH=../src ../../.venv/bin/python ../../run.py .
```

`runall.sh` reads the fork-tree prototype's `chains/` from its worktree; set `PA` to that folder if it sits elsewhere.
`runs/` was made on CPython 3.12.15, flask 3.1.2 and loguru 0.8.0.

## What the runner does for each decision

| # | decision | in `run.py` | probe |
|---|---|---|---|
| 1 | a chain runs as a fork tree, with replay when a thread is alive, the chain reads a stock, or the act left a file open | `run_chains`, `fork_stage`, `spawn_later`, `fallback_reason`; no flag | `test_tree.py`: each act runs once (`count(…) == 1` three stages down); each fallback prints `↺ … ran by replay: …`, and its act ran twice |
| 2 | a failed or refused stage blocks each later stage, and the line names it | `stage_gone`, `blocked_by`, `block_subtree`, `mark_refused` | `test_blocked.py`: `which failed`, `which was refused` (at run time and before the run), `which was blocked` two stages down, and under a replay |
| 3 | `use(stage)` is a default input | `resolve`, `stages_of` | `test_use_stage.py` |
| 4 | a stage of another test module is loaded rewritten, and every rule applies | `load`, and `visit` in `run_file`: the stage runs in this file's run, under its own module's shape and watch | `test_far.py` with `test_far_home.py`: a path refusal of the far stage blocks its user, also when `test_far.py` runs alone (`runs/probes_far-alone.txt`) |
| 5 | `before_each` leaves the form; `@before(fn)` replaces it | `before` and `BEFORE` in `cases.py`, and a `__getattr__` whose refusal points to `@before`; `build` runs each `@before` after the stages a case takes and before its fixtures; `is_before` refuses every other decorator | `test_before_each.py`: the file is refused at import; `test_before.py`: order, with a fixture, after a stage, a raising reset, another decorator refused; `test_reset.py`: a reset as a fixture still works |
| 6 | no one-act rule | none; the one-call fixture rule (`FORM_FIXTURE`) is removed too | `test_two_acts.py` |
| 7 | the watch covers only the test module, and its `@contextmanager` functions that a `with` of the test enters | `Paths.is_ours` compares the file; `Paths.py_start` steps over contextlib's frame; `arm` takes files | `test_watch.py`: code in the tests' folder passes, a one-way `@contextmanager` of the module is refused |
| 8 | an assert inside a reading is refused | `Paths.reading_of`, and its message in `Paths.line` | `test_reading_assert.py`: refused when the helper's assert holds and when it fails |
| 9 | a refusal in a helper names the test's line and the helper's line | `Paths.called_at`, `test_line`, `who` | `test_helper_lines.py`: a helper, a helper of a helper (the test's line), a helper in a reading (the check's line) |
| 10 | a fixture may use a fixture; each factory runs once in a case; a cycle, and a factory parameter with no `use()` default, are refused before the run | `resolve` keeps one value of each factory in `made`; `fixture_faults` walks every factory from `shape_of` and `refuse_case` | `test_composed.py`; `test_stock_in_a_fixture.py`: a stock used by a factory keeps its rules |
| 11 | stages are for probing a pipeline; fixtures share setup | `FORM.md` only | `examples/` |

## Probe results

Each probe's docstring begins with what the run must show, and may quote text with `Says "…"`.
`verify.py` reads the summary that the runner writes to `FORM_SUMMARY`, and compares.
Every probe matches: 94 tests and one refused file, of 19 files, in `runs/probes_verify.txt`, and 5 tests in `runs/probes_far-alone_verify.txt`.

| file | what it proves |
|---|---|
| `test_tree.py` | 1: three stages, each act once; the three fallbacks replay |
| `test_blocked.py` | 2 |
| `test_use_stage.py`, `test_use_far.py` | 3 and 4, from the stage-as-input prototype |
| `test_far.py`, `test_far_home.py` | 4 |
| `test_before_each.py`, `test_before.py`, `test_reset.py` | 5 |
| `test_two_acts.py` | 6 |
| `test_watch.py`, `flat.py` | 7 |
| `test_reading_assert.py` | 8, with one hole: an asserting helper of another module passes |
| `test_helper_lines.py` | 9 |
| `test_composed.py`, `test_stock_in_a_fixture.py` | 10 |
| `test_paths.py`, `test_reading_acts.py`, `test_stock_fingerprint.py`, `test_case_names.py`, `helpers.py` | prototype 980's probes |

The whole run: `runs/probes.txt`, 113 cases: 55 passed, 8 failed, 40 refused, 10 blocked, and 1 file refused.
A cycle of fixtures cannot be written with `def`s alone, since a default names only an earlier function: `test_composed.py` builds one by setting `__defaults__`.
`runs/probes_acts.txt` counts the shop's acts over `test_use_stage.py`: `sign_up ann` runs 3 times, where the stage-as-input prototype's replay ran it 9 times.

A control (`runs/control_previous-runner.txt`) runs six of the new probe files under the stage-as-input runner.
There each later stage of `test_tree.py` is blocked, because a replay runs the act again; `test_before_each.py` imports; code in the tests' folder is refused; and no refusal names the test's line.
So the probes tell the two runners apart.

## Regression: the flaskr ports and the fork tree's `chains/`

The outcome of every case is the same as before, on all five targets.

| target | before | now |
|---|---|---|
| `blog-fixtures` | 13 passed | 13 passed |
| `blog-fixtures_mutant-login` | 4 passed, 9 failed | 4 passed, 9 failed |
| `blog-stages` | 15 passed | 15 passed |
| `blog-stages_mutant-login` | 5 passed, 1 failed, 9 blocked | 5 passed, 1 failed, 9 blocked |
| `chains` (under `--tree`) | 44 passed, 1 failed, 1 refused, 2 blocked | the same |

Each difference in the text, and why:

- **`blog-stages`, both runs: each later stage prints `↺ … ran by replay: the act left a file, socket or pipe open (fd 6 → …)`** (item 1). `test_app_with_data` calls `tempfile.mkstemp()` and never closes the descriptor. That fallback also protects the port: its database is a file that a fork does not copy, and the later stages write to it.
- **`chains`: a blocked line names the stage and what it did** (item 2). `blocked: one_way_in was refused` became `blocked: it takes the product of one_way_in (test_web.py:208), which was refused`. `blocked: wrong_total › … diverged on replay: expected 999, read 1200` became `… which failed`. A blocked case prints one line, not one line for each of its checks.
- **`chains`: the thread fallback's reason** reads `a fork copies only the thread that forks`, not an issue number.
- `blog-fixtures_mutant-login` differs only in the address of a `sqlite3.Row`. The fd path in the `↺` lines changes with each run.

Prototype 980's probes, under this runner (`runs/probes.txt`):

- **`test_assert_in_a_helper` passes; it was refused** (item 7). `check_dir` sits in `helpers.py`, which is not the test module.
- **`no_threads` names 3 faults, not 5** (item 7). The two in `start_all`, of `helpers.py`, are gone.
- **Each refusal in a helper adds `reached from line N of the test`** (item 9).

## Holes kept in mind

- **An asserting or branching helper of another module is not watched** (items 7 and 8). `test_asserting_helper_of_another_module` and `test_assert_in_a_helper` pass. #1010 keeps this in mind, and decides no rule for it.
- **A stage of another module runs again in each file that takes it,** and counts in that file's tally too. In a folder run, `test_far_home.py`'s cases show twice in the count.
- **A callback that C code calls is read as the test's act** (`test_callback_called_by_c`): C leaves no frame. This is prototype 980's hole, unchanged.
- **The watch now compares files**, so code that Python generates (a dataclass's `__init__`, whose file is `<string>`) is never the test's. The stage-as-input runner compared folders, and read `<string>` as a file of the tests' folder: in the control, `Shop()` built in an act was refused for its generated `__init__`.
- The open-file fallback reads `/proc/self/fd`, so it works on Linux only.

## Files

- `FORM.md`: the rules sheet the porter reads.
- `run.py`, `cases.py`: the runner and what a test imports. `verify.py`: probe docstrings against a run. `runall.sh`: every run into `runs/`.
- `examples/tests/`: `test_members.py` (a fixture, a fixture that uses it, a stage, `use(stage)`), `test_loans.py` (a pipeline of three stages on a stage of `test_members.py`, `@before`, `raises`, a `with` setup). `examples/blocked/test_due_dates.py`: a stage that fails on purpose, and the stage it blocks. `examples/src/lending.py`: their code under test.
- `probes/`: the probes above. `undertest/`: their code under test (`shop.py`, `chain.py`, `registry.py`, `undertest.py`).
- `runs/`: each output, folded at 100 bytes.
