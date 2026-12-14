# Rater 2

The final report of rater 2, as it gave it. Its key: sketch=K second-name=M keyed-case-line=Q oxitest=T.

Summary: the three form ports (K, M, Q) use the same test files and notes. Their runners differ in only two ways: the name of the check, and whether a refused `case(...)` lists the names to write. All three refuse every seed before it runs. Each prints a line that points to the right line, and each can let a case through with a one-line suppression that carries a reason. Q's line for a case gives the exact fix. M's check name matches what actually happens. pytest and oxitest (T) have no by-position check. A value in the right order runs with no line, and a swap is seen only when it changes a value or raises. Separately, I found a bug that K, M and Q share: a suppressed case drops an extra positional value without a word.

1. SCORES

| version | 8 What the line tells | 9 Letting a case run on purpose |
|---|---|---|
| ORIGINAL_pytest | 2 | 2 |
| PORT_K | 4 | 3 |
| PORT_M | 4 | 4 |
| PORT_Q | 5 | 3 |
| PORT_T | 2 | 1 |

All runs are under `_review/`, and their outputs are in `_review/<copy>.out`. TMPDIR was `_review/tmp/<copy>`.

2. EVIDENCE

PORT_K (criterion 8 = 4)
- Seed 1. With the name, `use(incomplete_frame, simulate=_simulate_no_frame_available)` passed: 33 passed, exit 0. By position, it printed `! enable_no_frame_available refused  tests/test_activation.py:180` and `[parameter-by-position] use(incomplete_frame, …) gives 1 value by position; name it: simulate=… (line 183)`. Exit 1. The line gives what went wrong, where, and the exact fix.
- Seed 2 printed `[parameter-by-position] enable_no_frame_available passes 2 inputs by position: name each` at `:176`. Exit 1. It gives what and where, but not which names. I had to read the test header (`:161`) to get `writer`, `incomplete_frame_context`.
- Seed 3 printed `format_message passes 4 inputs by position: name each` at `test_add_option_format.py:40`. Exit 1. Same: no names.
- The bracket name says "parameter", but the words on the line say "value" and "inputs".

PORT_K (criterion 9 = 3)
- I wrote `# purba: suppress[parameter-by-position] enable_no_frame_available gives writer, then the frame fixture, in the test's parameter order` above `@before`. Result: `✓ enable_no_frame_available …`, then `⚠ suppressed [parameter-by-position] … name each` and the reason. The count was `· 1 suppressed`, exit 0.
- I could copy the name from the brackets. The line does not give the comment syntax; that is in FORM.md:210.
- In the test file, "parameter-by-position" sits above a `def` that has parameters, so a reader can take it for a rule about the def. FORM.md:207 itself says "gives a value by position".
- The suppression covers every case of the test (FORM.md:210), not only the one case I meant.
- A wrong name gets a hint: `suppress[value-by-position] names no check; did you mean 'parameter-by-position'?`

PORT_M (criterion 8 = 4)
- The output is the same as K except for the name in brackets. Seed 1: `[value-by-position] use(incomplete_frame, …) gives 1 value by position; name it: simulate=… (line 183)`. Seed 2: `… passes 2 inputs by position: name each`. Seed 3: `format_message passes 4 inputs by position: name each`. All exit 1.
- The name matches the words "value by position". Cases still give no names.

PORT_M (criterion 9 = 4)
- `# purba: suppress[value-by-position] <reason>` gave `⚠ suppressed [value-by-position] …` and `· 1 suppressed`, exit 0. Writing it was as easy as in K.
- The text in the file names what it lets pass: a value given by position.
- The same limits as K apply: the syntax is not on the line, and the suppression covers every case of the test.

PORT_Q (criterion 8 = 5)
- Seed 1 printed the same line as K: `… name it: simulate=… (line 183)`.
- Seed 2 printed `… passes 2 inputs by position: name each: writer=…, incomplete_frame_context=…`.
- Seed 3 printed `… passes 4 inputs by position: name each: message=…, format=…, expected=…, writer=…`.
- All exit 1. Each line alone tells me what to type.

PORT_Q (criterion 9 = 3)
- The suppression works the same as in K (exit 0, `· 1 suppressed`). Its `⚠` line in the report lists `writer=…, incomplete_frame_context=…`, which helps a reader of the report.
- The text in the file uses the same name as K, "parameter-by-position", with the same ambiguity.

