## Spec

This slice adds `purba-dispatch`. Dispatch takes each module once, with its texts and its selected tests. It holds one worker of execution, and hands that worker the name of each test's function. It returns each test beside its outcome, or beside the error it gave in place of an outcome, in order. An error does not stop the run. Execution's worker keeps the error of a module that fails to load, so the module's body runs once. Dispatch holds no PyO3, and adds no gate. I checked each item against `main` at `503a1cb`. The probe ran on a copy of that tree, on Linux.

**One fact shapes the interface: a test of dispatch cannot get a `TestId`.** Only selection constructs one, from parsing's `Module`. Dispatch's manifest cannot name parsing, even as a dev-dependency. On the probe, `lint:wiring` refused it: "dispatch uses parsing, in crates/dispatch/Cargo.toml". So dispatch reads a test through its own trait.

### The interface

```rust
// purba-dispatch: uses selection and execution
pub trait Test {
    fn function(&self) -> &str;          // what dispatch reads of a selected test
}
impl Test for purba_selection::TestId { /* TestId::function */ }

pub struct Module<T> { /* path, rewritten text, text of each assert, its selected tests */ }
impl<T> Module<T> {
    pub const fn new(path: PathBuf, text: String, asserts: Vec<String>, tests: Vec<T>) -> Self; // command builds it
}

#[must_use]
pub fn hand<T: Test>(modules: Vec<Module<T>>) -> Vec<(T, Result<Outcome, purba_execution::Error>)>;
```

`hand` calls `purba_execution::attach` once. Inside it, it builds one `purba_execution::Module` for each module, and calls `worker.run` for each of its tests, in order.

