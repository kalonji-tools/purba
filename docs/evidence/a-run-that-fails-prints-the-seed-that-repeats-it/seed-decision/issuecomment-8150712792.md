## Spec

**purba seeds each generator that a test leaves unseeded, and a run that fails prints the seed that repeats it.** The person decided it on 2026-12-28, in four rounds of this grilling, after [the prototype](https://github.com/kalonji-tools/purba/issues/1906#issuecomment-8149101268) and two blind ratings: [the picks of the first](https://github.com/kalonji-tools/purba/issues/1911#issuecomment-8150086858) and [of the second](https://github.com/kalonji-tools/purba/issues/1913#issuecomment-8150554551). Each purba line below is at `8126b019`. No line of `crates/` changes, and [What shape, design and architecture does execution take, once the open questions of this map are decided?](https://github.com/kalonji-tools/purba/issues/1785) decides which part holds the seeds.

### 1. Two new records

[A new question gets a new record, L46](https://github.com/kalonji-tools/purba/blob/8126b019/docs/decisions/a-new-question-gets-a-new-record.md?plain=1#L46). [The record of the seed, L36-L48](https://github.com/kalonji-tools/purba/blob/8126b019/docs/decisions/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew.md?plain=1#L36-L48) says that purba seeds `random` in each case. No title on `main` says which other generators it seeds, or where a seed comes from (a judgement). Neither record has a command that checks it yet.

**"purba seeds each generator that a test leaves unseeded"** Area: execution.

- **purba seeds numpy's shared generator by its name, and gives a seed to each generator that code builds with none.** So `default_rng()`, `Random()`, Faker, factory_boy, model_bakery and Hypothesis draw the same again in a second run with the same seed.
- **When it seeds stays as today:** before a module loads, and before each case and each [replay](https://github.com/kalonji-tools/purba/blob/8126b019/CONTEXT.md?plain=1#L335). A [reader](https://github.com/kalonji-tools/purba/blob/8126b019/CONTEXT.md?plain=1#L307) keeps the state of its case.
- **A seed that the module gives as it loads stays, directly or via a helper that it calls.** A seed that an import gives does not stay:

  | in the module, as it loads | the test draws, under the seeds 81, 81 and 82 |
  |---|---|
  | `random.seed(42)` | 654, 654, 654 |
  | `seed_everything(42)`, a helper | 654, 654, 654 |
  | `import lib`, and `lib` calls `random.seed(0)` | 476, 476, 601 |

- **The order of a set of strings follows the seed too.** Python fixes that order as it starts. So purba starts itself again, once, with the seed of the run as `PYTHONHASHSEED`. A `PYTHONHASHSEED` that is already set stays, and purba then does not start again.
- **purba has no hook for a library that draws from a source of its own.** A fixture seeds it: `pl.set_random_seed(random.getrandbits(32))`.
- **Considered Options.** By name alone: with one seed, a `default_rng()` in a test drew 941, then 980. Each seed of a load stays: a library's `random.seed(0)` gives 864 under each seed. Only a direct call stays: the seed of `seed_everything(42)` is lost, 556 and 846. The order of a set left alone: one seed gave four names in six runs. A hook in purba: a new public name, for what a fixture does.
- **Downside.**
  - No seed reaches `uuid4()`, `secrets`, polars, duckdb or sqlite3's `random()`. [What does purba do when a replay draws other values than its case, from a source that no seed reaches, such as `uuid4`?](https://github.com/kalonji-tools/purba/issues/1836) decides the replay.
  - Two cases of a test draw the same from a `default_rng()` at the top of the module.
  - purba puts a function in the place of `random.Random.seed` and of `randbits`, a private name of numpy, which a release of numpy can remove.
  - A seed at the top of a helper's own file does not stay, because an import gives it.
  - The second start takes 8 to 18 ms for each run, and each test sees `PYTHONHASHSEED` in its environment.
  - Where `PYTHONHASHSEED` was already set, as [tox sets it](https://github.com/tox-dev/tox/blob/4.71.1/src/tox/tox_env/python/api.py#L593-L595), the printed command repeats the order of a set only with the same variable.

**"A run that fails prints the seed that repeats it"** Area: execution, configuration, reporting.

- **Each run draws a new seed, unless the tester gives one.** It is a whole number from 0 to 4294967295.
- **The name of the dial is `random-seed`. The command line and the environment may set it, and no other level:**

  | order | where | example |
  |:-:|---|---|
  | 1 | code | no: a module calls `random.seed(42)` |
  | 2 | the command line | `purba --random-seed 81` |
  | 3 | the environment | `PURBA_RANDOM_SEED=81` |
  | 4 | the project | no: a project error |
  | 5, 6 | the user, the system | no: a project error |

- **A run that fails prints the seed on its `rerun` line, and says below it what the seed repeats:**

  ```text
  1 case: 1 failed
  rerun 1 failed: purba @.purba/failed.q --random-seed 81
  --random-seed 81 repeats any random values of this run
  ```

- **A run that prints no such line, as after a Ctrl-C, prints the command that the tester typed, with the seed:**

  ```text
  3 cases: 1 failed, 1 interrupted, 1 unreached
  rerun: purba test_queue.py --random-seed 81
  --random-seed 81 repeats any random values of this run
  ```

- **A seed prints only where code of a test module ran.** A run that purba refuses, or whose modules do not parse, prints today's lines. A module that raises as it loads prints its seed. A run that passes prints none.
- **A wrong seed is an error, and its line says what to write:**

  ```text
  purba: invocation error: --random-seed must be a whole number from 0 to 4294967295, not abc: pass the seed that a run printed, or no --random-seed for a new one
  purba: invocation error: PURBA_RANDOM_SEED must be a whole number from 0 to 4294967295, not abc: set the seed that a run printed, or unset it for a new one
  pyproject.toml project error: random-seed under [tool.purba] would give each run the same random values: remove it, and pass --random-seed 81 to repeat one run
  ```

  An empty `PURBA_RANDOM_SEED` counts as unset, as an empty `PURBA_IMPLICIT_ROOT` does.
- **Considered Options.** The project sets it: a fault that another seed shows never shows in CI. A seed on each run: noise under a pass. A seed only where a failure drew: it misses a draw at the top of the module and one in a forked child. 16 bits: 65,536 different runs. 128 bits: 39 digits fill the line. The name `seed`: 3.67, beside 4.67. No words: 4.00, beside 5.00 on three files. "the random values": 3.00, beside 4.00 where nothing drew. No command after a Ctrl-C: 3.33, beside 4.33. Words that name the sources: a third rating, and a Faker user must know that Faker draws from `random`.
- **Downside.**
  - "any random values" is false for the sources that no seed reaches. Three of three raters named it.
  - The command after a Ctrl-C runs the slow test again (3 of 3).
  - The seed prints for a failure that drew nothing.
  - A later run replaces `.purba/failed.q`, so an older command runs other tests under its seed. [What does a `rerun` command do, once a later run has replaced the failures that it names?](https://github.com/kalonji-tools/purba/issues/1912) decides it.
  - RSpec, Minitest and Jest say `--seed` ([the research](https://github.com/kalonji-tools/purba/issues/1833#issuecomment-8096937005)).

### 2. Lines of other records that change

| record | today | with this decision |
|---|---|---|
| [the seed, L44-L48, L56-L57, L63](https://github.com/kalonji-tools/purba/blob/8126b019/docs/decisions/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew.md?plain=1#L44-L63) | seeds `random` in each case; Faker, and a generator that a module builds, draw other values; this issue decides the details | a seed that the module gave stays; both downsides go, but for `uuid4`; links the two new records |
| [the levels, L58](https://github.com/kalonji-tools/purba/blob/8126b019/docs/decisions/purba-reads-configuration-from-six-levels.md?plain=1#L58) | the project may set each dial | each dial but `random-seed` |
| [the levels, L86](https://github.com/kalonji-tools/purba/blob/8126b019/docs/decisions/purba-reads-configuration-from-six-levels.md?plain=1#L86) | execution declares three dials | and `random-seed` |
| [the rerun, L150](https://github.com/kalonji-tools/purba/blob/8126b019/docs/decisions/purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md?plain=1#L150) | the line names `.purba/failed.q` | links the record that adds the seed |
| [an interrupted run, L63-L66](https://github.com/kalonji-tools/purba/blob/8126b019/docs/decisions/an-interrupted-run-prints-its-count-and-dies-by-the-signal.md?plain=1#L63-L66) | dies after the count | prints the two lines of the seed after the count |
| [a process of its own, L57](https://github.com/kalonji-tools/purba/blob/8126b019/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L57) | adds a seed of `random` to a test | a seed of each generator, and `PYTHONHASHSEED` |
| [the modules of a run, L51](https://github.com/kalonji-tools/purba/blob/8126b019/docs/decisions/execution-runs-the-modules-of-a-run.md?plain=1#L51) | links the record of the seed | links the new record too |

The example screens of other records stay until the build, because `main` prints no seed.

[Pull request 1908](https://github.com/kalonji-tools/purba/pull/1908) is open. It changes the record of the seed too, and says that purba seeds `random` in a holder. Whichever merges second takes the lines of the other.

### 3. `CONTEXT.md`

- **A new term, Random seed:** the number from which purba derives the seed of each generator in a run. The dial `random-seed` sets it, and else purba draws it.

### 4. The facts that the person weighed

| fact | source |
|---|---|
| with one seed, a second run and a replay draw the same from each generator that Python or numpy seeds, on Linux and macOS | [the findings of the prototype](https://github.com/kalonji-tools/purba/issues/1906#issuecomment-8149101268) |
| the seeds that a load gives, polars with a fixture (34, 34, 867) and without (811, 878, 138), and two cases at the top of a module (712, 712), and each rule weighed | [`given.out`](https://github.com/kalonji-tools/purba/blob/71cb67ff6c4c2137f138c38bfc4a8707966aa7a6/proto/1913/probes/given.out), [`given-own.out`](https://github.com/kalonji-tools/purba/blob/71cb67ff6c4c2137f138c38bfc4a8707966aa7a6/proto/1913/probes/given-own.out), [`given-any.out`](https://github.com/kalonji-tools/purba/blob/71cb67ff6c4c2137f138c38bfc4a8707966aa7a6/proto/1913/probes/given-any.out), [`given-name.out`](https://github.com/kalonji-tools/purba/blob/71cb67ff6c4c2137f138c38bfc4a8707966aa7a6/proto/1913/probes/given-name.out) |
| the order of a set: four names in six runs with one seed, and one name in six runs after a second start | [`again.out`](https://github.com/kalonji-tools/purba/blob/71cb67ff6c4c2137f138c38bfc4a8707966aa7a6/proto/1913/probes/again.out) |
| a price drawn before a load raised came back as 318 twice | [`unrun.out`](https://github.com/kalonji-tools/purba/blob/71cb67ff6c4c2137f138c38bfc4a8707966aa7a6/proto/1913/probes/unrun.out) |
| the scores of the names, and of the words | [`means.txt` of the first rating](https://github.com/kalonji-tools/purba/blob/a9e65e010a7f802809d97925ca65e3771e861460/proto/1911/means.txt), [of the second](https://github.com/kalonji-tools/purba/blob/71cb67ff6c4c2137f138c38bfc4a8707966aa7a6/proto/1913/means.txt) |

### Disclosed

- **The second start ran as a script around purba, on Linux only.** No run tried it on macOS or under a debugger.
- **No real suite ran** with any of this.
- **Four choices came from the agent, and the person agreed to them with this spec:** a `PYTHONHASHSEED` that is already set stays; the command after a Ctrl-C repeats each flag that the tester typed; a second interrupt prints the two lines too; and a wrong `PURBA_RANDOM_SEED` is refused also when the flag gives a seed. The prototype does the third, and not the last.
- **The build writes two lines that no rating scored:** the refusal in the user's file, in the form of [the line of `cases-at-once`](https://github.com/kalonji-tools/purba/blob/8126b019/docs/decisions/purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once.md?plain=1#L65), and a `--random-seed` with no number, which is the line above without ", not abc".
- **Both ratings used three raters of one model.** Two of the six said that they had notes on purba in their context.

Assisted-by: Claude:claude-opus-5-6
