## Findings of the blind rating

Three raters scored each name and each screen, each in a fresh context and with the forms under shuffled letters. They got [this prompt](https://github.com/kalonji-tools/purba/blob/a9e65e010a7f802809d97925ca65e3771e861460/proto/1911/RATER_PROMPT.md?plain=1). The [README](https://github.com/kalonji-tools/purba/blob/a9e65e010a7f802809d97925ca65e3771e861460/proto/1911/README.md?plain=1) says what each test does. A round compares only with itself.

### Criterion 8, "what the line tells", which comes first

The mean, with the score of raters 1, 2 and 3 ([`means.txt`](https://github.com/kalonji-tools/purba/blob/a9e65e010a7f802809d97925ca65e3771e861460/proto/1911/means.txt)):

| what fails | `flag and words` | `flag only` | pytest | oxitest |
|---|---|---|---|---|
| a test that draws | **5.00** (5 5 5) | 4.00 (4 4 4) | 3.00 (3 3 3) | 1.00 (1 1 1) |
| a test of values that its module drew | **5.00** (5 5 5) | 4.00 (4 4 4) | 3.00 (3 3 3) | 1.00 (1 1 1) |
| a failure of the rater's own that draws | **5.00** (5 5 5) | 4.00 (4 4 4) | 3.00 (3 3 3) | 1.00 (1 1 1) |
| a test that draws, and then a Ctrl-C | **4.00** (4 4 4) | 2.00 (2 2 2) | 3.00 (3 3 3) | 1.00 (1 1 1) |
| a test that draws nothing | 3.00 (3 3 3) | **4.00** (4 4 4) | 3.33 (3 3 4) | 3.33 (3 3 4) |

| the line that refuses | score |
|---|---|
| `purba --seed abc` | 5.00 (5 5 5) |
| `seed = 81` under `[tool.purba]` | 5.00 (5 5 5) |
| `pytest --randomly-seed=abc` | 3.00 (3 3 3) |

### Criterion 9, "what the key tells"

| `random-seed` | `seed` | pytest-randomly's `randomly-seed` | Hypothesis' `hypothesis-seed` |
|---|---|---|---|
| **4.67** (5 4 5) | 3.67 (4 3 4) | 2.67 (3 2 3) | 1.67 (2 1 2) |

### What the raters name

**Both forms of purba**

- Each rater pasted the `rerun` command, and the same values came back (3 of 3).
- The command reads `.purba/failed.q`, which a later failure overwrites. An older command then ran another test, with the seed of the first and no warning (raters 2 and 3).

**`flag and words`**

- The words tell why the number is there (3 of 3).
- On the failure that drew nothing, the words speak of random values, which is a mild false lead (3 of 3).
- After a Ctrl-C the line names the flag, and no command stands on the screen (3 of 3).
- "repeats" can also say that this run was a repeat, and a value of `uuid4` does not come back (rater 1).

**`flag only`**

- Nothing says what `--seed` is for (3 of 3).
- After a Ctrl-C, `seed N` does not say that it is a flag. Two raters typed it as it stands, and got the usage error (raters 1 and 3).

**pytest** prints the flag on each run, also on one that passes. It stands in the header, far from the failure, and nothing says what it repeats (3 of 3).

**oxitest** prints no seed, and no rater got a random failure back on purpose (3 of 3).

**The names**

- `random-seed` says what the number feeds. It can briefly read as "pick a random seed" (raters 1 and 2).
- `seed` does not say of what: values, the order of the tests, or data (3 of 3).
- `randomly-seed` made each rater think of the order of the tests, and `hypothesis-seed` of that library alone (3 of 3).

**The two refusals** give the reason or the range, and what to do (3 of 3). At 120 columns, the line of `pyproject.toml` breaks inside `--seed` (raters 2 and 3).

### Limits

- The draw gave raters 1 and 2 the same order, and put `flag and words` first for all three.
- The screens name their runner, so no rater was truly blind to which form is purba. Rater 2 also had notes on purba in its context, and says that it saw no preference in them.
- The names were judged on paper. oxitest has no seed, so it has no score on criterion 9, and Hypothesis' name stands in its place.
- The two refusals had one wording each, beside pytest's refusal of a wrong seed alone.
- The agent wrote the tests, and no real suite is ported.
- The raters are one model with one prompt. Their equal scores are not the agreement of three people.

The reports: [rater 1](https://github.com/kalonji-tools/purba/blob/a9e65e010a7f802809d97925ca65e3771e861460/proto/1911/ratings/rater1.md?plain=1), [rater 2](https://github.com/kalonji-tools/purba/blob/a9e65e010a7f802809d97925ca65e3771e861460/proto/1911/ratings/rater2.md?plain=1), [rater 3](https://github.com/kalonji-tools/purba/blob/a9e65e010a7f802809d97925ca65e3771e861460/proto/1911/ratings/rater3.md?plain=1). The tests: [`seeds/`](https://github.com/kalonji-tools/purba/tree/a9e65e010a7f802809d97925ca65e3771e861460/proto/1911/seeds) and [`own-seeds/`](https://github.com/kalonji-tools/purba/tree/a9e65e010a7f802809d97925ca65e3771e861460/proto/1911/own-seeds).

Assisted-by: Claude:claude-opus-5-6
