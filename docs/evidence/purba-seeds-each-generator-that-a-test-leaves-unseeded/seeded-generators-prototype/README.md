# PROTOTYPE (#1906), throwaway: the generators that purba seeds

It answers [Do the candidates for the generators that purba seeds hold?](https://github.com/kalonji-tools/purba/issues/1906).
It stands on `proto/1903-shared-loads` at `d4852eb0`, with the changes of `proto/1864-warning-filters` and `proto/1783-seed`.

`crates/execution/src/proto_seeds.py` holds the mechanism, and `crates/execution/src/seeds.rs` calls it.

`PURBA_PROTO_SEED` picks the candidate:

| value | what purba seeds before each case and each replay |
|---|---|
| unset, or `main` | as `main` does |
| `seed` | `random`. It is the control |
| `name` | also numpy, Faker, factory_boy and model_bakery |
| `feed` | the same, and purba gives a seed to each generator that code builds with none |

| variable | what it does |
|---|---|
| `PURBA_SEED=<n>` | gives the seed of the run |
| `PURBA_PROTO_GIVEN=own` | keeps a seed that the module gives as it loads, and not one that a library gives. The default keeps both |
| `PURBA_PROTO_DREW=<file>` | writes a line for each case: what it drew from |

| command | what it does |
|---|---|
| `build.sh <venv>` | builds the release wheel and installs it |
| `python -I probe.py <purba> [<folder>]` | runs `project/` under each candidate, at N=1 and N=4, with a holder and without |
| `reach.sh <venv>` | says which libraries' draws repeat |
| `cost.sh <purba> <rounds>` | the CPU time of a run, with the candidates in turn |
| `step.py <candidate> <proto_seeds.py>` | the time that seeding takes in one case |
| `first/` | the first probe, which imitates purba's fork and runs no purba |

In the output of `probe.py`, `replay` says whether a replay or a reader drew what the case drew. `again` compares a second run with the same seed, `alone` a run of that test alone, and `other seed` a run with another seed.

`raw/` holds the output of 2026-12-28, of a wheel built from `ba286812`. Linux ran CPython 3.12.15, 3.13.13, 3.14.4 and free-threaded 3.14.10. `probe-own-*.txt` ran with `PURBA_PROTO_GIVEN=own`.
`probe-macos-intel.txt` and `probe-macos-arm.txt` come from the runners `macos-26-intel` and `macos-latest` of GitHub, with CPython 3.13.17. `drew-*.txt` holds the lines of `PURBA_PROTO_DREW`.

On CPython 3.14.4 and free-threaded 3.14.10 of uv, `import _ctypes` leaves a file descriptor on the interpreter's own file, and numpy imports it. So purba loads such a module again in each test's process, and in the control a generator at the top of the module then differs in a replay. `first/ctypes_descriptor.py` prints the descriptor.
