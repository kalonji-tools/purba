## Spec, read against `main` at `d620f05f`

`main` moved two commits since this issue was filed: #1163 and #1193.
No code of a moving type changed. Two records changed: [`each-part-is-a-crate.md`](https://github.com/kalonji-tools/purba/blob/d620f05f/docs/decisions/each-part-is-a-crate.md) and [`a-concern-is-what-no-part-can-own.md`](https://github.com/kalonji-tools/purba/blob/d620f05f/docs/decisions/a-concern-is-what-no-part-can-own.md). The line numbers below are at `d620f05f`.

### A premise of #1191 was false

[#1191 Decision 4](https://github.com/kalonji-tools/purba/issues/1191#issuecomment-7095856444) said: "Then only `catch` builds an internal error, and the compiler still holds that."
Execution builds an internal error at five more places, and two of them hold no panic to catch:

| line at `d620f05f` | what it builds from |
|---|---|
| [`lib.rs` L477](https://github.com/kalonji-tools/purba/blob/d620f05f/crates/execution/src/lib.rs#L477) | the panic of a watched call |
| [`step.rs` L25](https://github.com/kalonji-tools/purba/blob/d620f05f/crates/execution/src/step.rs#L25) | the note of the panic hook |
| [`zygote.rs` L159](https://github.com/kalonji-tools/purba/blob/d620f05f/crates/execution/src/zygote.rs#L159) | a frame that holds no message |
| [`zygote.rs` L186](https://github.com/kalonji-tools/purba/blob/d620f05f/crates/execution/src/zygote.rs#L186) | the part and the message that a frame from the child holds |
| [`zygote.rs` L606](https://github.com/kalonji-tools/purba/blob/d620f05f/crates/execution/src/zygote.rs#L606) | the panic of the zygote's child |

Execution also builds `Outcome { kind }` at [`zygote.rs` L794, L797, L800, L841 and L881](https://github.com/kalonji-tools/purba/blob/d620f05f/crates/execution/src/zygote.rs#L794-L802). Its field is private, so outside `purba-errors` it needs a public constructor too.

The person agreed to two answers in this issue's grilling:

1. **`Error::internal` is public, and clippy refuses a call of it outside execution.**
2. **`Outcome::new` is public, and the same list refuses a call of it outside execution.**

This is the shape of "one parser": [`.cargo/clippy.toml`](https://github.com/kalonji-tools/purba/blob/d620f05f/.cargo/clippy.toml) lists each method, and the one caller carries the one `#[expect]` ([`parsing/src/lib.rs` L463-L467](https://github.com/kalonji-tools/purba/blob/d620f05f/crates/parsing/src/lib.rs#L463-L467)).

The probe, on a clone at `d620f05f`, reverted after: execution's `Error` gained `pub const fn internal(part: String, message: String)`, and `.cargo/clippy.toml` listed `purba_execution::Error::internal`. Reporting called it with no `#[expect]`. Dispatch called it under `#[expect(clippy::disallowed_methods)]`.

```
$ mise exec -- cargo clippy -p purba-reporting -p purba-dispatch
error: use of a disallowed method `purba_execution::Error::internal`
  --> crates/reporting/src/lib.rs:24:5
error: could not compile `purba-reporting` (lib) due to 1 previous error
exit 101

$ # the same, with reporting's call removed
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.20s
exit 0
```

`Outcome::new` was not probed. It is the same lint on the same kind of path, so its refusal is predicted.
This rewrites the done-when line that said `catch` alone builds an internal error.

### The crate

`crates/errors`, the package `purba-errors`. Its only dependency is `serde`.

| item | from | who calls it |
|---|---|---|
| `Outcome`, `Outcome::new` | execution | `new`: execution only, by the clippy list |
| `Kind`, `Quote` | execution | |
| `Shown` | assertion | assertion builds it |
| `Error`, `ErrorKind`, `Error::project` | execution | any part |
| `Error::internal(panic::Caught)` | new | execution only, by the clippy list |
| `catch` | execution | command, execution, reporting's tests |
| `Warning` | execution | selection builds it, in place of its `Suppressed` |
| `Suppressed`, `Tally` | execution | |
| `panic` | `execution/src/panic.rs` | execution (`wrap_hook`, `take`, `caught`), the crate `purba` (`caught`) |

`Error::caught` stays private, so `catch` keeps its own door.
In execution, one private function wraps each of the two constructors and carries the one `#[expect]`. Each of the five places above, and the 5 places that build an outcome, call those two.

### What each crate uses after it

| crate | uses `purba-errors` for | still uses execution |
|---|---|---|
| reporting | everything it named of execution | no. Its manifest drops `purba-execution` |
| command | `catch`, `Error`, `Warning` | `interrupted()`, and `set_hooks` in its tests |
| selection | `Warning` | n/a |
| assertion | `Shown` | n/a |
| dispatch | `Error`, `Outcome`, `Suppressed`, and `Kind`, `Quote`, `Shown` in its tests | yes |
| execution | every moved name | n/a |
| `purba` | `panic::caught` | `set_hooks` |

`cargo tree -p purba-reporting -e normal` lists 88 crates at `d620f05f`, with `pyo3 v0.29.2` and `libc v0.2.189`. After the move it should list `purba-errors` and `serde`'s own tree. That count is unmeasured until the build.

### The gate

`scripts/check-wiring.sh` reads each line of `## The cross-cutting concerns`. A line that says "Its crate is `purba-<x>`." names a concern's crate. The rules come from the prototype of #1191, on `proto/1191-q8` (local, never pushed):

| shape | refusal |
|---|---|
| a part uses a concern's crate, and the concern's line does not name the part | `concern-unnamed`: "A part may use the crate of a concern only when the line of that concern names the part." |
| a concern's crate uses a part, in any table | `concern-uses-part`: "The crate of a concern uses no part, because each part may use it." |
| a concern's crate names pyo3 | `off-seam`, the rule of #1193, unchanged |
| a `purba-<x>` that no part and no concern's line names | `no-part-crate`, today's rule |

"in every part" names each part. A use of a concern's crate needs no arrow in the parts diagram.

### `LANDSCAPE.md`

- [L82](https://github.com/kalonji-tools/purba/blob/d620f05f/LANDSCAPE.md?plain=1#L82) `reporting -- "an outcome" --> execution` goes.
- [L75](https://github.com/kalonji-tools/purba/blob/d620f05f/LANDSCAPE.md?plain=1#L75) narrows to `command -- "whether an interrupt was kept" --> execution`.
- [L143](https://github.com/kalonji-tools/purba/blob/d620f05f/LANDSCAPE.md?plain=1#L143) covers an outcome, an error, a warning and a tally (#1191 Q2).
- [L159](https://github.com/kalonji-tools/purba/blob/d620f05f/LANDSCAPE.md?plain=1#L159) gains "Its crate is `purba-errors`." It already says "in every part".
- The part lines of execution and reporting, where a sentence names what they hold.

### Records

New: **the names of an outcome and an error live in `purba-errors`, a crate that links no Python.** It answers #1191, which is a question. No title on `main` answers it. Its Decision Outcome is a draft for the person.

Rewritten:

| record | what changes |
|---|---|
| [an error says its kind…](https://github.com/kalonji-tools/purba/blob/d620f05f/docs/decisions/an-error-says-its-kind-and-reporting-takes-four-ways-in.md?plain=1) | L29 "change in execution alone", L33 now held by `lint:rust`, L34 `Tally`, the downsides L45 and L47 go, and the Confirmation gains the refusal of `Error::internal` |
| [a concern's shared names may live in a part](https://github.com/kalonji-tools/purba/blob/d620f05f/docs/decisions/a-concerns-shared-names-may-live-in-a-part.md?plain=1#L39) | the errors row leaves the table, and links the new record |
| [each part is a crate](https://github.com/kalonji-tools/purba/blob/d620f05f/docs/decisions/each-part-is-a-crate.md?plain=1) | the row of the crate `purba` (L45), the edge `purba-reporting --> purba-execution` (L63), the check's bullet (L69) and the Confirmation gain the rules of a concern's crate, the `pub use` of `Shown` leaves the downside (L75) |
| [a gate refuses each invariant…](https://github.com/kalonji-tools/purba/blob/d620f05f/docs/decisions/a-gate-refuses-each-invariant-a-tool-can-see.md?plain=1#L46-L47) | "an outcome is data" (L46, L70) and "an outcome is final" (L47, L71): where the gate refuses, what it misses, and where the `compile_fail` tests live |
| [a concern is what no part can own](https://github.com/kalonji-tools/purba/blob/d620f05f/docs/decisions/a-concern-is-what-no-part-can-own.md?plain=1) | a concern may have a crate, which uses no part |
| [a panic inside a test gives that test an internal error](https://github.com/kalonji-tools/purba/blob/d620f05f/docs/decisions/a-panic-inside-a-test-gives-that-test-an-internal-error.md?plain=1#L56) | L56 "Execution's module `panic`" |
| [reporting renders the exit code…](https://github.com/kalonji-tools/purba/blob/d620f05f/docs/decisions/reporting-renders-the-exit-code-and-command-returns-it.md?plain=1#L31-L36) | L31 "Execution defines each kind", L36 "execution: `Tally`" |

I checked the 11 records that the issue listed "to check". Two of them change, and are the last two rows above. The other nine name the seam or a moving name only in passing, or in a frozen link at a commit, so they stay. The exception is a `**Reach:**` line that names `crates/execution/src/lib.rs` for a type that moves, such as [a failed expectation shows its expected value and its reading, L23](https://github.com/kalonji-tools/purba/blob/d620f05f/docs/decisions/a-failed-expectation-shows-its-expected-value-and-its-reading.md?plain=1#L23). It gains `crates/errors/src/lib.rs`. The plan lists each one.

### Files

| file | change |
|---|---|
| `crates/errors/**` | new: `Cargo.toml`, `src/lib.rs`, `src/panic.rs`, and `tests/tally.rs` and `tests/panic.rs`, moved from execution |
| `crates/execution/src/{lib,step,zygote}.rs` | the moved names go; the two private constructors; the encode of an error reads `kind()` and `Display` |
| `crates/{assertion,selection,command,dispatch,reporting,purba}/**` | imports, manifests; `Shown` leaves assertion; selection's `Suppressed` goes; `judged` goes |
| `.cargo/clippy.toml` | two `disallowed-methods` entries |
| `scripts/check-wiring.sh`, `scripts/test/check-wiring.bats` | the rules of a concern's crate |
| `.config/tasks.toml` | the description of `lint:wiring` |
| `LANDSCAPE.md`, `docs/decisions/**`, `docs/README.md` | as above; `mise run fmt:index` writes the index |

### Choices this spec makes beyond the issue

- **A new record answers #1191.** A question's answer is its spec, and the record is its implementation. The issue listed only rewrites.
- **A panic in `crates/errors` names no part.** `panic::part` skips `errors` as it skips `purba`, so the catcher's part shows. Otherwise a line would read `internal error: errors: …`, and errors is no part.
- **Execution re-exports nothing of `purba-errors`.** Each crate names `purba_errors::` itself. A `pub use` carries an arrow that no check sees ([each part is a crate, L75](https://github.com/kalonji-tools/purba/blob/d620f05f/docs/decisions/each-part-is-a-crate.md?plain=1#L75)).
- **`Error::internal` takes a `panic::Caught`, and not two strings.** Each of the five places has a `Caught` or the two fields of one. The clippy entry names the path, so the probe still applies.
- **`set_hooks` stays in execution**, and calls `purba_errors::panic::wrap_hook`. It also installs the signal handler, which needs pyo3.
- **The clippy list has the same misses as "one parser":** an `#[expect]` outside execution, a `[lints]` table that allows `clippy::disallowed_methods`, and a `Deserialize` of an outcome or an error. The reviewer looks for them.
- **`SUPPRESSIBLE` stays in execution** (#1191 Q6).

### Tests

New in `scripts/test/check-wiring.bats`, beside the 19 there today:

- a part that the concern's line names uses the concern's crate, and the check passes;
- a part that the line does not name uses it, and the check refuses `concern-unnamed`;
- the concern's crate uses a part, and the check refuses `concern-uses-part`;
- "in every part" lets each part use it.

The refusal of `Error::internal` and `Outcome::new` outside execution is a probe that no test holds, as for "one parser". The new record lists both probes.
The Rust tests that cover the moved code move with it: `tally.rs`, `panic.rs`, the unit tests of `panic.rs`, and the two `compile_fail` tests of `Outcome`. The plan names the test that covers each moved name.

Assisted-by: Claude:claude-opus-5-5
