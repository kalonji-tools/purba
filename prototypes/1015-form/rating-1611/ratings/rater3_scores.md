RATER 3: bool vs number seeds, criteria 9 and 8

Three versions use plain Python equality, where `True == 1` holds: the original (pytest), PORT_K (its own runner) and PORT_M (oxitest). Each of them passes both seeds. Seed 2 should pass, so they get it right. Seed 1 should fail, so they get it wrong: the buggy bool count goes through without a sound. PORT_T (its own runner, with the rule "a bool is never a number" at FORM.md:42) gives the opposite result. It fails both seeds: seed 1 correctly, and seed 2 wrongly. No version gives both verdicts that the testers meant. The two seeds pull against each other: a strict rule catches seed 1 only by also failing seed 2.

I ran every version in copies under `_review/`, each with its own TMPDIR. First I ran each one unchanged: all four exited 0 with 32 passed. Each version has a counterpart of both seeds. In K and T, I put the reads before the first check, because FORM says "the act ends at the first check". In M, each assert has a message, because a message-less assert aborts the run (probe below).

1. TABLE

| Version | S1 crit 9 | S1 crit 8 | S2 crit 9 | S2 crit 8 |
|---|---|---|---|---|
| ORIGINAL (pytest) | 1 | passes | 5 | passes |
| PORT_K (own runner, Python ==) | 1 | passes | 5 | passes |
| PORT_M (oxitest) | 1 | passes | 5 | passes |
| PORT_T (own runner, bool is never a number) | 5 | 4 | 1 | 3 |

Every wrong verdict scores 1, whether it is a silent pass or a loud fail. The difference between those two shows only under criterion 8.

2. EVIDENCE

ORIGINAL
- S1, crit 9 = 1: `tests/flaskr/test_blog.py:68 assert count == 1` gave `test_update PASSED`, `32 passed`, exit 0. The tester meant a fail. A control (`count == 2`) failed with exit 1, so the check does run. It passes only because True == 1.
- S1, crit 8: passes.
- S2, crit 9 = 5: `:58 assert created == True` gave `test_create PASSED`, exit 0, as the tester meant. A control (`== False`) failed with `assert 1 == False`.
- S2, crit 8: passes.

PORT_K
- S1, crit 9 = 1: `:160 assert count == 1` gave `✓ test_update › count == 1   True`, then `32 cases: 32 passed … (44 checks held)`, exit 0.
- S1, crit 8: passes.
- S2, crit 9 = 5: `:148` gave `✓ test_create › created == True   1`, exit 0.
- S2, crit 8: passes.

PORT_M
- S1, crit 9 = 1: `:107 assert count == 1, "an update adds no post"` gave only dots, `32 passed`, exit 0. A control (`== 2`) failed with exit 1 and printed `- left: True  + right: 2`, so the check does run.
- S1, crit 8: passes.
- S2, crit 9 = 5: `:95` passed, exit 0. A control (`== False`) failed with `- left: 1 + right: False`.
- S2, crit 8: passes.

PORT_T
- S1, crit 9 = 5: exit 1, `31 passed · 1 failed`. Only test_update failed, which is the verdict the tester meant.
- S1, crit 8 = 4: it printed `✗ test_update › count == 1   tests/flaskr/test_blog.py:147 · assert at line 160 / expected 1 / reading True / why a bool is not an int`. This tells you exactly what went wrong and where: the count is a bool. To learn what to change, you must open line 157 to see that `count` came from `post_count(db)`. The line does not name the function. Per FORM, `✗` means "the code's fault", which is correct here.
- S2, crit 9 = 1: exit 1, `31 passed · 1 failed`, but the tester meant a pass.
- S2, crit 8 = 3: it printed `✗ test_create › created == True … assert at line 148 / expected True / reading 1 / why an int is not a bool`. The mismatch is clear, and `reading 1` shows that the post does exist. But `✗` marks this as the code's fault ("A refusal is the test's fault; a failure is the code's"), and here the code is right: the check must change. The line gives no hint of a fix. I probed two fixes and both pass with exit 0: `created == 1` and `bool(created) == True`.

3. STRONG AND WEAK POINTS

ORIGINAL
- Strong: seed 2 passes as meant. A failing comparison shows the bool plainly: `assert True == 2`.
- Weak: seed 1 is a silent pass. `-v` shows only `PASSED`, with no sign of the bool.

PORT_K
- Strong: seed 2 passes. Its pass lines print the reading, so `count == 1   True` is in the log for a careful reader. FORM.md:42 says plainly that "`True == 1` holds".
- Weak: seed 1 still passes with exit 0. The bug is visible only if someone reads the passing lines.

PORT_M
- Strong: seed 2 passes. Its failure box shows the left and right values and the message (from the controls).
- Weak: seed 1 is a silent pass, and even `-vv` prints only dots, so the True reading never appears. `oxitest run --help` shows no option for comparing bools and numbers. `--strict` covers only bare-assert, dict-parametrize, mark reason and marker description.

PORT_T
- Strong: it is the only version that catches seed 1, and its failure line includes a `why` that names the type clash. The rule is written down (FORM.md:42), and the fixes are easy (both probed).
- Weak: seed 2, a correct SQLite `EXISTS` result of 1, fails and is labelled a code fault. The strict rule applies to `==` only (see section 5).

4. No sum, ranking or weighting is given.

5. BUGS AND ROUGH EDGES (not scored)
- PORT_T: with a `True` reading, `count == 1` and `count != 1` both fail, so a check and its opposite fail together. The `!=` failure has no `why` line: `expected != 1 / reading True`. FORM.md:42 says this on purpose ("`True != 1` fails too, as in Python"), but it contradicts "a bool is never a number". Order operators are not covered: `✓ test_update › count >= 1   True`. The code confirms this: `bool_split` runs only for `ast.Eq` in `PORT_T/run.py`, around line 2061.
- PORT_T: going by FORM only (not probed), a bare `assert x` is refused and only `assert not x` exists. So you cannot check that an int flag is truthy without writing `== 1` or `bool(...)`.
- PORT_M: if the seeded assert has no message, the run aborts before any test runs: `STRICT VIOLATIONS … test_update  bare-assert  line 107`, exit 3. The tester must write a message just to run the check.
- PORT_M: failure headers print the full absolute path.
- PORT_K and PORT_T are the same except for FORM.md:42 and `bool_split`/`verdict` in run.py (checked with diff).

All copies, outputs (`out_*.txt`) and exit codes (`exits.txt`) are in /tmp/claude-rating-1611-68dc11/blind/rater3/_review/.

Not checked: I did not run the type checkers (uvx might download), so I do not know whether pyright or ty flags `created == True` or the bool return. I tried only one placement of each seed per version.
