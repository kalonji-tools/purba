## Round 1: what the prototype measured, answered

Assertion's load puts the module in `sys.modules` before its body runs ([`crates/assertion/src/lib.rs` L189-L191](https://github.com/kalonji-tools/purba/blob/4f572c2/crates/assertion/src/lib.rs#L189-L191)).
Nothing takes it out when `compile()` or the body raises.
A run takes one file, and execution keeps that the load failed, so purba never reads the entry again.
Today only code that the module started before it raised sees the entry, such as a thread or an `atexit` hook.
The entry matters once a run loads more than one module, or once a test's folder is on `sys.path`.

### The prototype

The prototype is on the branch [`proto/658-a-failed-load-and-sys-modules`](https://github.com/kalonji-tools/purba/tree/proto/658-a-failed-load-and-sys-modules), which never merges.
In [`7496c4f`](https://github.com/kalonji-tools/purba/commit/7496c4f), `PURBA_PROTO_658` picks what load leaves under the name after a failed load.
[`prototype-658/run.sh`](https://github.com/kalonji-tools/purba/blob/7496c4f/prototype-658/run.sh) builds the wheel from `4f572c2`, installs it, and runs each case under each choice.
An `atexit` hook in each case records what a later observer sees.

| after a failed load | a new name | a new name, its folder on `sys.path` | `abc.py`, which shadows a module Python loads at startup | `sys.exit(3)` at import |
|---|---|---|---|---|
| **keep** (`main`) | the half-made module, and no error | the half-made module | `import abc` gives the test module: `AttributeError: … 'ABCMeta'` | the module stays |
| **remove** | `ModuleNotFoundError` | the body runs again, and raises again | a second `abc`, whose `ABCMeta` differs from the one at startup | gone |
| **put back what the name held** | `ModuleNotFoundError` | the body runs again, and raises again | the original `abc` | gone |
| **`None`** | `ModuleNotFoundError: import of test_fresh halted` | halted, and the body runs once | every `import abc` halts | `None` |

- **purba prints the same lines and exits 4 under each choice, in each case.** The choice changes only what other code sees.
- **`builtins.py` fails inside load, before its body runs.** No code runs after it, so the prototype cannot tell the choices apart there. [A test module named builtins.py replaces builtins, and purba's own load fails](https://github.com/kalonji-tools/purba/issues/662) holds it.

### Prior art

| tool | after a failed load | source |
|---|---|---|
| `importlib`, `unittest`, pytest's default mode | removes the entry | [`_bootstrap.py` L908-L921](https://github.com/python/cpython/blob/v3.15.1/Lib/importlib/_bootstrap.py#L908-L921) |
| pytest's `--import-mode=importlib` | keeps it, as `main` does | [`pathlib.py` L714-L716](https://github.com/pytest-dev/pytest/blob/9.1.1/src/_pytest/pathlib.py#L714-L716) |
| oxitest | puts back the module it displaced, after a half-made module "poisoned subsequent imports" | [`70fbc27a`](https://github.com/kalonji-tools/oxitest/commit/70fbc27a), [`_loader.py` L276-L283](https://github.com/kalonji-tools/oxitest/blob/731c2b3f76c708125eb4984d9725652208f5ae81/python/oxitest/_bridge/_loader.py#L276-L283) |

oxitest caught only `Exception`, so a `SystemExit` at import left its module in place.
The prototype puts the entry back on any raise, `SystemExit` included.

### Answered

The person took each recommendation on 2026-10-26.

| question | answer |
|---|---|
| what the entry holds after a load fails | **what the name held before the load.** A name that held nothing leaves `sys.modules`. Any raise from `compile()` or the body does this. |
| what a later `import` sees | **`ModuleNotFoundError` while the test's folder is off `sys.path`.** Once [How does a test module import a module beside it, or the package it belongs to?](https://github.com/kalonji-tools/purba/issues/637) puts it there, the import runs the file again and raises again, as `importlib` does. |
| where the answer lands | **one pull request, with a new record, the change to load and its tests.** The spec follows. |

Assisted-by: Claude:claude-opus-5-5
