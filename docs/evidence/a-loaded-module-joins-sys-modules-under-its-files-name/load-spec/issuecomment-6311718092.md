## Spec

This slice adds PyO3 to `purba-assertion`, and a `load` beside its rewrite. Execution gives `load` the rewritten text of a module. `load` makes a module that holds `_purba_ran`, and runs its body through `compile()` and `exec()`. The module crosses into Rust, and its namespace stays in Python. The index of the last marked assert that ran crosses into Rust as a number. I checked each item against `main` at `ee3e065`. The probes ran on a copy of that tree, on Linux, on Python 3.12.14 and 3.14.7.

### The interface

```rust
/// A module that `compile()` and `exec()` made from a rewritten text.
pub struct Loaded<'py> { /* module: Bound<'py, PyModule>, ran: Bound<'py, Ran> */ }

impl<'py> Loaded<'py> {
    pub const fn module(&self) -> &Bound<'py, PyModule>; // its namespace stays in Python
    pub fn take(&self) -> Option<usize>;                 // the last index that ran, which this call clears
}

/// Compiles `text` as the module at `path`, gives it `_purba_ran`, and runs its body.
pub fn load<'py>(py: Python<'py>, path: &Path, text: &str) -> PyResult<Loaded<'py>>;
```

- **`_purba_ran` is a private `#[pyclass]` that Rust reads.** Calling it records its index, and gives its value back unchanged, so the assert tests that value. `assert _purba_ran(1, 1 == 2)` still raises `AssertionError`.
- **Each loaded module gets its own `_purba_ran`.** It is put in the module's namespace before the body runs, under the crate's constant `RAN`, as the seam record's downside already states.
- **`take` reads the last index and clears it.** Execution calls it once before a test, to drop the index of a module-level assert. It calls it again after the test, to read the test's own index. `None` means that no marked assert ran, which is `unknown`.
- **`load` takes the text, not a `Rewrite`.** [A worker loads each module once](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-worker-loads-each-module-once.md#decision-outcome) hands execution the rewritten text as plain data.
- **The module is named by its file's stem.** Its `__file__` is the path, and `compile()` gets the same path, so a traceback names the file.
- **`load` does not use `PyModule::from_code`.** That function runs the body inside `PyImport_ExecCodeModuleEx`, before `_purba_ran` can join the namespace.

### Files

| file | change |
|---|---|
| `crates/assertion/Cargo.toml` | names `pyo3.workspace = true`, with no feature. A workspace build unifies it with the `abi3-py312` of `purba` |
| `crates/assertion/src/lib.rs` | `Ran`, `Loaded` and `load` |
| `crates/assertion/tests/load.rs` | the tests below |
| `.config/tasks.toml` | `test:rust` exports `LD_LIBRARY_PATH` on Linux, from the same `sysconfig` `LIBDIR` as `DYLD_FALLBACK_LIBRARY_PATH` on macOS. The comment that names macOS alone is rewritten |
| `docs/decisions/` | a new record for decision 1 |
| `/Cargo.lock` | `purba-assertion` gains `pyo3` |

`.config/gates`, `.config/readers` and `.cargo/deny.toml` need no change. `pyo3` is already in the lock through `purba`.

### The gates

No row of [a gate refuses each invariant a tool can see](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/a-gate-refuses-each-invariant-a-tool-can-see.md#decision-outcome) names the load as the code that first builds it. Three gates already read the crate:

| gate | what it reads in this slice |
|---|---|
| `mise run lint:rust` | the PyO3 code, under the workspace's pedantic, nursery and cargo lints |
| `mise run lint:wiring` | no new use between parts. `pyo3` is not a part |
| `mise run lint:licences` | `pyo3` and its dependencies, already allowed |

### Records this writes

- **A new record holds decision 1.** Its title states the choice. Its Considered Options are the two options of decision 1, and its Context holds the table of "The probe".
- **[The skeleton crosses the seam in execution and assertion](https://github.com/kalonji-tools/purba/blob/main/docs/decisions/the-skeleton-crosses-the-seam-in-execution-and-assertion.md#confirmation).** Its Confirmation gains this: `mise run test:rust` checks that assertion's load runs the rewritten text as a module that holds `_purba_ran`, and that the last index that ran reaches Rust. "No command checks the rest yet" stays, because execution's part is not built.

### Tests

Rust, in `crates/assertion/tests/load.rs`, pushed before the code. The same push carries the change to `test:rust`. Without it, the Linux test binary does not load, and the run fails for the wrong reason. A stub `load` makes an empty module and runs nothing, so each test fails:

- the body of a loaded module runs: `value = 1` gives `value == 1`
- a module's two marked asserts give `take() == Some(1)`, and a second `take()` gives `None`
- `kept = _purba_ran(7, [])` gives `kept == []` and `take() == Some(7)`
- `dir/test_named.py` loads as `test_named`, with `__file__` and `co_filename` equal to `dir/test_named.py`
- a `@dataclass` under `from __future__ import annotations` loads and pickles, if you choose that in decision 1

All Rust tests of one binary share one interpreter, so each test loads a module of its own name.

### The probe

The probe built `load` on a copy of `main`, and ran `test:rust`, `lint:rust`, `lint:wiring` and `lint:licences` green on Linux.

| check | result |
|---|---|
| a Rust test that calls Python, with no `LD_LIBRARY_PATH` | the binary does not load: `libpython3.12.so.1.0: cannot open shared object file`, exit 127 |
| the same test, with `LD_LIBRARY_PATH` from `sysconfig` `LIBDIR` | 5 of 5 pass |
| the dataclass test, with the module kept out of `sys.modules` | `AttributeError` from `dataclasses._is_type`, so the test is red for the right reason |

A Python script then loaded six modules both ways, through `compile()` and `exec()`, on 3.12.14 and 3.14.7. The results are the same on both:

| a test module that | out of `sys.modules` | in `sys.modules` |
|---|---|---|
| defines a `@dataclass` under `from __future__ import annotations` | `AttributeError` as it loads | loads |
| defines a `@dataclass` with plain annotations | loads | loads |
| pickles an instance of its own class | `PicklingError` | pickles |
| pickles its own function | `PicklingError` | pickles |
| calls `typing.get_type_hints` on a class with a forward reference | `NameError` | gives the hints |
| calls `inspect.getmodule` on its own function | `None` | the module |

The probe did not run on macOS or Windows. On Windows, `test:rust` renders no assignment, and the red push shows whether the test binary finds the Python DLL. If it does not, the slice adds the path for Windows too.

### Facts for later slices

- **[Add purba-execution and purba-fixtures](https://github.com/kalonji-tools/purba/issues/571) clears the last index with `take()`.** Its Carries already asks for the clear. `take()` before a test is that clear.
- **A module that raises while it loads stays in `sys.modules`, if you choose that in decision 1.** `importlib` removes it. In the skeleton, `test_b.py` is never loaded, and an error at load belongs to the design in depth of errors.

### Decide

**1. Whether a loaded module joins `sys.modules`.** The module is made by `compile()` and `exec()`, so no import puts it there. Some of the standard library looks a module up there by its `__name__`:

```python
from __future__ import annotations
import dataclasses

@dataclasses.dataclass   # dataclasses looks up sys.modules["test_a"] here
class Point:
    x: int
```

- **Put the module in `sys.modules` under its file's stem, before its body runs.** The body above loads. The six rows of the probe all pass. It is one line before `exec()`.
  ```rust
  py.import("sys")?.getattr("modules")?.set_item(&*name, &module)?;
  ```
  The new record's downside: a test module whose stem names a module already loaded, such as `test.py`, replaces that module in `sys.modules`.
- **Keep the module out of `sys.modules`.** The body above raises `AttributeError` as it loads. A test that pickles its own class or function fails. The new record's downside lists the four failures of the probe.

My recommendation is to put the module in `sys.modules`. The skeleton's modules use none of the six, but a tester's module that uses a dataclass would not load at all. The name is the stem, and two modules with one stem cannot meet, because a run takes one module.

Assisted-by: Claude:claude-opus-5-5
