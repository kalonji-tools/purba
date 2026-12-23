All nine purba versions were the same project (same test file and pyproject.toml, checked with diff). Only the runner build differs, so every difference below comes from the runner. On seed 1, the 3-way tie (user4 is one edit from user1, user2 and user3), D and M give all three names. Q, T and W each guess a different single name: Q user2, T user3, W user1. In SET_2, F is the only version that refuses no correct code and also catches both the typo and the tag. B and H already refuse the unchanged file: "[name-near] reset_logger is not a test" appears in their shipped OUTPUT.txt, exit 4. H also misses `tset_bread`. K is clean but silent on `tset_bread`.

**1. Scores**

SET_1 × seed 1

| version | seed 1 |
|---|---|
| ORIGINAL_pytest | 2 |
| PORT_R (oxitest) | 3 |
| D | 5 |
| M | 5 |
| Q | 3 |
| T | 3 |
| W | 3 |

SET_2 × seeds 0, 2, 3, 4

| version | s0 | s2 | s3 | s4 |
|---|---|---|---|---|
| ORIGINAL_pytest | 5 | 5 | 1 | 3 |
| PORT_R (oxitest) | 5 | 2 | 3 | 2 |
| B | 1 | 1 | 3 | 4 |
| F | 5 | 5 | 4 | 5 |
| H | 1 | 1 | 1 | 3 |
| K | 5 | 5 | 1 | 4 |

All runs are in `/tmp/blind-eval-n4/blind/rater2/_review/<V>_s<N>/SEED_OUT.txt`, and the script is `_review/run.sh`.

**2. Evidence**

ORIGINAL_pytest
- s1 (my fault): pytest has no `use`. I wrote fixtures `user2`, `user3`, `user1`, and a fixture `db(user2, user3, user1)`. Then `@pytest.mark.parametrize("user4", ["d"])` on `test_db(db)`, which overrides one of db's inputs with a wrong name. Printed: "In tests/loguru/test_add_option_format.py::test_db: function uses no argument 'user4'", "collected 0 items / 1 error", "Interrupted", exit 2. It gives no candidates and no line, and none of the 20 tests run.
  - Side probe (not scored): `def test_db(user4)` gives "fixture 'user4' not found / available fixtures: capfd, … user1, user2, user3, writer", line 105, exit 1. That would rate about 4.
- s0: "20 passed", exit 0.
- s2: "collected 20 items … 20 passed", exit 0. The helper is ignored, which is correct.
- s3: "20 passed", exit 0. `tset_bread` is silently dropped.
- s4 (my fault): I wrote `@pytest.mark.slwo`, and added a pyproject.toml that registers slow and network. Printed: ":39: PytestUnknownMarkWarning: Unknown pytest.mark.slwo - is this a typo? You can register custom marks…", "20 passed, 1 warning", exit 0. It suspects a typo but does not name `slow`, it advises registering, and the run stays green.

PORT_R (oxitest, strict="abort")
- s1 (my fault): I wrote fixtures user2, user3, user1, and `def test_db(user4: oxi.Fixture[str])`. Printed: "test_db - fixture 'user4' not found (did you mean 'user2'?)", "collected 0 items", exit 3. It is one guess in a tie, and a probe with `user0` also gives 'user2'.
- s0: "20 passed", exit 0.
- s2: "toast_bread  module-level-def   toast_bread line 189 / strict violations found — aborting (exit 3)", and no test ran. A probe shows `_toast_bread` is accepted ("20 passed"), but the report never says so.
- s3: "tset_bread  module-level-def   tset_bread line 189", exit 3. It is caught with a line, but the reason is generic and it does not say the name is near `test`.
- s4 (my fault): I wrote `@oxi.mark.slwo` with `markers = ["slow: …", "network: …"]`, and a probe with `@oxi.mark.slow` passed. Printed: "unknown marker 'slwo' on …::test_function_format_without_exception / Hint: register it in pyproject.toml: markers = ["slwo: <description>"]", exit 3, 0 collected. The only fix it offers is to register the typo.

D
- s1: "use(db, …) gives user4, which is no parameter of db (line 156): did you mean user2, user3 or user1?", "20 passed, 1 blocked", exit 4. It names the whole tie, the line, and blocks only test_db.

