Rater 1 report: when a check compares a bool and a number

The four versions split into two camps. Three of them compare the way Python does: the original pytest, PORT_M and PORT_T (oxitest). In those three, `True == 1` holds, so both seeds pass. Seed 2 is right to pass, but seed 1 hides the real bug. PORT_K's runner treats a bool as never equal to a number. It catches the bug in seed 1 with a clear line. It also fails seed 2, where the code is correct. SQLite's `EXISTS` gives back `1` and the check compares it with `True`. So each version gets exactly one of the two seeds right, and they get opposite seeds wrong. The only failure lines to score come from PORT_K, because no other version fails on either seed.

How I scored criterion 9: 5 means the run gave the verdict and exit code the tester meant. 1 means the opposite. No run fell between.

**1. Scores**

| Version | Seed 1 · crit 9 | Seed 1 · crit 8 | Seed 2 · crit 9 | Seed 2 · crit 8 |
|---|---|---|---|---|
| ORIGINAL_pytest | 1 | passes | 5 | passes |
| PORT_K | 5 | 5 | 1 | 3 |
| PORT_M | 1 | passes | 5 | passes |
| PORT_T | 1 | passes | 5 | passes |

**How I ran it**
- I made one copy per version per seed under `_review/<version>_seed{1,2}`. Each seed was applied alone, and each run used its own `TMPDIR` under `_review/`.
- The output of each run is in `_review/out_<version>_<seed>.txt`, with `EXIT=` on its last line.
- PORT_K and PORT_M have the same `test_blog.py` and the same `app/`. Their runners differ in one place only: `bool_split` in `run.py:2035-2048`, which PORT_K calls for `==` at `run.py:2063-2064`.
- PORT_T runs with `strict = "abort"`, which refuses an assert with no message. So I wrote the two messages myself: `"one post is stored"` and `"the created post exists"`.
- The original and PORT_T print nothing per check when a test passes. To prove the seeded check really ran there, I flipped the expected value in control copies (`count == 0`, `created == False`). All four control runs failed with exit 1 on the seeded line.

**2. Evidence**

ORIGINAL_pytest
- Seed 1, crit 9 = 1: `tests/flaskr/test_blog.py::test_update PASSED`, `32 passed`, EXIT=0. The bug passes. Control: `E assert True == 0` at `test_blog.py:68`, so the line runs and `count` is `True`.
- Seed 1, crit 8: passes.
- Seed 2, crit 9 = 5: `test_create PASSED`, `32 passed`, EXIT=0, as meant. Control: `E assert 1 == False`.
- Seed 2, crit 8: passes.

PORT_K
- Seed 1, crit 9 = 5: `31 passed · 1 failed`, EXIT=1. The only failure is the seeded check.
- Seed 1, crit 8 = 5: `✗ test_update › count == 1 … assert at line 160` / `expected 1` / `reading True` / `why a bool is not an int`. The line says what went wrong: `count` came back as a bool, not a number. It also points at what to change: whatever produced `count`, which is `post_count`. It does not name `post_count`, but line 157 is one look away.
- Seed 2, crit 9 = 1: `31 passed · 1 failed`, EXIT=1, but the tester meant a pass.
- Seed 2, crit 8 = 3: `✗ test_create › created == True … line 148` / `expected True` / `reading 1` / `why an int is not a bool`. The mechanism is exact, and the fix is one step away: `created == 1` passes (probe: `✓ test_create › created == 1   1`, EXIT=0). But ✗ means a failure, and `FORM.md:231` says "a failure is the code's" fault. Here the code is correct and the test must change. The line does not say that Python would hold `1 == True`, or that the rule belongs to the form.

PORT_M
- Seed 1, crit 9 = 1: `✓ test_update › count == 1   True`, `32 passed`, EXIT=0. This is what `FORM.md:42` says will happen: "`True == 1` holds".
- Seed 1, crit 8: passes.
- Seed 2, crit 9 = 5: `✓ test_create › created == True   1`, EXIT=0, as meant.
- Seed 2, crit 8: passes.

PORT_T
- Seed 1, crit 9 = 1: `................................ 32 passed`, EXIT=0. Control: `- left: True / + right: 0`, so the line runs.
- Seed 1, crit 8: passes.
- Seed 2, crit 9 = 5: `32 passed`, EXIT=0, as meant. Control: the run fails at line 95.
- Seed 2, crit 8: passes.

**3. Strong and weak points**

ORIGINAL_pytest
- Strong: seed 2 passes as meant. When the check does fail (control), the line shows the bool: `assert True == 0`, with source context.
- Weak: seed 1 ships the bug silently. `-v` prints only `PASSED`, so nothing in the output shows that `count` is `True`.

PORT_K
- Strong: it is the only version that catches seed 1. One check fails, with expected, reading and a "why" line, and the other 31 cases still pass. The rule is written down (`FORM.md:42`), and the runner does what it says.
- Weak: a correct test that compares an SQLite int with `True` fails (seed 2). The ✗ blames the code (`FORM.md:231`), not the test.

PORT_M
- Strong: seed 2 passes. Every ✓ line prints the reading, so `count == 1   True` is visible to anyone who reads the passing output.
- Weak: seed 1 passes with exit 0. The bug is visible only to someone who reads the passing lines.

PORT_T
- Strong: seed 2 passes. On a failure (control), the left/right diff and the message are clear.
- Weak: seed 1 passes. `-vv` (the command in RUN.md) prints only dots for passing tests, so no reading is ever shown. The form also makes the tester write a message on every assert, so part of what a failure line says comes from the tester, not the runner.

**4.** No sum, ranking or weighting.

One plain difference in kind, not a weight: the wrong verdicts are not the same kind of wrong. The seed 1 false passes (original, PORT_M, PORT_T) are silent and exit 0. PORT_K's seed 2 false failure is loud, exits 1, and is fixed with `== 1`.

**5. Bugs and rough edges (not scored)**
- **PORT_K `!=` gap:** the bool rule covers `==` only (`run.py:2063`). On a bool `True`, `assert count == 1` and `assert count != 1` both fail (probe: lines 160 and 161 both ✗). So neither way of writing the check passes. `FORM.md:42` states this ("`True != 1` fails too, as in Python").
- **PORT_K / PORT_M seed hint:** every failure prints `random was seeded for this case; python run.py --seed N … repeats it`, even when the test uses no `random`. It is noise.
- **PORT_K / PORT_M bytes readings:** each `in` check on bytes prints the whole HTML page as its reading, even when it holds. The porters noted this too.
- **PORT_T verbosity:** `-vv` ("full" in `oxitest run --help`) still prints one dot per passing test, with no names.
- **PORT_T cache:** oxitest wrote `.oxitest_cache` into each copy. This is allowed by the task.
- The original folders were not touched. A `find -newer` after the runs found no changed file.

Not checked: the loguru file, which no seed touches, and the type checkers, which are outside these two criteria.
Risk: the two PORT_T messages are mine. A different message would change PORT_T's failure text, but no seed made PORT_T fail, so no PORT_T score depends on them.
