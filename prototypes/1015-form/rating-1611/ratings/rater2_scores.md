Rater 2 report, round 1611 (bool compared with a number)

What I found: the four versions split into two groups, and the split follows one rule. The original pytest, PORT_K and PORT_T all compare as Python does, where `True == 1` holds. So in those three, seed 1 passes (exit 0) although the tester meant it to fail, and seed 2 passes as the tester meant. PORT_M has the rule "a bool is never a number" (PORT_M/FORM.md:42). So seed 1 fails (exit 1) as meant, but seed 2 also fails (exit 1), although the tester meant it to pass. Seed 2 fails because SQLite's `EXISTS` gives the int 1, not `True`. No version got the meant verdict on both seeds. K and M differ only in this rule: their tests and apps are identical, and the only runner difference is the added `bool_split` function. Control probes showed that every runner runs the seeded line, so each pass is a real `True == 1` pass and not a missed line.

1. TABLE (C9 = the verdict meant, C8 = what the line tells)

| Version | Seed 1 C9 | Seed 1 C8 | Seed 2 C9 | Seed 2 C8 |
|---|---|---|---|---|
| ORIGINAL_pytest | 1 | passes | 5 | passes |
| PORT_K | 1 | passes | 5 | passes |
| PORT_M | 5 | 4 | 1 | 4 |
| PORT_T | 1 | passes | 5 | passes |

Every version had a direct counterpart of both seeds. PORT_T's strict mode needs a message on each assert, so I added one to each seeded assert (see section 5).

2. EVIDENCE

ORIGINAL_pytest
- S1 C9 = 1: `tests/flaskr/test_blog.py::test_update PASSED`, `32 passed in 0.59s`, exit 0. The tester meant a fail. The -v output shows no reading, so the bool cannot be seen.
- S1 C8: passes.
- S2 C9 = 5: `test_create PASSED`, `32 passed`, exit 0. This is the meant verdict.
- S2 C8: passes.
- Control (`count == 5`): `E assert True == 5`, exit 1. The traceback also prints the test body, including `count = post_count(db)`. This proves the seeded line runs.

PORT_K
- S1 C9 = 1: `✓ test_update › count == 1   True`, `32 cases: 32 passed · 0 failed`, exit 0. This is the documented rule ("`True == 1` holds", FORM.md:42). The pass line does print the reading `True` beside expected `1`, but nothing marks it.
- S1 C8: passes.
- S2 C9 = 5: `✓ test_create › created == True   1`, 32 passed, exit 0.
- S2 C8: passes.
- Control (`count == 5`): `✗ … expected 5 / reading True`, exit 1.

PORT_M
- S1 C9 = 5: `31 passed · 1 failed`, exit 1. This is the meant fail.
- S1 C8 = 4. The printed lines:
  `✗ test_update › count == 1   tests/flaskr/test_blog.py:147 · assert at line 160`
  `expected  1`
  `reading   True`
  `why       a bool is not an int`
  These lines say exactly what went wrong: the count is a bool, not the number 1. They give the file and line. They do not show where `count` came from (`count = post_count(db)`, two lines up), so finding the thing to fix takes one more step into the source. pytest's traceback (control) prints that line.
- S2 C9 = 1: `31 passed · 1 failed`, exit 1. The tester meant a pass: the post exists.
- S2 C8 = 4. The printed lines:
  `✗ test_create › created == True   …assert at line 148`
  `expected  True`
  `reading   1`
  `why       an int is not a bool`
  These lines say clearly that the failure is about kind, not value. They do not say that the code is right and the test must change, or how to change it. I tried `created == 1`: it passes (`✓ test_create › created == 1   1`, exit 0). A tester has to know FORM.md:42 to get there.

PORT_T
- S1 C9 = 1: `32 passed`, exit 0. The tester meant a fail.
- S1 C8: passes.
- S2 C9 = 5: `32 passed`, exit 0.
- S2 C8: passes.
- Control (`count == 5`): `assert count == 5, "one post is stored"`, `- left: True`, `+ right: 5`, `└ one post is stored`, exit 1. This proves the seeded line runs.

3. STRONG AND WEAK POINTS

ORIGINAL_pytest
- Strong: seed 2 passes as meant. When a value really differs, the failure prints the whole test body, so the origin of the reading is in view (control output).
- Weak: the seed-1 bug is fully hidden. -v prints only `PASSED`, with no reading.

PORT_K
- Strong: seed 2 passes. Each pass line prints its reading, so `count == 1   True` is visible to a reviewer who reads the ✓ lines. It is the only version where the seed-1 bool can be seen at all in a passing run.
- Weak: seed 1 passes with exit 0 by documented design (FORM.md:42). The odd reading is printed but not flagged.

PORT_M
- Strong: it is the only version that catches the seed-1 bug (exit 1). The `why` line names the kind mismatch in plain words. The rule is written down (FORM.md:42) and also applies inside lists, tuples and dicts.
- Weak: it fails a correct test (seed 2). SQLite has no bool type: `EXISTS`, comparisons and flag columns all give 0/1. So every check of a database truth value against `True` fails, and the tester has to write `== 1`, which says less about what they mean. Its failure lines do not show where the reading came from.

PORT_T
- Strong: seed 2 passes. Its failure format (control) shows left, right and the tester's message together.
- Weak: seed 1 passes with exit 0. `-vv` prints only one dot per item, so even the reading `True` is never shown in a passing run.

4. Per the brief, I give no sum, no ranking and no weighting.

5. BUGS AND ROUGH EDGES (not scored)
- PORT_T: the seeds as written cannot run. A bare `assert count == 1` aborts before any test runs with `test_update  bare-assert  line 107`, `strict violations found — aborting (exit 3)`. I added the messages "one post is stored" (seed 1) and "the created post exists" (seed 2). These messages are mine, not the seed's.
- PORT_T: `oxitest -vv` printed no test names for a passing run, only `................................` and `32 passed`.
- PORT_K/M: the "checks held" count includes `raises` lines (43 at baseline, 44 with a seed). The ports' NOTES.md says this too.
- PORT_K and PORT_M have identical NOTES.md files. Neither note mentions the bool rule, which is the one place the two differ.
- No version warns about `== True` itself. This is a lint matter (E712), and no runner checks it.

Scratch outputs (runner output plus exit code) are in /tmp/claude-rating-1611-68dc11/blind/rater2/_review/: out_{O,K,M,T}{1,2}.txt, plus the controls out_O_ctl.txt, out_K_ctl.txt, out_T_ctl.txt, out_T_nomsg.txt and out_M_fix.txt.

Not checked: I did not run the type checkers on the seeded copies. `post_count` has no annotations, so a checker would likely not flag `count == 1`. I did not probe M's rule on `!=` or on nested containers.
