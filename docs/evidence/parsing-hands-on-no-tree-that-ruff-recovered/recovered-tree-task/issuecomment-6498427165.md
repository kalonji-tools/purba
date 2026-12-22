[The comment that decided this issue's shape](https://github.com/kalonji-tools/purba/issues/671#issuecomment-6491871031) chose that parsing refuses a module with a syntax error, in ruff's words. On 2026-10-29 the person answered three more questions that the tree raised. This spec builds on `main` at `b64bb14`, where [A module that did not load prints its error once for each of its tests](https://github.com/kalonji-tools/purba/issues/681) gives the line of an error that belongs to no test.

## Today and after

On the wheel from `main` at `b64bb14`:

```
 module                     TODAY (b64bb14)                                      AFTER
 ─────────────────────────  ───────────────────────────────────────────────────  ──────────────────────────────────────────────────────────────
 test_paren.py              test_paren.py error: SyntaxError: invalid syntax     test_paren.py error: SyntaxError: Expected a parameter or the
 def test_ok(): …             (test_paren.py, line 4)                              end of the parameter list
 def test_bad1(:            test_paren.py::test_ok blocked: … did not load       0 tests: 0 passed, 0 failed, 0 raised, 0 unknown, 0 blocked;
 def test_bad2(): …         test_paren.py::test_bad1 blocked: … did not load       1 error
                            test_paren.py::test_bad2 blocked: … did not load     exit 4
                            3 tests: …, 3 blocked; 1 error
                            exit 4

 test_notest_eof.py         0 tests: …, 0 blocked; 0 errors                      test_notest_eof.py error: SyntaxError: unexpected EOF while
 x = (                      exit 2                                                 parsing
                                                                                 0 tests: …, 0 blocked; 1 error
                                                                                 exit 4

 test_return.py             test_return.py error: SyntaxError: 'return' outside  the same. ruff passes it, and CPython names it at load
 def test_ok(): …             function (test_return.py, line 4)
 return 5                   test_return.py::test_ok blocked: … did not load
```

`test_bad1` in the first row is a name that selection read from the tree that ruff recovered.

```
 command ──► parsing ──┬── Ok(module)    ──► selection ──► assertion ──► dispatch     as today
                       ├── Err(Read)     ──► invocation error, exit 3                as today
                       └── Err(Syntax)   ──► reporting: "<path> error: <text>" once, then the count
                                             selection, assertion and dispatch see nothing of the module
```

The error carries its location as data, and its text holds none:

```
 SyntaxError {
     message: "Expected a parameter or the end of the parameter list",
     start:   line 4, column 15,
     end:     line 4, column 16,
 }
 Display: "SyntaxError: Expected a parameter or the end of the parameter list"
```

## Answered

| question | answer | from |
|---|---|---|
| does parsing hand a later part a tree that ruff recovered | **never.** `parse` gives an error in place of a `Module`, and the guard in `rewrite` goes | the person, 2026-10-29, [on this issue](https://github.com/kalonji-tools/purba/issues/671#issuecomment-6491871031). It answers [Does parsing ever hand a later part a tree that ruff recovered?](https://github.com/kalonji-tools/purba/issues/675) with its first shape |
| what the error carries | **ruff's message, and the line and column where the error starts and ends, as data.** The text holds no location, and reporting may ignore the location | the person, 2026-10-29: "I do not need that meta data in the text", and "reporter can be design later with the metadata at hand" |
| how the text starts | **`SyntaxError: `**, so that a syntax error starts the same way whichever part finds it | the person, 2026-10-29 |
| how many of ruff's errors the error keeps | **the first that ruff lists.** On `test_two.py`, ruff lists three errors, and two come from one mistake | the person, 2026-10-29 |
| what a column counts | Unicode scalars, in the text after a byte order mark. `LineIndex::line_column` counts them, and so does a `SyntaxError` from CPython's parser | [the research of failure facts](https://github.com/kalonji-tools/purba/issues/710#issuecomment-6497804204) |
| the exit code | 4, unchanged. A project error with no test still exits 4 | [the exit-code record](https://github.com/kalonji-tools/purba/blob/b64bb14/docs/decisions/a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md#decision-outcome) |

## Spec

One pull request, with code and records. It closes this issue and [Does parsing ever hand a later part a tree that ruff recovered?](https://github.com/kalonji-tools/purba/issues/675).

**1. Parsing** (`crates/parsing/src/lib.rs`, `crates/parsing/Cargo.toml`, `/Cargo.toml`)

```rust
pub enum Error {
    /// The file cannot be read.
    Read(io::Error),
    /// ruff found a syntax error in the text.
    Syntax(SyntaxError),
}

/// The first syntax error that ruff lists for a module.
pub struct SyntaxError { /* message, start, end */ }

/// A line and a column, each from 1. The column counts Unicode scalars.
pub struct Position { /* line, column */ }

pub fn parse(path: &Path) -> Result<Module, Error>
```

- `SyntaxError` gives `message()`, `start()` and `end()`. Its `Display` is `SyntaxError: <message>`.
- `parse` still calls `parse_unchecked_source`. On a syntax error, it frees ruff's tree with the work list of `Module`'s drop, then returns the error. `parse_module` would drop the tree inside ruff, and that drop overflows a 256 KiB stack on a module that nests deep.
- `Module::has_syntax_error` and its field go.
- `ruff_source_file` joins `[workspace.dependencies]` at `=0.0.17`, and `purba-parsing` names it, for `LineIndex`. `Cargo.lock` already holds it, through ruff's crates.

**2. Command** (`crates/command/src/lib.rs`)

- A `Read` error stays `Error::Read(path, error)`, an invocation error that exits 3.
- On a `Syntax` error, `run` calls `report.not_loaded(&path.display(), &error)`, then `report.finish()`. Selection, assertion and dispatch see nothing of the module.

**3. Assertion** (`crates/assertion/src/lib.rs`)

- The guard in [`rewrite`](https://github.com/kalonji-tools/purba/blob/b64bb14/crates/assertion/src/lib.rs#L65-L70) goes, with the doc line above it.

Selection, dispatch, execution and reporting do not change. Reporting prints the error through `Display`, and ignores its location.

**4. Tests.** Each fails today for the reason shown:

| test | checks | fails today because |
|---|---|---|
| `parsing/tests/parse.rs`, `a_syntax_error_is_not_an_error_of_parse` becomes a case that the parse refuses | `def test_one(:` then `x = = 2` two lines below gives `Error::Syntax`: the message `Expected a parameter or the end of the parameter list`, start `1:14`, end `1:15`, and the text `SyntaxError: Expected a parameter or the end of the parameter list` | the parse gives a module |
| `parsing/tests/parse.rs`, a new case | `é = = 1` gives start `1:5`, a column in Unicode scalars | the same |
| `parsing/tests/parse.rs`, the case of a module that nests deeper than its stack | a module that nests 20,000 deep and has a syntax error gives `Error::Syntax` on the small stack | the same |
| `parsing/tests/parse.rs`, `a_missing_file_is_not_found` | the error is `Error::Read`, of kind `NotFound` | there is no `Error` |
| `assertion/tests/rewrite.rs`, `a_module_with_a_syntax_error_keeps_its_text` | goes. No module with a syntax error reaches `rewrite` | |
| `command/tests/run.rs`, `a_module_that_does_not_parse_shows_its_syntax_error` | the bare, starred and double-starred asserts each print `<path> error: SyntaxError: <ruff's message>` and `0 tests: 0 passed, 0 failed, 0 raised, 0 unknown, 0 blocked; 1 error`, and exit 4 | each prints CPython's text and a blocked line |
| `command/tests/run.rs`, a new case | `x = (` with no test prints `<path> error: SyntaxError: unexpected EOF while parsing` and the same count, and exits 4 | it prints `0 errors`, and exits 2 |
| `command/tests/run.rs`, a new case | `return 5` at module level, with one test, keeps CPython's line and a blocked line, and exits 4 | it passes today. It shows that load keeps a path for a syntax error that ruff passes |
| `tests/skeleton.bats`, a new case | `test_paren.py` on the installed wheel: the two lines, exit 4, an empty stderr | it prints CPython's text and three blocked lines |

ruff's messages for the three asserts are `Expected an expression`, `Starred expression cannot be used here` and `Expected an expression`. The command case of a deep nesting keeps CPython's error, because ruff finds no syntax error in it.

**5. Records.** ✋ marks a line in a Decision Outcome, which is yours to own.

A new record answers [Does parsing ever hand a later part a tree that ruff recovered?](https://github.com/kalonji-tools/purba/issues/675), because no title on `main` answers it.

`docs/decisions/parsing-hands-on-no-tree-that-ruff-recovered.md`:

- **Context:** ruff recovers from a syntax error, and parsing handed the recovered tree on. Facts: `test_bad1` named from a recovered tree, `0 tests` and exit 2 for a module with no test, `return` and `nonlocal` that ruff passes, ruff's three errors where CPython names one, and the drop that overflows. Each links this spec or the comment that decided the shape.
- **Considered Options**, the two shapes that [the question](https://github.com/kalonji-tools/purba/issues/675) names:

| option | | trace |
|---|---|---|
| `Module` keeps `has_syntax_error()`, and each part that reads the tree checks it | Rejected. Selection then names tests from a recovered tree, and a module with no test hides its error | the question's second shape, and the code at `b64bb14` |
| `parse` returns an error in place of a `Module` | Chosen. No later part can hold a recovered tree | the question's first shape, and the person's choice on this issue |

- **Decision Outcome**, drafted for you:

| | line |
|---|---|
| ✋ | **Parsing hands on no tree that ruff recovered.** |
| ✋ | **A module with a syntax error gives a project error in place of a module.** Command prints the module's line, and hands nothing to selection, assertion or dispatch. |
| ✋ | **The error holds ruff's first syntax error: its message, and the line and column where it starts and ends.** A column counts Unicode scalars, in the text after a byte order mark. |
| ✋ | **Its text is `SyntaxError: ` and ruff's message, and holds no location.** The line reads `<path> error: SyntaxError: <message>`. |

- **Downside:**
  - **The printed line names no line or column.** CPython's text names the line today. The design in depth of reporting renders the location.
  - **ruff's words and lines are not CPython's.** For `x = (` on the last line, ruff names the line after it.
  - **Two parts find syntax errors, and print two texts.** A syntax error that ruff passes, such as `return` outside a function, shows at load in CPython's words.
  - **A second mistake in a module shows only on the next run.**
  - **The count names no test of a module that does not parse.** It reads `0 tests`, though the file holds tests.
- **Confirmation:** `mise run test:rust` checks the error, its location, and the freed tree of a deep module. It checks command's lines for a module that does not parse, with a test and with none. `mise run test:wheel` checks them on the installed `purba`.

Edits to records on `main`:

| file | line | | after |
|---|---|---|---|
| [purba parses Python with ruff's parser](https://github.com/kalonji-tools/purba/blob/b64bb14/docs/decisions/purba-parses-python-with-ruff.md?plain=1#L50) | 50, "The prescan path parses and raises nothing on a syntax error…" | ✋ | "Parsing returns a syntax error as an error, and never panics, because a file that fails to parse is a project error, not a crash." |
| the same | Confirmation, 100 | | "`/Cargo.toml` pins `ruff_python_parser`, `ruff_python_ast`, `ruff_text_size` and `ruff_source_file` at `=0.0.17`." |
| the same | Confirmation, the table at 102 to 106 | | gains the row `ruff_source_file` · `purba-parsing` |
| the same | Confirmation, 108 | | "…which parse a module through `purba-parsing`, and refuse a module with a syntax error." |
| [An error stops only the work that depends on it](https://github.com/kalonji-tools/purba/blob/b64bb14/docs/decisions/an-error-stops-only-the-work-that-depends-on-it.md?plain=1#L54-L57) | Confirmation, after 55 | | "`mise run test:rust` checks that the error of a module that does not parse shows, though the module holds no test." |
| the same | 57 | | goes, because this issue closes |
| [A test that selection refuses prints before any test runs](https://github.com/kalonji-tools/purba/blob/b64bb14/docs/decisions/a-test-that-selection-refuses-prints-before-any-test-runs.md?plain=1#L32) | Downside, 32 | | goes. Selection never reads a recovered tree |
| [the tester record](https://github.com/kalonji-tools/purba/blob/b64bb14/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md?plain=1#L41) | 41 | ✋ | gains "A module that does not parse prints only its line." |
| the same | 50, "The line of a module that does not load holds its path, then `error`." | ✋ | "The line of a module that does not parse or load holds its path, then `error`." |
| the same | Confirmation, 73 | | "It checks the lines of a module that does not parse, and of one that does not load." |

The landscape does not change. [Parsing](https://github.com/kalonji-tools/purba/blob/b64bb14/LANDSCAPE.md?plain=1#L59) already "reports a file that does not parse as a project error", and the risk "parsing refuses a file that CPython runs" now can fire.

**6. This issue's body**, before the first commit:

- **Task** becomes "Parsing refuses a module that ruff cannot parse, with ruff's first syntax error, before selection reads it."
- **Done when** becomes the after column of `test_paren.py` and `test_notest_eof.py` above. The error carries the start and end of its location, and its text holds none.
- **Files** gains `crates/command/src/lib.rs`, `crates/assertion/src/lib.rs`, the two manifests, and the test files.
- "What it does today" moves to `main` at `b64bb14`, with the today column above.
- The out-of-scope line on one error for each test goes, because [a blocked test has no outcome](https://github.com/kalonji-tools/purba/blob/b64bb14/docs/decisions/a-blocked-test-has-no-outcome.md#decision-outcome) decides it. A new line puts how reporting renders the location in the design in depth of reporting.

On "agree", I set the type of this issue and of [the question](https://github.com/kalonji-tools/purba/issues/675) to Task. I post the question's answer on it as its spec, with a link here.

**Not in this spec.**

- How reporting renders the location, such as an arrow under the source line. The design in depth of reporting decides it, with [the research of failure facts](https://github.com/kalonji-tools/purba/issues/710#issuecomment-6497804204).
- A location for a syntax error that CPython finds at load. Its offset counts bytes, as the research found, and the map's fog item on the line of each error holds it.
- How many syntax errors one file reports, and how parsing decodes a module. The design in depth of parsing, and [Does parsing decode a module by its encoding declaration, as CPython does?](https://github.com/kalonji-tools/purba/issues/644), hold them.

Assisted-by: Claude:claude-opus-5-5
