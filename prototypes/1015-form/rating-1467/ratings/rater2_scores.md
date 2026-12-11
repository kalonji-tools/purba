# Rater 2

Key: nested=Q flat=M oxitest=K ([`KEY.txt`](KEY.txt)). The report as the rater gave it.

I seeded all three faults in every version, including ORIGINAL_pytest, and kept each run's output and exit code. Only the two form ports, M and Q, name a default on a test with cases or a copied case. In both, a tester can let each fault pass with a one-line comment that holds a reason, and both runners print that reason. pytest and K pass the copied case and say nothing. K also passes the default seeds and says nothing. pytest blocks seed 2 with a clear line but stops the whole run, and it shows seed 1 only as failures that never name the default. M and Q have the same tests, the same cases.py and the same run.py. The one difference is run.py:34, `LINES = "flat"` in M and `"nested"` in Q, so only the printed lines differ.

**1. Scores**

| Version | C8 default | C8 copied case | C9 default | C9 copied case |
|---|---|---|---|---|
| ORIGINAL_pytest | 3 | 1 | 2 | 1 |
| PORT_K | 1 | 1 | 2 | 1 |
| PORT_M | 4 | 4 | 4 | 4 |
| PORT_Q | 5 | 5 | 4 | 4 |

**2. Evidence**

**ORIGINAL_pytest**

- C8, seed 1 (exit 1). This is the nearest form of the seed: pytest's parametrize cannot leave `writer` out of only one case. So the seed is `writer=_make_writer()`, and no case names `writer`. The lines are `test_format[b-Nope-Nope\n] FAILED` and `assert 'Message: a\nNope\n' == 'Nope\n'`, with "5 failed, 27 passed". They tell you that output builds up from case to case. They never say "default", and they make loguru look broken.
- C8, seed 2 (exit 2). The line is `In tests/flaskr/test_blog.py::test_login_required: function already takes an argument 'path' with a default value`, then `Interrupted: 1 error during collection`. It names the test and the parameter, and the change you must make is clear. But none of the 32 tests ran.
- C8, seed 3 (exit 0). The line is `test_login_required[create_again] PASSED`, with "33 passed". Nothing flags the copy. With a plain duplicate and no id, pytest renames the two cases `[/create0]` and `[/create1]`, which is only a faint hint.
- C9, default. pytest has no suppression. `@pytest.mark.xfail(reason=...)` on seed 1 gives exit 0 ("26 passed, 5 xfailed, 1 xpassed"), and `-rxX` prints the reason. But the mark hides every failure of the test, and its text says "expected to fail", not "this default is allowed". On seed 2 there is no way at all: with the xfail mark added, the run still stops with exit 2.
- C9, copied case. There is no way to let it pass, and none is needed because nothing fires. A tester has only a plain comment, which no tool reads or checks.

**PORT_K (oxitest)**

- C8, seed 1. In K's own form of the seed, the case class gets `writer: Writer = field(default_factory=Writer)`, the test parameter gets `writer: Writer = Writer()`, and `no_fields` leaves `writer` out. The output is `32 passed`, exit 0: the run is silent. With only the parameter default (variant s1a), the run gives exit 1 and "5 failed · 27 passed". It prints `no_fields - test_format … - left: 'Message: a\nNope\n'`, the case's values and the assert message. Like pytest, it never names the default.
- C8, seed 2. `path: str = "/create"` gives `32 passed`, exit 0: silent.
- C8, seed 3. `create_again=Route(path="/create")` gives `33 passed`, exit 0. Even with `-vv` the run prints only dots, so the copy's name never appears.
- C9, default. There is no suppression. On s1a, `@oxi.mark.xfail(reason=...)` first gave exit 1, because xfail is strict by default and case `message_field` passed. With `strict=False` it gave exit 0 ("1 xpassed · 26 passed · 5 xfailed"). The run never prints the reason.
- C9, copied case. There is no way to let it pass, and none is needed. A tester has only a comment, as in pytest.

**PORT_M**

