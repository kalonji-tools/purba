# A tester reads a line for each case

## Context and Problem Statement

The walking skeleton needs a way to start a [run](../../CONTEXT.md#run).
A run must show each [outcome](../../CONTEXT.md#outcome).
How a run starts joins the [public surface](../../CONTEXT.md#public-surface).
[purba's public surface starts empty and has no plugin API](purbas-public-surface-starts-empty-and-has-no-plugin-api.md#decision-outcome) lets a name join only with the issue that needs it.
[A run exits 0 only when it checked something and every case passed or is a known failure](a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md) holds what a run returns.

| fact | source |
|---|---|
| a console script calls its function with no arguments, and passes the integer it returns to `sys.exit` | [the entry points specification](https://github.com/python/packaging.python.org/blob/d1ad4ad3d6d6f3a3582e4c6b8a1b6f8284f4cb3b/source/specifications/entry-points.rst?plain=1#L125-L142) |
| maturin wraps an extension module that has no Python source in a package, whose `__init__.py` imports every name in the module's `__all__` | [maturin's PyO3 bindings](https://github.com/PyO3/maturin/blob/v1.15.0/src/binding_generator/pyo3_binding.rs#L147-L158) |
| PyO3 appends each name that a module adds to its `__all__` | [PyO3's `PyModule::add`](https://github.com/PyO3/pyo3/blob/v0.29.2/src/types/module.rs#L487-L501) |
| `python -m` on a package runs its `__main__` submodule, and refuses a package that has none | [CPython's `runpy`](https://github.com/python/cpython/blob/v3.15.0/Lib/runpy.py#L145-L156) |
| command hands the outcomes to reporting, and the diagram draws no stream | [the landscape](../../LANDSCAPE.md#the-parts-and-their-dependencies) |
| dispatch hands command each test beside its outcome, or beside the error it gave in place of one | [the landscape, L61 and L128 at `210b709f`](https://github.com/kalonji-tools/purba/blob/210b709f/LANDSCAPE.md?plain=1#L61) |

## Considered Options

- **`python -m purba`, alone or beside the console script.** It needs a `__main__.py` in purba's package, so command holds a Python file. [Every part of the skeleton is Rust, inside the extension module](every-part-of-the-skeleton-is-rust-inside-the-extension-module.md#decision-outcome) keeps Python files out.
- **A data format for an [integrator](../../CONTEXT.md#integrator) now, such as JSON Lines.** Reporting decides a format in its design in depth, and a format chosen now joins the public surface first.
- **A test that raised prints as failed.** The tester cannot tell a defect that an assert found from an exception that stopped the test.
- **A reason over several lines prints each line break as `\n`.** An escaped reason is hard to read.
- **A reason over several lines prints only its first line.** A cut reason hides the rest of the assert or the error.
- **A reason breaks only at `\n` and `\r`, and prints each other control character as it is.** Python's `str.splitlines` reads a vertical tab as a line break. An escape code moves the cursor of a terminal, so a reason can erase the line above it.

## Decision Outcome

**Reach:** `/pyproject.toml` `crates/**`

**Area:** command

**A [tester](../../CONTEXT.md#tester) runs `purba <query>`, and reads a line for each [case](../../CONTEXT.md#case) and a count.**
A console script adds one command and one private name, and the wheel keeps its layout.

- **`purba` is a console script.** `pyproject.toml` declares `purba = "purba:_main"` under `[project.scripts]`.
- **`_main` stays outside the public surface.** The command name `purba` joins it.
- **A run takes one [query](../../CONTEXT.md#query), and the flags `--random-seed`, `--timeout`, `--passed-output` and `--cases-at-once`.** [A run that fails prints the seed that repeats it](a-run-that-fails-prints-the-seed-that-repeats-it.md#decision-outcome) holds the first flag, and the lines of its errors. [A case may run for 60 s by default](a-case-may-run-for-60-s-by-default.md#decision-outcome) holds the second. [purba hides what a case wrote, unless the case counts against the run, CPython itself wrote in it, or `passed-output` is on](purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run.md#decision-outcome) holds the third. [purba picks a test by its name, and the tests of a run by one query](purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md#decision-outcome) holds the query. [purba runs one case of a module at a time, unless a flag, a variable or the project raises `cases-at-once`](purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once.md#decision-outcome) holds the fourth, and the lines of its errors.
- **For an [invocation error](../../CONTEXT.md#invocation-error), purba writes one line to stderr.** The line says why. It is `purba: invocation error: `, then one of `usage: purba [--random-seed <number>] [--timeout <number>s] [--cases-at-once <number>] [--passed-output] [<query>]`, `column <n>: <what the query expects there>`, `the query nests deeper than 255 levels at column <n>`, `the query nests deeper than 255 levels through the alias <name>`, `<name> takes one argument; write <form>`, `cannot read the working folder: <error>`, `<variable> is <value>; set 1 or 0`, `<variable> is no variable of purba; the nearest is <dial's variable>`, `no pyproject.toml holds [tool.purba]; add it to <file>`, `no pyproject.toml holds [tool.purba]; add one with it to <folder>`, `<id> names no test file: <why>`, `cannot write to stdout: <error>`, `cannot read <file>: <error>`, `<file>: <why its text is no query>`, `the query nests deeper than 255 levels through the file <file>`, `cannot write .purba/failed.q: <error>` and `cannot remove .purba/failed.q: <error>`. A term of the query that names nothing gives `<term> names no test`, `<term> names no test file` or `<term> names no test or alias`, with the nearest of its kind. A term of a tag that the project's file does not register gives `[tool.purba.tags] holds no tag "<tag>"; did you mean "<nearest>"?`. [A tie](purba-names-every-name-the-fewest-edits-from-an-unknown-word-within-a-third-of-it-outside-a-query.md#decision-outcome) names each near name, joined by `or`, and a tag that no tag is near gets no `did you mean`.

  A wrong `passed-output` gives `--passed-output takes no value, not <value>: pass --passed-output to show what each hidden case wrote` or `PURBA_PASSED_OUTPUT must be 1 or 0, not <value>: set 1 to show what each hidden case wrote`.

  Once another run replaced `.purba/failed.q`, purba refuses an older `rerun` command. [purba picks a test by its name, and the tests of a run by one query](purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md#decision-outcome) holds the line of that refusal.

  purba writes one line for each error of a flag or of a `PURBA_*` variable. Under `-O`, the warning of [a test module keeps its asserts under -O, and a run under -O warns that no other assert runs](a-test-module-keeps-its-asserts-under-o.md#decision-outcome) comes once, before the first such line.
- **A run prints to stdout the lines it finds before the run, then each other test's line, each unused suppression's and tag's, and the count.** After a failure, the line that names `.purba/failed.q` follows the count, as [the record of selection](purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md#decision-outcome) holds. The line that says what the seed of the run repeats comes last, as [a run that fails prints the seed that repeats it](a-run-that-fails-prints-the-seed-that-repeats-it.md#decision-outcome) says. [purba hides what a case wrote, unless the case counts against the run, CPython itself wrote in it, or `passed-output` is on](purba-hides-what-a-case-wrote-unless-the-case-counts-against-the-run.md#decision-outcome) says when the run also prints what a case wrote. [What a case wrote prints under its line, below `wrote:` and after six spaces](what-a-case-wrote-prints-under-its-line-below-wrote.md#decision-outcome) says how. [One case at a time has the debugger, and a line names the case at each stop](one-case-at-a-time-has-the-debugger-and-a-line-names-the-case-at-each-stop.md#decision-outcome) names one line more, which prints in the terminal and names no outcome.

  ```mermaid
  flowchart TD
    interrupt{"an interrupt before selection ends?"}
    interrupt -- yes --> silent["no line and no count"]
    interrupt -- no --> paths
    subgraph paths["each folder that stage one cannot read, each path that no id can hold, and each test file, in the order of the paths"]
      kind{"a folder, a path that no id can hold, or a test file?"}
      kind -- "a folder" --> folder["the folder's line"]
      kind -- "a path that no id can hold" --> unnamed["the line of the path"]
      kind -- "a test file" --> parse{"does purba read and parse the module, and does selection meet no internal error?"}
      parse -- no --> module["the module's line, and no line for a test"]
      parse -- yes --> refused["the line of each test that selection refuses, of each case() that names no test of the module or has no name of its own, and of each function whose name is near the prefix test, in source order"]
      refused -- "a purba comment of the module has a fault" --> blocked
      refused -- "the rewrite met an internal error" --> blocked["the module's line, then each other test's line as blocked"]
    end
    paths --> others["each other test's line, as execution hands the test on"]
    others --> unused["the line of each unused suppression, in the order of the paths, and in source order"]
    unused --> untagged["the line of each registered tag that no test carries, by its name"]
    untagged --> count["the count"]
    count -- "no interrupt, and a case or a test file that keeps the run from exit 0" --> rerun["the line that names .purba/failed.q, with the seed of the run if code of a test module ran"]
    count -- "code of a test module ran, and either an interrupt came, or the run has errors and none belongs to a test file" --> typed["the command that the tester typed, with the seed of the run"]
    rerun -- "code of a test module ran" --> repeats["the line that says what the seed repeats"]
    typed --> repeats
  ```

  A module that does not load prints its line, then the line of each of its tests. When a module's process ends after a test of it ran, the line of that end follows the test's line. The line of each test left comes next. purba prints no line of the end when the test's line names it, or when no test is left. An end past the time limit prints its line also when no test is left, as [at its time limit, purba asks a case to stop, and kills it 10 s later](at-its-time-limit-purba-asks-a-case-to-stop-and-kills-it-10-s-later.md#decision-outcome) says.

  A load that the first interrupt lands in prints no line of its own, unless it meets an internal error. [The interrupt record's Downside](an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md#decision-outcome) names exceptions, as when the parent's ignore or mask holds an interrupt signal.

  The line of a thread's exception prints when purba takes the exception. It follows the line of the test that ran then, and the error of a load prints before the first test of its module. An [unreached test](../../CONTEXT.md#unreached-test) prints no line, as [An interrupted run prints its count, and dies by the signal](an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome) says. [An interrupted run prints its count, and dies by the signal](an-interrupted-run-prints-its-count-and-dies-by-the-signal.md#decision-outcome) holds why a run that an interrupt stops before selection ends prints no count.

```
tests/test_a.py::test_one passed
tests/test_a.py::test_two failed
    assert 1 == 2
      expected  2
      reading   1
tests/test_a.py::test_three project error: [no-expectation] no expectation stated
3 cases: 1 passed, 1 failed, 1 blocked; 1 project error
rerun 1 failed, 1 blocked: purba @.purba/failed.q --random-seed 81
--random-seed 81 repeats any random values of this run
```

- **The line of a file that changed while cases ran side by side prints below the lines of those cases.** [Side by side, purba charges no case with a changed file](side-by-side-purba-charges-no-case-with-a-changed-file.md#decision-outcome) holds that rule.
- **Each line holds the path from the [root](../../CONTEXT.md#root), then `::` and the test function's name.** A case of a test with cases adds `::` and [the name that binds it](an-id-spells-a-case-by-the-name-that-binds-it.md#decision-outcome). The line then names the case's outcome, `blocked`, or the kind of its error. A test in a class names each class on the way before its function, and a `::` comes before each class.

  The line of a module or of a folder holds its path, then the kind of its error. The line of a `pyproject.toml` holds its path from the working folder, then the kind of its error. The line of a thread that a module's load left alive holds that module's path, then the kind of its error. The line of a function whose name is near `test` holds its file's path, then `::`, its name, and the kind of its error.
- **A line that is not `passed` or `interrupted` gives a reason.** Under a failed line, each assert it quotes prints on a line of its own, indented by four spaces. [A failed expectation shows its expected value and its reading](a-failed-expectation-shows-its-expected-value-and-its-reading.md#decision-outcome) says what prints under each quote of an expectation. [A failed line quotes each expectation that did not hold, or else the last assert that did not hold, without its comments](a-failed-line-quotes-the-last-assert-that-did-not-hold-without-its-comments.md#decision-outcome) says which asserts a failed case quotes, and which part of their text.

  A case in which no expectation and no piece in the test's body ran gives a project error. It reads `no expectation stated`, or `no expectation ran` when its test states one.
  [A tuple assert keeps CPython's warning, and selection refuses a test that ends with one](a-tuple-assert-keeps-cpythons-warning-and-counts-as-no-assert.md#decision-outcome) says which assert counts as none.

  A `raised` line gives the type and message of the exception, such as `ValueError: boom`. The line of an error gives its text. A `blocked` line names what blocked it: the module that did not load, or the end of the module's process. A case that a kept default blocks names its test, which keeps a default.
- **Under a `raised` line, a line names the frame that the exception came from, when it is not the test's own.** Reporting indents it by four spaces. The frame is the innermost one outside Python's standard library: `raised inside the generator gen() at test_iterable.py:3`, or `raised in parse() at test_iterable.py:7`. A raise in the test's own code, or in a comprehension or a `lambda` inside it, adds no line. A raise whose every frame lies in the standard library adds none either. The path is relative to the root, or absolute for a frame outside it.
- **Under the line of a case, each verdict that a suppression turned into a warning prints with its reason.** [A suppression is an outcome and not a switch](a-suppression-is-an-outcome-and-not-a-switch.md#decision-outcome) says how.
- **A reason prints on one line.** It breaks at each character that Python's `str.splitlines` reads as a line break. Its lines join with one space, each without the whitespace at its ends. An empty line drops out. Each other control character prints as Python's `repr` writes it, such as `\t` or `\x1b`.
- **The count names the cases, then each outcome, `blocked`, `unreached` and each kind of error above 0, then the suppressed verdicts.** `case`, `known failure` and each kind of error take an `s`, except at 1. [A line names its kind in the glossary's words](a-line-names-its-kind-in-the-glossarys-words.md#decision-outcome) gives the order of the columns.
- **A run writes no data for an integrator yet.** The integrator reads the exit code.

**Downside:**

- **`python -m purba` fails.** CPython prints `No module named purba.__main__; 'purba' is a package and cannot be directly executed`.
- **A reason changes a string literal that spans several lines.** Each run of whitespace in it that holds a line break prints as one space.
- **A reason that holds the text of an escape, such as `\x00` or `\t`, prints as one that holds that character.** purba does not escape a backslash, so the tester cannot tell the two apart.
- **`from purba import *` imports `_main`.** PyO3 lists `_main` in `__all__`, and maturin's `__init__.py` imports each name on that list.
- **The end-to-end test of the walking skeleton reads text.** Reporting rewrites the text in its design in depth, and that test with it.
- **An integrator gets only the exit code until reporting decides a format.**
- **A raise inside a library that the tester installed names a frame of that library.** Execution passes over the frames of the standard library.
- **The line never names a frame whose file name is in angle brackets, such as `<string>`.** A raise there names the next frame out, or none when that frame is the test's own. Code that the standard library generates, and a string that the test runs by `exec`, have such a name.

## Confirmation

`mise run test:rust` checks each line and the count that reporting writes.
It also checks the text of each error that command returns, with two exceptions.
They are an error of a flag or of a `PURBA_*` variable, and the refusal of an older `rerun` command.
`mise run test:wheel` checks those texts in `tests/implicit_root.bats`, `tests/seed.bats`, `tests/timeout.bats`, `tests/cases_at_once.bats` and `tests/passed_output.bats`.

`mise run test:wheel` runs the installed `purba` on `test_a.py`, and checks the lines it prints.
It checks that `_main` writes the line of a usage error to stderr.
It checks that a test that aborts purba leaves the line of each test before it.
It checks the lines of a module that does not parse, and of one that does not load.

`mise run test:wheel` checks in `tests/iterable.bats` the line that names the frame of a raise in a generator and in a function. It checks there a case that changes its folder before it raises. It checks there a run from a subfolder of the root, and a frame outside the root, which the line names by its absolute path. `mise run test:rust` checks in `crates/execution/tests/run.rs` which frame a raise names. It checks in `crates/execution/tests/hand.rs` that the frame crosses the fork.

[bats tests the installed wheel from outside purba](bats-tests-the-installed-wheel-from-outside-purba.md#decision-outcome) decides what `mise run test:wheel` runs.
[A test that selection refuses prints before any test runs](a-test-that-selection-refuses-prints-before-any-test-runs.md#decision-outcome) says when a refused test's line prints.

No command checks the rest.
