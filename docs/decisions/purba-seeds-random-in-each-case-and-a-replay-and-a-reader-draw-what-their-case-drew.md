# purba seeds `random` in each case, and a replay and a reader draw what their case drew

## Context and Problem Statement

The prototype of the form seeded `random` in each case.
No title on `main` answers whether purba seeds `random`.

| fact | source |
|---|---|
| no file name and no title of a record on `main` names a seed or `random`, and `CONTEXT.md` holds neither word | [`titles.txt` L1-L3](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-titles/titles.txt) |
| the prototype of the form seeded `random` in each case, from the seed of the run and the name of the case, and took `--seed N` | [`FORM.md` L169 at `107b09a6`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/form-prototype/FORM.md) |
| purba's fork runs Python's hooks, as `os.fork` does | [`fork.rs` L1-L3 at `f6947c74`](https://github.com/kalonji-tools/purba/blob/f6947c74/crates/execution/src/fork.rs?plain=1#L1-L3) |
| Python seeds `random` again in each forked child | [`Lib/random.py` L995-L996 at `v3.13.13`](https://github.com/python/cpython/blob/v3.13.13/Lib/random.py#L995-L996) |
| a replay runs the test again in a new fork of the zygote; a reader forks from the case's process, before any reading | [`zygote.rs` L526-L531 at `f6947c74`](https://github.com/kalonji-tools/purba/blob/f6947c74/crates/execution/src/zygote.rs?plain=1#L526-L531), [`forked.rs` L431-L435 at `f6947c74`](https://github.com/kalonji-tools/purba/blob/f6947c74/crates/execution/src/forked.rs?plain=1#L431-L435) |
| `exp.sh` runs purba on CPython 3.12.15, which has `os.getrandom`, and on 3.13.13, which has none | [`getrandom.txt` L1-L4](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-reruns/getrandom.txt), [`exp.sh` L7-L8 at `cd4bb6d2`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/exp.sh) |
| runs of 20 with `[readings-differ]` where a replay reads the second expectation, on CPython 3.12.15: `main` 13, keep 0, seed 0 | [`exp.out` L2, L11, L20 at `cd4bb6d2`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/exp.out), [`test_replay.py` at `cd4bb6d2`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/test_replay.py) |
| runs of 20 with `[readings-differ]` where a reader reads an expectation that draws, on CPython 3.12.15: `main` 10, keep 0, seed 0 | [`exp.out` L3, L12, L21 at `cd4bb6d2`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/exp.out), [`test_reader.py` at `cd4bb6d2`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/test_reader.py) |
| runs of 20 with `[readings-differ]` where the test starts no thread, on CPython 3.13.13 with no `os.getrandom`: `main` 10, keep 13, seed 0 | [`exp.out` L4, L13, L22 at `cd4bb6d2`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/exp.out), [`test_plain.py` at `cd4bb6d2`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/test_plain.py) |
| on CPython 3.13.13, a module of two tests that imports `random` loads 3 times under `main` and keep, and once under seed; on 3.12.15 it loads once under each mode | [`s8.out` L1, L4-L21](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-reruns/s8.out), [`test_loads.py` at `cd4bb6d2`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/test_loads.py) |
| on CPython 3.12.15, under seed, two runs with one given seed draw the same values, a run with the seed that purba printed draws the first run's values, and two cases of one test draw other values; under keep, two cases of one test draw the same values; under `main` and keep, two runs with one given seed draw other values | [`exp.out` L6, L15-L16, L24-L25, L28-L30 at `cd4bb6d2`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/exp.out), [`test_fails.py` at `cd4bb6d2`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/test_fails.py), [`test_cases.py` at `cd4bb6d2`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/test_cases.py), [`exp.sh` L7, L35-L36, L42-L45 at `cd4bb6d2`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/exp.sh) |
| on CPython 3.12.15, under each mode, a `random.Random()` that the module builds as it loads draws other values in each run | [`exp.out` L8, L17, L26 at `cd4bb6d2`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/exp.out), [`test_load.py` at `cd4bb6d2`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/test_load.py), [`exp.sh` L7, L37 at `cd4bb6d2`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/exp.sh) |
| runs of 20 with `[readings-differ]` under seed, where a replay reads an expectation that draws from Faker's shared generator: 9; from `uuid4`: 9 | [`extra.out` L3-L4 at `cd4bb6d2`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/extra.out), [`test_faker_replay.py` at `cd4bb6d2`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/test_faker_replay.py), [`test_uuid.py` at `cd4bb6d2`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/test_uuid.py) |
| runs of 20 with `[readings-differ]` under seed, where a reader reads an expectation that draws from Faker's shared generator: 10; from `uuid4`: 9; from `random`: 0 | [`reader.out` L1, L4-L5, L11, L13-L14](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-reruns/reader.out), [`test_faker_reader.py`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-reruns/test_faker_reader.py), [`test_uuid_reader.py`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-reruns/test_uuid_reader.py), [`test_reader.py` at `cd4bb6d2`](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/test_reader.py) |
| `mise run test:wheel` passes 557 of 557 tests in mode `main`, and 557 of 557 in mode seed | [`test-wheel-main.log` L1-L2, L13, L570-L571](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-reruns/test-wheel-main.log), [`test-wheel-seed.log` L1-L2, L13, L570-L571](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-reruns/test-wheel-seed.log) |
| pytest-randomly and Hypothesis seed the generators that a test draws from; unittest, nose2, pytest-xdist, Django and Twisted trial do not | [`issuecomment-8096937005.md` L3](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-research/issuecomment-8096937005.md) |

## Considered Options

- **Seed nothing, as `main` does.** A replay or a reader draws other values than its case, and purba names a fault that the test does not have.
- **Keep the state of `random` in each fork of purba, with no seed.** On CPython 3.13.13 with no `os.getrandom`, each case loads its module again, and the fault stays.
  On CPython 3.12.15, two cases of one test draw the same values.
  No run repeats another's values.

## Decision Outcome

**Reach:** `crates/**`

**Area:** execution

**purba seeds `random` in each case, and a replay and a reader draw what their case drew.**
Of the three modes, only seed gave no `[readings-differ]` from `random` on both Pythons.
Only seed repeats a run from a given seed.

purba seeds `random` in each case, from the seed of the run, the module, the test and the case, before the case builds its inputs.
Before the zygote loads a module, purba seeds `random` from the seed of the run and the module.
It does so before the zygote takes its first list of descriptors.
purba also seeds `random` in the second [zygote](../../CONTEXT.md#zygote), which loads nothing.

A replay gets its case's seed.
A reader keeps the state of its case's `random`.
So each draws from `random` what its case drew.

A seed that the module gives as it loads stays, in place of the seed of the case.

[purba seeds each generator that a test leaves unseeded](purba-seeds-each-generator-that-a-test-leaves-unseeded.md#decision-outcome) says which seed stays, and which other generators purba seeds.
[A run that fails prints the seed that repeats it](a-run-that-fails-prints-the-seed-that-repeats-it.md#decision-outcome) says where the seed of the run comes from.
[Execution runs the modules of a run](execution-runs-the-modules-of-a-run.md#decision-outcome) holds the jobs of execution.
[Each test runs in a process of its own](each-test-runs-in-a-process-of-its-own.md#decision-outcome) holds what else purba adds to a test.
[A holder loads the libraries at the top of a module](a-holder-loads-the-libraries-at-the-top-of-a-module.md#decision-outcome) holds the seed of a library that a holder loads.
[A load that leaves a file descriptor or a shared mapping makes each test load its module](a-load-that-leaves-a-file-descriptor-or-a-shared-mapping-makes-each-test-load-its-module.md#decision-outcome) says why the seed comes before the first list.

**Downside:**

- **A replay and a reader still draw other values than their case from `uuid4`.** [A test that does not repeat is a breach of its case](a-test-that-does-not-repeat-is-a-breach-of-its-case.md#decision-outcome) says what purba does then.
- **When two expectations of a test draw from `random`, the reader of the second one draws what the first one drew.** [purba seeds each generator that a test leaves unseeded](purba-seeds-each-generator-that-a-test-leaves-unseeded.md#context-and-problem-statement) holds the probe.
- **purba imports `random` in each zygote, even for a module that does not import it.**

## Confirmation

`mise run test:wheel` checks in `tests/seed.bats` that a run draws the same from `random` as an earlier run with the same seed.
It checks that a replay and a reader draw what their case drew.
It checks that a seed that the module gives as it loads stays.
It checks that a module that imports `random` runs its body once where the system refuses the syscall `getrandom`. That shows that purba seeds `random` before the first list of descriptors.

Two tests hold a number that comes from the seed 81: one in `tests/seed.bats`, and one that `mise run test:rust` runs. So both fail when a release of purba changes the key that it makes from a seed.

[Does purba seed `random` in each case?](https://github.com/kalonji-tools/purba/issues/1783) decided this record.

## Evidence

- **[seed-prototype](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-prototype/).** A copy of `proto/1783/` at `cd4bb6d2`, with the README, `exp.sh`, `extra.sh`, `exp.out`, `extra.out`, and the module of each scenario that a row cites. `exp.sh` and `extra.sh` name the module of each scenario in the copy, except `s8`, whose module is `test_loads.py`. The copy leaves out `m8.sh`, the logs of `mise run test:wheel`, and the modules of `s7`, `r1` and `m8`, because no row cites them. It also leaves out the `pyproject.toml` of each scenario, which held only `[tool.purba]`. `exp.sh` ran with CPython 3.12.15 and 3.13.13, and `extra.sh` ran with 3.12.15, each on 2026-12-26 on the wheel of `718fdf2f`.
- **[seed-reruns](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-reruns/).** Runs at `cd4bb6d2` on 2026-12-26, each output with its command and its head, but the first part of `getrandom.txt` has no head. `run.sh` ran `mise run test:wheel` in modes `main` and seed, with CPython 3.12.14, and checked `os.getrandom` on the two Pythons of `exp.sh`. The item leaves out the times that `run.sh` also measured. `run2.sh` checked `os.getrandom` again, and counted the loads of `test_loads.py` on the wheel that `test:wheel` built, with CPython 3.12.15 and 3.13.13. `run3.sh` ran purba on `test_uuid_reader.py`, `test_faker_reader.py` and `test_reader.py`, on that wheel, with Faker 40.83.0.
- **[seed-modes](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-modes/).** The prototype's change to `crates/`, as `git diff ed8820ae 5cabcad8 -- crates` prints it. Its switch `PURBA_PROTO_SEED` picks the mode that a row of the Context names. Mode `main` changes nothing. Mode keep keeps the state of `random` in each fork of purba. Mode seed also seeds `random`, as the Decision Outcome says.
- **[seed-print](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-print/).** The change to `crates/` from the wheel of `exp.out` and `extra.out` to `5cabcad8`, as `git diff 718fdf2f 5cabcad8 -- crates/` prints it. The wheel of `718fdf2f` also printed a seed that `PURBA_SEED` gave.
- **[seed-titles](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-titles/).** Three commands on the file names and the titles of the records and on `CONTEXT.md` at `f6947c74`, each of which prints nothing.
- **[form-prototype](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/form-prototype/).** A copy of `prototypes/1015-form/FORM.md` at `107b09a6`. `FORM.md` describes the form of the prototype. `main` does not hold that commit.
- **[seed-research](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-research/).** The answer on [How do test runners seed the random generators of a test, and what does a run of the same test again draw?](https://github.com/kalonji-tools/purba/issues/1833), as it read on 2026-12-26. A research agent read the source of each runner at a pinned tag, and probed with `os.fork` what a fork does to the generators. Its Limits name what it did not read or probe.
- **[seed-answers](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-answers/).** The agent's table of the answers on [Does purba seed `random` in each case?](https://github.com/kalonji-tools/purba/issues/1783), as it read on 2026-12-26. It quotes the criterion of the person.
- **[seed-decision](../evidence/purba-seeds-random-in-each-case-and-a-replay-and-a-reader-draw-what-their-case-drew/seed-decision/).** The agent's spec on [Does purba seed `random` in each case?](https://github.com/kalonji-tools/purba/issues/1783), as it read on 2026-12-26, before post pass 1 marked it. It reads `main` at `ed8820ae`. The person agreed to it in the session. That is unmeasured, because no posted comment holds it.
