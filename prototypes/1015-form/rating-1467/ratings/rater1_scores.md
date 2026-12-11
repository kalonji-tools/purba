# Rater 1

Key: nested=Q flat=K oxitest=M ([`KEY.txt`](KEY.txt)). The report as the rater gave it.

The two form ports (PORT_K and PORT_Q) are the only versions whose runner names a default on a test with cases, or a copied case, at all. Both refuse the test and give each fault a bracketed name. A one-line comment with a reason lets the fault pass. PORT_Q's lines also say the exact edit and the case it applies to. PORT_K's single flat line names the fault but not the case that needs the change. pytest names seed 2 only. Its message is clear, but it stops the whole session. oxitest (PORT_M) is silent on seeds 2 and 3. For seed 1 it shows only symptoms: output that builds up across cases. A copied case passes silently in both pytest and oxitest.

PORT_K and PORT_Q run the same `run.py`. They differ only in `cases.py:34` (`LINES = "flat"` / `"nested"`) and one line of FORM.md.

## 1. Scores

| Version | 8: default | 8: copied case | 9: default | 9: copied case |
|---|---|---|---|---|
| ORIGINAL_pytest | 3 | 1 | 2 | 1 |
| PORT_K (form runner, flat lines) | 4 | 4 | 4 | 3 |
| PORT_M (oxitest) | 2 | 1 | 2 | 1 |
| PORT_Q (form runner, nested lines) | 5 | 5 | 4 | 3 |

## 2. Evidence

All output is in `/tmp/claude-1467/eval/blind/rater1/_review/*.out`, one copied folder per run.

**ORIGINAL_pytest**

- Seed 1, nearest form. pytest cases cannot name `writer`, so I gave the default `writer=_make_writer()` and no case names it. Exit 1, 5 failed: `assert 'Message: a\nNope\n' == 'Nope\n'`, and every failure shows the same `writer = <function _make_writer.<locals>.w at 0x734dc965f920>`. These lines show state shared between cases. They never say the cause is a default.
- Seed 2. Exit 2: `In tests/flaskr/test_blog.py::test_login_required: function already takes an argument 'path' with a default value`, then `Interrupted: 1 error during collection`. This line is clear, but it has no line number, and none of the 20 loguru items ran.
- Seed 3. Exit 0, `test_login_required[create_again] PASSED`, 33 passed. Without an id it prints `[/create0]` and `[/create1]`, which is the only hint.
- 9, default. `@pytest.mark.xfail(reason=…)` on seed 1 gave exit 0: `26 passed, 5 xfailed, 1 xpassed`. The reason prints only with `-rxX`, not with the RUN.md command. It swallows any AssertionError in all six cases. Seed 2 has no way to pass.
- 9, copied. pytest detects nothing, so there is nothing to suppress. A tester can write only a free comment.

**PORT_K**

- Seed 1. Exit 1: `tests/loguru/test_add_option_format.py::test_format project error: [default-with-cases] the parameter writer has a default, and each case of a test names each input`. It names the cause, but not the case or the line. It needed a second run, after I dropped the default, to get `! format_no_field refused … gives no 'writer'`.
- Seed 2. Exit 1: `…::test_login_required project error: [default-with-cases] the parameter path has a default, and each case of a test names each input`. The fix (drop the default) is implied, not stated.
- Seed 3. Exit 1: `…::test_login_required project error: [same-inputs] the case login_required_create_again at line 94 gives the inputs of the case login_required_create at line 93`. It names both cases and both lines. It does not say the fix.
- 9. `# purba: suppress[default-with-cases] <reason>` above the decorator, and `suppress[same-inputs]` above the def. Both runs exit 0. The report shows `⚠ suppressed [...]` under the affected case, and the reason on the next line. The name comes straight from the printed line, but the comment syntax is only in FORM.md. A misspelled name gets `did you mean 'same-inputs'?`.
- 9, copied, scored 3. The suppression covers the whole test. A second copy that I added, `login_required_update_again`, also passed (exit 0). It printed the first copy's reason, `login_required_create_again repeats login_required_create on purpose…`. The comment in the file names one case but lets every copy pass.

