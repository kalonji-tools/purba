## Findings of the blind rating

Three raters scored each screen and each name, each in a fresh context and with the forms under shuffled letters. They got [this prompt](https://github.com/kalonji-tools/purba/blob/dcedf5b12f0d738caecb120eb3ea6e117901ae26/proto/1900/RATER_PROMPT.md?plain=1). The [README](https://github.com/kalonji-tools/purba/blob/dcedf5b12f0d738caecb120eb3ea6e117901ae26/proto/1900/README.md?plain=1) says what each test does. A round compares only with itself.

### Criterion 8, "what the line tells", which comes first

The mean, with the score of raters 1, 2 and 3 ([`means.txt`](https://github.com/kalonji-tools/purba/blob/dcedf5b12f0d738caecb120eb3ea6e117901ae26/proto/1900/means.txt)):

| what hangs | `says killed` | `outcome only` | pytest | oxitest |
|---|---|---|---|---|
| a test that waits | 4.00 (4 4 4) | 4.00 (4 4 4) | 5.00 (5 5 5) | 2.00 (2 2 2) |
| a test that purba must kill | **4.00** (4 4 4) | **3.00** (3 3 3) | 1.00 (1 1 1) | 2.00 (2 2 2) |
| the load of a module | 4.00 (4 4 4) | 4.00 (4 4 4) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| the end of a module | 4.00 (4 4 4) | 4.00 (4 4 4) | 1.00 (1 1 1) | 1.00 (1 1 1) |
| two hangs that the rater wrote | **4.00** (4 4 4) | **3.00** (3 3 3) | 1.00 (1 1 1) | 2.00 (2 2 2) |

The two forms of purba print the same screen on the first, the third and the fourth row.

### Criterion 9, "what the key tells"

| `time-limit` | `timeout` | pytest's `timeout` | oxitest's `timeout`, with `seconds=300` on the mark |
|---|---|---|---|
| 3.00 (3 3 3) | 3.00 (3 3 3) | 3.00 (3 3 3) | 4.00 (4 4 4) |

Each rater guessed right what each name does, before it read the meaning.

### What the raters name

**`says killed`**

- It told all three that the code went on when purba asked it to stop, and why the stock was left unchecked.
- It does not say why purba had to kill, or what to look for, such as a bare `except:` (3 of 3). "it" can be the test or its process (raters 1 and 3).

**`outcome only`**

- A test that stopped and a test that did not read the same (3 of 3). The later blocked case then has no reason on the screen.

**Both forms of purba**

- Each run ended, and each problem has a function and a line.
- The line shows only the innermost call. It leaves out the test's own line, or the function whose loop never ends (3 of 3).
- `its end` can be the end of the file or the exit of Python (3 of 3).
- No line names the setting that holds the limit, so a tester whose test is only slow does not learn what to change (raters 1 and 3).
- After the hung end of a module, no `rerun` line prints (3 of 3).

**pytest** shows the most on the test that waits: the test's line, the value and the loop. It never ended on the other four files.

**oxitest** names the test that runs, also while it hangs. It gives no file and no line, and it never ended on the same four files.

**The names**

- No name says the unit, except oxitest's mark (3 of 3).
- `time-limit` says that it is a maximum. On the command line it reads a little more like a limit on the whole run, and it has two spellings, `time-limit` and `time_limit` (3 of 3).
- `timeout` matches `timed out` on the screen (rater 1). `timeout[300]` can look like an index or a code (raters 1 and 3).
- No name says that the inputs and the undo count (3 of 3).

### One more thing the rating showed

A loop that catches everything does not always force the kill. When the ask lands between two rounds of the loop, outside its `try`, the test stops there. Rater 1's first loop had no sleep, and `and purba killed it` came in 3 of 5 runs.

### Limits

- The screens name their runner, so no rater was truly blind to which form is purba. The two forms of purba differ only in the rated words.
- The names were judged on paper, because no runner reads them yet.
- The agent wrote the tests, and no real suite is ported.
- The raters are one model with one prompt. Their equal scores are not the agreement of three people.

The scores and the words of each rater: [rater 1](https://github.com/kalonji-tools/purba/blob/dcedf5b12f0d738caecb120eb3ea6e117901ae26/proto/1900/ratings/rater1.md?plain=1), [rater 2](https://github.com/kalonji-tools/purba/blob/dcedf5b12f0d738caecb120eb3ea6e117901ae26/proto/1900/ratings/rater2.md?plain=1), [rater 3](https://github.com/kalonji-tools/purba/blob/dcedf5b12f0d738caecb120eb3ea6e117901ae26/proto/1900/ratings/rater3.md?plain=1). The ported tests: [`seeds/`](https://github.com/kalonji-tools/purba/tree/dcedf5b12f0d738caecb120eb3ea6e117901ae26/proto/1900/seeds) and [`ported/`](https://github.com/kalonji-tools/purba/tree/dcedf5b12f0d738caecb120eb3ea6e117901ae26/proto/1900/ported).
