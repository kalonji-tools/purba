## Findings

Both fixes score above the form that they fix, where they change its screen. On the three files where they change one word at most, both forms got 5 from each rater. Each rater ran every screen on Linux with CPython 3.12.15, in [`proto/1913`](https://github.com/kalonji-tools/purba/tree/83bf2d9198b671a5da98daf33d53fb74b3c6a7e6/proto/1913), and purba was the wheel of [`357d2b6a`](https://github.com/kalonji-tools/purba/commit/357d2b6af5ceb87b312589f141a53cd54ee255bf).

### Criterion 8, "what the line tells"

The mean, then raters 1, 2 and 3 ([`means.txt`](https://github.com/kalonji-tools/purba/blob/83bf2d9198b671a5da98daf33d53fb74b3c6a7e6/proto/1913/means.txt), and [each report](https://github.com/kalonji-tools/purba/tree/83bf2d9198b671a5da98daf33d53fb74b3c6a7e6/proto/1913/ratings)):

| the failure | `with fixes` | `as picked` | pytest | oxitest |
|---|---|---|---|---|
| a test that draws | 5.00 (5 5 5) | 5.00 (5 5 5) | 3.00 (3 3 3) | 1.00 (1 1 1) |
| values that the module drew | 5.00 (5 5 5) | 5.00 (5 5 5) | 3.00 (3 3 3) | 1.00 (1 1 1) |
| the rater's own | 5.00 (5 5 5) | 5.00 (5 5 5) | 2.67 (3 3 2) | 1.00 (1 1 1) |
| a test that draws, then a Ctrl-C | 4.33 (5 4 4) | 3.33 (4 3 3) | 2.67 (3 2 3) | 1.00 (1 1 1) |
| a test that draws nothing | 4.00 (4 4 4) | 3.00 (3 3 3) | 3.67 (4 3 4) | 3.33 (4 3 3) |

| the refusal | mean |
|---|---|
| `--random-seed abc` | 4.67 (5 5 4) |
| `random-seed` under `[tool.purba]` | 4.67 (5 4 5) |
| `PURBA_RANDOM_SEED=abc` | 4.33 (4 5 4) |

A round compares only with itself. This rating gives no sum and no ranking.

### What the raters said

- **"any" leaves room for none (3 of 3).** On the failure that drew nothing, each of them named "the random values" as misleading about the cause.
- **The command after a Ctrl-C brought the failure back (3 of 3).** Under `as picked` each rater had to build one. Rater 3 first pasted `purba @.purba/failed.q`, and it ran the failure of an older run.
- **That command also waits in the slow test again (3 of 3).** The screen does not offer the failed test alone.
- **"any" has a second reading, "every kind of random value", and that one is false (3 of 3).** With the same seed, `secrets` gave other values (3 of 3), and so did `uuid4` (rater 3) and the order of a set of strings (raters 1 and 3).
- **A module that purba refuses before it runs still gets a seed (3 of 3).** It drew nothing.
- **A bare `--random-seed` reads "not nothing"** (rater 2).

### Two probes that these gaps asked for

- **The order of a set of strings differs under one seed.** Python fixes its hash seed as it starts, so purba can set it only by starting again ([the research, item 7](https://github.com/kalonji-tools/purba/issues/1833#issuecomment-8096937005)). A script that starts purba once more, with the seed of the run as `PYTHONHASHSEED`, gave one order in 6 runs of 6, and the printed command repeated 4 failures of 4. It took 8 to 18 ms more for each run ([`again.out`](https://github.com/kalonji-tools/purba/blob/83bf2d9198b671a5da98daf33d53fb74b3c6a7e6/proto/1913/probes/again.out)). The script is not purba, and it ran on Linux only.
- **A seed helps a module that raises as it loads, and not one that purba refuses or cannot parse.** A price drawn before the raise came back as 318 twice under `--random-seed 81`. The other two print the same seed lines, and no code of theirs ran ([`unrun.out`](https://github.com/kalonji-tools/purba/blob/83bf2d9198b671a5da98daf33d53fb74b3c6a7e6/proto/1913/probes/unrun.out)).

### Limits

- The screens name the runners, and rater 1 had notes that name purba in its context. It says that it scored only what it ran.
- The three refusals had one wording each, so their scores compare no alternative.
- The agent wrote the test files, and the raters are one model with one prompt.

Assisted-by: Claude:claude-opus-5-6
