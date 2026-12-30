## Answer

**purba refuses a `rerun` command once another run has replaced the failures that it names, and the line gives both ways on. The person agreed to it on 2026-12-30, in the agent's session, which no link reaches.**

```text
purba: invocation error: .purba/failed.q holds the failures of another run, with --random-seed 97, not 81: pass --random-seed 97 to run those, or give the id of a test in place of @.purba/failed.q to keep 81
```

- **purba keeps the seed of the run that wrote `.purba/failed.q`.** A run that reads the file with another seed is an [invocation error](https://github.com/kalonji-tools/purba/blob/b8b7ecc9/CONTEXT.md#invocation-error), and exits 3.
- **`purba @.purba/failed.q` with no seed runs the newest failures,** under a new seed.
- **The `rerun` line itself does not change for this.** The seed on it says which run it belongs to.

**What this costs:**

- purba cannot tell two runs with the same seed apart, as where CI gives each run one seed.
- A tester cannot try the failures under a chosen seed. With no `--random-seed`, each run draws a new one.

## The rating

Three raters, each in a fresh context, scored the screen of an older command on criterion 8, "what the line tells". Each cell is the mean, then the score of each rater. 5 is best. **A round compares only with itself.** ([scores](https://github.com/kalonji-tools/purba/blob/e33e3eb4/proto/1912/means.txt), [reports](https://github.com/kalonji-tools/purba/tree/e33e3eb4/proto/1912/ratings), [prompt](https://github.com/kalonji-tools/purba/blob/e33e3eb4/proto/1912/RATER_PROMPT.md), [tests](https://github.com/kalonji-tools/purba/tree/e33e3eb4/proto/1912/older))

| what the older command gives | score |
|---|--:|
| the refusal, with both ways on | 4.67 (5 · 4 · 5) |
| the refusal, and nothing after `not 81` | 3.00 (3 · 3 · 3) |
| the refusal, and only `pass --random-seed 97 to run those` | 2.67 (2 · 3 · 3) |
| the failures of the newer run, under the older seed | 1.00 (1 · 1 · 1) |
| pytest 9.2.0 with pytest-randomly 5.1.0 | 2.67 (2 · 3 · 3) |
| oxitest 4.0.0 | 1.00 (1 · 1 · 1) |

- **Strong:** the line with both ways on brought the older failure back, with the same value, in two commands (3 of 3).
- **Weak:** it does not say which test the file holds now (raters 1 and 3), and it puts the other run first (rater 2).
- **With no refusal, purba ran the wrong test and said nothing.** The value on the screen came from neither earlier run (3 of 3).
- **The hint with the newer seed alone led away from the older failure** (3 of 3).
- **At 120 columns, a refusal can break inside a seed** (3 of 3).

## Limits

- The agent wrote the tests of this screen. No real suite is in it.
- The raters are agents of one model, on Linux with CPython 3.12.15.

[purba seeds each generator that a test leaves unseeded, and a run that fails prints its seed](https://github.com/kalonji-tools/purba/issues/1961) builds this in its pull request, which closes this question.

Assisted-by: Claude:claude-opus-5-6
