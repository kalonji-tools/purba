# PROTOTYPE, throwaway: the bases of a stock as protocols, beside the nominal classes of PR 1529. Never merge.

No code of the bases exists in purba yet, so `runtime.py` imitates purba: plain Python classes stand in for the Rust bases, and the rules for protocols are this prototype's sketch. The run-time half is unmeasured on purba.

Run: `./run.sh` (pyright 1.1.414 strict via npx, ty 0.0.113 from purba's mise, run time on CPython 3.12.15 and 3.14.4 via uv). Raw output: `OUTPUT.txt`.

## What a type checker flags (pyright, ty)

| line of `probe.py` | nominal | protocol |
|---|---|---|
| M1 `async def sample`, at the class | flags, flags | passes, passes |
| M2 a `sample` that yields, at the class | flags, flags | passes, passes |
| M3 `async def discard`, at the class | flags, flags | passes, passes |
| U3 `use(UsersDb, nope=5)` | flags, flags | flags, flags |
| U4 `use(UsersDb, rows="5")` | flags, flags | flags, flags |
| U5 `db: Url = use(UsersDb)`, which gives `Path` | flags, flags | flags, flags |
| U6 `use(Lacks)`, a stock with no `restore` | passes, passes | flags, flags |
| U9 `use(AsyncServer)` | passes, passes (M1 flagged the class) | flags, passes |
| U10 `s: Sampler = use(Sampler)`, a helper with `sample` and `discard` | passes, passes | flags, flags: the stub types it as a stock that gives `float` |
| U11 `use(YieldServer)` | passes, passes (M2 flagged the class) | flags, passes |
| U12 `use(AsyncDiscard)` | passes, passes (M3 flagged the class) | flags, flags |
| U1, U2, U7, U8, S1 | passes, passes | passes, passes |

## What purba does at run time (same on 3.12.15 and 3.14.4)

| class | nominal | protocol |
|---|---|---|
| `UsersDb`, a `Checkpoints` stock | stock | stock |
| `Lacks`, no `restore` | refused as the module loads | **plain fixture: no undo, and the test gets the instance** |
| both kinds | refused | refused |
| a `Samples` stock with no `Fingerprints` | `stock-without-fingerprints` | `stock-without-fingerprints` |
| `Sampler`, a helper with `sample` and `discard` | plain fixture | **refused: `stock-without-fingerprints`** |
| `Cache`, a helper with `open`, `checkpoint`, `restore` and `fingerprint` | plain fixture | **stock: purba runs its `restore`** |
| `KeyPair`, a helper with `fingerprint` | plain fixture | plain fixture |
| `restore` that takes no value and no mark | stock | stock: neither check reads a signature |

The protocol rules at run time are this prototype's sketch: a stock matches `Fingerprints` and exactly one of `Samples` and `Checkpoints`.
