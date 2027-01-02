# A run that fails prints the seed that repeats it

## Context and Problem Statement

[purba seeds each generator that a test leaves unseeded](purba-seeds-each-generator-that-a-test-leaves-unseeded.md#decision-outcome) holds what the [random seed](../../CONTEXT.md#random-seed) of a run reaches.
No title on `main` says where that seed comes from, or where a tester reads it.
That is a judgement.

Each score is a mean of three raters, and 5 is best.
The screens of the first rating spell the flag `--seed`.
The screens of the second rating spell it `--random-seed`.
A score compares only with the scores of its own rating.

| fact | source |
|---|---|
| on what the key tells, `random-seed` scored 4.67, `seed` 3.67, `randomly-seed` 2.67 and `hypothesis-seed` 1.67 | [`means.txt` L14-L17 at `a9e65e01`](../evidence/a-run-that-fails-prints-the-seed-that-repeats-it/first-seed-rating/means.txt#L14-L17) |
| words that say what the seed repeats scored 5.00 on three files whose failure drew a value, and the flag alone 4.00; after a Ctrl-C they scored 4.00 and 2.00, and on a failure that drew nothing 3.00 and 4.00 | [`means.txt` L2-L3, L6-L7, L10-L11, L18-L19, L25-L26 at `a9e65e01`](../evidence/a-run-that-fails-prints-the-seed-that-repeats-it/first-seed-rating/means.txt) |
| on a failure that drew nothing, "any random values" scored 4.00, and "the random values" 3.00 | [`means.txt` L6, L9 at `71cb67ff`](../evidence/a-run-that-fails-prints-the-seed-that-repeats-it/second-seed-rating/means.txt#L6-L9) |
| after a Ctrl-C, the command that the tester typed, above "any random values", scored 4.33, and "the random values" alone 3.33 | [`means.txt` L14, L17 at `71cb67ff`](../evidence/a-run-that-fails-prints-the-seed-that-repeats-it/second-seed-rating/means.txt#L14-L17) |
| the lines of a wrong flag, of a wrong variable and of the key in the project's file scored 4.67, 4.33 and 4.67 | [`means.txt` L18-L20 at `71cb67ff`](../evidence/a-run-that-fails-prints-the-seed-that-repeats-it/second-seed-rating/means.txt#L18-L20) |
| each rater read "any random values" also as "every kind of random value", which is false for `secrets` | [`issuecomment-8150295123.md` L30](../evidence/a-run-that-fails-prints-the-seed-that-repeats-it/second-seed-rating/issuecomment-8150295123.md) |
| each rater said that the command after a Ctrl-C waits in the slow test again | [`issuecomment-8150295123.md` L29](../evidence/a-run-that-fails-prints-the-seed-that-repeats-it/second-seed-rating/issuecomment-8150295123.md) |
| under one seed, a price that a module drew before its load raised came back as 318 | [`unrun.out` L13-L26 at `71cb67ff`](../evidence/a-run-that-fails-prints-the-seed-that-repeats-it/unrun-module-probe/unrun.out#L13-L26) |
| the prototype also printed a seed for a module that purba refused, and for one that did not parse | [`unrun.out` L1-L12 at `71cb67ff`](../evidence/a-run-that-fails-prints-the-seed-that-repeats-it/unrun-module-probe/unrun.out#L1-L12) |
| the prototype sees no draw of a case that draws only in a forked child, and it counts only what a case draws after the load | [`drew-3.12.15.txt` L27](../evidence/a-run-that-fails-prints-the-seed-that-repeats-it/drawing-cases-probe/drew-3.12.15.txt#L27), [`test_children.py` L13-L29](../evidence/a-run-that-fails-prints-the-seed-that-repeats-it/drawing-cases-probe/test_children.py#L13-L29) and [`proto_seeds.py` L189-L206](../evidence/a-run-that-fails-prints-the-seed-that-repeats-it/drawing-cases-probe/proto_seeds.py#L189-L206) at `a2c8fa57` |
| RSpec, Minitest and Jest take `--seed` | [`issuecomment-8096937005.md` L64-L65, L67](../evidence/a-run-that-fails-prints-the-seed-that-repeats-it/seed-research/issuecomment-8096937005.md) |

## Considered Options

- **The project sets the seed.** A fault that another seed shows then never shows in CI.
- **Each run prints its seed.** The line is noise under a pass.
- **A seed prints only where a failure drew.** purba misses a draw at the top of the module, and one in a forked child.
- **The name `seed`.** It scored lower than `random-seed`.
- **No words say what the seed repeats.** The flag alone scored lower on each file whose failure drew a value.
- **The words say "the random values".** They scored lower where nothing drew.
- **No command prints after a Ctrl-C.** The words alone scored lower.

## Decision Outcome

**Reach:** `crates/**` `tests/**`

**Area:** execution, configuration, reporting

**A run that fails prints the seed that repeats it.**
A tester then gets the same values again from the command on the screen.

- **Each run draws a new seed, unless the tester gives one.** It is a whole number from 0 to 4294967295.
- **The name of the [dial](../../CONTEXT.md#dial) is `random-seed`. The command line and the environment may set it, and no other level:**

  | order | where | example |
  |:-:|---|---|
  | 1 | code | no: a module calls `random.seed(42)` |
  | 2 | the command line | `purba --random-seed 81` |
  | 3 | the environment | `PURBA_RANDOM_SEED=81` |
  | 4 | the project | no: a [project error](../../CONTEXT.md#project-error) |
  | 5, 6 | the user, the system | no: a project error |

  The flag may stand before or after the query. The tester writes it as `--random-seed 81` or as `--random-seed=81`. A second `--random-seed` is an invocation error.

  This is an exception to [purba reads configuration from six levels, and the higher level overwrites the lower](purba-reads-configuration-from-six-levels.md#decision-outcome), where the project may set each other dial.
- **A run that fails prints the seed on its `rerun` line, and says below it what the seed repeats:**

  ```text
  1 case: 1 failed
  rerun 1 failed: purba @.purba/failed.q --random-seed 81
  --random-seed 81 repeats any random values of this run
  ```

- **A run that fails with no such `rerun` line, as after a Ctrl-C, prints the command that the tester typed, with the seed:**

  ```text
  3 cases: 1 failed, 1 interrupted, 1 unreached
  rerun: purba test_queue.py --random-seed 81
  --random-seed 81 repeats any random values of this run
  ```

  The command repeats each flag that the tester typed. A second interrupt prints the two lines too.
- **A seed prints only where code of a test module ran.** The `__init__.py` of a package around the module counts as its code, from the start of the import. A run that purba refuses, or in which no module parses and compiles, prints no seed and no typed command. The same holds for a run that an interrupt stops before the code of a module starts. A run whose module raises as it loads prints the seed. A run that passes prints none, and so does a run that skipped each case.
- **When an interrupt stops the run before a module loads, a library that [a holder loaded](a-holder-loads-the-libraries-at-the-top-of-a-module.md#decision-outcome) for that module counts as its code.** Without an interrupt, that library does not count.
- **A wrong seed is an error, and its line says what to write:**

  ```text
  purba: invocation error: --random-seed must be a whole number from 0 to 4294967295, not abc: pass the seed that a run printed, or no --random-seed for a new one
  purba: invocation error: PURBA_RANDOM_SEED must be a whole number from 0 to 4294967295, not abc: set the seed that a run printed, or unset it for a new one
  pyproject.toml project error: random-seed under [tool.purba] would give each run the same random values: remove it, and pass --random-seed 81 to repeat one run
  ```

  An empty `PURBA_RANDOM_SEED` counts as unset, as an empty `PURBA_IMPLICIT_ROOT` does. purba refuses a wrong `PURBA_RANDOM_SEED` also when the flag gives a seed. In the error of `pyproject.toml`, the number after `--random-seed` is the value in that file. Where that value is no seed, the number is 81.

**Downside:**

- **"any random values" is false for the sources that no seed reaches.** [purba seeds each generator that a test leaves unseeded](purba-seeds-each-generator-that-a-test-leaves-unseeded.md#decision-outcome) names them.
- **The command after a Ctrl-C runs the slow test again.**
- **The seed prints for a failure that drew nothing.**
- **A later run replaces `.purba/failed.q`, so an older command no longer repeats its run.** purba refuses that command, as [purba picks a test by its name, and the tests of a run by one query](purba-picks-a-test-by-its-name-and-the-tests-of-a-run-by-one-query.md#decision-outcome) says.
- **A tester who knows `--seed` from another runner meets another name.**
- **Three lines have no score from a rating.** One refuses a `random-seed` in the user's file, in the form of the line of [`cases-at-once`](purba-runs-one-case-of-a-module-at-a-time-unless-a-flag-a-variable-or-the-project-raises-cases-at-once.md#decision-outcome). Another refuses a `--random-seed` with no number, and is the first error line above, without ", not abc". The third is `usage: purba [--random-seed <number>] [--timeout <number>s] [--cases-at-once <number>] [--passed-output] [<query>]`.

## Confirmation

In `tests/seed.bats`, `mise run test:wheel` checks the seed, its two lines and each error. In `tests/interrupt.bats`, it checks the two lines after a first interrupt, and after a second one.
In `tests/imports.bats`, it checks the seed of a run whose `__init__.py` raises.
In `tests/passed_output.bats`, it checks that purba refuses a `random-seed` in the user's file.
`mise run test:rust` checks the flag, and that it beats the variable, in `crates/config/tests/command_line.rs`.

No command checks a run with a `random-seed` in the system's file, because that file belongs to the machine.

[Which generators does purba seed, where does the seed of a run come from, and what line prints it?](https://github.com/kalonji-tools/purba/issues/1835) decided this record.

## Evidence

- **[first-seed-rating](../evidence/a-run-that-fails-prints-the-seed-that-repeats-it/first-seed-rating/).** The agent's findings on [How do raters who know nothing of the design score the line that names the seed of a run, with and without words that say what the seed repeats, and the name of the setting that gives it?](https://github.com/kalonji-tools/purba/issues/1911), as they read on 2026-12-28. `README.md` and `means.txt` of that blind rating come from the branch `proto/1911-seed-rating` at `a9e65e01`. Three raters of one model scored it, and one of them had notes on purba in its context.
- **[second-seed-rating](../evidence/a-run-that-fails-prints-the-seed-that-repeats-it/second-seed-rating/).** The agent's findings on [How do raters who know nothing of the design score a fix for each gap in the lines of the seed of a run, spelled `--random-seed`?](https://github.com/kalonji-tools/purba/issues/1913), as they read on 2026-12-28. `README.md` and `means.txt` of that blind rating come from the branch `proto/1913-seed-fixes` at `71cb67ff`. Three raters of one model scored it, and one of them had notes that name purba in its context.
- **[unrun-module-probe](../evidence/a-run-that-fails-prints-the-seed-that-repeats-it/unrun-module-probe/).** A probe of the same branch at `71cb67ff`, on a wheel of `357d2b6a`. `unrun.sh` runs a module that purba refuses, one that does not parse, and one that draws and raises as it loads.
- **[drawing-cases-probe](../evidence/a-run-that-fails-prints-the-seed-that-repeats-it/drawing-cases-probe/).** Files of the branch `proto/1906-seeded-generators` at `a2c8fa57`. `drew-3.12.15.txt` says what purba saw each case draw from, on a wheel of `ba28681236e71896ed2b03ca13d7cd93ca481cc4`. `test_children.py` holds the case that draws in a forked child, and `proto_seeds.py` finds what a case drew from.
- **[seed-research](../evidence/a-run-that-fails-prints-the-seed-that-repeats-it/seed-research/).** The findings of the agent's research on [How do test runners seed the random generators of a test, and what does a run of the same test again draw?](https://github.com/kalonji-tools/purba/issues/1833), as they read on 2026-12-26. They name the source of each runner at a pinned tag.
- **[seed-decision](../evidence/a-run-that-fails-prints-the-seed-that-repeats-it/seed-decision/).** The agent's spec on [Which generators does purba seed, where does the seed of a run come from, and what line prints it?](https://github.com/kalonji-tools/purba/issues/1835), as it read on 2026-12-28. It reads `main` at `8126b019`. The person agreed to it.
