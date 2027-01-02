# PROTOTYPE (#1975), throwaway: a holder loads the libraries at the top of a module

It builds [the record of the holder](../../docs/decisions/a-holder-loads-the-libraries-at-the-top-of-a-module.md) on `main` at `65d1b6c1`, and measures the two places where the record does not fit the layout of real projects.
`crates/execution/src/process/holder.rs` holds almost all of it, and its first lines name each variable.

`PURBA_PROTO_HOLDER` picks which modules share:

| value | the rule |
|---|---|
| unset, or `folder` | the [base folder](../../CONTEXT.md#base-folder) of the module goes first on the `sys.path` of its holders, and the package around the module loads first. Modules share within one base folder |
| `record` | rule 3 of the record: the list ends at a name that the base folder holds. A module in a package gets no holder |
| `mark` | as `folder`, but the base folder joins `sys.path` only at the first name that it holds |
| `off` | no holder |

`PURBA_PROTO_EXITS=1` shares a library that registers an `atexit` function, as the record says. `PURBA_PROTO_FREEZE=1` calls `gc.freeze()` in each holder. `PURBA_PROTO_KEEP=1` ends no holder early. `PURBA_PROTO_TOLD=1` prints what each holder does.

| file of `raw/` | command | what it shows |
|---|---|---|
| `probe-*.txt` | `raw.sh probe` | 57 scenarios against the wheel of `main`, on CPython 3.12, 3.13 and 3.14 |
| `suites-*.txt` | `raw.sh small`, `pydantic`, `networkx` | the time of the import lines of six real projects, in their own layout |
| `memory.txt` | `raw.sh memory` | the peak memory of the same |
| `one-module.txt` | `raw.sh one` | what a run of one module pays, 30 runs each |
| `libraries.txt` | `raw.sh libraries` | which of 33 popular import names a holder keeps |
| `prompt.txt` | `prompt.py` | a `breakpoint()` in a library, in a terminal |
| `time-limit-race.txt` | in the file | a library whose import ends at its time limit |
| `suites-of-purba.txt` | `suite.sh` | the bats tests of purba on 3.14 and 3.12 |
| `rust.txt` | in the file | the Rust tests |

`mac.sh <sha>` compiles the code for a Mac, on Linux. It gave exit 0 at `3d9c63f2`. Nothing ran on a Mac.

The wheel of each file but `rust.txt` is that of `2e7816fe`, on Linux, on 2027-01-02. The projects are the default branches of that day. `suites.py` writes each test module again with its own imports and one trivial test, since purba refuses a module that imports pytest.

Three test modules of purba have a new first statement, so that purba itself forks their zygote: they look for purba as the parent of the zygote. One Rust test counts one more place on the page of the guard.

## The finished code

`built/` holds the same measures of the code that the pull request builds, at `61e469c6`, beside `main` at `ff5cb56e`, on Linux, on 2027-01-02.
There, `folder` and `proto` name that code, and `holders 0` says only that it prints no count.

| file of `built/` | command |
|---|---|
| `suites-*.txt` | `built.sh`: five runs of each way for the four small projects, three for pydantic and networkx, in turns |
| `memory.txt` | `MEMORY=1 WAYS="main folder" suites.py`, one run of each |
| `one-module.txt` | `one.sh`, 30 runs of each |
| `probe-*.txt` | `WAYS=folder SHOW=1 PROBE_JOBS=6 probe.py` |
