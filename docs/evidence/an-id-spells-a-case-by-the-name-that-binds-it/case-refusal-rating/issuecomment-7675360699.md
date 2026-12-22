## Resolved

**The person picked the form that refuses both shapes. On criterion 8, which the spec puts first, it holds the top mean on both seeds, 5.00. The form that runs both holds 4.00 on a name bound again, and 2.00 on a case under an `if`.** Selection refuses a `case(…)` under a statement at the module's level, whether or not import runs it, and each `case(…)` of a name that the module binds again. [Rewrite the record of an id of a case, so that selection refuses a case(…) under a statement and each case(…) of a name bound again](https://github.com/kalonji-tools/purba/issues/1509) writes it into the record.

The rating is [`proto/1501-case-under-a-statement` at `9a5b6c93`](https://github.com/kalonji-tools/purba/tree/9a5b6c93/prototypes/1015-form/rating-1501): [the prompt](https://github.com/kalonji-tools/purba/blob/9a5b6c93/prototypes/1015-form/rating-1501/ratings/RATER_PROMPT.md), [the ported tests](https://github.com/kalonji-tools/purba/tree/9a5b6c93/prototypes/1015-form/rating-1501/benchmark), and the scores of [rater 1](https://github.com/kalonji-tools/purba/blob/9a5b6c93/prototypes/1015-form/rating-1501/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/9a5b6c93/prototypes/1015-form/rating-1501/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/9a5b6c93/prototypes/1015-form/rating-1501/ratings/rater3_scores.md). The second real test is dogpile.cache's `tests/cache/test_dbm_backend.py` at `dc9f4233`, whose original defines one of its four classes under `if has_fcntl:`.

A round compares only with itself.

5 is best. On criteria 4 and 5, 5 is simplest. Each cell is the mean of the three raters, then each rater's score. The raters scored criteria 1 to 7 on dogpile.cache's file alone, because the two forms hold one loguru file.

| criterion | pytest | oxitest | runs | refuses |
|---|--:|--:|--:|--:|
| 1. readability | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) |
| 2. clarity | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 3.67 (3 · 4 · 4) |
| 3. ease of use | 3.33 (3 · 4 · 3) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) |
| 4. complexity for the tester | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | 2.33 (3 · 2 · 2) |
| 5. complexity of the implementation | 4.00 (4 · 4 · 4) | 2.33 (2 · 2 · 3) | 1.67 (1 · 3 · 1) | 1.67 (1 · 3 · 1) |
| 6. minimum working test | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 3.33 (4 · 3 · 3) | 3.33 (4 · 3 · 3) |
| 7. fidelity | reference | 4.33 (4 · 5 · 4) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) |
| **8a. what the run tells: a name bound again** | 1.00 (1 · 1 · 1) | 1.00 (1 · 1 · 1) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| **8b. what the run tells: a case under an `if`** | 2.00 (2 · 2 · 2) | 1.00 (1 · 1 · 1) | 2.00 (2 · 2 · 2) | 5.00 (5 · 5 · 5) |

The picked form scored below the form that runs both on criteria 1 to 3: 3.00 to 4.00 on readability and on ease of use, and 3.67 to 4.00 on clarity. Its port copies the two tests of the class under `if has_fcntl:` into tests of their own under `@skip_if`. The two ports also differ in what each porter chose, so criteria 1 to 3 do not measure the rule alone.

The lines of the two forms, each confirmed by [a fresh probe](https://github.com/kalonji-tools/purba/blob/9a5b6c93/prototypes/1015-form/rating-1501/ratings/redteam.txt):

| the seed | runs | refuses |
|---|---|---|
| (a) a copy of a case keeps its name and takes the `ProxyBackend` arguments | `! a case of test_backend_delete at line 120 has no name, so the run cannot show it: bind each case to a name of its own, …`; the copy runs as `condition_delete`, with the new arguments; exit 1 | `! DBMBackendConditionTest_delete is bound at lines 144 and 145, so the name holds no one case: give each case a name of its own`; neither copy runs; exit 1 |
| (b) a case under `if RUN_EXTRA:`, run where it holds and where it fails | where it holds, the case runs; where it fails, the case is gone, and no line says so; exit 0 | the same line in both runs: ``! DBMBackendNoLockTest_delete at line 149 sits under the `if` at line 148, and the runner cannot see whether import binds it: put each case at the top of the module; to run a case only where a condition holds, give it a test of its own under @skip_if``; exit 1 |

pytest and oxitest pass both seeds with exit 0, and no line names the lost case (3 of 3).

The strong and the weak points, as the raters wrote them:

- **refuses**: the run names each seeded case, its lines and what to change, on both seeds (3 of 3). The two copied tests can drift, and raters 2 and 3 each changed one copy while the other still passed. It refuses a case under an `if` where the condition holds too, and one `@skip_if` joins the conditions of three classes, twice (3 of 3).
- **runs**: the plainest test bodies, 3 to 4 lines (3 of 3). A case under an `if` whose condition fails is gone with no line, and the later case of a name bound again runs the new arguments under the old name (3 of 3).
- **pytest**: the smallest test, 6 lines (3 of 3). Silent on both seeds, and pytest 9 never calls the module's `teardown()` (3 of 3).
- **oxitest**: the port keeps the shared file, the check `== NO_VALUE` and a cleanup that runs (3 of 3). Silent on both seeds, and one collection error collects 0 items for the whole run (3 of 3).

Found along the way. In the form that runs both, the later of two `case(…)` under one `if` passes a check that the same line at the top fails: `expected=len("a")` prints `✓ under_second`, where `top_second` is refused as a computed expected value (rater 1, the porter of "runs", and the probe).

Faults of this kit, not of a form. The first porter of "runs" read the switch of "refuses" in the runner, and moved the class under `if has_fcntl:` into copied tests. Its port was dropped, the form took the runner of `7d7d4d03`, and a fresh porter kept the `if` of the original. The raters still saw that the two forms' runners differ by the switch (3 of 3). [The README](https://github.com/kalonji-tools/purba/blob/9a5b6c93/prototypes/1015-form/rating-1501/README.md) lists each fault, with the raters who named it.

Unchecked: one porter ported each form, and each rater ran each seed once. Rater 1's claim that `run.py tests tests/dogpile` runs the file twice had no probe.

## What comes next

[Rewrite the record of an id of a case, so that selection refuses a case(…) under a statement and each case(…) of a name bound again](https://github.com/kalonji-tools/purba/issues/1509) writes the pick into [An id spells a case by the name that binds it](https://github.com/kalonji-tools/purba/blob/74bd5cb6/docs/decisions/an-id-spells-a-case-by-the-name-that-binds-it.md), and drops its link to this issue.

Assisted-by: Claude:claude-opus-5-5
