# Port notes: test_extraneous_numerical_content

## Where the port differs

1. **Method → top-level function.** TESTS.md, "A test": purba does not call a method of a class.
2. **`@pytest.mark.xfail(strict=True)` → `@purba.known_failure("dateutil #1029: …")`.** SWITCHES.md: the reason is a non-empty string literal. The original mark has no reason, so I took it from the test's comment and issue link. A known failure is always strict.
3. **`expected = datetime(2000, 4, 20)`; `assert res == expected` → `assert res.isoformat() == "2000-04-20T00:00:00"`.** TESTS.md, "An expectation": an expected value is a literal. Same input, same expected date. For a naive datetime the two checks agree; a tz-aware result fails both.

## Rules missing, wrong or unclear

- **What is a literal?** TESTS.md does not say, and gives no route for a value with no literal form, such as a `datetime`. By trial, a constructor call is refused, bound to a name or inline:
  `project error: [computed-expected] line 22 computes datetime(2000, 4, 20), and an expected value is a literal`
- **"blocks the case as it runs" is wrong for `[computed-expected]`.** TESTS.md keeps `blocked:` for a file that did not load. purba prints this refusal as `project error:`, before any test runs; the count reads `1 blocked; 1 project error`.
- **The line number points at the assert (22), not at the line that computes `expected` (21):** `line 22 computes expected`.

## Surprises

- A known-failure line shows only the reason, not the reading (`2014-04-25T20:00:00`). So the run cannot show that the test still fails for the bug's reason. SWITCHES.md does not say what the line holds.
- purba writes `.purba/` (`failed.q`, `.gitignore`) into `port/`; a clean run deletes `failed.q`. The rules name this file only in the rerun line.