- C8, seed 1 (exit 1). The line is `tests/loguru/test_add_option_format.py::test_format project error: [default-with-cases] the parameter writer has a default, and each case of a test names each input`. It names the test, the parameter and the check. It does not name `format_no_field`, the case that leaves `writer` out. The 6 cases leave the count without a word ("26 cases: 26 passed · … 1 project error"). When I dropped only the default, a second run was needed: `! format_no_field refused … gives no 'writer', an input of test_format with no default`.
- C8, seed 2 (exit 1). The line is `…::test_login_required project error: [default-with-cases] the parameter path has a default…`. It tells both what is wrong and the fix (drop the default).
- C8, seed 3 (exit 1). The line is `…::test_login_required project error: [same-inputs] the case login_required_create_again at line 96 gives the inputs of the case login_required_create at line 93`. It names both cases and both lines. The change you must make is implied, not stated.
- C9, both lines. The bracket name tells you which check to name. The comment syntax, `# purba: suppress[<name>] <reason>`, comes from FORM.md:212, not from the printed line. My comment worked on the first try, and each run gave exit 0 with "1 suppressed". Under the case the run prints `⚠ suppressed [same-inputs] …`, and the reason on the next line. When I removed the copy, a stale suppression gave exit 1: `! line 88 suppresses same-inputs, which test_login_required does not break`. Two points cost a mark: the suppression covers the whole test, and the line does not tell you how to write it.

**PORT_Q**

- C8, seed 1 (exit 1). The lines are `! refused: [default-with-cases] test_format has cases… drop the default of writer, `= use(writer)`; give `writer=use(writer)` in format_no_field (line 43)` and `so none of its 6 case(s) runs`. The count says "6 refused". You get both changes in one round.
- C8, seed 2 (exit 1). The lines are `drop the default of path, `= '/create'``, `none of its 3 case(s) runs`, and "3 refused".
- C8, seed 3 (exit 1). The lines are `! login_required_create_again refused   tests/flaskr/test_blog.py:96` and `[same-inputs] … gives the inputs of login_required_create (line 93): give it inputs of its own, or remove it`.
- C9, both lines. The suppression is the same as in M and gave the same results: exit 0, and `⚠ suppressed …` followed by my reason. The stale-suppression error is the same.

**3. Strong and weak points**

- **ORIGINAL_pytest**
  - Strong: seed 2 is loud and names the parameter.
  - Weak: seed 2 stops the whole session. Seed 1 misleads. Seed 3 is silent. xfail is too broad a tool for this.
- **PORT_K**
  - Strong: when a case fails, the run prints the case's values and the assert message (s1a).
  - Weak: the run is silent on all three seeds in K's own form. `-vv` prints no case names. The strict default of xfail and the hidden reason make the workaround harder.
- **PORT_M**
  - Strong: each line names the check, the test and the parameter. For a copy, it names both cases with their lines. Suppressions and stale suppressions work.
  - Weak: seed 1 misses the case that leaves `writer` out, so the fix takes two runs. Cases that did not run leave the count without a word. The line has no words that tell you the fix.
- **PORT_Q**
  - Strong: each line gives the fix with the exact text and the line number, and says what did not run. Those cases count as refused.
  - Weak: the scope of a suppression and the stale-line placement are the same as in M (see section 5). The `⚠` line keeps "give it inputs of its own, or remove it" under a case that the tester let pass on purpose.

**5. Bugs and rough edges (not scored)**

- M and Q: one test-wide `suppress[same-inputs]` let a second, unrelated copy pass. With `login_required_update_again` added, the run gave exit 0 and "2 suppressed". It printed the /create reason under the update copy.
- M and Q: the stale-suppression line prints under `test_delete`, the last test of the file, not under `test_login_required`.
- M: a project error is not counted as a case. Seed 1 shows "26 cases" and seed 3 shows "32 cases", with no word about the cases that did not run.
- Q's FORM.md has no "project error" paragraph. M's FORM.md has one (line 236). This matches how each runner behaves.
- K: `xfail` is strict by default (`strict=True`), and its reason is never printed.
- My own mistake: in the first seed-1 attempt on pytest, a perl substitution put the helper between the decorator and the def. I restored the file and redid the change with the Edit tool before the run that I report.

All copies and outputs (`run*.txt`) are in `/tmp/claude-1467/eval/blind/rater2/_review/`. Each copy is named `<version>_s1`, `_s2`, `_s3` or `_s1a`, and `_pass`, `_stale`, `_second` or `_fix1` for the follow-up probes.

I did not run the type checkers on the seeds. On M and Q I suppressed only seed 1 (the default), not seed 2.
