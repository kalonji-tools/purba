# A load that raised names the top-level line where it stopped, and the frame that raised

## Context and Problem Statement

A module whose load raises gives one [project error](../../CONTEXT.md#project-error), and each of its tests prints as [blocked](../../CONTEXT.md#blocked-test).
Before this record, the project error named no line of the module.

| fact | source |
|---|---|
| on `main`, the project error of a module whose load raised holds the type and the message of the exception, and no line of the module; each of its tests prints `blocked: … did not load` | [`lib.rs` L71-L73 at `a1e51e2a`](https://github.com/kalonji-tools/purba/blob/a1e51e2a/crates/execution/src/lib.rs#L71-L73), [issuecomment-7670080096.md L90-L96](../evidence/a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised/before-reset-probe/issuecomment-7670080096.md) |
| under a `raised` line of a test, a line names the innermost frame of the raise outside Python's standard library | [the record of one line for each test, L82 at `a1e51e2a`](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md?plain=1#L82) |
| on an error of collection, pytest 9.2.0 prints the line of the import in the test file, then the line that raised in the imported module | [redteam.txt L91-L96 at 991a8ec9](../evidence/a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised/load-error-blind-rating/redteam.txt#L91-L96), [README.md L80 at 991a8ec9](../evidence/a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised/load-error-blind-rating/README.md#how-it-ran) |
| on what the line tells, when a reset raises, when a library raises, and when an imported module raises: both lines 5.00, 4.00 and 5.00, as pytest; the innermost frame alone 5.00, 3.00 and 4.00; the `at` line alone 3.67, 3.33 and 4.00; no line 2.00, 2.00 and 1.67; each rater gave both lines a score at least as high as it gave each other form, on each raise | [issuecomment-7679651583.md L3, L11, L13-L15](../evidence/a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised/load-error-rating-resolution/issuecomment-7679651583.md) |
| when `remove(12345)` raises inside loguru, no rated form names line 11, the tester's line that called it; pytest prints it | [issuecomment-7679651583.md L23](../evidence/a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised/load-error-rating-resolution/issuecomment-7679651583.md) |
| the person kept, as a cost with no issue of its own, that no line names the line of the tester's file that called a library | [issuecomment-7679802449.md L25](../evidence/a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised/load-raise-line-decision/issuecomment-7679802449.md) |
| the rated form printed the lines of the two examples below | [redteam.txt L462-L496 at 991a8ec9](../evidence/a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised/load-error-blind-rating/redteam.txt#L462-L496) |
| a syntax error that ruff passes, such as `return` outside a function, fails at load, in CPython's text with its file and its line | [the record that parsing hands on no tree that ruff recovered, L44 at `a1e51e2a`](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/parsing-hands-on-no-tree-that-ruff-recovered.md?plain=1#L44), [the record that CPython alone refuses, L37](https://github.com/kalonji-tools/purba/blob/a1e51e2a/docs/decisions/cpython-alone-refuses-a-module-that-its-compiler-refuses.md?plain=1#L37) |
| the loader calls `compile` and `exec` from Rust | [`load.rs` L1207-L1211 at `a1e51e2a`](https://github.com/kalonji-tools/purba/blob/a1e51e2a/crates/assertion/src/load.rs#L1207-L1211) |
| on CPython 3.13.13 and 3.14.10, a module that CPython cannot compile leaves no frame of its own, and a module that imports it keeps only the frame of the import; 3.12 is unmeasured | [issuecomment-7680267590.md L3, L41, L44-L56](../evidence/a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised/load-record-probe/issuecomment-7680267590.md) |

## Considered Options

- **No line under the project error, as before.** Nothing points to the place that raised.
- **Only the innermost frame.** When a library raises, the form names only the library's frame, at an absolute path. When an imported module raises, the form does not name the line of the import.
- **Only the line at the top of the module.** When a function or an imported module raises, the form does not name the line that raised.
- **The last frame in the module, in place of the last frame of all.** When a library raises, the form names the line of the tester's file that calls the library, and not the library's frame. The rating scored no such form. The person accepted the first cost under the Downside in place of this form.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** errors

**Under the project error of a module whose load raised, purba names the line at the module's top that ran, and the frame that raised.**
The two lines held the top mean on each raise that the rating scored.
Each rater gave them a score at least as high as it gave each other form, on each raise.

```text
tests/loguru/test_add_option_format.py project error: RuntimeError: seeded
    at tests/loguru/test_add_option_format.py:19
    raised in reset_logger() at tests/loguru/test_add_option_format.py:11
tests/loguru/test_add_option_format.py::test_format blocked: tests/loguru/test_add_option_format.py did not load
```

- **The first line, `at <path>:<N>`, names the line at the module's top that ran when the raise came.** Reporting indents each line under the project error by four spaces.
- **The second line is `raised in f() at <path>:<N>`, by the rule of the line under a `raised` line.** It names the innermost frame outside Python's standard library, as [a tester reads a line for each case](a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md#decision-outcome) says. No second line prints when the first line names that frame. The path is relative to the [root](../../CONTEXT.md#root), or absolute for a frame outside it.
- **When an `__init__.py` around the module raises, the first line names the line at the top of that file.** purba [runs that file before the module](purba-puts-a-test-modules-base-folder-first-on-sys-path.md#decision-outcome). When that file calls a library that raises, no other line names the file. No rating scored this.
- **A `lambda` or a generator expression at the top of the module gets the second line,** and inside a test it gets none. A `lambda` can stand far above its call, so the first line alone does not show it. No rating scored this.
- **When each test loads the module itself, the two lines stand under the project error of the test.**
- **When an imported module raises, the first line names the line of the import, and the second line names the frame in that module.**

  ```text
  tests/freezegun/test_configure.py project error: RuntimeError: seeded
      at tests/freezegun/test_configure.py:3
      raised in <module>() at tests/freezegun/seeded.py:1
  ```

- **A syntax error adds no line that names its own module, as CPython leaves no frame of that module.** A syntax error that ruff passes, such as `return` outside a function, prints no line under the project error. A syntax error in a module that the test module imports at its top prints only the `at` line, at the import. CPython's text names the file and the line of the error.
- **The rest of the shape stays.** The project error names the type and the message, each test prints `blocked: … did not load`, and the count keeps each test, as [a blocked test has no outcome](a-blocked-test-has-no-outcome.md#decision-outcome) shows. Where Python finds no module that a test module imports, [purba says where it finds a module that a test fails to import](purba-says-where-it-finds-a-module-that-a-test-fails-to-import.md#decision-outcome) adds words after the message.

**Downside:**

- **When a function of the tester's file calls a library that raises, no line names the line of that call.** pytest names it. The line under a `raised` line of a test has the same cost.
- **The frame of a library outside the root prints at its absolute path,** as the line under a `raised` line does.

## Confirmation

`mise run test:wheel` checks the lines on the installed `purba`.
In `tests/skeleton.bats`, a function, a `lambda`, a generator expression and the standard library raise.
In `tests/imports.bats`, an `__init__.py`, an imported module and a library outside the root raise, and CPython refuses an imported module.
In `tests/zygote.bats`, a module raises when a test loads it again.

[A module resets at its top, and purba has no `@before` and neither calls nor refuses `setup_module` or `setup_function`](a-module-resets-at-its-top-and-purba-has-no-before-and-neither-calls-nor-refuses-setup-module-or-setup-function.md#decision-outcome) says that a reset that raises stops the load of its module.

## Evidence

- **[load-error-blind-rating](../evidence/a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised/load-error-blind-rating/).** The report and probe output of a blind rating of four forms of the lines of a failed load. Three raters, each in a fresh context, ran each version with three seeds, one at a time, and scored it. A script ran each version with no seed and with each seed, in fresh copies of the ports.
- **[before-reset-probe](../evidence/a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised/before-reset-probe/).** The agent's probe on [Does a test keep @before(fn), which runs a function at the start of each of its cases?](https://github.com/kalonji-tools/purba/issues/1484), as it read on 2026-12-13. It shows what a wheel of `main` at `3088186f` prints when a reset at the top of a module raises.
- **[load-error-rating-resolution](../evidence/a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised/load-error-rating-resolution/).** The agent's resolution of [How do raters who know nothing of the design score the lines that name where a module raised as it loaded?](https://github.com/kalonji-tools/purba/issues/1517), as it read on 2026-12-13. Three raters scored four forms of the lines blind, on three seeds, beside pytest and oxitest.
- **[load-raise-line-decision](../evidence/a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised/load-raise-line-decision/).** The agent's resolution of [Does the line of a module that did not load name the line that raised?](https://github.com/kalonji-tools/purba/issues/1502), as it read on 2026-12-13. The person chose two lines, in two rounds on that issue, and accepted their costs.
- **[load-record-probe](../evidence/a-load-that-raised-names-the-top-level-line-where-it-stopped-and-the-frame-that-raised/load-record-probe/).** The agent's probe on [Write the record that the line of a module that did not load names its line that ran, and the frame that raised](https://github.com/kalonji-tools/purba/issues/1519), as it read on 2026-12-13. It runs CPython 3.13.13 and 3.14.10, not purba, and lists the frames that each `SyntaxError` keeps.
