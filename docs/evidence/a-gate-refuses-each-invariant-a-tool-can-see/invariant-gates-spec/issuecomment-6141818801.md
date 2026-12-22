## Probe: two misses that the data and final gates do not refuse

A scratch crate outside the tree ran on 2026-10-13. Its pins were pyo3 `=0.29.2` with `abi3-py312`, serde `1.0.229` with `derive`, and the pinned nightly `2026-10-12` (`rustc 1.101.0-nightly (080cc2714 2026-10-11)`). pyo3's `serde` feature was off, and `cargo tree -e features -i pyo3` shows it off.

| struct | `cargo check` |
|---|---|
| `Passed { count: Cell<u32> }`, with `fn bump(&self)` that sets `count` | exit 0 |
| `Raised { #[serde(skip)] error: Option<Py<PyAny>> }` | exit 0 |
| control, feature `bare`: `Bare { #[serde(skip)] error: Py<PyAny> }` | exit 101, `Py<PyAny>: Default` is not satisfied |
| control, feature `unskipped`: `Unskipped { error: Py<PyAny> }` | exit 101, `Py<PyAny>: Serialize` and `Deserialize<'de>` are not satisfied |

Each struct derives `Serialize` and `Deserialize`. The two controls show that the probe can fail.

<details><summary><code>Cargo.toml</code></summary>

```toml
[package]
name = "probe"
version = "0.0.0"
edition = "2024"
publish = false

[lib]
crate-type = ["rlib"]

[dependencies]
pyo3 = { version = "=0.29.2", features = ["abi3-py312"] }
serde = { version = "1", features = ["derive"] }

[features]
bare = []
unskipped = []
```

</details>

<details><summary><code>src/lib.rs</code></summary>

```rust
use std::cell::Cell;

use pyo3::prelude::*;
use serde::{Deserialize, Serialize};

// A private `Cell` field that changes through `&self`.
#[derive(Serialize, Deserialize)]
pub struct Passed {
    count: Cell<u32>,
}

impl Passed {
    pub fn bump(&self) {
        self.count.set(self.count.get() + 1);
    }
}

// An `Option<Py<PyAny>>` field that `#[serde(skip)]` leaves out.
#[derive(Serialize, Deserialize)]
pub struct Raised {
    #[serde(skip)]
    error: Option<Py<PyAny>>,
}

// Control: a bare `Py<PyAny>` under `#[serde(skip)]`.
#[cfg(feature = "bare")]
#[derive(Serialize, Deserialize)]
pub struct Bare {
    #[serde(skip)]
    error: Py<PyAny>,
}

// Control: a `Py<PyAny>` that no `skip` leaves out.
#[cfg(feature = "unskipped")]
#[derive(Serialize, Deserialize)]
pub struct Unskipped {
    error: Py<PyAny>,
}
```

</details>

Assisted-by: Claude:claude-opus-5-5
