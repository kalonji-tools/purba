# The blind rating of the line of a case whose process purba cannot wait for. Never merge.

Three raters, each in a fresh context, scored three builds of purba beside pytest and oxitest.
The builds differ only in the line that purba prints when a hook of the test or of its module waits for any child, and takes a process that purba forked before purba waits for it.
Build A prints the issue's first words, build B adds a `[reaped]` tag, the cause and a remedy, and build C adds the cause to A's words.
Each rater ran each version, ported from loguru's `test_add_option_format.py` and two small tests whose hook of `os.register_at_fork` waits for any child, and did each task of [the prompt](ratings/RATER_PROMPT.md).

**A round compares only with itself.**

## The form

5 is best. Each cell is the mean of the three raters, then each rater's score.

| form | the task | pytest | oxitest | purba A | purba B | purba C |
|---|---|--:|--:|--:|--:|--:|
| the line of a case whose process purba cannot wait for | run the suite, change the two small tests the way the output leads so that they run and keep a hook, seed a failure, and run the failures again | **5.00** (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 2.00 (2 · 2 · 2) | **4.00** (4 · 4 · 4) | 3.00 (3 · 3 · 3) |

The lines on each build, from [`ratings/redteam.txt`](ratings/redteam.txt):

```text
A  tests/test_fork_hook.py::test_sum project error: purba cannot wait for the process that read an expectation alone: No child processes (os error 10)
A  tests/test_fork_hook_module.py::test_join project error: purba cannot wait for the test's process: No child processes (os error 10)
B  tests/test_fork_hook.py::test_sum project error: [reaped] a wait in the test took the process that purba forked to read assert sum(counted) == 6 alone; leave purba's children unwaited
B  tests/test_fork_hook_module.py::test_join project error: [reaped] a wait in the module took the test's process that purba forked; leave purba's children unwaited
C  tests/test_fork_hook.py::test_sum project error: purba cannot wait for the reader of assert sum(counted) == 6: No child processes (os error 10); something in the test waited for it first
C  tests/test_fork_hook_module.py::test_join project error: purba cannot wait for the test's process: No child processes (os error 10); something in the module waited for it first
```

What decided each score, as the raters wrote it. A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.txt`](ratings/redteam.txt), from [`ratings/redteam.sh`](ratings/redteam.sh), tagged C1 to C6).

- A names no cause, no expectation and no remedy (3 of 3) ✓ C1. Raters 2 and 3 read `TESTS.md` to learn that the hook was the cause, and rater 1 inferred it "from the fork model".
- C names the cause and the expectation, and no remedy (3 of 3) ✓ C1.
- B names the cause and a remedy (3 of 3) ✓ C1. Rater 3 followed it and made each hook `lambda: None` ✓ C4. Raters 1 and 2 kept a hook that waits, and made `test_sum` one expectation and moved the module's hook into `test_join` ✓ C3. No line points to that change (raters 2 and 3).
- On each build, once the hooks changed, the seeded failures ran, and the printed `purba @.purba/failed.q` ran them again (3 of 3) ✓ C5.
- pytest and oxitest ran both small tests with no change, since neither forks a process that the hook can take (3 of 3). oxitest's `-vv` names no test, so its output does not show them (3 of 3).

## The rest of the round

The seven criteria of the earlier rounds, word for word, as context. For both complexity rows, 5 is simplest.

| criterion | pytest | oxitest | purba A | purba B | purba C |
|---|--:|--:|--:|--:|--:|
| readability | 4.00 | 3.00 | 3.67 | 3.67 | 3.67 |
| clarity | 4.00 | 4.67 | 3.33 | 3.67 | 3.67 |
| ease of use | 4.00 | 4.00 | 3.00 | 3.00 | 3.00 |
| complexity for the tester | 3.33 | 2.00 | 3.00 | 3.00 | 3.00 |
| complexity of the implementation | 2.67 | 1.67 | 2.33 | 2.33 | 2.33 |
| smallest test | 5.00 | 4.00 | 4.00 | 4.00 | 4.00 |
| fidelity | reference | 4.33 | 3.00 | 3.00 | 3.00 |

Rater 3 scored clarity 3 for A and 4 for B and C, because the criterion asks "what a failure on screen means". Each other row is the same for A, B and C from each rater.

Each rater's own ranking, by its own weighting: rater 1 pytest 4.20, oxitest 3.95, B 3.10, C 3.00, A 2.90; rater 2 pytest 4.06, oxitest 3.65, B 3.55, C 3.35, A 3.15; rater 3 pytest 44, oxitest 35, B 34, C 32, A 29.

## Faults of these builds and this kit, not of the words

- On each build, while a hook takes the reader, a failure of the first expectation does not print: the case is blocked, and the run exits 4, not 1 (the porter, and 3 of 3) ✓ C2. No probe checked whether a refusal of a fork on `main` masks it too.
- The two small tests are made for this round. No real test that this round found reaches the line once purba holds `SIGCHLD` at its default.
- The port's notes quote build A's line, so they do not match the output of B or C (raters 1 and 3) ✓ C6. The porter ran build A, as in the earlier rounds.
- The rules explain the cause beside the line, in the same words on each build, so a rater can learn the cause from them on A.
- The faults of the port in the earlier rounds hold: a raise that stops raising is the project error `[second-path]` and does not fail (raters 1 and 3), purba does not capture output (3 of 3), and pyright reports 26 errors on the purba port (3 of 3).
- Rater 2 found that `assert "a" == expected` passed, with a computed name on the right. No probe of this round checked it.

## How it ran

| what | where |
|---|---|
| purba | the code of [`08ede959395aa7d9648bb72b2beae0d607e221f9`](https://github.com/kalonji-tools/purba/commit/08ede959395aa7d9648bb72b2beae0d607e221f9) on this branch, from [`main` at `b110d3a5`](https://github.com/kalonji-tools/purba/commit/b110d3a5); `maturin build --release` on a clean detached checkout with a target folder each, as is (A), with `PURBA_PROTO_WORDS=B` (B), and with `PURBA_PROTO_WORDS=C` (C); [`probes/`](probes) shows the issue's two cases and both lines on each build, and pytest on the same files |
| the venvs | CPython 3.12.15, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0, and one build of purba each |
| purba's rules | [`rules-a/`](rules-a), [`rules-b/`](rules-b) and [`rules-c/`](rules-c): `TESTS.md` and `RERUN.md` of the earlier round with build B's line of a path, and a section on a process that purba forks; the three differ only in the two lines they quote |
| the port | [`benchmark/purba/`](benchmark/purba): the port of loguru's file of the earlier rounds, which the porter kept unchanged, and the two small tests as the originals have them; [`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md), with its outputs in [`ratings/porter/`](ratings/porter) |
| pytest and oxitest | [`benchmark/pytest/`](benchmark/pytest) and [`benchmark/oxitest/`](benchmark/oxitest): the earlier rounds' loguru files and the two small tests; oxitest's carry a message on each assert, which its strict mode asks for |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`rater1_scores.md.gz`](ratings/rater1_scores.md.gz), [`rater2_scores.md.gz`](ratings/rater2_scores.md.gz) and [`rater3_scores.md.gz`](ratings/rater3_scores.md.gz) (gzipped, since they quote a misspelling that the typos hook rewrites) |
