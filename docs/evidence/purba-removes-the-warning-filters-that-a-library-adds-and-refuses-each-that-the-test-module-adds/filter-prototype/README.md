# Prototype: which warning filters block a case

Throwaway. It answers [Do the candidates for a warning filter that a library or a test module adds hold?](https://github.com/kalonji-tools/purba/issues/1864)

The code is `crates/execution/src/filters.rs` and the places that call it. `PURBA_PROTO_FILTERS` picks a mode:

| mode | a filter that a library adds | a filter that the test module adds |
|---|---|---|
| `main`, the default | refuses the module, or the case at its next statement | refuses at the module's top and in the act |
| `step` | goes back after the load, the build of the inputs, a statement, the entry of a `with` and a reading | refuses in each place |
| `import` | the same, and also as the outermost import ends | refuses in each place |

`PURBA_PROTO_CALLS=refuse` refuses a filter that a library adds when the test calls it, as `main` does.

- **How a filter goes back.** purba copies the filters before the outermost import, and writes that copy back into the same list as the import ends, also when it raises. An open `catch_warnings` still puts back its own.
- **How purba sees an import end.** An object takes the place of `_find_and_load` in `_frozen_importlib`, which Python calls for each module that it does not hold yet.
- **How purba knows who added a filter.** An object takes the place of `filterwarnings`, `simplefilter` and `resetwarnings` in `warnings`. It names the file of the first frame outside `warnings`.
- **How purba sees a list that code edits by hand.** At a boundary, the filters differ, and none of these functions ran. purba then refuses, as it cannot tell who edited the list.

## Run it

Build the wheel of `05dd64bb` (`maturin build --release`), install it with numpy and scipy into a venv, then:

```console
$ proto/1864/run.sh <venv>                              # each scenario, in each mode
$ proto/1864/run.sh <venv> main import import+refuse
$ proto/1864/cost.sh <venv> 6
$ cd proto/1864/noise && PURBA_PROTO_FILTERS=import purba test_usual.py
```

A free-threaded Python needs a wheel of its own: `maturin build --release -i <python3.14t>`.

## What each file holds

| file | what |
|---|---|
| `cases/` | the scenarios; the number of a file is the number in the issue, 8 is question 3, 9 holds a lazy loader, a thread that imports and an import that raises, 10 holds a filter and a warning inside one statement, and 11 edits the list at the top |
| `raw/scenarios-*.txt` | each scenario in each mode, on CPython 3.12.14, 3.13.13, 3.14.4 and 3.14.10 free-threaded |
| `raw/control-main-312.txt` | the same scenarios on a wheel of `f6947c74`, whose crates equal those of `cad75910` |
| `raw/calls-refuse-312.txt` | `import` beside `import+refuse` |
| `noise/`, `raw/noise-312.txt` | a usual call of 11 libraries, and six calls whose warning a library hides |
| `raw/cost-312.txt` | 960 trivial tests in each mode, on the wheel of `f55065d2` |
| `raw/suite-*.txt` | the wheel tests under `main` (the wheel of `f55065d2`) and under `import`, and the Rust tests under `import`; three tests fail under `bats --jobs`, which ignores SIGINT, and pass without it (`suite-wheel-serial.txt`) |
| `facts/` | the probe of the 500 most-downloaded packages |
