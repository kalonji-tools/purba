# How purba's fork leaves `random`: three modes, measured

The switch `PURBA_PROTO_SEED` picks a mode. Its code is in `crates/execution/src/fork.rs` and `forked.rs` on this branch.

- `main`: as `main`. Python seeds `random` again after each fork.
- `keep`: each fork of purba keeps the `random` state of the process that forked: the zygote's in a case and a replay, the case's in a reader.
- `seed`: as `keep`, and purba seeds `random` from the seed of the run and the module at the start of the zygote, before it lists its descriptors, and from the seed of the run, the module, the test and the case before each test and each replay. The seed of the run is `PURBA_SEED`, or one that purba draws and prints as `purba: seed N`.

## The results

`exp.sh` ran each scenario under each mode on the wheel of `718fdf2f`, with CPython 3.12.15 and 3.13.13 (uv's builds). Its output is `exp.out`.

| measure | `main` | `keep` | `seed` |
|---|---|---|---|
| M1 `[readings-differ]` where a replay reads check 2 (`s1`, 3.12.15) | 13 of 20 | 0 of 20 | 0 of 20 |
| M2 `[readings-differ]` where a reader reads a check that draws (`s2`, 3.12.15) | 10 of 20 | 0 of 20 | 0 of 20 |
| M3 `[readings-differ]` with no thread, on a Python with no `os.getrandom` (`s5`, 3.13.13) | 10 of 20 | 13 of 20 | 0 of 20 |
| M4 a failing draw in two runs with `PURBA_SEED=42` (`s3`) | differs | differs | same |
| M4 a run again with the seed that purba printed (`s3`) | — | — | same |
| M5 two cases of one test, in one run (`s4`) | differ | same | differ |
| M6 a draw of `random` as the module loads, two runs with `PURBA_SEED=42` (`s6`) | differs | differs | same |
| M6 a `random.Random()` that the module builds as it loads (`s6`) | differs | differs | differs |
| M7 a test that seeds `random` itself (`s7`) | passes | passes | passes |
| loads of a module of two tests that imports `random`, 3.13.13 (`s8`) | 3 | 3 | 1 |
| M8 200 cases, mean of 5 runs (`m8.sh`, 3.12.15) | 2.70 s | — | 2.66 s |

`keep` fails M3: where the zygote loads nothing, each case and each replay imports `random` afresh, and Python seeds it from the system as it loads.

## purba's own tests

`mise run test:wheel` at `5cabcad8`: in mode `main`, 557 of 557 pass. In mode `seed` with `PURBA_SEED=7`, 557 of 557 pass.

## What no mode fixes

`extra.sh` ran on the same wheel, with Faker 40.83.0. Its output is `extra.out`.

| measure | `main` | `seed` |
|---|---|---|
| a module that builds `Faker()` loads (`r1`) | — | passes |
| `[readings-differ]` where a replay reads a check that draws from Faker's shared generator (`r3`) | 9 of 20 | 9 of 20 |
| `[readings-differ]` where a replay reads a check that draws from `uuid4` (`r2`) | — | 9 of 20 |

Faker seeds its shared generator again in a forked child, as `random` does, and `seed` seeds only `random`. No seed reaches `os.urandom`, which `uuid4` reads.
