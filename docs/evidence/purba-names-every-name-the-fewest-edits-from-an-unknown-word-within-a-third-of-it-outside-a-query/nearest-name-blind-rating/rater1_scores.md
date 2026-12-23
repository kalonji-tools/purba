I ran every seed on a copy in /tmp/blind-eval-n4/blind/rater1/_review/<copy>/, and each copy keeps its output with the exit code in OUT.seed.txt. The five SET_1 builds give the same report except on a tie. When several parameters are equally near the wrong name, Q names all the tied ones, B lists every parameter, and D, H and K each pick a different single name. The SET_2 builds differ on three behaviours:
- **False alarm on a correct file:** F and R refuse the unchanged file's helper `reset_logger` (exit 4). T and W do not.
- **Swapped letters:** R and W catch the swapped-letter typo `tset_bread`. F and T miss it.
- **Tag suggestion:** R and W suggest the registered tag (`did you mean "slow"?`). F and T do not.

## 1. Scores

SET_1 × seed 1

| Version | Seed 1 |
|---|---|
| ORIGINAL_pytest | 2 |
| PORT_M (oxitest) | 4 |
| SET_1/PORT_B | 4 |
| SET_1/PORT_D | 3 |
| SET_1/PORT_H | 3 |
| SET_1/PORT_K | 3 |
| SET_1/PORT_Q | 5 |

SET_2 × seeds 0, 2, 3, 4

| Version | s0 | s2 | s3 | s4 |
|---|---|---|---|---|
| ORIGINAL_pytest | 5 | 5 | 1 | 3 |
| PORT_M (oxitest) | 5 | 2 | 3 | 2 |
| SET_2/PORT_F | 1 | 1 | 1 | 2 |
| SET_2/PORT_R | 1 | 1 | 3 | 4 |
| SET_2/PORT_T | 5 | 5 | 1 | 3 |
| SET_2/PORT_W | 5 | 5 | 4 | 5 |

## 2. Evidence

**ORIGINAL_pytest**
- **Seed 0:** `20 passed`, exit 0. It refuses nothing.
- **Seed 1 (my own fault):** fixtures `user1`/`user2`/`user3` feed a fixture `row`, and `@pytest.mark.parametrize("user4", ["d"])` sits on `test_db(row)` (line 110).
  - Output: `In tests/loguru/test_add_option_format.py::test_db: function uses no argument 'user4'`, `collected 0 items / 1 error`, exit 2.
  - It names the test and the wrong name. It gives no line and no valid names, and it blocks the whole module.
- **Seed 2:** `20 passed`, exit 0. Correct, nothing refused.
- **Seed 3:** `20 passed`, exit 0. `tset_bread` is silently not run.
- **Seed 4 (my own fault):** `@pytest.mark.slwo` at line 39, plus a new pyproject.toml that registers the markers `slow` and `network`.
  - Output: `test_add_option_format.py:39: PytestUnknownMarkWarning: Unknown pytest.mark.slwo - is this a typo?  You can register custom marks…`, exit 0.
  - It gives the right line and hints at a typo. It does not name `slow`, and the run still passes.

**PORT_M (oxitest, strict = "abort")**
- **Seed 0:** `20 passed`, exit 0.
- **Seed 1 (my own fault):** `oxi.partial(DbCase, user4="d")`, where the frozen dataclass `DbCase` has the fields `user2`, `user3`, `user1` (line 197).
  - Output: `TypeError: partial(DbCase): unknown field(s) ['user4'] / valid fields: ['user1', 'user2', 'user3']`, with a caret on line 197 inside a traceback through oxitest internals. `collected 0 items`, exit 3.
  - It names the wrong field, the line and all valid fields. The traceback adds noise, and the whole module is lost.
- **Seed 2:** `…::toast_bread  module-level-def   toast_bread line 189` / `strict violations found — aborting (exit 3)`.
  - This enforces a rule the project opted into ("no stray helpers", pyproject line 5).
  - It gives no reason and no fix, and the whole run aborts.
- **Seed 3:** `…::tset_bread  module-level-def   tset_bread line 189`, exit 3.
  - It catches the right function and line. The reason is identical to the helper case, and it never mentions the misspelled prefix.
- **Seed 4 (my own fault):** `@oxi.mark.slwo`, with `markers = ["slow: …", "network: …"]` in `[tool.oxitest]`.
  - A probe with `slow` passes, so the config is read.
  - Output: `unknown marker 'slwo' on …::test_function_format_without_exception` / `Hint: register it in pyproject.toml: … markers = ["slwo: <description>"]`, exit 3, 0 items.
  - The hint steers toward registering the typo, and it does not offer `slow`.

