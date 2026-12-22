## Resolved

**Yes, in two lines. Under the project error, a line names the line at the top of the module that ran when the raise came. Below it, a line names the innermost frame of the raise outside Python's standard library, when that frame is another one.** The person decided this on 2026-12-13, in two rounds on this issue, after [the blind rating](https://github.com/kalonji-tools/purba/issues/1517#issuecomment-7679651583).

```
tests/freezegun/test_configure.py project error: RuntimeError: seeded
    at tests/freezegun/test_configure.py:3
    raised in <module>() at tests/freezegun/seeded.py:1
tests/freezegun/test_configure.py::test_default_ignore_list_is_overridden blocked: tests/freezegun/test_configure.py did not load
```

1. **The line names the place that raised, in two frames.** The first line is `at <path>:<N>`, the line at the top of the module that ran. The second line is `raised in f() at <path>:<N>`, by the rule of the line under a `raised` line, as [a tester runs purba on one module and reads one line for each test, L82](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md?plain=1#L82) says. The second line is left out when it names the frame of the first. The form scored 5.00, 4.00 and 5.00, the top mean of the four forms on each seed. Each rater gave it a score at least as high as each other form on each seed.
2. **When a module that the module imports raises, the first line names the line of the import, and the second names the frame in the imported module.** On that seed, the form scored 5.00 (5 · 5 · 5), as pytest did.
3. **The rest of the shape stays.** The project error names the type and the message, each test prints `blocked: … did not load`, and the count keeps each test, as [a blocked test has no outcome, L42-L47](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/a-blocked-test-has-no-outcome.md?plain=1#L42-L47) shows.

The options that the person rejected:

- **No line under the project error, as on `main`.** It scored 2.00, 2.00 and 1.67, the lowest of the four forms on each seed.
- **Only the innermost frame.** It scored 5.00, 3.00 and 4.00. In (b), it names only loguru's frame, at an absolute path in site-packages. In (c), it does not name the line that imports `seeded` (3 of 3).
- **Only the line at the top of the module.** It scored 3.67, 3.33 and 4.00. It never names the line that raised, and in (c) it does not name `seeded.py` (3 of 3).
- **Each frame, as pytest prints an error of collection.** Round 1 left it out of the rating, as the line of pytest stands for it.

The costs that the person accepted:

- **When a library raises, no line names the line of the tester's file that called it** (3 of 3). pytest prints it. The person kept this as a cost, with no issue of its own. The line under a `raised` line of a test follows the same rule.
- **The frame of a library outside the root prints at its absolute path**, as the line under a `raised` line does.

Not checked:

- An error that leaves no frame of the module, such as a `SyntaxError`.
- Each rater ran each seed once, and no seed raised more than one call below the tester's code.

## What comes next

[Write the record that the line of a module that did not load names its line that ran, and the frame that raised](https://github.com/kalonji-tools/purba/issues/1519) writes 1 to 3 into a record.

Assisted-by: Claude:claude-opus-5-5
