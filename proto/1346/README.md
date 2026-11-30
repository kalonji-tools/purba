# The blind rating of the words that open the line of a fork that another wait took. Never merge.

Three raters, each in a fresh context, scored three builds of purba beside pytest and oxitest.
The builds differ only in the words that open the line that purba prints when a hook of `os.register_at_fork` waits for any child, and takes the fork that reads a later expectation alone.
Build A prints the words of `main`, `a wait in the test`, build B prints `a wait other than purba's`, and build C prints `a wait in the test or its module`.
Each rater ran each version, ported from loguru's `test_add_option_format.py` and two small tests whose hook waits for any child: one in the test, and one in the module.
Each rater did each task of [the prompt](ratings/RATER_PROMPT.md).

**A round compares only with itself.**

## The form

5 is best. Each cell is the mean of the three raters, then each rater's score.

| form | the task | pytest | oxitest | purba A | purba B | purba C |
|---|---|--:|--:|--:|--:|--:|
| the line of a fork that a wait other than purba's took | run the suite, change the two small tests the way the output leads so that they run and keep a hook, seed a failure, and run the failures again | 3.67 (4 · 4 · 3) | 3.00 (4 · 3 · 2) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | **4.67** (5 · 4 · 5) |

The lines on each build, from [`ratings/redteam.txt`](ratings/redteam.txt):

```text
A  tests/test_fork_hook_module.py::test_join project error: [reaped] a wait in the test took the process that purba forked to read assert joined == "a-b" alone; leave purba's children unwaited
B  tests/test_fork_hook_module.py::test_join project error: [reaped] a wait other than purba's took the process that purba forked to read assert joined == "a-b" alone; leave purba's children unwaited
C  tests/test_fork_hook_module.py::test_join project error: [reaped] a wait in the test or its module took the process that purba forked to read assert joined == "a-b" alone; leave purba's children unwaited
```

What decided each score, as the raters wrote it. A ✓ marks a claim that a fresh probe confirmed ([`ratings/redteam.txt`](ratings/redteam.txt), from [`ratings/redteam.sh`](ratings/redteam.sh), tagged C1 to C6).

- A says `a wait in the test` for `test_fork_hook_module.py`, whose wait is at module level (3 of 3) ✓ C1, C2.
- B is true, and does not say where the wait is (3 of 3) ✓ C1.
- C is true for both files, and says where to look (3 of 3) ✓ C1.
- On each build, the raters made each hook wait for nothing, and every case ran (3 of 3) ✓ C3. Each rater said that the remedy leads only to that change.
- Once the hooks changed, the seeded failures ran, and the printed `purba @.purba/failed.q` ran them again (3 of 3) ✓ C4.
- pytest and oxitest ran both small tests with no change, since neither forks a process that the hook can take (3 of 3). Rater 3 found that the hook stays in their process, and that a later test that forks then hangs. No probe of this round checked it.

## What no rater met

A hook that a library registers as the test's module imports it gives C's words too ✓ C5. The wait is then in neither the test nor its module.
B's words hold there. The round has no case of it, so no score reflects it.

## The rest of the round

The seven criteria of the earlier rounds, word for word, as context. For both complexity rows, 5 is simplest.

| criterion | pytest | oxitest | purba A | purba B | purba C |
|---|--:|--:|--:|--:|--:|
| readability | 4.33 | 3.33 | 3.67 | 3.67 | 3.67 |
| clarity | 3.67 | 4.00 | 3.67 | 4.33 | 4.33 |
| ease of use | 5.00 | 4.00 | 3.00 | 3.00 | 3.00 |
| complexity for the tester | 3.67 | 2.00 | 3.00 | 3.00 | 3.00 |
| complexity of the implementation | 2.33 | 2.00 | 2.67 | 2.67 | 2.67 |
| smallest test | 5.00 | 4.00 | 5.00 | 5.00 | 5.00 |
| fidelity | reference | 5.00 | 3.67 | 3.67 | 3.67 |

Rater 1 scored clarity 3 for A and 4 for B and C, and rater 3 scored it 4 for A and 5 for B and C. Each other row is the same for A, B and C from each rater.

Each rater's own ranking, by its own weighting: rater 1 pytest 4.10, C 3.90, B 3.70, oxitest 3.65, A 3.35; rater 2 pytest 4.13, oxitest 3.75, C 3.40, B 3.40, A 3.25, with C above B on criterion 8 alone; rater 3 pytest 4.06, C 4.05, B 3.90, A 3.60, oxitest 3.50.

## Faults of these builds and this kit, not of the words

- The port's notes quote build A's line, so they do not match the output of B or C (3 of 3) ✓ C6. The porter ran build A, as in the earlier rounds.
- The rules explain the cause beside the line, in the same words on each build: "A test or a module that waits for any child".
- While a hook takes a fork, a failure of the first expectation does not print, and the run exits 4, not 1 (raters 1 and 3, as in the earlier round).
- `os.waitpid(-1, os.WNOHANG)` in the hook passes (the porter, and 3 of 3). That wait finds no ended process, so it takes none of purba's.
- purba does not capture output (3 of 3), and pyright reports 26 errors on the purba port (raters 1 and 2).

## How it ran

| what | where |
|---|---|
| purba | the code of [`de826d5060c00d3769c6a235a3bc0c69295e34e3`](https://github.com/kalonji-tools/purba/commit/de826d5060c00d3769c6a235a3bc0c69295e34e3) on this branch, from [`main` at `5b865184`](https://github.com/kalonji-tools/purba/commit/5b865184); `maturin build --release` on a clean detached checkout with a target folder each, as is (A), with `PURBA_PROTO_WORDS=B` (B), and with `PURBA_PROTO_WORDS=C` (C); [`probes/`](probes) shows both small tests on each build, and pytest on the same files |
| the venvs | CPython 3.12.15, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0, and one build of purba each |
| purba's rules | [`rules-a/`](rules-a), [`rules-b/`](rules-b) and [`rules-c/`](rules-c): the rules of the earlier round; the three differ only in the two lines they quote |
| the port | [`benchmark/purba/`](benchmark/purba): the port of loguru's file of the earlier rounds, which the porter kept unchanged, and the two small tests as the originals have them; [`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md), with its outputs in [`ratings/porter/`](ratings/porter) |
| pytest and oxitest | [`benchmark/pytest/`](benchmark/pytest) and [`benchmark/oxitest/`](benchmark/oxitest): the earlier rounds' loguru files and the two small tests; oxitest's carry a message on each assert, which its strict mode asks for |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md) and [`rater3_scores.md.gz`](ratings/rater3_scores.md.gz) (gzipped, since it quotes a misspelling that the typos hook rewrites), with each local path replaced by `<eval>` or `<home>` |
