# Rater 3

Key: nested=M flat=Q oxitest=K ([`KEY.txt`](KEY.txt)). The report as the rater gave it.

The two form ports, M and Q, are the only versions that catch all three seeds and name each one with a bracketed check name. They are also the only ones that offer a targeted, reasoned way to let a breach pass. M and Q share the same runner and the same test files; they differ only in `cases.py:34` (`LINES = "nested"` in M, `"flat"` in Q), so every difference between them is in what gets printed. pytest catches only seed 2, and it does so with a precise collection error. oxitest (K) catches none of the seeds. Where pytest and K fail at all, it is because seed 1 makes a shared writer, and the failure looks like a bug in the format code. Neither has a way to let a breach pass, only a blanket `xfail`.

## 1. Scores

| Version | 8: default | 8: copied case | 9: default | 9: copied case |
|---|---|---|---|---|
| ORIGINAL_pytest | 3 | 1 | 2 | 1 |
| PORT_K (oxitest) | 1 | 1 | 2 | 1 |
| PORT_M | 5 | 5 | 4 | 4 |
| PORT_Q | 4 | 4 | 3 | 4 |

All outputs and exit codes are in `/tmp/claude-1467/eval/blind/rater3/_review/<V>_<seed>.out`. Every baseline run passed: 32 of 32, exit 0.

## 2. Evidence

### ORIGINAL_pytest

- **Seed 1** (`writer=make_writer()`, with the conftest builder copied in; parametrize cannot leave a value out of one case, so every case uses the default): exit 1, 5 failed. `AssertionError: assert 'Message: a\nNope\n' == 'Nope\n'`. The diff shows that output builds up across cases. Nothing names the default, and the failure looks like a bug in the format code.
- **Seed 2**: exit 2. `In tests/flaskr/test_blog.py::test_login_required: function already takes an argument 'path' with a default value`. This line names the test, the parameter and the clash, so the fix is clear. But it is a collection error: `Interrupted: 1 error during collection`, and none of the 32 tests ran.
- **Seed 3** (`pytest.param("/create", id="create_again")`): exit 0, `33 passed`. Silent. A plain copy of `"/create"` gets renamed to `[/create0]`/`[/create1]`, which is only a faint hint.
- Criterion 8, default = 3: seed 2 is told well, seed 1 points at the wrong cause.
- Criterion 9, default = 2: `@pytest.mark.xfail(reason=...)` gave exit 0 on the first try (`26 passed, 5 xfailed, 1 xpassed`). It covers all 6 cases and would hide any future format bug, and the reason never prints under `-v`. Seed 2 cannot be let pass at all.
- Criterion 9, copied case = 1: there is nothing to let pass. A plain comment that no tool reads is all the tester has.

### PORT_K (oxitest)

- **Seed 1**, two ways:
  - As a signature default (`writer: Writer = Writer()`): exit 1, `5 failed · 27 passed`, with `- left: 'Message: a\nNope\n'` and the porter's message `format 'Nope' should render 'b' as 'Nope\n'`. That message blames the format string.
  - As a case-field default (`field(default_factory=Writer)`, left out of `no_fields`): exit 0, `32 passed`. Silent.
- **Seed 2**: exit 0, `32 passed`. Silent. `strict = "abort"` does not flag it.
- **Seed 3**: exit 0, `collected 33 items` / `33 passed`. `-vv` prints only dots; the name `create_again` appears only in `--json`.
- Criterion 8 = 1 for both lines.
- Criterion 9, default = 2: `@oxi.mark.xfail(reason=...)` first gave exit 1 with `1 xpassed · 26 passed · 5 xfailed`, with no word saying why it failed (the default is `strict=True`). Adding `strict=False` gave exit 0. The reason shows only in `--json`, and the mark is test-wide.
- Criterion 9, copied case = 1: a plain `#` comment, never checked.

### PORT_M