ORIGINAL_pytest (criterion 8 = 2)
- Seed 1 has no counterpart: a pytest fixture takes a per-case value only as `request.param`, which has no name. The nearest is `parametrize("incomplete_frame_context", [_simulate_no_frame_available], indirect=True)`. It passed (32 passed, exit 0) with no line.
- Seed 2 has no counterpart either, because the test's inputs are fixtures resolved by name. The nearest is a swap in `test_disable`: `(False, "tests")`. It printed `FAILED tests/test_activation.py::test_disable[False-tests] - TypeError: Inval...` with `name = False / should_log = 'tests'`. Exit 1. I had to work out the swap from the bound values.
- Seed 3 swap printed `FAILED …test_format[Message: {message}-a-Message: a\n]` and `assert 'a\n' == 'Message: a\n'`, exit 1. Again I could only infer the swap.

ORIGINAL_pytest (criterion 9 = 2)
- There is no by-position check, so there is nothing to suppress. A by-position value runs with no record.
- What a tester has instead is a per-case xfail: `pytest.param(False, "tests", marks=pytest.mark.xfail(raises=TypeError, strict=True, reason="values swapped by position on purpose: …"))`. It printed `XFAIL …test_disable[False-tests] - values swapped by position on purpose: …`, exit 0. It is scoped to one case and prints its reason.
- The failure line did not point me to this route.

PORT_T (criterion 8 = 2)
- Seed 1 has no counterpart: oxitest has no fixture inputs that a case can set (NOTES: "oxitest has none"). The nearest is `FrameCase(simulate_no_frame_available)`. It passed: `53 passed`, exit 0, no line.
- Seed 2 is the same edit, because the test has one input. Silent, exit 0.
- Seed 3, `FormatCase("a", "Message: {message}", "Message: a\n")`, was silent too: 53 passed, exit 0.
- I also ran swaps, which are not the seeds. `FormatCase("Message: {message}", "a", …)` printed `message_field - test_format`, `message = 'Message: {message}', fmt = 'a'` and `- left: 'a\n' + right: 'Message: a\n'`, exit 1. `ActivationCase(False, "tests")` was reported as `1 error` (TypeError).
- pyright and ty flag the typed swap: `test_activation.py:54:35 … "Literal[False]" is not assignable to "str"`. They miss a swap of two values of the same type (0 errors).

PORT_T (criterion 9 = 1)
- There is no such way. The only text is a free comment, `# by position on purpose: FrameCase has one field…`. The run did not change (53 passed), and nothing reads or prints the comment.
- I could find no per-case xfail. `@oxi.mark.xfail(reason=…)` on `test_disable` applied to all 9 cases: `8 xpassed · 44 passed · 1 xfailed`, exit 1, and the reason was not printed.

3. STRONG AND WEAK POINTS

- **K.** Strong: it refuses before the run; the line names the case and the line; the `use()` line names the fix. Weak: a refused case says "name each" with no names; the check name "parameter" does not match the line's own words "value/inputs".
- **M.** Strong: the same refusal as K; its check name matches FORM.md:207 and the printed words. Weak: a refused case gives no names, as in K.
- **Q.** Strong: every refusal lists the exact `name=…` to write, for a case and for `use()`. Weak: it uses K's ambiguous check name. A probe with 5 values for 4 parameters printed `passes 5 inputs … name each: message=…, format=…, expected=…, writer=…`: four names, and no "(takes 4)" as the `use()` line gives.
- **pytest.** Strong: per-case xfail with a printed reason; ids show the values in order. Weak: no signal for a value given by position. A swap shows up only as a failure on values.
- **T.** Strong: a typed case dataclass lets pyright and ty catch a swap of two values of different types. The failure block shows the case name, the bound values and the porter's message. Weak: positional values pass silently under `strict = "abort"`, and there is no per-case way to accept something on purpose.

4. No sum, ranking or weighting.

5. BUGS AND ROUGH EDGES (not scored)

- **Bug in K, M and Q.** Under a suppression, an extra positional value is dropped without a word. `case(test_format, "a", "Message: {message}", "Message: a\n", use(writer), "extra")` with the suppression gave `✓ format_message`, exit 0, in Q (`_review/Q_s3extra`) and in K (`_review/K_s3extra`). FORM.md:211 promises "as in a call", and a call would raise TypeError. The cause is `dict(zip(params, case.args))` in run.py (Q:980). M has the same code but was not run.
- A suppression is per test only (FORM.md:210), so it cannot be scoped to the one case it means.
- In all three ports, pyright and ty give the same diagnostic count with and without the positional seeds (26/25), so only the runner catches them.
- oxitest's `-vv` printed only dots; no names of passing cases.

Not checked: M's 5-values case; per-case marks in oxitest; any oxitest docs (outside my folder).
