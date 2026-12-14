# Rater 3

The final report of rater 3, as it gave it. Its key: sketch=M second-name=T keyed-case-line=K oxitest=Q.

K, M and T are the same port, run by three builds of one runner. The test files, NOTES.md and FORM.md are the same in all three. Only two things differ. The check's name is `parameter-by-position` in K and M, and `value-by-position` in T (run.py:580, FORM.md:207). When a whole case gives its values by position, K lists the keywords to write; M and T say only "name each" (run.py:983). All three refuse every seed and name the check in brackets. None of their lines says the check can be suppressed. The pytest original and the oxitest port Q have no check for a value by position. Q ran all three seeds silently, with exit 0. pytest shows a swap only through the failure the swap causes.

**1. Scores**

| version | 8 What the line tells | 9 Letting a case run on purpose |
|---|---|---|
| ORIGINAL_pytest | 3 | 3 |
| PORT_K | 5 | 4 |
| PORT_M | 4 | 4 |
| PORT_Q | 2 | 2 |
| PORT_T | 4 | 4 |

**2. Evidence**

Every run is under `<eval>/blind/rater3/_review/<copy>/out.txt`, with the exit code on the last line.

**PORT_K: criterion 8 = 5.** Seed 1 by name (`K_s1a`) gave `✓ enable_no_frame_available › result == 'yes\n'`, exit 0.
- Seed 1 (exit 1): `! enable_no_frame_available refused tests/test_activation.py:180` / `[parameter-by-position] use(incomplete_frame, …) gives 1 value by position; name it: simulate=… (line 183)`. It tells what went wrong, the line, and the exact fix.
- Seed 2 (exit 1): `[parameter-by-position] enable_no_frame_available passes 2 inputs by position: name each: writer=…, incomplete_frame_context=…`. It gives the complete fix.
- Seed 3 (exit 1): `format_message passes 4 inputs by position: name each: message=…, format=…, expected=…, writer=…`. It gives the complete fix.

**PORT_K: criterion 9 = 4.** I wrote `# purba: suppress[parameter-by-position] enable_no_frame_available gives writer and incomplete_frame_context in the test's order, on purpose` above `@before`. The run then gave `33 passed … · 1 suppressed`, exit 0, and printed `⚠ suppressed [parameter-by-position] … name each: writer=…, incomplete_frame_context=…` with the reason on the next line.
- What costs points:
  - The refused line never says that a suppression exists. I needed FORM.md:210 for the syntax and the placement.
  - My first placement was above the case line, the line the refusal points to (`K_s2sup_atcase`). The runner ignored it without a notice: same refusal, exit 1.
- What holds: a suppression with no reason is refused (`line 160: suppress[parameter-by-position] gives no reason`).

**PORT_M: criterion 8 = 4.** Seed 1 gave the same line as K, with `name it: simulate=…`. Seed 2: `[parameter-by-position] enable_no_frame_available passes 2 inputs by position: name each`. Seed 3: `format_message passes 4 inputs by position: name each`. For seeds 2 and 3 the line says what is wrong and where, but I had to open the test to find the names.

**PORT_M: criterion 9 = 4.** The suppression text is identical to K's and the result is the same: exit 0, `1 suppressed`. The ⚠ line lists no names. It has the same silent-misplacement cost as K, because the code is the same.

**PORT_T: criterion 8 = 4.** The lines are the same as M's, but with `[value-by-position]`. In seed 1 the bracketed name repeats the line's own words ("gives 1 value by position").

**PORT_T: criterion 9 = 4.** I wrote `# purba: suppress[value-by-position] …`, which gave exit 0 and `1 suppressed`. A wrong name was refused with a hint (`T_s2supwrong`): `suppress[parameter-by-position] names no check; did you mean 'value-by-position'?`. The name says what the comment lets pass, a value given by position, and matches FORM.md:207's own words. A reader can misread "parameter-by-position" as being about the test's own parameters. That difference is real, but smaller than one step of the scale.

