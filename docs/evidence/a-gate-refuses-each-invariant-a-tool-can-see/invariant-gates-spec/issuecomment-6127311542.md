## Spec

A gate can refuse six of purba's eight invariants. Each gate is built with the first code it reads. Two rounds of questions settled every answer below, and none is open. One pull request adds the record and rewrites one line of the invariant record. `LANDSCAPE.md` and `CONTEXT.md` do not change, because `Gate` and `Invariant` already have entries.

### What the answers settled

| question | answer |
|---|---|
| what "a gate can decide a breach" means | **each refusal it makes is a breach, and it may miss some.** The record names what each gate misses, and the reviewer checks the rest. `clippy` already gates purba on these terms |
| the gate for "the diagram is the only wiring" | **it exists once each part has a boundary that a tool reads.** [Design the architecture: crate topology, module layout, pipeline shape, and seam direction](https://github.com/kalonji-tools/purba/issues/29) decides whether purba pays for one, and this map rules that design out of scope |
| when a gate is built | **in the pull request that adds the first code it reads, run green and red there.** [purba parses Python with ruff](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/purba-parses-python-with-ruff.md#confirmation) already does this for the ruff pin |
| the Python halves | **named as a miss now.** The Python gate lands with the first Python file of a part, and that pull request picks its tool |
| what the record states for each invariant | **the design it needs, the code that first builds it, and what it misses.** The tool is evidence that a gate can decide, and not a design. The pull request that builds the gate may pick another tool that runs green and red |
| the "lazy work" gate | **a test with two modules that selects one,** and not the scenario with 10,000 tests |
| where the answer lives | **a new record,** because no title on `main` answers the question. The record and the invariant record each link the other in one line |

### Two claims, probed

Each probe used a scratch crate outside the tree, on purba's pins: ruff `=0.0.12`, pyo3 `=0.29.2` with `abi3-py312`, and the pinned nightly.

| claim | green | red |
|---|---|---|
| **one parser**: clippy's `disallowed-methods` names `ruff_python_parser::parse_module`, and the parsing module carries `#[expect(clippy::disallowed_methods, reason = …)]` | `cargo clippy -- -D warnings` exits 0. The `expect` is met, so clippy read `clippy.toml` | a call to `parse_module` from `selection` draws `use of a disallowed method`, and the exit is 101 |
| **an outcome is data**: `#[derive(Serialize, Deserialize)] enum Outcome` | `cargo check` exits 0 | the variant `Raised { error: Py<PyAny> }` draws `Py<PyAny>: serde::Serialize is not satisfied`, and the exit is 101 |

The probes showed two misses. pyo3 has an opt-in `serde` feature, and with it on, a `Py<T>` of a `#[pyclass]` that serialises passes. ruff exposes more than one entry point that parses, so the gate must list each of them. No other claim below was run.

### 1. The record

**Title:** `a-gate-refuses-each-invariant-a-tool-can-see.md`, "A gate refuses each invariant a tool can see, from the first code it reads".

- **Context:** [an invariant needs no design of its own](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/an-invariant-needs-no-design-of-its-own.md) names eight invariants, and its Confirmation says that no check refuses a breach yet. [A gate owns the mechanical standard](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-gate-owns-the-mechanical.md) applies to them, and [a standard a gate cannot decide does not become a gate](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-standard-a-gate-cannot-decide-does-not-become-a-gate.md) keeps out each one that no command decides. The facts, in a table with their sources:
  - `src/lib.rs` is purba's only product file
  - a gate is run green and red, because a check that refuses nothing is a suggestion (gate record, Confirmation)
  - the commit that first names a ruff crate carries the declaration and its check together (ruff record, Confirmation)
  - the two probes above (this issue)
  - `.config/mise.toml` pins no Python linter
  - in one crate, a module can use any other module that it can see, so no compiler error marks an arrow that the diagram does not draw
- **Considered Options:**
  - **A gate refuses every breach, and only breaches.** Rejected. One invariant might meet that bar, and the reviewer would keep seven, though a tool sees most breaches of six of them.
  - **A gate refuses only breaches, and names what it misses.** Chosen.
  - **A crate for each part now, so a gate can refuse a dependency that the diagram does not draw.** Rejected. It decides crate topology inside a question about gates.
  - **Every gate at the walking skeleton.** Rejected. The skeleton may hold no second part and no outcome type yet.
  - **Each gate at the design in depth of its part.** Rejected. Code would then stand without its gate until that design merges.
  - **Each gate in the pull request that adds the first code it reads.** Chosen.
- **Decision Outcome**, reach `/LANDSCAPE.md` `/Cargo.toml` `clippy.toml` `src/**`. I draft it, and the person owns it. It states:

  **A gate refuses each invariant that a tool can see, from the first code the gate reads.**

  - **A tool sees a breach when each refusal it makes is a breach.** It may miss some. The table names what each gate misses, and the reviewer checks it.
  - **The pull request that adds the first code a gate reads also adds the gate,** and runs it green and red.
  - **A tool named below is evidence that a gate can decide, and not a design.** The pull request that builds the gate may pick another tool that runs green and red.

  | invariant | a gate refuses it once | the code that first builds it | what it misses |
  |---|---|---|---|
  | one parser | (no condition: clippy sees it in one crate) | the first ruff crate in `Cargo.toml`, and the first Python file of a part for the Python half | an entry point that the list omits, and Python's `ast.parse` until its half is built |
  | an outcome is data | the outcome must encode to bytes | the outcome type | a `Py<T>` of a `#[pyclass]` that serialises, if pyo3's `serde` feature is on |
  | an outcome is final | the outcome has private fields and no method that takes `&mut self` | the outcome type | a part that builds a replacement outcome |
  | one identity | only selection constructs a test's identity | the identity type | a part that formats its own name for a test |
  | lazy work | selection and execution both exist | the walking skeleton, as a test that selects one of two modules and refuses any import, rewrite, fixture or run for the other | a path that the test does not take |
  | the diagram is the only wiring | each part has a boundary that a tool reads | the code of the second part | an import between parts in Python, until its half is built |

  **The two async invariants have no gate.** Which loop and which task hold a value is known only at run time. The fixtures design tests the risk "an async fixture leaves its loop or its task".
- **Downside**, one lead-in for each cost:
  - **Four gates wait for a choice that a part's design makes.** If that design chooses otherwise, the invariant stays with the reviewer, and that pull request rewrites its row.
  - **Each gate misses something, so the reviewer still reads for each invariant.** The table names where to look.
  - **No gate refuses a breach of the two async invariants.** A test of the fixtures design sees one breach, and not the class.
- **Confirmation:** no gate exists yet. The two probes on this issue ran green and red. Each pull request that builds a gate adds its own green and red run to this section.

### 2. The rewrite

**[An invariant needs no design of its own](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/an-invariant-needs-no-design-of-its-own.md), line 69.** "Which of them a gate refuses is a later question on [purba's landscape, drawn and ranked]" becomes a link to the new record, which says which gate refuses which invariant, and when. Lines 67, 68 and 70 stay, because each is still true.

### Outside this spec

- Building any gate. Each one lands with the first code it reads.
- The crate topology, and the Python tool for each Python half.
- How the async invariants hold. That belongs to the design of execution.

Assisted-by: Claude:claude-opus-5-5