M
- s1: "…which is no parameter of db (line 156): db takes user2, user3, user1", exit 4. The full signature contains the intended name.

Q
- s1: "…(line 156): did you mean user2?", exit 4. One guess, so wrong 2 times out of 3.

T
- s1: "…(line 156): did you mean user3?", exit 4. One guess.

W
- s1: "…(line 156): did you mean user1?", exit 4. One guess.

B
- s0: "reset_logger project error: [name-near] reset_logger is not a test, and its name is near the prefix test", "20 passed; 1 project error", exit 4. It refuses correct code.
- s2: the same reset_logger line, plus "[name-near] toast_bread is not a test, and its name is near the prefix test", exit 4. It treats a helper as a misspelled test.
- s3: "[name-near] tset_bread is not a test…", which is correct, but it sits next to the false reset_logger line, exit 4.
- s4: "[tool.purba.tags] holds no tag "slwo"; did you mean "slow"?", "19 passed, 1 blocked", plus the reset_logger noise, exit 4.

F
- s0: "20 cases: 20 passed", exit 0.
- s2: "20 passed", exit 0.
- s3: "tset_bread project error: [name-near] tset_bread is not a test, and its name is near the prefix test", exit 4, all 20 ran. It does not spell out `test_bread` and gives no line.
- s4: "holds no tag "slwo"; did you mean "slow"?", exit 4, 1 blocked.

H
- s0: the false reset_logger line, exit 4.
- s2: the reset_logger and toast_bread lines, both false, exit 4.
- s3: only the false reset_logger line. `tset_bread` is not reported, exit 4.
- s4: "holds no tag "slwo"" with no suggestion, plus noise, exit 4.

K
- s0: "20 passed", exit 0.
- s2: "20 passed", exit 0.
- s3: "20 passed", exit 0. Silent.
- s4: "holds no tag "slwo"" with no suggestion, exit 4, 1 blocked.

**3. Strong and weak points**

- **ORIGINAL_pytest:** never refuses correct code.
  - Silent on `tset_bread`.
  - An unknown mark only warns, with exit 0.
  - The wrong parametrize name stops the whole collection and offers no candidates.
- **PORT_R:** every catch names the place: a line or a node id.
  - It aborts the whole run every time.
  - On a tie it guesses the first fixture.
  - The marker hint points to the wrong fix.
  - It refuses a helper with a bare rule code ("module-level-def") and does not say that `_name` is legal.
  - The NOTES claims I checked hold: 20 passed with exit 0 under strict mode, and "no stray helpers" is enforced.
- **D:** lists only the names that are near. In a probe with an extra param `connection_timeout`, it still listed only user2, user3 and user1.
  - Its messages (name, line, candidates) are the most precise. No weak point showed up on this seed.
- **M:** lists the signature on a tie. With one clear match it says "did you mean user1?" (probe `usr1`).
  - Its tie list grows with far params: "db takes user2, user3, user1, connection_timeout".
- **Q:** the message gives the name and the line.
  - On a tie it picks the first-declared name. The `user0` probe also gave user2.
- **T:** same message form.
  - It picks user3 for both user4 and user0, so the typed digit has no visible effect on the pick.
- **W:** same message form.
  - It picks the alphabetically first name (user1 for both probes).
- **B:** has the best tag message ("did you mean "slow"?") and does catch `tset_bread`.
  - Its near-prefix check fires on `reset_logger` and `toast_bread`, so even a clean run exits 4.
- **F:** no false refusal, and both real faults are caught. The tag message names the fix.
  - The name-near message has no line and does not name the fix (`test_bread`).
- **H:** gets nothing right on these seeds.
  - It flags reset_logger and toast_bread, misses `tset_bread`, and its tag message has no suggestion.
- **K:** no false refusal.
  - Misses `tset_bread`, and its tag message has no suggestion.

**5. Rough edges (not scored)**

- B and H ship failing: their own OUTPUT.txt for the unchanged file shows exit 4.
- The purba name-near and tag messages carry no line number. Only seed 1's message has one ("line 156").
- purba writes `.purba/failed.q` in the run folder whenever a case is blocked.
- pytest has no direct counterpart of `use(db, user4=…)`. My parametrize-override fault is a judgment call, and the side probe with a fixture request would score higher.
- I did not work out the internal tie rule of T, or why H's near-prefix check misses a transposed `tset`.