**PORT_M (oxitest)**

- Seed 1a, a test-parameter default `writer: Writer = Writer()`. Exit 1, 5 failed: `no_fields - test_format`, `- left: 'Message: a\nNope\n'`. The parameter line lists `message`, `fmt` and `expected`, but not `writer`, so the cause is hidden.
- Seed 1b, a `field(default_factory=Writer)` on the case class, with one case left out. Exit 0, `32 passed`, silent.
- Seed 2. Exit 0, `32 passed`, silent. A probe showed that the case's value wins (`path = '/no/such/route'`), so the default is dead code that nobody is told about.
- Seed 3. Exit 0, `33 passed`. Even with `-vv` it prints only dots, so the copy's name never shows.
- 9, default. `@oxi.mark.xfail(reason=…, strict=False, raises=AssertionError)` gave exit 0: `1 xpassed · 26 passed · 5 xfailed`. The reason is never printed. With the default `strict=True`, it exits 1 and shows no failure line. I found `mark.xfail` through `oxitest.mark.__doc__`, not from the output.
- 9, copied. Nothing to let pass.

**PORT_Q**

- Seed 1. Exit 1: `! refused: [default-with-cases] test_format has cases, so each case names each input:` / `drop the default of writer, `= use(writer)`; give `writer=use(writer)` in format_no_field (line 43)` / `so none of its 6 case(s) runs`. It gives the full fix in one run.
- Seed 2. Exit 1: `drop the default of path, `= '/create'``, with the count `3 refused`.
- Seed 3. Exit 1: `! login_required_create_again refused   tests/flaskr/test_blog.py:94` / `[same-inputs] login_required_create_again gives the inputs of login_required_create (line 93): give it inputs of its own, or remove it`.
- 9. It uses the same comment, results and typo hint as PORT_K. It has the same whole-test scope problem: the second copy also printed the first copy's reason.

## 3. Strong and weak points

- **ORIGINAL_pytest**
  - Strong: the seed 2 line names the test and the parameter. `xfail` takes a reason.
  - Weak: a copied case passes silently. Seed 2 stops the whole session. Seed 1 shows only symptoms. `xfail` hides every failure in the test, not just this one.
- **PORT_K**
  - Strong: one grep-friendly line per fault, with `file::test`. A suppression must give a reason, the name comes from the line, and a typo gets a hint.
  - Weak: the seed 1 line leaves out the case to fix, so it takes two runs. The count line says `26 cases … 1 project error`, which drops the 6 cases that did not run. A suppression's reason is reused for other faults of the same kind.
- **PORT_M**
  - Strong: failures show the case name and the assert message.
  - Weak: nothing ever names the default or the copied case. 4 of the 5 seed runs exit 0. The xfail reason is never printed, and the strict default exits 1 with no explanation.
- **PORT_Q**
  - Strong: the exact edit, the case and the line in one run. Counts are honest (`6 refused`).
  - Weak: the same whole-test suppression scope as PORT_K. Once suppressed, the warning still prints "drop the default…" above the reason, which reads as an instruction for something kept on purpose.

## 5. Bugs and rough edges (not scored)

- PORT_K and PORT_Q: a suppression shows its one reason under a different, later fault of the same name.
- PORT_K: a test refused for a default drops out of the case count.
- pytest: with the RUN.md flags, an xfail reason is not shown.
- oxitest: `-vv` prints no test names. A strict xfail gives exit 1 with no line that says why.
- oxitest: a default on a parameter that a case also fills is accepted with no notice.

I did not run the type checkers on the seeded copies. In PORT_K and PORT_Q I suppressed seed 1, not seed 2. For PORT_M and pytest, seed 1 is my nearest equivalent, because neither version lets a case name `writer`.
