# PROTOTYPE (#1903), throwaway: one load of a library for the modules of a run that import it

It answers [Does sharing the load of a library between modules keep each outcome, and how much time does it save?](https://github.com/kalonji-tools/purba/issues/1903).
It stands on `proto/1808-prompt-turns` at `c922894c`.

A holder is a process that imports libraries and runs no test. purba asks it for the zygote of a module, so the zygote starts with those libraries. The holder forks the zygote, waits for it, and gives purba its wait status. A holder that needs more libraries is forked from one that has fewer. `crates/execution/src/holder.rs` holds it all, and its first lines name each variable.

`PURBA_PROTO_SHARE` picks the candidate:

| value | what a module's zygote starts with |
|---|---|
| unset, or `off` | nothing. It is the control |
| `own` | libraries that the top level of the module imports, the most used one first |
| `first` | libraries that the module imports above each other statement, in its own order |
| `lead` | as `first`, but an import of the standard library is not shared by its name, and splits nothing |
| `all` | each library that two modules import. It refuses none |

Each candidate but `all` refuses a library whose import raises, warns, writes, ends the process, or leaves a thread, a descriptor, a shared mapping, a process, a signal handler, a hook of `sys`, a warning filter or a changed environment. Each module then loads that library itself.

| command | what it does |
|---|---|
| `build.sh <venv>` | builds the release wheel and installs it |
| `python -I probe.py <purba> [scenario ...]` | runs each scenario under each candidate at N=1 and N=4, against the control |
| `python -I alone.py <purba>` | says whether a test reads the same alone as beside another module |
| `python -I draws.py <purba>` | says whether two modules behind one holder draw the same value from `random` |
| `suites.py <purba> <suite> <root> <runs> <glob>...` | times the import lines of a real suite |
| `nothing.sh <purba>` | times a run that shares nothing |
| `python -I libraries.py <purba> <site-packages> <name>...` | says which libraries a holder shares |
| `loads.py`, `loads_by_text.py` | the first measure, which imitates purba's fork and runs no purba |

`raw/` holds the output of 2026-12-28, of a wheel built from `e6bff653`. The suites, `alone.txt` and `one-module.txt` ran later that day, with `PURBA_PROTO_ALWAYS` added. Linux ran CPython 3.12.15, and `macos-*.txt` comes from the runners of GitHub with CPython 3.13.
`PURBA_PROTO_ALWAYS=1`, or `always` in `suites.py`, is `lead` that loads a library in a holder also when one module alone imports it.
`PURBA_PROTO_FILTERS=1` shares a library that changes the warning filters. purba still blocks a module that imports one, with sharing or without.