- **Seed 1**: exit 1. `! refused: [default-with-cases] test_format has cases, so each case names each input: drop the default of writer, `= use(writer)`; give `writer=use(writer)` in format_no_field (line 43)` / `so none of its 6 case(s) runs`. This names the fault, the default, the case and the line, and gives both fixes.
- **Seed 2**: exit 1. `[default-with-cases] … drop the default of path, `= '/create'`` / `3 refused`.
- **Seed 3**: exit 1. `! login_required_create_again refused tests/flaskr/test_blog.py:94` / `[same-inputs] login_required_create_again gives the inputs of login_required_create (line 93): give it inputs of its own, or remove it`.
- Criterion 8 = 5 and 5.
- **Letting seed 1 pass**: `# purba: suppress[default-with-cases] format_no_field takes the stock writer…` placed above `@before`. Exit 0 on the first try, with `1 suppressed`. The `⚠ suppressed` line sits under `format_no_field`, followed by the reason.
- **Letting seed 3 pass**: `# purba: suppress[same-inputs] …`. Exit 0, with the `⚠` line under `login_required_create_again`.
- Criterion 9 = 4 and 4. The bracketed name is the suppression key, but the comment syntax is only in `FORM.md:212`, not on the printed line. The suppression covers every case of the test (FORM.md:212), so a second, unplanned duplicate (`login_required_update_again`) passed with exit 0 and had the first case's reason printed under it.

### PORT_Q

- **Seed 1**: exit 1. `tests/loguru/test_add_option_format.py::test_format project error: [default-with-cases] the parameter writer has a default, and each case of a test names each input`. It names the test and the parameter, but not which case leaves `writer` out. The count reads `26 cases … 1 project error`: the 6 cases drop out of the count.
- **Seed 2**: exit 1, the same form: `the parameter path has a default…`.
- **Seed 3**: exit 1. `…::test_login_required project error: [same-inputs] the case login_required_create_again at line 94 gives the inputs of the case login_required_create at line 93`. Both cases and both lines are named; what to change is left implicit.
- Criterion 8 = 4 and 4.
- **Letting the seeds pass**: the same comments as in M give exit 0 on the first try.
- Criterion 9, default = 3: the `⚠` line `the parameter writer has a default…` never names a case. In a probe where a second case also left `writer` out, it passed with exit 0 and no line named it, whereas M listed `format_no_field (line 44), format_function (line 59)`.
- Criterion 9, copied case = 4: it has the same test-wide scope issue as M (`2 suppressed`, the wrong reason under the second copy).

## 3. Strong and weak points

- **pytest**
  - Strong: the seed-2 error is exact.
  - Weak: that error stops the whole run (exit 2, 0 tests run). Seeds 1 and 3 are silent or point at the wrong cause. `xfail` is blanket and its reason is hidden.
- **K**
  - Strong: the assert messages make the seed-1 failure readable.
  - Weak: all three seeds are silent or misattributed. `xfail` needs `strict=False` with no hint why, and its reason only reaches `--json`. A shared mutable default on a test with cases passes strict mode.
- **M**
  - Strong: every line names the fault, the cases and the lines, and gives the fix. The `refused` count shows the scale ("none of its 6 case(s) runs"). A stale suppression is caught: `! line 88 suppresses same-inputs, which test_login_required does not break`, exit 1.
  - Weak: the suppression is test-wide. The `⚠` still prints "drop the default…/remove it" under a suppression the tester chose on purpose.
- **Q**
  - Strong: a one-line `file::test project error: [name]` with node ids. The seed-3 line is complete about what went wrong. It has the same stale-suppression check.
  - Weak: the default line never names the case that leans on the default, before or after suppression. The cases of a test it refuses vanish from the count (`26 cases`). It has the same test-wide scope as M.

## 4. No sum, ranking or weighting.

## 5. Bugs and rough edges (not scored)

- **M and Q**: one `suppress[same-inputs]` lets later, different duplicates through and prints the first case's reason under them (the `M_p_more` and `Q_p_more` probes).
- **M and Q**: a `# purba:` comment with a blank line before the `def` is silently ignored. The original error comes back, with no hint that a misplaced suppression was seen (the `p_blank` probes).
- **M and Q**: no printed line gives the suppression syntax.
- **K**: the default `xfail` is strict. The exit-1 summary `1 xpassed` does not say "strict".
- I read `oxitest.mark.__doc__` through the venv's Python to find `xfail`.

I did not run pyright or ty on any seeded copy. I also took M and Q's identical tests and runner from `diff` rather than a full read of `run.py`.
