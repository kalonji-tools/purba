I ran every seed on its own copy under `/tmp/blind-eval-n4/blind/rater3/_review/runs/`. Each copy's output and exit code are in its `SEED_OUTPUT.txt`.

In SET_1, the five builds all name the bad keyword, the helper and the right line (156). They differ only on the three-way tie. M and T give all three candidates. B, Q and W each pick one candidate without saying it is a guess, and the three pick three different names. In SET_2, only F flags the typo test, leaves the clean file and the helper alone, and suggests `slow`. D finds the typo test and suggests `slow`, but on every run it also flags `reset_logger`, even on the unchanged file (exit 4). H never gives a false alarm, but it misses `tset_bread` and gives no tag suggestion. K flags the clean file, misses `tset_bread`, and gives no tag suggestion.

## 1. Scores (criterion 8)

**SET_1 × seed 1**

| ORIGINAL_pytest* | PORT_R* | B | M | Q | T | W |
|---|---|---|---|---|---|---|
| 3 | 4 | 2 | 5 | 2 | 5 | 2 |

**SET_2**

| seed | ORIGINAL_pytest | PORT_R | D | F | H | K |
|---|---|---|---|---|---|---|
| 0 | 5 | 5 | 1 | 5 | 5 | 1 |
| 2 | 5 | 2 | 1 | 5 | 5 | 1 |
| 3 | 1 | 3 | 3 | 4 | 1 | 1 |
| 4 | 3* | 2* | 4 | 5 | 3 | 2 |

\* = a fault of its own, described below.

## 2. Evidence

**ORIGINAL_pytest**
- s0: "20 passed", exit 0. Nothing refused.
- s1, my fault: fixtures `user2`, `user3`, `user1`; a fixture `db(user2, user3, user1)`; then `@pytest.mark.parametrize("user4", ["d"])` on `def test_db(db)`. This is pytest's way to give one of db's inputs a value. Output: "In …::test_db: function uses no argument 'user4'", exit 2, "Interrupted: 1 error during collection", so no tests ran. It names the bad name, but not `db`, not a line, and no candidates.
- s2: "20 passed", exit 0. Nothing refused.
- s3: "collected 20 items … 20 passed", exit 0. `tset_bread` is silently never run.
- s4, my fault: markers `slow` and `network` registered in a new `pyproject.toml`, and `@pytest.mark.slwo` on the test. Output: "PytestUnknownMarkWarning: Unknown pytest.mark.slwo - is this a typo? You can register custom marks…", line 39, exit 0. It raises the typo idea, but does not name `slow`, and it is only a warning. A control run with `@pytest.mark.slow` gives no warning.

**PORT_R (oxitest, `strict = "abort"`)**
- s0: "20 passed", exit 0.
- s1, my fault: a frozen dataclass `DbCase(user2, user3, user1)` and `@oxi.parametrize(d=oxi.partial(DbCase, user4="d"))`. Output: "TypeError: partial(DbCase): unknown field(s) ['user4'] / valid fields: ['user1', 'user2', 'user3']", exit 3, "collected 0 items". The valid set is complete. But the line (196) is only inside a raw traceback through the runner's internals, and the whole file is dropped.
- s2: "toast_bread  module-level-def   toast_bread line 189 / strict violations found — aborting (exit 3)". This is the project's own rule ("no stray helpers", `pyproject.toml` comment). It refuses a helper the tester meant, gives a bare rule code, and says nothing on how to fix it. Nothing runs.
- s3: the same "module-level-def tset_bread line 189", exit 3. It catches the typo at the exact line, but does not say the name is near `test` or that the function is not collected as a test.
- s4, my fault: `markers = ["slow: …", "network: …"]` and `@oxi.mark.slwo`. Output: "unknown marker 'slwo' on …::test_function_format_without_exception / Hint: register it in pyproject.toml: markers = ["slwo: <description>"]", exit 3, 0 collected. The diagnosis is clear, but the hint steers toward registering the typo. A control run with `@oxi.mark.slow` passes 20.

**B** — s1: "use(db, …) gives user4, which is no parameter of db (line 156): did you mean user3?", exit 4. The diagnosis is exact. The fix is one of three tied names, shown as the answer.

**M** — s1: "…no parameter of db (line 156): db takes user2, user3, user1", exit 4. It gives the full valid set and no false pick.

**Q** — s1: "…(line 156): did you mean user1?", exit 4. Same single pick as B, a different name.

