# Rater 3: the report, as the rater gave it

KEY (not seen by the rater): sketch=M where=T way-out=K both=W oxitest=Q

I ran all six seeds in a copy of each version, 36 runs in all, with TMPDIR under `_review/tmp`. K, M, T and W are the same form with the same test files: `diff -r` shows no difference in `tests/`, `app/`, `cases.py` or `FORM.md`. Only the wording in `run.py` differs. M prints bare messages. K adds fix hints. T adds a file:line for each fixture and each raise. W adds both the locations and the hints. So the four differ only on seeds 1 to 4. On seeds 5 and 6 they print the same line. Q (oxitest) finds fixtures by their `Fixture[T]` type, not by name, so seed 1 runs with no fault there. On seed 2 Q prints a wrong cycle path, and on seed 4 it drops the exception type. pytest prints the most and is the most exact on a fixture that raises.

**1. Scores** (* = scored on the nearest thing, because the version has no counterpart)

| | s1 | s2 | s3 | s4 | s5 | s6 |
|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 4 | 4 | 5 | 5 | no fault | 3* |
| PORT_K | 4 | 3 | 4 | 4 | 4 | 5 |
| PORT_M | 3 | 3 | 4 | 4 | 4 | 5 |
| PORT_Q | no fault | 2 | 4 | 3 | no fault* | 4* |
| PORT_T | 4 | 4 | 5 | 5 | 4 | 5 |
| PORT_W | 5 | 4 | 5 | 5 | 4 | 5 |

Exit codes: s1 form 1 / Q 0 / pytest 1; s2 to s4 all 1; s5 form 1 / Q 0 / pytest 0; s6 form 1 / Q* 3 / pytest* 2.

**2. Evidence**

ORIGINAL_pytest
- s1 (`def client(ap)`): "fixture 'ap' not found", with `def client(ap):` at conftest.py:35. The "available fixtures:" list holds `app`, but there is no "did you mean". This is repeated in 12 blocks.
- s2 (`client(app, auth)`): "recursive dependency involving fixture 'client' detected". It shows `def client(app, auth)` at conftest.py:35 and `def auth(client)` at :60. Both ends of the loop are visible.
- s3: the source line with a caret, then "AttributeError: 'Flask' object has no attribute 'test_clint'. Did you mean: 'test_client'?" and "conftest.py:38". This is complete.
- s4: `> path = app.config["DATABSE"]`, "KeyError: 'DATABSE'", conftest.py:22. This is complete, but the run prints 223 lines, with the fixture body 12 times.
- s5: no counterpart. The original is already a parametrize list of tuples, and its baseline run passes: no fault.
- s6*: no `case(…)`. The nearest thing is two stacked `parametrize("client", [False]/[True], indirect=True)` marks. Output: "test_blog.py::test_create_update_validate: duplicate parametrization of 'client'". It names the test and the input, but gives no line and no fix, and stops the whole run ("Interrupted: 1 error during collection").

PORT_K
- s1: "the parameter app of client has no default, and the runner cannot see which fixture builds it: give app a default, `app: Flask = use(…)`, or a value". It gives what is wrong and the fix shape. It gives no line for `client`, and `use(…)` does not name `App`.
- s2: "validate_create refused test_blog.py:167 / a cycle of fixtures: client → auth → client: drop one use(…) of it". The case line is given, but not which `use(…)` closes the loop: dropping the one at :70 would be wrong.
- s3: "project error: client raised AttributeError: 'Flask' object has no attribute 'test_clint'". It names the fixture and the attribute, but no line.
- s4: "project error: App.sample raised KeyError: 'DATABSE'". It names the stock and the method, but no line.
- s5: "a case of test_format at line 41 has no name, so the run cannot show it: bind each case to a name of its own, `name = case(test, …)`, once". This is clear. But it names only one of two faults. When I bound names by unpacking the comprehension, four new refusals came: "gives expected=…, an expected value, which computes `expected`; an expected value is a literal…".
- s6: "validate_create sets the parameters of client twice, at test_blog.py:169 and test_blog.py:170; the case has one client, so keep one use(client, …) that sets them". It gives what, where (both lines), why and the fix.

PORT_M
- s1: the same text with no hint: "…cannot see which fixture builds it". It gives no line and no fix shape.
- s2: "a cycle of fixtures: client → auth → client". It gives no hint and no location for each link.
- s3, s4, s5, s6: the same lines as K.

