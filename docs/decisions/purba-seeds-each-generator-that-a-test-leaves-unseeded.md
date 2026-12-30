# purba seeds each generator that a test leaves unseeded

## Context and Problem Statement

[purba seeds `random` in each case, and a replay and a reader draw what their case drew](purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew.md#decision-outcome) names one generator.
No title on `main` says which other generators the [random seed](../../CONTEXT.md#random-seed) of a run reaches.
That is a judgement.

Each fact but the last three comes from a prototype, on Linux with CPython 3.12.15 unless the row names another system.
Three values in a row are the draws of three runs, under the seeds 81, 81 and 82.

| fact | source |
|---|---|
| where purba gives a seed to each generator that code builds with none, a second run with the same seed draws the same from `random`, numpy, Faker, factory_boy, model_bakery, Hypothesis, and each `Random()` and `default_rng()` of the module and of the test | [`probe-3.12.15.txt` L198-L262 at `a2c8fa57`](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seeded-generators-prototype/probe-3.12.15.txt#L198-L262) |
| each of those generators draws the same again on a macOS runner with Intel and on one with ARM, with CPython 3.13.17 | [`README.md` L35](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seeded-generators-prototype/README.md), [`probe-macos-intel.txt` L197-L261](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seeded-generators-prototype/probe-macos-intel.txt#L197-L261) and [`probe-macos-arm.txt` L197-L261](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seeded-generators-prototype/probe-macos-arm.txt#L197-L261) at `a2c8fa57` |
| where purba seeds each library by its name alone, a `default_rng()` in a test draws 941, 980 and 327 | [`given-name.out` L4](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seed-rule-probes/given-name.out#L4) and [`test_inside.py`](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seed-rule-probes/test_inside.py) at `71cb67ff` |
| where each seed that a load gives stays, a module draws 864, 864 and 864 after it imports a library that calls `random.seed(0)` | [`given-any.out` L5](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seed-rule-probes/given-any.out#L5), [`test_library.py`](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seed-rule-probes/test_library.py) and [`lib_seeds.py`](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seed-rule-probes/lib_seeds.py) at `71cb67ff` |
| where only a seed that the module gives with no helper stays, a module that calls `seed_everything(42)` draws 556, 556 and 846 | [`given-own.out` L3](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seed-rule-probes/given-own.out#L3) and [`test_helper.py`](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seed-rule-probes/test_helper.py) at `71cb67ff` |
| under one seed, the first name of a set of strings was one of four in six runs; once a script started purba again with the seed as `PYTHONHASHSEED`, it was one name in six runs | [`again.out` L1-L14](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seed-rule-probes/again.out#L1-L14) and [`again.py`](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seed-rule-probes/again.py) at `71cb67ff` |
| that second start took 8 to 18 ms for each run | [`again.out` L20-L25 at `71cb67ff`](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seed-rule-probes/again.out#L20-L25) |
| polars draws 34, 34 and 867 where a fixture seeds it from `random`, and 811, 878 and 138 where none does | [`given.out` L7-L8](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seed-rule-probes/given.out#L7-L8) and [`test_polars.py`](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seed-rule-probes/test_polars.py) at `71cb67ff` |
| a second run draws other values from polars, duckdb, sqlite3's `random()`, `secrets` and `uuid4()` | [`reach-3.12.15.txt` L31-L36 at `a2c8fa57`](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seeded-generators-prototype/reach-3.12.15.txt#L31-L36) |
| two cases of one test each draw 712, 712 and 637 from a `default_rng()` at the top of their module | [`given.out` L9-L10](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seed-rule-probes/given.out#L9-L10) and [`test_top.py`](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seed-rule-probes/test_top.py) at `71cb67ff` |
| when two expectations of a test draw from the same generator, the fork that reads the second one alone draws what the first one drew | [`issuecomment-8152260593.md` L15-L18](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/second-draw-and-start-probe/issuecomment-8152260593.md) |
| after an expectation that draws from a new `Random()`, the fork that reads a new `default_rng()` alone draws another value than its case | [`probe-3.12.15.txt` L262](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seeded-generators-prototype/probe-3.12.15.txt#L262) and [`test_reader.py` L19-L20](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seeded-generators-prototype/test_reader.py#L19-L20) at `a2c8fa57` |
| the prototype puts a function of its own in the place of `random.Random.seed` and of `randbits`, a private name of numpy | [`proto_seeds.py` L102, L137](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seeded-generators-prototype/proto_seeds.py#L102) and [`issuecomment-8149101268.md` L70](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seeded-generators-prototype/issuecomment-8149101268.md) at `a2c8fa57` |
| tox sets `PYTHONHASHSEED` before it runs commands, unless `--hashseed notset` | tox [`api.py` L593-L595](https://github.com/tox-dev/tox/blob/4.71.1/src/tox/tox_env/python/api.py#L593-L595) and [`parser.py` L439-L448](https://github.com/tox-dev/tox/blob/4.71.1/src/tox/config/cli/parser.py#L439-L448) at `4.71.1` |
| CPython picks the seed of its hashes as it starts, and picks a random one where `PYTHONHASHSEED` is not set, is empty or is `random` | CPython [`init_config.rst` L782-L793](https://github.com/python/cpython/blob/v3.12.15/Doc/c-api/init_config.rst?plain=1#L782-L793), [`preconfig.c` L534-L540](https://github.com/python/cpython/blob/v3.12.15/Python/preconfig.c#L534-L540) and [`initconfig.c` L1575-L1598](https://github.com/python/cpython/blob/v3.12.15/Python/initconfig.c#L1575-L1598) at `v3.12.15` |
| Python ignores `PYTHONHASHSEED` under `-E` and `-I` | [CPython `cmdline.rst` L282-L315 at `v3.12.15`](https://github.com/python/cpython/blob/v3.12.15/Doc/using/cmdline.rst?plain=1#L282-L315) |

## Considered Options

- **purba seeds each library by its name alone.** A `default_rng()` in a test then draws other values under one seed.
- **Each seed that a load gives stays.** A library's `random.seed(0)` then gives the same values under each seed of the run.
- **Only a seed that the module gives with no helper stays.** The seed of `seed_everything(42)` is lost.
- **purba leaves the order of a set of strings alone, as `main` does.** One seed then gives a set more than one order.
- **purba has a hook for a library that draws from a source of its own.** It is a new public name, for what a fixture does.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution

**purba seeds each generator that a test leaves unseeded.**
The seed of a run then repeats what the test drew.

- **purba seeds numpy's shared generator by its name, and gives a seed to each generator that code builds with none.** So `default_rng()`, `Random()`, Faker, factory_boy, model_bakery and Hypothesis draw the same again in a second run with the same seed.
- **purba seeds them when it seeds `random`:** before a [holder](../../CONTEXT.md#holder) loads a library, before a module loads, and before each case and each [replay](../../CONTEXT.md#replay). A fork of the case's process that reads an expectation alone keeps the state of the case. [The record of `random`](purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew.md#decision-outcome) holds why.
- **A seed that the module gives as it loads stays, directly or via a helper that it calls.** A seed that an import gives does not stay. The prototype drew these values:

  | in the module, as it loads | the test draws, under the seeds 81, 81 and 82 |
  |---|---|
  | `random.seed(42)` | 654, 654, 654 |
  | `seed_everything(42)`, a helper | 654, 654, 654 |
  | `import lib`, and `lib` calls `random.seed(0)` | 476, 476, 601 |

  [`given.out` L3, L5-L6 at `71cb67ff`](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seed-rule-probes/given.out#L3-L6) holds them.
- **The order of a set of strings follows the seed too.** Python fixes that order as it starts. So purba starts itself again, once, before it prints anything, with the seed of the run as `PYTHONHASHSEED`. A `PYTHONHASHSEED` that is already set stays, and purba then does not start again. An empty one and `random` count as not set, as Python reads them.
- **purba has no hook for a library that draws from a source of its own.** A fixture seeds it, as `pl.set_random_seed(random.getrandbits(32))` seeds polars.

[A run that fails prints the seed that repeats it](a-run-that-fails-prints-the-seed-that-repeats-it.md#decision-outcome) says where the seed of a run comes from, and where the tester reads it.
[Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) holds what else purba adds to a test.

**Downside:**

- **No seed reaches `uuid4()`, `secrets`, polars, duckdb or sqlite3's `random()`.** [A test that does not repeat is a breach of its case](a-test-that-does-not-repeat-is-a-breach-of-its-case.md#decision-outcome) says what purba does there.
- **Two cases of a test draw the same from a `default_rng()` at the top of the module.**
- **When two expectations of a test each draw, the fork that reads the second one alone can draw another value than the case.** From the same generator, it draws what the first one drew.
- **A test can see that purba put functions in the place of Python's and numpy's.** They are `seed` and `setstate` of `random` and of `random.Random`, and `seed`, `set_state` and `randbits` of numpy. purba also puts a finder first in `sys.meta_path`.
- **A release of numpy can remove `randbits`.** It is a private name of numpy.
- **A seed at the top of a helper's own file does not stay, because an import gives it.**
- **The second start adds time.**
- **A Ctrl-C can land while Python starts, and purba starts it twice.** Python then prints lines of its own on stderr. It exits 1, or it drops the Ctrl-C and the run goes on.
- **A file `random.py` on `PYTHONPATH` blocks each test module.** It hides the `random` of Python, where purba puts its functions.
- **Each test sees `PYTHONHASHSEED` in its environment.**
- **A program that calls purba's `_main` starts again from its top.** The script of a probe did so ([`issuecomment-8152260593.md` L33](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/second-draw-and-start-probe/issuecomment-8152260593.md)), because it started the whole command line again ([`again.py` L6 at `71cb67ff`](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seed-rule-probes/again.py#L6)). purba does the same. So when pdb runs purba, the prompt of pdb appears twice before the run starts.
- **Where `PYTHONHASHSEED` was already set, as tox sets it, the printed command repeats the order of a set only with the same variable.**
- **Under `python -E` or `python -I`, the order of a set does not follow the seed.** The second start does not help there, because Python ignores the variable.
- **Under some programs that call purba, the order of a set does not follow the seed.** Python reads them from stdin, from `-c`, by `-m`, from a folder or from a zip file. purba starts a program again only when the command line names the file of that program.
- **Where the system refuses the second start, the run goes on, and the order of a set does not follow the seed.**
- **A process that `multiprocessing` starts with `spawn` or `forkserver` draws from no seed.** It is a new Python, which purba does not reach. A process that a test forks draws the same values again in a second run with the same seed.
- **No real suite ran with any of this.**

## Confirmation

`mise run test:wheel` checks these rules in `tests/seed.bats`:

- Each generator of `random` that a test leaves unseeded draws the same values in two runs with the same seed. Under another seed, it draws other values. The same holds for each generator of numpy, on a stand-in that has each name of numpy that purba reaches.
- A seed that the module gives as it loads stays, and a seed that an import gives does not stay.
- No seed reaches `secrets`, `uuid4()` or `SystemRandom`.
- The order of a set of strings follows the seed. purba starts itself again once. It does not start again where `PYTHONHASHSEED` is set, or where Python runs with `-E` or `-I`. It does not start again a program that Python reads from stdin or from `-c`.

It checks in `tests/interrupt.bats` that a Ctrl-C that lands as purba starts again ends purba.
It checks in `tests/debugger.bats` that a debugger of a test sees no function of purba at a draw.

No command runs purba with numpy, Faker, factory_boy, model_bakery or Hypothesis.
No command checks yet that purba seeds each generator before a holder loads a library.
[Wayfinder: the builds of execution, its reshape first and then each job that a record decided](https://github.com/kalonji-tools/purba/issues/1950) builds the holder.

[Which generators does purba seed, where does the seed of a run come from, and what line prints it?](https://github.com/kalonji-tools/purba/issues/1835) decided this record.

## Evidence

- **[seeded-generators-prototype](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seeded-generators-prototype/).** The agent's findings on [Do the candidates for the generators that purba seeds hold?](https://github.com/kalonji-tools/purba/issues/1906), as they read on 2026-12-28, and files of the branch `proto/1906-seeded-generators` at `a2c8fa57`. `README.md` says how the prototype works, and names `raw/`, `project/` and `crates/execution/src/` for files that sit beside it here. Each `.txt` holds the output of the wheel that `README.md` names. In a probe, `feed` is the candidate that gives a seed to each generator that code builds with none.
- **[seed-rule-probes](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seed-rule-probes/).** Probes of the branch `proto/1913-seed-fixes` at `71cb67ff`, on a wheel of `357d2b6a`. `given.sh` ran each `test_*.py` three times, under the seeds 81, 81 and 82, and each `given*.out` holds one rule for the seeds. `again.sh` ran a test that reads a set of strings, and `again.py` starts purba again. `README.md` names `probes/` and `probes/given/` for files that sit beside it here, and `given.sh` reads `lib_helper.py` and `lib_seeds.py` from `libs/`. The other parts of `README.md` describe a blind rating, which [A run that fails prints the seed that repeats it](a-run-that-fails-prints-the-seed-that-repeats-it.md#evidence) cites.
- **[second-draw-and-start-probe](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/second-draw-and-start-probe/).** The agent's probe on the pull request [docs(decisions): seed each generator, and print the seed](https://github.com/kalonji-tools/purba/pull/1914), as it read on 2026-12-28. Its script runs the wheel of `357d2b6a`, and `again.py` of the seed-rule-probes. It shows that L28 of `issuecomment-8149101268.md` says too much.
- **[seed-decision](../evidence/purba-seeds-each-generator-that-a-test-leaves-unseeded/seed-decision/).** The agent's spec on [Which generators does purba seed, where does the seed of a run come from, and what line prints it?](https://github.com/kalonji-tools/purba/issues/1835), as it read on 2026-12-28. It reads `main` at `8126b019`. The person agreed to it.