**PORT_Q: criterion 8 = 2.**
- Seed 1 has no counterpart: no case can set a fixture's input. The nearest edit is to choose the fixture by position, `FrameCase(simulate_no_frame_available)`. Because `FrameCase` has one field, this is also seed 2.
- Seeds 1+2 (`Q_s1s2`): `53 passed`, exit 0. Nothing printed.
- Seed 3 `FormatCase("a", "Message: {message}", "Message: a\n")`: `53 passed`, exit 0. Nothing printed.
- pyright and ty were clean on every seed.
- An extra swap probe (not a seed) failed clearly: `message_field - test_format`, `message = 'Message: {message}', fmt = 'a'`, `- left: 'a\n' + right: 'Message: a\n'`, plus the assert's message.

**PORT_Q: criterion 9 = 2.** There is no way, and none is needed: seed 2 already runs. A tester can only add a bare `#` comment, which oxitest never reads or reports. A reader of the file gets no text from the tool.

**ORIGINAL_pytest: criterion 8 = 3.** Its values are already given by position, so I swapped values instead.
- Seed 1 has no counterpart: a fixture gets only `request.param`, one value per case. The nearest edit was to swap the two entries of `params=[…]` in conftest:60. Result: 53 passed, exit 0. Only the order of the ids changed.
- Seed 2 has no tuple in that case, so I swapped the values in test_enable's `("", True)` to `(True, "")`. Result: `FAILED tests/test_activation.py::test_enable[True-] - TypeError: Invalid name...`, exit 1. The header shows `name = True, should_log = ''`. It tells the symptom; you infer the swap.
- Seed 3, swapped message and format: `FAILED …test_format[Message: {message}-a-Message: a\n]`, with `message = 'Message: {message}', format = 'a'` and `assert 'a\n' == 'Message: a\n'`, exit 1. The swap is visible in the bound values, but the cause and the fix are never stated.

**ORIGINAL_pytest: criterion 9 = 3.** pytest has no check to suppress. What a tester has instead is `pytest.param(True, "", marks=pytest.mark.xfail(raises=TypeError, strict=True, reason="values given by position, swapped on purpose: name=True must raise"))`. It gave `test_enable[True-] XFAIL (values given by ...)` and `52 passed, 1 xfailed`, exit 0.
- It is a standard idiom, and `strict=True` enforces it.
- It marks an expected failure; it does not let the case pass, and it says nothing about position.
- The reason is cut short in the `-v` line.

**3. Strong and weak points**

- **ORIGINAL_pytest.**
  - Strong: a failure binds each value to its name in the header, and the id shows the values.
  - Weak: no guard on the order of values. The short summary cuts the reason (`TypeError: Invalid name...`). A swap that kept the result the same would pass unseen.
- **PORT_K.**
  - Strong: each seed is refused before it runs, with the file and line and the exact keywords to write. A suppression needs a reason and is reported in the count line.
  - Weak:
    - The case is refused even when its values are in the right order. With the suppression, the same case passed.
    - The line never mentions the suppression.
    - A misplaced suppression is ignored without a notice.
    - The suppression covers every case of the test and sits 16 lines above the case that needs it.
    - Type checkers add nothing: pyright gives 26 errors and ty 25 diagnostics, before and after each seed.
- **PORT_M.**
  - Strong: same as K.
  - Weak: same as K, and the case lines say only "name each".
- **PORT_T.**
  - Strong: same as M. The bracketed name matches the rule's text, and a wrong name gets a "did you mean" hint.
  - Weak: same as M.
- **PORT_Q.**
  - Strong: each case is a named dataclass. When a wrong value does change the result, the failure is clear (the swap probe), and type checkers are clean.
  - Weak:
    - It is silent on all three seeds.
    - The order of the dataclass fields silently gives a positional value its meaning.
    - It has no counterpart for seed 1.
    - Seeds 1 and 2 become the same edit.

**4.** I give no sum, ranking or weighting.

**5. Bugs and rough edges (not scored)**

- **K, M, T:** a `# purba: suppress[…]` placed directly above the case's line is ignored without a word (`K_s2sup_atcase`).
- **K, M, T:** the count line has no skipped count (`33 cases: 33 passed · 0 failed · 0 refused · 0 blocked · 1 suppressed (33 checks held)`). This matches the porters' own finding 6.
- **Q:** `oxitest -vv --color=never` printed only dots, no line per item.
- **pytest `-v`:** it cuts the xfail reason short (`XFAIL (values given by ...)`).

I did not test the "did you mean" hint in K or M (their code path is the same as T's). I did not try a swap with K, M or T's suppression in place.