**T** — s1: "…(line 156): did you mean user2, user3 or user1?", exit 4. It names every tied candidate as a typo suggestion.

**W** — s1: "…(line 156): did you mean user2?", exit 4. Same single pick, a third name.

**D**
- s0: "reset_logger project error: [name-near] reset_logger is not a test, and its name is near the prefix test", "20 passed; 1 project error", exit 4. A clean file fails the run.
- s2: the same, plus "toast_bread … is near the prefix test", exit 4.
- s3: "tset_bread is not a test, and its name is near the prefix test" is correct, but the false `reset_logger` error comes with it, exit 4.
- s4: `[tool.purba.tags] holds no tag "slwo"; did you mean "slow"?` is right, plus the `reset_logger` noise; "19 passed, 1 blocked", exit 4.

**F**
- s0: 20 passed, exit 0.
- s2: 20 passed, exit 0.
- s3: "tset_bread … is not a test, and its name is near the prefix test", exit 4. It does not propose the name `test_bread`.
- s4: `holds no tag "slwo"; did you mean "slow"?`, 1 blocked, exit 4.

**H**
- s0: exit 0.
- s2: exit 0.
- s3: "20 cases: 20 passed", exit 0. `tset_bread` is silently not run.
- s4: `holds no tag "slwo"` with no suggestion, exit 4.

**K**
- s0: the false `reset_logger` error, exit 4.
- s2: flags both `reset_logger` and `toast_bread`, exit 4.
- s3: flags only `reset_logger`; `tset_bread` is missed, exit 4.
- s4: `holds no tag "slwo"` with no suggestion, plus the noise, exit 4.

## 3. Strong and weak points

- **ORIGINAL_pytest.** Strong: no false alarms (s0 and s2 clean); the mark warning raises "is this a typo?". Weak: the typo test passes silently (s3); a bad parametrize name stops the whole collection and gives no candidates; an unknown mark only warns (exit 0).
- **PORT_R.** Strong: never silent (s3 caught at line 189); the unknown-field error lists the valid fields. Weak: strict abort refuses a real helper (s2) with only "module-level-def"; the marker hint says "register slwo"; any of these faults runs 0 tests. An extra probe, not scored: `user4: oxi.Fixture[str]` gives "fixture 'user4' not found (did you mean 'user2'?)", which is a single pick on a tie.
- **B, Q, W.** Strong: one line with the helper, the bad name and the right line; only that case is blocked (20 passed). Weak: on a tie each picks one name (B user3, Q user1, W user2) and hides the other two. A probe with `usr1`, which has one unique near name, gave "did you mean user1?" in all five builds, so the gap is only the tie.
- **M.** Strong: on a tie it falls back to db's full parameter list; with a unique near name it gives the single suggestion (probe). Weak: the tie list is the whole signature and is not framed as near names. Here that equals the tie set, so it cost nothing.
- **T.** Strong: names exactly the tied candidates, framed as "did you mean". Weak: none seen on this seed.
- **D.** Strong: catches `tset_bread`; suggests `slow`. Weak: flags `reset_logger` on every run, the clean file included, and flags the helper `toast_bread`. No run of this file can exit 0.
- **F.** Strong: the only one correct on all four seeds; it caught `tst_bread` too (probe). Weak: no rename suggestion (`test_bread`); no line number in the name-near or tag errors.
- **H.** Strong: no false positives. Weak: misses the transposition `tset_bread` but catches the deletion `tst_bread` (probe, exit 4); no tag suggestion.
- **K.** Strong: catches `tst_bread` (probe). Weak: false alarms on `reset_logger` and `toast_bread`, misses `tset_bread`, and gives no tag suggestion. It flags names that are not tests and misses the real typo.

## 4. No sum, ranking or weighting

As asked, there is none.

## 5. Bugs and rough edges (not scored)

- oxitest is installed through a `.pth` file that points outside the venv. Its tracebacks show those source paths. I did not read those files; I used only `help()` output.
- purba's tag errors give no line number, but its `use()` errors do.
- purba writes `.purba/failed.q` into the run folder after a blocked case.
- oxitest's strict abort prints no rootdir or collected header and runs nothing.
- In my own shell, one `heredoc && ls` command hung and I stopped it. This is an environment quirk, not a version's fault.

Not done: I did not read oxitest's source. The seed 1 and seed 4 counterparts for the original and PORT_R are my own choice. A different counterpart, for example a fixture-name typo, would score differently.
