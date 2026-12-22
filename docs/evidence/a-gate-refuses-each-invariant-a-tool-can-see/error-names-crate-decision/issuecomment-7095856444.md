## Resolution

**Yes. The names of an outcome and an error move into `purba-errors`, the crate of the errors concern, and it links no Python.**
A gate lets a crate name pyo3 only where the line of the Rust/Python seam names its part.

### Decisions

1. **A crate of its own, with no pyo3.** A probe at `0f560edd` gave `Outcome` a field `#[serde(skip)] probe: Option<Py<PyAny>>` and a reader. `an_outcome_is_data` passed, and reporting, dispatch and command built. The same field in a crate with no pyo3 stopped at `error[E0433]: cannot find module or crate `pyo3``.
2. **`Outcome`, `Error`, `Warning` and `Tally` all move.** If only `Outcome` moved, reporting would still use execution for the rest, and would still link pyo3. `LANDSCAPE.md` L143 widens to cover them.
3. **It is the crate of the errors concern, not a new part.** The errors line already "keeps a test's outcome, an invocation error, a project error and an internal error apart". A part has one job, and this crate has none of its own.
4. **`catch` and the panic hook move with `Error`.** Then only `catch` builds an internal error, and the compiler still holds that. The crate `purba` gains a use of `purba-errors`.
5. **Selection hands out `Warning`.** Command no longer copies three fields into execution's shape, and a downside of the record of errors goes.
6. **The names of the strict checks stay where they are.** [A concern's shared names may live in a part](https://github.com/kalonji-tools/purba/blob/0f560edd/docs/decisions/a-concerns-shared-names-may-live-in-a-part.md?plain=1#L40-L44) stands.
7. **The arrows into `purba-errors` are not drawn.** The errors line names its crate, and the gate lets each part that the line names use it. A concern's crate uses no part.
8. **The seam's line decides which crate may name pyo3.** A prototype of the gate, on a local branch, gave these results. Today no gate refuses pyo3 in reporting: wiring, crates, licences, manifests and rust each exit 0. With the rule, that tree exits 1, and `0f560edd` as it is exits 0. Without the rule, a pyo3 line in `purba-errors` passes the gate. The rule skips `[dev-dependencies]`, because command's tests use pyo3 and command does not.
9. **Two tasks, and the rule comes first.** It passes on today's tree, and it guards the crate from its first commit.

These things move too, with no choice: `Kind`, `Quote`, `ErrorKind`, `Suppressed`, and `Shown`. `Kind` holds `Quote`, which holds `Shown`, so `Shown` leaves assertion.

### Rejected

- **The names stay in execution.** The invariant then rests on a test that a skipped field passes.
- **A new part named "outcome".** It adds a part with no job, and six arrows to the parts diagram.
- **The gate skips `purba-errors` by name.** Nothing would check who uses it.
- **A pyo3 rule for `purba-errors` alone.** The same gap stays open in reporting, which the seam rule already says passes data.
- **One task for the whole change.** One review would hold the crate, seven moves, two rules of the gate and at least five records.

### Where it lands

- [#1193](https://github.com/kalonji-tools/purba/issues/1193): the seam's rule in the wiring gate.
- [#1194](https://github.com/kalonji-tools/purba/issues/1194): `purba-errors`, the moves, the rule of a concern's crate, and the records. It waits on #1193.

Assisted-by: Claude:claude-opus-5-5
