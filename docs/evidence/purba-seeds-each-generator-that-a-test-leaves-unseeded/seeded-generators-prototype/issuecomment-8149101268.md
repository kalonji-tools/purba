## Findings of the prototype

The branch is [`proto/1906-seeded-generators` at `a2c8fa57`](https://github.com/kalonji-tools/purba/tree/a2c8fa573cedbdc39590e9f9f4a83e12ffa04fba/proto/1906). Its [README](https://github.com/kalonji-tools/purba/blob/a2c8fa573cedbdc39590e9f9f4a83e12ffa04fba/proto/1906/README.md) says how to run each probe, and [`proto_seeds.py`](https://github.com/kalonji-tools/purba/blob/a2c8fa573cedbdc39590e9f9f4a83e12ffa04fba/crates/execution/src/proto_seeds.py) holds the candidates. Each number below comes from a release wheel of `ba286812`. On Linux it ran on CPython 3.12.15, unless a line names another.

"By name" seeds `random`, numpy, Faker, factory_boy and model_bakery before each case and each replay. "Feed" does the same, and it also gives a seed to each generator that code builds with none.

### Does each generator draw what it must?

"Replay" says that a replay and a reader draw what their case drew. "Again" says that a second run with the same seed draws the same ([`random` only](https://github.com/kalonji-tools/purba/blob/a2c8fa573cedbdc39590e9f9f4a83e12ffa04fba/proto/1906/raw/probe-3.12.15.txt#L2), [by name](https://github.com/kalonji-tools/purba/blob/a2c8fa573cedbdc39590e9f9f4a83e12ffa04fba/proto/1906/raw/probe-3.12.15.txt#L98), [feed](https://github.com/kalonji-tools/purba/blob/a2c8fa573cedbdc39590e9f9f4a83e12ffa04fba/proto/1906/raw/probe-3.12.15.txt#L198)).

| the test draws from | `random` only: replay, again | by name: replay, again | feed: replay, again |
|---|---|---|---|
| `random`, also in a thread and in an async test | yes, yes | yes, yes | yes, yes |
| numpy's `np.random` | partly, no | yes, yes | yes, yes |
| factory_boy, model_bakery | yes, no | yes, yes | yes, yes |
| Faker | no, no | yes, yes | yes, yes |
| `Random()` or `default_rng()` at the top of the module | yes, no | yes, no | yes, yes |
| `Random()` or `default_rng()` in the test, `Random()` in a fixture | no, no | no, no | yes, yes |
| Hypothesis' examples | no, no | no, no | yes, yes |
| `random` and Faker in a process that the test forks | no, no | no, no | yes, yes |
| the name of a temporary file | no, no | no, no | no, yes |
| `uuid4()` | no, no | no, no | no, no |

- **"Partly" depends on the module.** numpy loads `np.random` at its first use. When the module does not use it as it loads, a replay builds another generator than its case.
- **N=4 gives each answer that N=1 gives**, for each candidate.
- **A test that runs alone draws what it drew in the whole run**, wherever "again" says yes.
- **The name of a temporary file differs in a replay while the file of the case is still there.** A test that removes its file gets the same name in the replay, under "feed" only.
- **No candidate repairs a reader of a second draw.** When two expectations of a test each draw, the reader of the second one draws what the first one drew. `random` does this today.
- **The feed meets its scenarios.** A subclass with a `seed` of its own, `SystemRandom`, a copy by `pickle`, and a wrong seed act as in Python.

### Do two cases draw other values?

Not always. Under "feed", two cases of a test draw the same from `default_rng()` and `RandomState()` at the top of the module, because purba holds no handle on them. `Random()` at the top differs in each case. A value that the module draws as it loads is the same in each case, under each candidate.

### Does a seed that the tester gives stay?

Yes, under both new candidates: at the top of the module and in the test, for `random`, numpy, Faker and factory_boy. The control loses `random.seed(42)` at the top of a module, as the record says today.

**A library that calls `random.seed(0)` as it loads needs a rule of its own.** The prototype tried two:

| the rule | what a module that imports this library draws from `random` |
|---|---|
| each seed given in a load stays | the same values in each run, whatever the seed of the run. With [a shared load](https://github.com/kalonji-tools/purba/issues/1903) the values follow the seed again, so sharing changes the test |
| only a seed that the module itself gives stays | values that follow the seed of the run, with a shared load and without ([`probe-own`](https://github.com/kalonji-tools/purba/blob/a2c8fa573cedbdc39590e9f9f4a83e12ffa04fba/proto/1906/raw/probe-own-3.12.15.txt)) |

### Which libraries does it reach?

One test drew from eleven sources ([`reach`](https://github.com/kalonji-tools/purba/blob/a2c8fa573cedbdc39590e9f9f4a83e12ffa04fba/proto/1906/raw/reach-3.12.15.txt)).

- **By name and feed both repeat** pandas, scipy, scikit-learn and networkx, because these draw from numpy's or Python's shared generator.
- **Feed alone repeats** numpy's `SeedSequence()`.
- **Neither repeats** polars, duckdb, sqlite3's `random()`, `secrets` and `uuid4()`. These belong to [What does purba do when a replay draws other values than its case, from a source that no seed reaches, such as `uuid4`?](https://github.com/kalonji-tools/purba/issues/1836)

### Can purba tell which cases drew?

Mostly. Under "feed", purba named a draw for each case that drew in its own process, and none for a test that draws nothing ([`drew`](https://github.com/kalonji-tools/purba/blob/a2c8fa573cedbdc39590e9f9f4a83e12ffa04fba/proto/1906/raw/drew-3.12.15.txt)).

- A draw in a process that the test forks is not seen, under either candidate.
- A temporary file counts as a draw, because Python's `tempfile` builds a `Random()`.
- "By name" does not see a generator that the test builds, nor Hypothesis.

### What does it cost?

About 50 µs for each case that has numpy, Faker and factory_boy loaded ([`step`](https://github.com/kalonji-tools/purba/blob/a2c8fa573cedbdc39590e9f9f4a83e12ffa04fba/proto/1906/raw/step-3.12.15.txt)). In a whole run I cannot measure it. The least CPU time of 960 trivial tests in seven runs is 2.17 s today, 2.27 s with `random` only, 2.25 s by name and 2.25 s with "feed" ([`cost`](https://github.com/kalonji-tools/purba/blob/a2c8fa573cedbdc39590e9f9f4a83e12ffa04fba/proto/1906/raw/cost-3.12.15.txt)). Other work ran on the machine, and the runs of one way differ by more than that.

### Other Pythons, and macOS

- **"Feed" gives the same rows** on CPython 3.12.15, 3.13.13, 3.14.4 and free-threaded 3.14.10. So do the macOS runners of GitHub, on Intel and on ARM, with CPython 3.13.17: each row of each candidate is as on Linux with 3.13.13 ([Intel](https://github.com/kalonji-tools/purba/blob/a2c8fa573cedbdc39590e9f9f4a83e12ffa04fba/proto/1906/raw/probe-macos-intel.txt), [ARM](https://github.com/kalonji-tools/purba/blob/a2c8fa573cedbdc39590e9f9f4a83e12ffa04fba/proto/1906/raw/probe-macos-arm.txt)).
- **On 3.14, "random only" and "by name" repeat less.** A replay there differs for `Random()` and `default_rng()` at the top of a module that imports numpy. On the 3.14 builds of uv, `import ctypes` leaves a file descriptor open, and numpy imports it. So purba loads the module again in each test's process ([the record of such a load](https://github.com/kalonji-tools/purba/blob/8126b019/docs/decisions/a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md)).
- **The feed uses a private name of numpy**, `randbits`. It works on numpy 1.26.4, 2.0.2, 2.2.6, 2.4.0 and 2.5.5.

### purba's own tests

524 of the 557 end-to-end tests pass, and the same 33 fail with "feed" and with no candidate at all ([`suite`](https://github.com/kalonji-tools/purba/blob/a2c8fa573cedbdc39590e9f9f4a83e12ffa04fba/proto/1906/raw/suite-3.12.15.txt)). I did not look for the cause of each of the 33. The branch stands on earlier prototypes that change what purba prints.

### What no probe covered

- A real test suite under a candidate.
- Code that calls `_random.Random` directly, which "feed" does not replace.
- A child process that the test starts with `subprocess`. Only a fork ran.

Assisted-by: Claude:claude-opus-5-6
