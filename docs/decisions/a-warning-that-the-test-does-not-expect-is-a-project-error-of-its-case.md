# A warning that the test does not expect is a project error of its case

## Context and Problem Statement

[A test expects a raise by raises and a warning by warns](a-test-expects-a-raise-by-raises-and-a-warning-by-warns.md#decision-outcome) decides how a test expects a warning.
No record decides what a warning that no test expects does to its case.

| fact | source |
|---|---|
| on `main`, a warning that the test does not expect passes; CPython prints it on stderr above the case's line, and prints nothing for a `DeprecationWarning` | [issuecomment-7850699410.md L23, L194-L198](../evidence/a-warning-that-the-test-does-not-expect-is-a-project-error-of-its-case/unexpected-warning-candidate/issuecomment-7850699410.md) |
| 4 of 9 real suites fail a test on any warning, by `filterwarnings = ["error"]` | [issuecomment-7850699410.md L27](../evidence/a-warning-that-the-test-does-not-expect-is-a-project-error-of-its-case/unexpected-warning-candidate/issuecomment-7850699410.md) |
| neither version fails a seed; "main" prints nothing on seed 1 (1.00), and "unexpected-warning" names each new warning inside a suppression (2.33) | [issuecomment-7851492428.md L3](../evidence/a-warning-that-the-test-does-not-expect-is-a-project-error-of-its-case/unexpected-warning-rating/issuecomment-7851492428.md) |
| a test module that imports a helper that holds `"\d"` blocked on the run that compiled the helper, and passed on the next | [issuecomment-7854045491.md L3](../evidence/a-warning-that-the-test-does-not-expect-is-a-project-error-of-its-case/compile-warning-probe/issuecomment-7854045491.md) |

## Considered Options

- **The case passes, as on `main`.** CPython prints the warning on stderr, and prints nothing for a `DeprecationWarning`.
- **The case keeps its outcome, and a `⚠` note names the warning.** The run would then read clean.
- **Only the warnings of the act and the readings count, as in the form prototype.** A warning as a fixture builds would go unseen.
- **Each stage of the case counts, and the load does not.** A warning of an import would go unseen.
- **Only what the run's filters show counts,** or only the categories that pytest shows. The run's default filters drop a `DeprecationWarning`. A filter of `error` changes the path of the code. pytest's categories are a list to keep.
- **No way out:** a test expects each warning by `warns`, or the case fails. A warning of a fixture or of the load cannot sit inside a `warns`, so its test cannot pass.
- **`PYTHONWARNINGS=ignore` is the way out.** It turns the check off for the whole run, with no reason.
- **The refusal ranks below `failed`, above `passed`.** The warning would stay hidden until each expectation holds.
- **The line names the first warning, and a count.** A tester would fix one warning, run again, and repeat.
- **The line names only the place that warned, or only the line of the test.** The place alone does not say which line of the test led to it. The line alone loses the place in the library.
- **A suppression of the check names the warning that it lets pass,** as pytest's mark names a message. It owes a new rating. It also changes the suppression record, where a suppression names one check and a reason.
- **A warning as the module compiles counts too.** A tuple assert would then block its module, against [a tuple assert keeps CPython's warning and counts as no assert](a-tuple-assert-keeps-cpythons-warning-and-counts-as-no-assert.md#decision-outcome).
- **A warning that no line of the test leads to does not count, and CPython prints it.** A file that the test leaves open would then pass. CPython would also name purba's own frame as its place.
- **A `SyntaxWarning` of a helper that the test module imports counts.** Its module would then block on the run that compiles the helper, and pass on the next.

## Decision Outcome

**Reach:** `crates/execution/**` `crates/fixtures/src/lib.rs` `crates/command/src/lib.rs` `crates/kit/src/expect.rs` `crates/selection/src/strict_check.rs` `tests/unexpected_warning.bats` `tests/unexpected_warning/**` `tests/warns.bats` `tests/warns/**` `tests/strictness.bats` `tests/strictness/test_unexpected_warning*.py`

**Area:** execution, strictness

**A warning that the test does not expect is a project error of its case, `[unexpected-warning]`.**
The person picked it over a run that lets the warning pass, which prints nothing for a `DeprecationWarning`.

- **Every category counts, a `DeprecationWarning` too.** Execution puts the filter `always` first, before the module loads. `PYTHONWARNINGS` and `-W` then change no case. A library's filter does not stay in front of it, as [purba removes the warning filters that a library adds, and refuses each that the test module adds](purba-removes-the-warning-filters-that-a-library-adds-and-refuses-each-that-the-test-module-adds.md#decision-outcome) says.
- **A warning counts as a fixture builds, in the act, in a reading, and in the undo of a stock.** It also counts inside a `warns` that it does not match. A warning of a fingerprint before or after a reading counts too.
- **A warning in the call counts too when no line of the test leads to it.** A file that the test leaves open gives such a warning, and so does a thread of the act.
- **A warning counts when CPython would show it.** A warning that a `catch_warnings(record=True)` takes, or that a replaced `warnings.showwarning` takes, does not count.
- **The warning that purba's own cancel of a task brings does not count,** as [the record of a task that a case leaves](purba-cancels-and-names-each-task-that-an-async-case-leaves-and-the-case-keeps-its-outcome.md#decision-outcome) says. It names a coroutine, or a step of an async generator, that nothing awaited.
- **A `SyntaxWarning` never counts, and CPython shows it.** CPython warns it as it compiles a source, and an import that finds the module in `__pycache__` compiles nothing.
- **The line names each distinct warning, joined by "; ".** Each names the line of the test that led to it, the warning, and the place that warned. A warning of a fixture names the fixture and its line instead. It does not get the words `and a test expects a warning by warns`, since a `warns` in the test cannot see it. A warning as a fixture lets go of its variables, or in a thread that a fixture starts, names the fixture, and no line. A warning as a stock that is a dataclass starts names the stock, and no line.
- **A fork or a replay that reads an expectation alone adds no warning.**
- **The check sits in the practice tier.** A suppression with a reason lets the case run. Each warning then shows under the case as a suppressed verdict.
- **The refusal joins row 5 of the order of a case's line, beside `swallowed-raise`.** A raise that ends the call ranks above it.
- **A warning as the module loads is a project error of the module, and blocks each test of the module.** It counts only when a line of the module leads to it, or a line of the `__init__.py` of a package around the module. The next bullet holds the one exception. A warning as the module compiles does not count, and CPython shows it. A module's suppression of `unexpected-warning` lets the tests run. Each case then shows the warnings of the load as a suppressed verdict.
- **purba collects garbage once as a load ends, and each warning then charges the module.** The load can leave an object in a cycle, such as a file that it never closed. Otherwise that object charges each test. [An exception that CPython ignores is a project error](of-the-exceptions-cpython-ignores-only-a-threads-is-a-project-error.md#decision-outcome) holds what that costs.

| where it warned | its line |
|---|---|
| the act | [unexpected-warning] line 12 gave UserWarning: loud (test_act.py:12), and a test expects a warning by warns |
| a fixture | [unexpected-warning] line 8 of made gave UserWarning: made (test_act.py:8) |
| the undo of a stock | [unexpected-warning] line 20 of Drawer.restore gave UserWarning: put back (test_act.py:20) |
| a thread of the act | [unexpected-warning] the call of the test gave UserWarning: loud (test_act.py:30), and a test expects a warning by warns |
| two warnings | [unexpected-warning] line 38 gave UserWarning: a (app.py:5); line 38 gave FutureWarning: b (app.py:9), and a test expects a warning by warns |
| the load | [unexpected-warning] importing the file gave UserWarning: loud (test_load.py:5) |

**Downside:**

- **One suppression covers each warning of its test.** A new warning in a suppressed test passes under the old reason.
- **A test whose setup gives a library's warning needs a suppression.** When the library no longer warns, the suppression suppresses nothing, and the run fails.
- **A replaced `warnings.showwarning` hides a warning from the check, and purba does not guard it.**
- **A warning after the undo of the last stock does not count,** such as a `ResourceWarning` as the process exits.
- **Where CPython itself closes an object that the load left in a cycle, the warning names no place.** No line of the tester's runs then. A `__del__` that warns there names its own line.
- **A warning in a thread that a stock keeps from one fingerprint to the next names the call of the test.**
- **A warning that a `warns` sends on names the line of the `with`, and not the statement inside it.**
- **A warning as the module compiles shows only in the text of the load, on stdout, and fails no case.** The `SyntaxWarning` of an invalid escape like `"\d"` is one. [purba hides what a case wrote, unless the case counts against the run, CPython itself wrote in it, or `passed-output` is on](purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run.md#decision-outcome) says when that text shows.
- **A `SyntaxWarning` that CPython warns as it compiles shows only on the run that compiles its source.** A test that warns one by `compile()` gets no refusal for it either, and neither does a library that warns one by hand.

## Confirmation

`mise run test:rust` checks each stage that counts, the line, the join of row 5, and the rank of a raise.
It checks a suppression, the load, a fork that adds no warning, and a `SyntaxWarning` in each stage of the case.
`mise run test:wheel` checks the figure, a case of the check, and a `SyntaxWarning` on the installed purba.
It checks in `tests/stock_reading.bats` that a warning of a fingerprint before or after a reading names the fingerprint.
It checks in `tests/ignored_exception.bats` that a warning of what a load left in a cycle charges the module.
It checks in `tests/imports.bats` that a warning as an `__init__.py` runs is a project error of the test module.

[Does a warning that the test does not expect fail its case?](https://github.com/kalonji-tools/purba/issues/1603) decided the rule.

## Evidence

- **[unexpected-warning-candidate](../evidence/a-warning-that-the-test-does-not-expect-is-a-project-error-of-its-case/unexpected-warning-candidate/).** The agent's agreed candidate on [Does a warning that the test does not expect fail its case?](https://github.com/kalonji-tools/purba/issues/1603), as it read on 2026-12-18. Its probes run the same warnings on a wheel of `main` at `d64e92bd`, and on pytest 9.2.0. It also names the 4 of 9 real suites that fail a test on any warning.
- **[unexpected-warning-rating](../evidence/a-warning-that-the-test-does-not-expect-is-a-project-error-of-its-case/unexpected-warning-rating/).** The agent's resolution of [How do raters who know nothing of the design score a refusal of a warning that the test does not expect, beside a run that lets the warning pass?](https://github.com/kalonji-tools/purba/issues/1631), as it read on 2026-12-18. Three blind raters score two versions of the form beside pytest and oxitest. It gives their scores, and the strong and weak points that they wrote.
- **[compile-warning-probe](../evidence/a-warning-that-the-test-does-not-expect-is-a-project-error-of-its-case/compile-warning-probe/).** The agent's probe on the pull request [feat: refuse a warning that the test does not expect](https://github.com/kalonji-tools/purba/pull/1632), as it read on 2026-12-18. It runs a wheel of `289ff3ac` twice on CPython 3.12.14, on a test module that imports a helper that holds `"\d"`. The first run blocks the module, and the second run passes.
