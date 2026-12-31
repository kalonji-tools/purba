# PROTOTYPE (#1968), throwaway: a line names the case at each stop of a debugger

It answers what the build of [One case at a time has the debugger, and a line names the case at each stop](https://github.com/kalonji-tools/purba/issues/1968) does on `main` at `2afd06c4`.

- `crates/reporting` words the line, and `crates/command` hands it to execution with the test.
- `crates/execution/src/process/terminal.rs` writes it in the process of the case. It sees each `breakpoint()` and each start of a `Pdb` by the audit hook of `main`, and each later stop of a `Pdb` by a function in the place of `pdb.Pdb.set_trace`.
- No case waits for its turn, since one case runs at a time.

`python -I probe.py <venv>...` runs each scenario of `run/` in a terminal of its own, on the purba of each venv. Linux only.
`raw/<python>.txt` holds its output for `main`, and then for the prototype.
The two scenarios of `ipdb` need it in the venv: `raw/ipdb.txt`.
