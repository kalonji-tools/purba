# Rater 1

The final report of rater 1, as it gave it. Its key: sketch=T second-name=M keyed-case-line=K oxitest=Q.

K, M and T run the same runner. Each one refuses every value given by position and prints a line with a name in brackets. They differ only in that name and in whether the case-level line names the inputs: K names them, M and T only say "name each". All three let a by-position case run through a `# purba: suppress[<name>] <reason>` comment above the test's `def`. pytest and Q never refuse a value by position. An in-order positional passes silently in both. A swapped one shows up only as a later failure. Neither has a way to let a by-position value through on purpose, because it is never stopped. The scores below follow from runs in `<eval>/blind/rater1/_review/` (outputs in `out_<version>_<seed>.txt`). TMPDIR pointed under `_review/tmp/`.

**1. Scores**

| version | 8 What the line tells | 9 Letting a case run on purpose |
|---|---|---|
| ORIGINAL_pytest | 3 | 2 |
| PORT_K | 5 | 3 |
| PORT_M | 4 | 4 |
| PORT_Q | 2 | 2 |
| PORT_T | 4 | 3 |

**2. Evidence**

**ORIGINAL_pytest** — a parametrize tuple is positional already, so each seed swaps two values.
- Seed 1 has no counterpart, because a fixture gets a choice only as one `request.param`. The nearest thing is an indirect parametrize on `("writer", "incomplete_frame_context")`.
  - In order it passes (`[None-_simulate_no_frame_available] PASSED`).
  - Swapped, it errors at setup (exit 1): `ERROR at setup of test_log_before_enable_incomplete_frame_context[_simulate_no_frame_available-None]` … `yield from request.param(monkeypatch)` … `TypeError: 'NoneType' object is not callable` at `tests/conftest.py:63`.
  - The id shows the order, but the line points into the fixture, not the case. It never says "position".
- Seed 2 (nearest: `("tests", False)` swapped in `test_disable`) fails, exit 1: `FAILED tests/test_activation.py::test_disable[False-tests] - TypeError: Inval...`. The long form shows `name = False`, `should_log = 'tests'` and the swapped tuple in the decorator source. A reader can infer the swap from the bound values; the error comes from loguru's `_logger.py:1901`.
- Seed 3 fails, exit 1: `test_format[Message: {message}-a-Message: a\n]`, with `message = 'Message: {message}', format = 'a'` and `assert 'a\n' == 'Message: a\n'`. The swap is visible from the bound values. Nothing says what to change.
- Criterion 9: there is no way to allow a value by position, because it is the norm and is never refused. The nearest a tester has is `pytest.param(False, "tests", marks=pytest.mark.xfail(raises=TypeError, strict=True, reason=…))`. With `-rx` it prints `XFAIL …test_disable[False-tests] - values swapped by position on purpose…` (exit 0). That lets a failure stand, not a position.

**PORT_K / PORT_M / PORT_T** — the test files are identical. `diff` of `run.py` shows two differences: line 580 (`BY_POSITION = "parameter-by-position"` in K and T, `"value-by-position"` in M), and K's extra key list at lines 983-984.
- The seed 1 fixture with `simulate=` passes (53/53, exit 0). Given by position, it is refused (exit 1): `! enable_no_frame_available refused   tests/test_activation.py:180` / `[parameter-by-position] use(incomplete_frame, …) gives 1 value by position; name it: simulate=… (line 183)`. M prints the same with `[value-by-position]`. All three give the cause, both lines and the exact fix.
- Seed 2 is refused, exit 1, at `tests/test_activation.py:176`:
  - K: `[parameter-by-position] enable_no_frame_available passes 2 inputs by position: name each: writer=…, incomplete_frame_context=…`
  - M: `[value-by-position] … passes 2 inputs by position: name each`
  - T: `[parameter-by-position] … name each`
- Seed 3 is refused, exit 1, at `tests/test_add_option_format.py:40`:
  - K: `… passes 4 inputs by position: name each: message=…, format=…, expected=…, writer=…`
  - M and T: `… name each`. The tester must open the test to learn the four names.
