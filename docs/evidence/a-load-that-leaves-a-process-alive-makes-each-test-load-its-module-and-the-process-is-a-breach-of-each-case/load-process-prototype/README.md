# Prototype: a process that a module's load leaves alive

Throwaway. It answers [Do the candidates for a process that a module's load leaves alive hold?](https://github.com/kalonji-tools/purba/issues/1834).

`PURBA_PROTO_LOAD` picks a candidate; [`proto_load.rs`](../../crates/execution/src/proto_load.rs) says what each does.
Linux only: the check reads `/proc`, and makes the zygote and each case's process a subreaper.

## Run

```bash
maturin build --out /tmp/claude-1784-68dc11/wheel-proto
python -m venv /tmp/claude-1784-68dc11/venv-proto
/tmp/claude-1784-68dc11/venv-proto/bin/pip install /tmp/claude-1784-68dc11/wheel-proto/*.whl
proto/1834/modes.sh    # scenarios A-M under each candidate -> modes/<candidate>.out
proto/1834/cost.sh     # median wall time of 5 runs -> cost.out
V=<a venv of CPython 3.14.4 with the wheel> proto/1834/py314.sh   # multiprocessing under forkserver -> py314.out
```

`main/` holds the same scenarios on a wheel of `f6947c74`, CPython 3.12.14.
The scenarios: `probe.sh` (A-H), `probe2.sh` (J, I), `probe3.sh` (K, G2, M).