**SET_1 versions, seed 1.** Every build reports the same line 156, which matches `grep -n`, and blocks only this case: `21 cases: 20 passed, 1 blocked; 1 project error`, exit 4. Each prints `use(db, …) gives user4, which is no parameter of db (line 156)` followed by:
- **B:** `db takes user2, user3, user1`. The roster is complete, but it does not mark which names are near.
- **D:** `did you mean user1?`. It picks one of three equally near names.
- **H:** `did you mean user2?`. It picks one of three equally near names.
- **K:** `did you mean user3?`. It picks one of three equally near names.
- **Q:** `did you mean user2, user3 or user1?`. It names exactly the tied set, as a fix.

**SET_2 versions**
- **F:**
  - s0: `reset_logger project error: [name-near] reset_logger is not a test, and its name is near the prefix test`, exit 4. False alarm on a correct file.
  - s2: the same line, plus the same for `toast_bread`, exit 4. Both are false.
  - s3: only the `reset_logger` line, exit 4. `tset_bread` is not mentioned, so it misleads.
  - s4: `[tool.purba.tags] holds no tag "slwo"`, plus the `reset_logger` noise, exit 4. No suggestion.
- **R:**
  - s0: the same `reset_logger` false error, exit 4.
  - s2: `reset_logger` and `toast_bread` flagged, exit 4.
  - s3: `tset_bread … name is near the prefix test` is correct, but the `reset_logger` noise sits beside it, exit 4.
  - s4: `holds no tag "slwo"; did you mean "slow"?` plus the noise, exit 4.
- **T:**
  - s0: `20 cases: 20 passed`, exit 0.
  - s2: `20 passed`, exit 0.
  - s3: `20 passed`, exit 0. `tset_bread` is silently dropped.
  - s4: `holds no tag "slwo"`, `19 passed, 1 blocked`, exit 4. No suggestion.
- **W:**
  - s0: `20 passed`, exit 0.
  - s2: `20 passed`, exit 0.
  - s3: `tset_bread project error: [name-near] tset_bread is not a test, and its name is near the prefix test`, exit 4. It gives no line and no suggested name.
  - s4: `holds no tag "slwo"; did you mean "slow"?`, exit 4.

## 3. Strong and weak points

These rest on extra probes I ran on copies under `_review/P1_*`, `P2_*` and `P3_*`.

- **ORIGINAL_pytest:** Its report is clean when nothing is wrong. It never suggests a name. Seed 3 passes silently, and the unknown mark is only a warning. Under `--strict-markers` it errors with `'slwo' not found in markers configuration option`, still with no suggestion.
- **PORT_M:** It gives exact lines and full lists of valid fields. But one bad `partial` or an unknown marker empties the whole module, and the marker hint suggests registering the typo. The strict mode cannot tell a helper from a typo'd test.
- **B, D, H, K, Q (shared):** The report is one line with the correct line number, and only one case is blocked. A unique near name gives `did you mean password?` in all five builds. When no name is near, all five print `conn takes host, port, password`.
- **B:** On a tie it lists every parameter, including unrelated ones (probe: `acct takes host, user2, admin, user1`).
- **Q:** On a two-way tie it lists only the tied names (probe: `did you mean user2 or user1?`).
- **D, H, K:** Each picks one name on a tie, by a different rule. Probe for `user3`: D gives `user1`, H gives `user2`, K gives `user2`.
- **F:** It has false alarms (`reset_logger`, `toast_bread`) and misses swapped letters (`tets_bread`, `tset_bread`).
- **R:** It catches swapped letters and suggests tags, but it has the same false alarms as F.
- **T:** It has no false alarm on the seeds, but it misses swapped letters and gives no tag suggestion.
- **W:** It catches swapped letters and suggests tags, with no false alarm on the seeds.
- **All four SET_2 builds:** The probe flags the ordinary helper names `best_guess` and `latest_value` as near the prefix `test`.

## 4. No sums, ranking or weights are given.

## 5. Bugs and rough edges (not scored)

- PORT_M's NOTES.md places the autouse fixture in `tests/__fixtures__.py`. The real file is `tests/loguru/__fixtures__.py`.
- oxitest's seed-1 traceback shows runner internals (`_loader.py` line 277, `parametrize.py` line 127).
- H and W have byte-identical `purba.abi3.so` (md5 66a4e6e8…).
- My first SET_1 probe used `assert c`, which purba refuses as `[not-one-comparison]`. That masked the `use()` error, so I fixed the probe and reran it.

Not checked: oxitest without strict mode, and why the name-near check fires on some names and not others. I describe only what I saw.
