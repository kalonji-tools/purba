## Design spec

This replaces [the first spec](https://github.com/kalonji-tools/purba/issues/536#issuecomment-6155357211). Placement is unchanged. The first spec put command on the seam, and that was wrong.

- **Command takes data, and does not cross the seam.** [A concern is what no part can own](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-concern-is-what-no-part-can-own.md#decision-outcome) already says so: "Command takes the arguments and returns an exit code, both data, so it does not cross the seam." The first spec added command to the landscape's seam line, which would have made that record, and the "an outcome is data" row of [an invariant needs no design of its own](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/an-invariant-needs-no-design-of-its-own.md#decision-outcome), untrue. The seam record's title and Reach change with it, and the landscape stays as it is.
- **Which crate holds the PyO3 code is no longer this issue's to settle.** [How do the two homes of PyO3 compare when the walking skeleton runs through them?](https://github.com/kalonji-tools/purba/issues/548#issuecomment-6161924019) measured both homes. [How does a part's boundary show in the tree?](https://github.com/kalonji-tools/purba/issues/537) chooses, and lib's meaning goes there open.

Every part of the walking skeleton is Rust, inside the one extension module, and the wheel holds no Python source.
The skeleton crosses the Rust/Python seam in execution and assertion. An outcome leaves execution as data.

A [prototype](https://github.com/kalonji-tools/purba/tree/proto-536-cli-shape) ran this design, and ran a command executable beside it.

### Where each part lives

| part | language | what forced it |
|---|---|---|
| parsing | Rust | [purba parses Python with ruff](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/purba-parses-python-with-ruff.md#decision-outcome) chooses four Rust crates |
| selection | Rust | it reads parsing's AST, and ruff's AST exists only in Rust |
| assertion | Rust | it rewrites ruff's AST; only its `compile()` and `exec()` reach Python |
| execution | Rust | the prototype holds the module, the call and the exception through PyO3, and `cargo test` runs it |
| command, dispatch, fixtures, reporting | Rust | none of them holds Python state in the skeleton |

- **A Python file in purba has no runner but the end-to-end test.** [An implementation follows test-driven development](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/an-implementation-follows-test-driven-development.md#decision-outcome) names `bats` and `cargo test`. `cargo test` runs Rust, and `bats` runs the installed command.
- **Command is code inside the extension module, and never an executable of its own.** The console script `purba = "purba:_main"` stays as [a tester runs purba on one module](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md#decision-outcome) decides it.
- **The skeleton binds no language.** A part's design in depth may move the part to Python.

### Where the skeleton crosses the seam

| part | what crosses into Rust | what stays in Python |
|---|---|---|
| assertion | the rewritten source goes to `compile()` and `exec()`, and the module comes back | the module's namespace |
| execution | whether the call returned, or raised `AssertionError`, and the index of the last assert that ran | the traceback |
| command, fixtures, selection, parsing, dispatch, reporting | nothing | |

- **Command's entry `_main` reads `sys.argv` once, and the rest of command takes a list of strings.** In a console script, Rust's `std::env::args()` starts with the interpreter's path and then the script's path.
- **Assertion rewrites `assert 1 == 2` to `assert _purba_ran(7, 1 == 2)`.** The call counts that an assert ran, and records its index. After `AssertionError`, that index names the assert whose source text the failed line quotes.
- **Reporting writes to Rust's stdout.** Python's `sys.stdout` is block-buffered on a pipe, so a line that a test prints can reach the pipe after purba's lines. No skeleton test prints.

### What the prototype showed

| scenario | command inside the extension module | a Rust executable that spawns python |
|---|---|---|
| installed in the project's venv | that venv's python, exit 1 | the python beside the executable, exit 1 |
| one global executable, a free-threaded venv active | that venv's own `purba`, exit 1 | `$VIRTUAL_ENV`'s python, exit 1, only because that venv also held purba's extension |
| one global executable, no venv | `purba: command not found`, exit 127 | a base `python3`, `ModuleNotFoundError`, **exit 1** |

- **The executable's exit 1 reads as "a test failed".** [A run exits 0 only when it checked something and every test passed](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md#decision-outcome) gives 1 to a failed test. No test ran.
- **maturin 1.15.0 drops a `[[bin]]` from a PyO3 wheel without a warning.** The executable needs a second package, built with `bindings = "bin"`.
- **Each venv still needs purba's extension.** The executable does not remove one install.

### What the pull request lands

- **Two new records.** The agent drafts each Decision Outcome, and the person owns it.

  | record | Reach |
  |---|---|
  | `docs/decisions/every-part-of-the-skeleton-is-rust-inside-the-extension-module.md` | `src/**` `/pyproject.toml` `/Cargo.toml` |
  | `docs/decisions/the-skeleton-crosses-the-seam-in-execution-and-assertion.md` | `src/**` |

- **A rewrite of [a tester runs purba on one module](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md).** Its `python -m` option links the placement record and not this issue. The Confirmation line about this issue leaves.
- **No code.**

On resolution:

1. [How does a part's boundary show in the tree](https://github.com/kalonji-tools/purba/issues/537) gains options to weigh: a cli, a lib and a core, and the two homes of PyO3 that [the prototype](https://github.com/kalonji-tools/purba/issues/548#issuecomment-6161924019) measured. What lib holds is open there. "The cli holds configuration" conflicts with configuration as a [concern](https://github.com/kalonji-tools/purba/blob/main/CONTEXT.md#concern).
2. The map's fog line on the slices gains one clause. Today the Rust test binary does not link `libpython`. The first Rust test that calls Python links it, and on Linux the binary then fails to load until `test:rust` sets the library path there too. The task sets it on macOS alone.

### Rejected

- **Execution's import step in a Python file.** Only the end-to-end test runs it.
- **Command in `__main__.py`.** It brings back `python -m purba`, which [a tester runs purba on one module](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-tester-runs-purba-on-one-module-and-reads-one-line-for-each-test.md#considered-options) rejected.
- **Command as a Rust executable that spawns python.** purba chooses the interpreter, a missing extension exits 1, and the executable ships in a second wheel.
- **`std::env::args()`.** Command must guess how many leading entries belong to the interpreter.
- **The traceback's line number.** A live traceback reaches execution, and two asserts on one line are ambiguous.
- **`sys.stdout.write`.** Reporting crosses the seam for every line.

Assisted-by: Claude:claude-opus-5-5
