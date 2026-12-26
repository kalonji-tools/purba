## The answers of the grilling

The person answered in two rounds on 2026-12-26.

To round 0, which asked for the criteria of "worth it", the person wrote: "what we care most about is correctness, thus you can experiment as much as you need in this map. the inner machinism of purba is alread implemented." To its question on two findings of the probe, the person wrote "file both". The agent then filed [How do test runners seed the random generators of a test, and what does a run of the same test again draw?](https://github.com/kalonji-tools/purba/issues/1833), and built three modes of purba's fork on [`proto/1783-seed`](https://github.com/kalonji-tools/purba/tree/cd4bb6d2/proto/1783). To round 1, the person wrote "agree" to its three recommendations: D1 with D2, D3 with D6, and D4.

| | the decision | weighed and not chosen | where it lands |
|---|---|---|---|
| D1 | purba seeds `random` in each case, from the seed of the run, the module, the test and the case, before the case builds its inputs. Before the zygote loads a module, purba seeds `random` from the seed of the run and the module. | seed nothing, as `main` does; keep the state of `random` in each fork of purba, with no seed | the record of this issue |
| D2 | A replay gets its case's seed, and a reader keeps the state of its case's `random`. So each draws from `random` what its case drew. | a replay and a reader that Python seeds again, as on `main` | the record of this issue |
| D3 | Which generators purba seeds beside `random`, where the seed of a run comes from, how a tester sets it, where purba prints it, and the blind rating of its lines go to an issue of their own. | decide them in this issue | [Which generators does purba seed, where does the seed of a run come from, and what line prints it?](https://github.com/kalonji-tools/purba/issues/1835) |
| D4 | A replay that draws from a source that no seed reaches, such as `uuid4`, gets an issue of its own in this map. | | [What does purba do when a replay draws other values than its case, from a source that no seed reaches, such as `uuid4`?](https://github.com/kalonji-tools/purba/issues/1836) |
| D5 | A module that imports numpy, and a load that keeps `/dev/urandom` open, each get an issue of their own, outside this map. | | [Does a library that adds a warning filter as it loads, as numpy does, block each test that imports it?](https://github.com/kalonji-tools/purba/issues/1831), [Does the zygote count the descriptor of `/dev/urandom` that Python keeps open when it has no `os.getrandom`?](https://github.com/kalonji-tools/purba/issues/1832) |
| D6 | This issue closes through a pull request of its record, as the issue of the time limit did. | | this issue |

What the three modes gave, on the wheel of `718fdf2f`, from [`README.md` at `cd4bb6d2`](https://github.com/kalonji-tools/purba/blob/cd4bb6d2/proto/1783/README.md):

| measure, 20 runs each | `main` | keep | seed |
|---|---|---|---|
| `[readings-differ]` where a replay reads check 2, CPython 3.12.15 | 13 | 0 | 0 |
| `[readings-differ]` where a reader reads a check that draws, CPython 3.12.15 | 10 | 0 | 0 |
| `[readings-differ]` with no thread, on CPython 3.13.13 with no `os.getrandom` | 10 | 13 | 0 |
| a failing draw, two runs with one given seed | differs | differs | same |
| two cases of one test, in one run | differ | same | differ |
| `[readings-differ]` where a replay reads a check that draws from Faker's shared generator | 9 | — | 9 |
| `[readings-differ]` where a replay reads a check that draws from `uuid4` | — | — | 9 |

`mise run test:wheel` at `5cabcad8` passes 557 of 557 in mode `main`, and 557 of 557 in mode `seed` with `PURBA_SEED=7`.
