## Answered, in four rounds

```
 where a kind can turn into another kind, on main at 77ed22a
 ─────────────────────────────────────────────────────────────────────
 the part sees it ──► the carrier ──► reporting's line ──► exit code
        ①                  ②                ③                  ④
 ① execution files a panic as `raised`
 ② `Error(String)` holds a project error and an internal error as text
 ③ one arm `Err(error) => "{test} error: …"` prints every error alike
 ④ a panic exits 3, 125 does not exist, and 1 comes before every other code

 the gate: tests/kinds.bats, one run for each case, on the installed wheel
   stdout ── matched whole
   stderr ── matched whole; the panic case's only in its last two lines
   exit   ── run -N
   sees ① ③ ④ for each case it holds, and ② once a case shows it
```

| question | answer |
|---|---|
| Q1: the invariant | **No case of a kind prints a line, on a stream, or with an exit code that the records do not give its kind.** A project error and a test that raised still share 4 |
| Q2: the tool | **the test of the Destination, which matches the whole output of each run.** A type that reporting must match in full, and a check over the source, are rejected. The probe and the count are below |
| Q3′: where it lands | **a new record**, linked from the Confirmations of the lines record and the kinds record. The gate record stays as it is: its table holds invariants, and [an invariant needs no design of its own](https://github.com/kalonji-tools/purba/blob/77ed22a/docs/decisions/an-invariant-needs-no-design-of-its-own.md#decision-outcome) says a rule that a concern states is not one |
| Q4: the job | **the `wheel` job of Build, which builds the `fault` wheel on every cell where bats runs.** Build is required. The free-threaded Python is where a panic on another thread acts differently |
| Q5: the panic case | **its module also holds a test that passes, one that fails and one that raises.** One run then shows that each keeps its line, and that 125 comes before 1 and 4 |
| Q6: the red runs | **the test commit's own red run, and one mutant after green**: execution files purba's `PanicException` as `raised` |
| Q7: the streams | **whole stdout, and whole stderr, except in the panic case.** There only its last two lines are matched, built from the cell's version, Python, OS and architecture. Rust's hook prints a place in purba's source, and the traceback differs from one Python to the next |
| Q8: the misses | the six in the Downside below |

The probe of Q2, on clippy of the pins in `.config/mise.toml`, in a crate of its own with `#![deny(clippy::wildcard_enum_match_arm)]`:

```rust
pub enum Error { Project(String), Internal(String), Invocation(String) }
match r { Ok(_) => …, Err(error) => format!("error: {error:?}") }      // line 5: passes
match e { Error::Internal(_) => "internal error", _ => "project error" } // line 8: refused
```

```
error: wildcard match will also match any future added variants
 --> src/main.rs:8:55
```

With two variants, the `_` of line 8 passed too, because it covers one variant and another lint owns that case.
On `main`, `purba-reporting` and `purba-execution` pass the lint, and `purba-selection` and `purba-parsing` hold 6 such arms over ruff's tree.

The count of Q2: outside `crates/reporting`, the word `failed` stands on 25 lines of 5 files in `crates/`. One is the variable `failed` in [`execution`](https://github.com/kalonji-tools/purba/blob/77ed22a/crates/execution/src/lib.rs#L213), which prints nothing.

## Spec

One pull request of records, and no code.
[Which slices build the test of the errors map's destination, and in what order?](https://github.com/kalonji-tools/purba/issues/717) builds the test and the job.
No runner executes a record, so the implementation plan follows the implementation.

**1. A new record, drafted:** *A run of one case of each kind refuses a kind printed as another.* **Reach:** `tests/**` `.github/workflows/build.yml`.

No title on `main` names a gate for the kinds.

Context, as facts:

| fact | source |
|---|---|
| `tests/skeleton.bats` matches the whole output of each run and its exit code, and holds no test that raised and no internal error | [`tests/skeleton.bats`](https://github.com/kalonji-tools/purba/blob/77ed22a/tests/skeleton.bats#L14) |
| reporting prints every error through one arm | [`reporting`](https://github.com/kalonji-tools/purba/blob/77ed22a/crates/reporting/src/lib.rs#L90) |
| the error that execution hands is text | [`execution`](https://github.com/kalonji-tools/purba/blob/77ed22a/crates/execution/src/lib.rs#L80) |
| clippy's `wildcard_enum_match_arm` refuses a `_` arm over three variants, and passes an `Err(error)` arm that takes every error | this comment's probe |
| outside reporting, the word `failed` stands on 25 lines of 5 files in `crates/`, and one is a variable that prints nothing | this comment's count |
| the ruleset requires Build, and Build runs bats on Linux and macOS only | [`sign.yml`](https://github.com/kalonji-tools/purba/blob/77ed22a/.github/workflows/sign.yml#L26-L27), [`build.yml`](https://github.com/kalonji-tools/purba/blob/77ed22a/.github/workflows/build.yml#L160-L163) |
| a panic that crosses a test's call prints Rust's hook, PyO3's banner and a Python traceback on stderr | [a panic inside a test gives that test an internal error](https://github.com/kalonji-tools/purba/blob/77ed22a/docs/decisions/a-panic-inside-a-test-gives-that-test-an-internal-error.md#decision-outcome) |

Considered Options. Each trace names a source:

| option | trace | verdict |
|---|---|---|
| the test of the Destination | this issue's Decide 2: "the test of the Destination" | chosen: it reads what a tester reads, on each stream, with the exit code |
| a type that reporting must match in full | this issue's Decide 2: "a type that reporting must match in full" | rejected: a match in full refuses a missing arm and not a wrong word, and the probe passes an `Err(error)` arm that takes every error |
| a check over the source | this issue's Decide 2: "a check over the source" | rejected: the word of a kind stands in code that prints nothing |

Decision Outcome, drafted. ✋ It is yours to own:

- **No case of a kind prints a line, on a stream, or with an exit code that the records do not give its kind.**
- **`tests/kinds.bats` runs one case of each kind on the installed wheel, one run for each case.** It matches the exit code, the whole stdout, and the whole stderr.
- **The panic case matches only the last two lines of its stderr.** It builds them from the cell's version, Python, OS and architecture. Rust's hook and PyO3's traceback above them change with each edit and each Python.
- **The module of the panic case also holds a test that passes, one that fails and one that raises.** Each keeps its line, and the run exits 125.
- **The `wheel` job of Build runs the test, and builds the `fault` wheel, on each cell where bats runs.** Build is required.
- **The slice that builds the test runs it red twice.** The test commit runs red on the code before the fix. After green, a mutant files purba's own `PanicException` as `raised`, and the test runs red.

Downside, drafted. The reviewer keeps each miss:

- **A shape of a kind that the project holds no case of.** A thread's exception, a module named after a loaded module and a panic while a module loads are some.
- **A fault of purba that a part sees as a failed assert.** The switch causes a panic or an error purba never expects, and never a wrong answer.
- **The order of 1, 4 and 2 in one run.** Only the panic case meets more than one row, and `tests/skeleton.bats` sees 1 before 2.
- **Windows.** bats does not run there.
- **A defect in the code that `fault` adds.** It runs only in the test wheel.
- **A line above the last two on the panic case's stderr.** The test does not read it.

Confirmation: no command checks the record yet. [Which slices build the test of the errors map's destination, and in what order?](https://github.com/kalonji-tools/purba/issues/717) builds it, and that pull request adds the mutant's command and its output here.

**2. Record lines.** ✋ marks a line in a Decision Outcome, which is yours to own. Neither line below is one:

| record | line | after |
|---|---|---|
| [the lines](https://github.com/kalonji-tools/purba/blob/77ed22a/docs/decisions/a-line-names-its-kind-in-the-glossarys-words.md?plain=1#L69-L70) | 69-70, Confirmation, "No command checks this record yet. [Which gate …?] chooses its gate." | "No command checks this record yet. *A run of one case of each kind refuses a kind printed as another* names its gate." Linked |
| [the kinds](https://github.com/kalonji-tools/purba/blob/77ed22a/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L79) | 79, Confirmation, "No command checks the rest of this record." | the line stays, and a new line follows: "*A run of one case of each kind refuses a kind printed as another* names the gate of the kinds." Linked |

Assisted-by: Claude:claude-opus-5-5