- Criterion 9: I copied the bracket name from the line into `# purba: suppress[<name>] <reason>` above the `@before` of the test. All three pass (exit 0) and print `⚠ suppressed [<name>] …`, the reason on the next line, and `· 1 suppressed` in the count.
  - The friction is the same in all three:
    - The printed line gives neither the comment syntax nor its place; both come from FORM.md.
    - A comment above the case line that the refusal names is silently ignored. The same refusal comes back, with no hint (`out_PORT_K_s2_caseline.txt`).
    - The suppression covers every case of the test, not the one case.
  - A wrong name gets help: `suppress[value-by-position] names no check; did you mean 'parameter-by-position'?`
  - In the test file, M's `suppress[value-by-position]` names what it lets pass: a value given by position, the line's own words. K's and T's `parameter-by-position` reads like a property of the test's `def`. That is the one point between M and K/T.

**PORT_Q** — Q has no `use(…)`, and its fixtures take no value from a case.
- Seed 1 has no counterpart. The nearest thing is the fixture choice given by position, `FrameCase(simulate_no_frame_available)`: `53 passed`, exit 0, no line.
- Seed 2 is the same edit, because the test has one input. Again `53 passed`, exit 0.
- Seed 3, `FormatCase("a", "Message: {message}", "Message: a\n")`, gives `53 passed`, exit 0, no line.
- Extra swap probes:
  - `ActivationCase(False, "tests")` gives `parent_package - test_disable` / `name = False, should_log = 'tests'` / `TypeError: Invalid name … not: 'bool'`. It counts as `1 error`, exit 1. pyright and ty flag line 54.
  - The same-type swap in `FormatCase` gives `message_field - test_format` / `message = 'Message: {message}', fmt = 'a'` / `format 'a' should render 'Message: {message}' as 'Message: a\n'`, exit 1. Both checkers stay clean.
  - Neither header gives the case's file or line.
- Criterion 9: there is nothing to allow. A reason can only be a plain comment. The runner never reads or reports it (`53 passed`).

**3. Strong and weak points**

- **ORIGINAL_pytest**
  - Strong: the failure shows every value bound to its name, and the source with the offending tuple.
  - Weak: it reports a symptom far from the cause (`conftest.py:63`, loguru `_logger.py:1901`). The short summary truncates to `TypeError: Inval...`. A same-type swap would pass if the values gave the same result.
- **PORT_K**
  - Strong: every seed is caught before it runs, with the case's `file:line` and the exact `name=…` fix, including the order.
  - Weak: the bracket name is a slightly wrong noun. The suppression's place (above the `def`) differs from the line the refusal names, and a misplaced one is silent.
- **PORT_M**
  - Strong: the same early catch. The bracket name matches the printed words and reads well as a suppression.
  - Weak: seeds 2 and 3 say only "name each". It has the same silent-misplacement edge.
- **PORT_T**
  - Strong: the same early catch, with the case's `file:line`.
  - Weak: it has both small weaknesses — no key list, and the `parameter-…` name.
- **PORT_Q**
  - Strong: the frozen-dataclass cases let ty and pyright catch a swap across types. The port's assert messages make a failure readable.
  - Weak: an in-order positional is silent. A same-type swap is caught only by its assert. The case header has no path or line.

**4.** No sum, ranking or weighting is given.

**5. Bugs and rough edges (not scored)**
- K/M/T: a `# purba: suppress[…]` comment directly above the refused case line is silently ignored. The runner gives no "misplaced suppression" notice.
- K/M/T: pyright gives 26 errors before and after each seed, so no checker sees a positional `case(...)`. Only the runner does.
- K/M/T: the count line omits "skipped" and adds an unnamed `(54 checks held)`, which differs from FORM.md. NOTES finding 6 says the same.
- Q: a swapped case raising inside the act is counted as an `error` (`E`), not a failure.
- pytest: an indirect parametrize on a fixture with `params=` replaces both param items, so the run drops from 53 to 52.

I did not run ty on K/M/T or pytest. I did not run the swap probes in K/M/T with the suppression on. The Q and pytest seeds are "nearest thing" stand-ins, so their scores rest partly on extra probes I chose.
