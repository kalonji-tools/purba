# A loaded module joins sys.modules before its body runs

## Context and Problem Statement

Assertion's load makes a module from the rewritten text, as [purba crosses the seam in execution, assertion, parsing, fixtures and kit](the-skeleton-crosses-the-seam-in-execution-and-assertion.md#decision-outcome) states.
It runs the text through `compile()` and `exec()`.
`importlib` makes the module and does not load it, so nothing puts the module in `sys.modules`.
`dataclasses`, `pickle`, `typing` and `inspect` look a module up there by its `__name__`.

| a test module that | out of `sys.modules` | in `sys.modules` |
|---|---|---|
| defines a `@dataclass` under `from __future__ import annotations` | `AttributeError` as it loads | loads |
| defines a `@dataclass` with plain annotations | loads | loads |
| pickles an instance of its own class | `PicklingError` | pickles |
| pickles its own function | `PicklingError` | pickles |
| calls `typing.get_type_hints` on a class with a forward reference | `NameError` | gives the hints |
| calls `inspect.getmodule` on its own function | `None` | the module |

The probe gave the same results on Python 3.12.14 and 3.14.7, in [issuecomment-6311718092.md L77-L86](../evidence/a-loaded-module-joins-sys-modules-under-its-files-name/load-spec/issuecomment-6311718092.md).

| fact | source |
|---|---|
| dispatch's process loads no module, and forks a zygote for each module | [`dispatch`](https://github.com/kalonji-tools/purba/blob/bc00a163/crates/dispatch/src/lib.rs#L113-L126) |
| a zygote, a test's process and a replay each load at most once, so no process of purba loads two modules | [the zygote](https://github.com/kalonji-tools/purba/blob/bc00a163/crates/execution/src/zygote.rs#L909-L912), [a test's process](https://github.com/kalonji-tools/purba/blob/bc00a163/crates/execution/src/zygote.rs#L999-L1000), [a replay](https://github.com/kalonji-tools/purba/blob/bc00a163/crates/execution/src/zygote.rs#L1101-L1102) |
| purba makes the module under the name that it looks up in `sys.modules`, so that name is also its `__name__` | [`load.rs` L284-L291 at `e7075189`](https://github.com/kalonji-tools/purba/blob/e7075189/crates/assertion/src/load.rs#L284-L291) |
| a test module takes its name from its base folder: `test_a` in a folder with no `__init__.py`, and `tests.test_a` in a package | [purba puts a test module's base folder first on sys.path](purba-puts-a-test-modules-base-folder-first-on-sys-path.md#decision-outcome) |

## Considered Options

- **Keep the module out of `sys.modules`.** A module with a `@dataclass` under `from __future__ import annotations` does not load. A test that pickles its own class or function fails.

## Decision Outcome

**Reach:** `crates/**`

**Area:** assertion

**A loaded module joins `sys.modules` under its name, before its body runs.**
Each row of the probe passes.
The cost is one call before `exec()`.

That name is also the module's `__name__`.
[purba puts a test module's base folder first on sys.path](purba-puts-a-test-modules-base-folder-first-on-sys-path.md#decision-outcome) decides the name.
So `tests/test_a.py` loads as `test_a` in a folder with no `__init__.py`, and as `tests.test_a` in a package.
[A module whose load fails leaves sys.modules as it found it](a-module-whose-load-fails-leaves-sys-modules-as-it-found-it.md#decision-outcome) decides what a failed load leaves in `sys.modules`.

**Downside:**

- **Two modules with one name share one key.** No process of purba loads two modules, so they never meet.

## Confirmation

`mise run test:rust` checks that a loaded module is in `sys.modules` as its body runs.
It also checks that a `@dataclass` under `from __future__ import annotations` loads.
It checks that an instance of that class pickles.

## Evidence

- **[load-spec](../evidence/a-loaded-module-joins-sys-modules-under-its-files-name/load-spec/).** The agent's spec on [Add assertion's load, which compiles and runs the rewritten module](https://github.com/kalonji-tools/purba/issues/570), as it read on 2026-10-21. Its probe loads six modules through `compile()` and `exec()`, on Python 3.12.14 and 3.14.7.