PORT_T
- s1: "the parameter app of client at tests/flaskr/test_blog.py:52 has no default…". It gives the line but no fix shape.
- s2: "client → auth (test_blog.py:167) → client (test_blog.py:70)". It shows that auth enters at the case line, which points to the fix. It does not name the `app=` input.
- s3: K's line plus "raised in client() at tests/flaskr/test_blog.py:54".
- s4: K's line plus "raised in sample() at tests/flaskr/test_blog.py:31".
- s5, s6: the same lines as K.

PORT_W
- s1: T's location plus K's hint ("…at test_blog.py:52… give app a default, `app: Flask = use(…)`, or a value").
- s2: T's per-link locations plus ": drop one use(…) of it". It still does not say which link to drop.
- s3, s4: the same lines as T.
- s5, s6: the same lines as K.

PORT_Q
- s1: renaming the parameter to `ap: Fixture[Flask]` gives "32 passed", exit 0. Q injects by type, so this is no fault. A probe, not scored: dropping the wrapper (`ap: Flask`) gives "Error in fixture 'client': client() missing 1 required positional argument: 'ap'", with "Hint: check the fixture function body". That hint points the wrong way.
- s2: "FixtureCycleError: fixture cycle detected: auth → client → client" and "Hint: break the cycle by removing a dependency…". The path is wrong: it reads as client depending on itself. It gives no file and no line.
- s3: "Error in fixture 'client': 'Flask' object has no attribute 'test_clint'". It names the fixture and the attribute, but gives no type and no line.
- s4: "Error in fixture 'app': 'DATABSE'". The KeyError type is lost, and there is no line.
- s5*: the nearest thing is a dict comprehension spread into `@oxi.parametrize(**format_strings, …)`. It runs, with 32 passed: no fault.
- s6*: Q has no way for a case to set a fixture's input. The nearest thing is two stacked `oxi.partial(Route, path=…)` layers. Output: "TypeError: parametrize: field overlap between layers: ['path']. Each layer must provide disjoint fields." at test_blog.py line 107. It names the field and the rule. It also prints oxitest's internal frames, and the run aborts with 0 items collected (exit 3).

**3. Strong and weak points**
- **pytest.** Strong: it shows the source line and a file:line for each fault, and the fixture chain (s2). It gives a "Did you mean" (s3). Weak: the volume (s4 prints the fixture body 12 times). It gives no name suggestion on s1. On s6* it gives no line and halts the whole run.
- **All four forms.** Strong: s6 is the best line of the round, giving both lines, the reason and the fix. Each case-level fault prints the case and its line. Weak: on s5 only one of two faults is named. On s3 and s4, the line "random was seeded for this case; … --seed N … repeats it" is noise for a fixed fixture fault.
- **K vs M.** The hints help most on s1. On s2 the hint is generic.
- **T vs M.** The locations decide s3 and s4 (the raise line) and s2 (where each link enters).
- **W** has both the hints and the locations. It still never names the `app=` input in s2.
- **Q.** Strong: every fixture fault names the fixture ("Error in fixture 'app'"). Weak: the wrong cycle path (s2), the lost exception type (s4), no file:line at all, and one generic hint repeated 12 times. A wrongly named parameter is never caught (s1).

**4.** No sums, ranking or weighting are given.

**5. Bugs and rough edges (not scored)**
- **Form.** FORM.md says "A refusal names every fault at once", but s5 shows one fault and hides the non-literal `expected` (probe in `_review/probe5/K`).
- **Form.** A fixture raise prints as "!" refused and is also counted as a project error ("12 refused · 12 project errors"). FORM.md describes project errors as "⚠", for `discard` and `restore` only.
- **Q.** The cycle path "auth → client → client" is wrong. `str(KeyError)` is printed without its type.
- **Q.** NOTES.md places the fixtures in `tests/__fixtures__.py`; they are in `tests/flaskr/__fixtures__.py`. NOTES.md says `Fixture[T]` is "injected by annotation". The s1 run confirms it.
- **Q and pytest.** Both s6* probes abort the whole run, so the loguru tests never run.

I did not run the type checkers: they are outside criterion 8. The s6 scores for pytest and Q, and the s5 result for Q, are on stand-in faults that I chose, not on the seeds as written. All runs and edited copies are in `/home/snregales/.claude/jobs/6e5a1f96/tmp/eval-fx/blind/rater3/_review/` (`s1`–`s6`, `probe1`, `probe5`; seeded sources in `src/`).