- **Each test moves into `hand` and comes back beside its result.** `TestId` derives nothing, so dispatch cannot copy it. It does not need to.
- **One `attach` for the whole run.** The tests of a module then share one load, as [a worker loads each module once](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-worker-loads-each-module-once.md#decision-outcome) requires.
- **An error stands beside its test, and the next test runs.** Only a run shows the errors of the tester's code that reach dispatch, such as a test that raises `ValueError`. A run that stops at the first error hides the next one until the tester runs purba again.
- **The name `hand` comes from the landscape: "Hands each selected test to a worker".** I left out `run`, because `Worker::run` already uses it, and the glossary's run is one start of purba.

Execution changes its error and its worker: *Replaced by [this comment](https://github.com/kalonji-tools/purba/issues/572#issuecomment-6319862674).*

```rust
#[derive(Debug, Clone)]                                   // was Debug
pub struct Error(String);

loaded: HashMap<PathBuf, Result<Loaded<'py>, Error>>,     // was HashMap<PathBuf, Loaded<'py>>
```

`run` keeps the result of the first load of each path. A later test of a module that failed to load gets a copy of the same error, and the module's body does not run again. *Replaced by [this comment](https://github.com/kalonji-tools/purba/issues/572#issuecomment-6319862674).* On the probe with execution unchanged, a module whose body writes a file and raises ran its body three times for three tests.

### Files

| file | change |
|---|---|
| `/Cargo.lock` | gains `purba-dispatch` |
| `crates/dispatch/Cargo.toml`, `src/lib.rs` | the crate. Its manifest names `purba-selection` and `purba-execution` |
| `crates/dispatch/tests/hand.rs` | four tests, below |
| `crates/execution/src/lib.rs` | `Error` derives `Clone`. The worker keeps the result of each load. The doc of `Worker` says it keeps a failed load. *Replaced by [this comment](https://github.com/kalonji-tools/purba/issues/572#issuecomment-6319862674).* |
| `crates/execution/tests/run.rs` | one test, below |
| `docs/decisions/` | four records, under "Records this writes" |

`/Cargo.toml`, `LANDSCAPE.md`, `.config/tasks.toml`, `.config/gates`, `.config/readers` and `.cargo/deny.toml` need no change. `lint:rust`, `lint:wiring`, `lint:licences`, `lint:readers`, `lint:gates` and `test:rust` passed on the probe with no change to them.

### The gates

[A gate refuses each invariant a tool can see](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-gate-refuses-each-invariant-a-tool-can-see.md#decision-outcome) gives no new gate to dispatch. Each invariant that binds dispatch already has its gate, or has none yet:

| invariant | in dispatch | its gate |
|---|---|---|
| an outcome is data | dispatch returns execution's `Outcome` | `an_outcome_is_data`, on execution's type |
| an outcome is final | dispatch cannot build or change an `Outcome` | the two `compile_fail` doc tests on `Outcome` |
| one identity | dispatch reads a test only through `Test` | the three doc tests on `TestId`. Its row gains a miss, below |
| lazy work | dispatch calls only the tests it is handed | the end-to-end test of [Add the purba command](https://github.com/kalonji-tools/purba/issues/575). A test of dispatch also holds it |
| the diagram is the only wiring | dispatch uses selection and execution, both drawn | `lint:wiring` |

### Records this writes

- **[Execution calls a test by its function's name](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/execution-calls-a-test-by-its-functions-name.md#confirmation).** Its Confirmation gains: `mise run test:rust` checks that dispatch puts each outcome, or each error, beside its test. It loses its link to this issue. Its Downside gains a bullet: dispatch takes any value that implements `Test`, so command can hand it a type of its own. The gate for one identity misses it, and the reviewer looks for it.
- **[A worker loads each module once, and command hands each module once](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-worker-loads-each-module-once.md#decision-outcome).** The row "how often execution loads a module" gains: a module that fails to load keeps its error, and each next test of it gets that error. Its Confirmation gains: `mise run test:rust` checks that the tests of one module share one worker of dispatch, and that a module that fails to load runs its body once. It loses its link to this issue. The Decision Outcome is yours, and I draft it.
- **[A gate refuses each invariant a tool can see](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-gate-refuses-each-invariant-a-tool-can-see.md#decision-outcome).** The "what it misses" cell of the one-identity row gains "a type of another part that implements dispatch's `Test`". The Decision Outcome is yours, and I draft it.
- **[A run exits 0 only when it checked something and every test passed](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-run-exits-0-only-when-it-checked-something-and-every-test-passed.md#decision-outcome).** The table gains row 4, and row 2 leaves out a test that raised an error:

  | code | the run |
  |---|---|
  | 2 | no test failed or raised an error, and a test is `unknown` or no test ran |
  | 4 | no test failed, and a test raised an error |

  The Downside gains a bullet: dispatch has only the text of an error, so a defect of purba that reaches dispatch also exits 4. "The design in depth of errors may divide 3" names [How does purba's exit code name the phase and the kind of what went wrong?](https://github.com/kalonji-tools/purba/issues/609). The Decision Outcome is yours, and I draft it.

### Tests

The first push holds the types, a `hand` whose body is `todo!()`, and execution unchanged.

Rust, in `crates/dispatch/tests/hand.rs`. Each test hands `hand` a `Named(&str)` that implements `Test`, and writes its rewritten text by hand, as execution's tests do. Each panics at `todo!()`:

- `test_a.py`'s three tests give passed, failed with `assert 1 == 2`, and `unknown`, each beside its name, in order
- a module whose `test_left_out` appends to a list, with only `test_check` handed, gives one result: passed. So `test_left_out` never ran
- two tests that append to one module-level list both pass, so they share one worker
- `test_one` raises `ValueError('boom')`, and `test_two` passes. The result is the error `ValueError: boom` beside `test_one`, and passed beside `test_two`

Rust, in `crates/execution/tests/run.rs`. It fails because the worker loads the module again:

- a module whose body counts its runs and raises gives the same error, `ValueError: load 1`, to both of its tests. *Replaced by [this comment](https://github.com/kalonji-tools/purba/issues/572#issuecomment-6319862674).*

### The probe

| mutant | result |
|---|---|
| a new `attach` for each test | `the_tests_of_a_module_share_one_worker` fails |
| the first error stops the run | `an_error_stands_beside_its_test_and_the_run_goes_on` fails |
| the outcomes reversed | `each_outcome_stands_beside_its_test` fails |
| execution forgets a failed load | `a_module_that_fails_to_load_runs_its_body_once` fails |
| `purba-parsing` as a dev-dependency of dispatch | `lint:wiring` exits 1: "dispatch uses parsing, in crates/dispatch/Cargo.toml" |
| a command crate that matches `purba_execution::Kind::Failed`, with only dispatch in its manifest | does not compile: `E0433`, "cannot find module or crate `purba_execution`" |

The probe did not run on macOS or Windows.

### After the merge

- **[Add purba-reporting](https://github.com/kalonji-tools/purba/issues/573) gains, in place:** each test arrives beside `Result<Outcome, Error>`, and `Error` prints Python's text, such as `ValueError: boom`. Reporting decides the line of a test that raised an error. *Replaced by [this comment](https://github.com/kalonji-tools/purba/issues/572#issuecomment-6319862674).*
- **[Add purba-command](https://github.com/kalonji-tools/purba/issues/574) gains, in place:** command cannot name `Kind`, because the diagram draws no arrow from command to execution. Reporting can give command what the exit code needs, or the diagram gains an arrow. The table now holds code 4.
- **The map's Out of scope bullet becomes:** "**Every outcome beyond passed, failed and unknown.** The skeleton carries an error beside its test, and reports it, but makes no outcome of it. What a test that raises another exception, a module that does not parse, and Ctrl-C during a run become belongs to the designs in depth of errors and of interrupt handling."

### Decided in this thread

- Dispatch reads a test through its own trait, `Test`, which `TestId` implements.
- An error stands beside its test, and the run goes on.
- The worker keeps the error of a failed load, and gives it to each later test of that module. *Replaced by [this comment](https://github.com/kalonji-tools/purba/issues/572#issuecomment-6319862674).*
- A run in which a test raised an error, and none failed, exits 4, until [the exit code's phases and kinds](https://github.com/kalonji-tools/purba/issues/609) renumber the table.
- Reporting decides the line of a test that raised an error.

Assisted-by: Claude:claude-opus-5-5

