# Prototype of #1854: the name of the dial of the count of cases at once

Throwaway. Nothing here is built, and nothing here merges.

**Question.** How do raters who know nothing of the design score the name of the dial that sets how many cases of a module run at once, and the lines of its errors?

## What was rated

- **Seed 1, criterion 9 "what the key tells".** Five names, each in purba's three places: `purba --<name> 4`, `PURBA_<NAME>=4 purba`, and `<name> = 4` under `[tool.purba]`. The names: `cases-at-once` (the words of the record of the cases side by side), `jobs`, `parallel`, and two names of other runners, `numprocesses` (pytest-xdist) and `test-threads` (cargo-nextest). Each rater first wrote what each name does, then read `MEANING.md`, then scored.
- **Seeds 2 to 4, criterion 8 "what the line tells".** Two versions of three lines. A names the value and the rule. B also says what to write, and on seeds 3 and 4 it names the table or the place to go.
  - Seed 2: `purba --cases-at-once 0` (invocation error, exit 3).
  - Seed 3: `cases-at-once = "auto"` under `[tool.purba]` (project error, exit 4).
  - Seed 4: `cases-at-once = 8` in `~/.config/purba/purba.toml` (project error, exit 4).

The prompt is in `RATER_PROMPT.md`. `blind.sh` wrote each rater's folder, under `blind/`, and the draw, in `KEY.txt`.

## Means

```text
criterion 9, seed 1      rater 1/2/3   mean
cases-at-once            4/5/4         4.33
numprocesses             3/4/3         3.33
jobs                     2/3/3         2.67
parallel                 2/3/2         2.33
test-threads             2/2/2         2.00

criterion 8              A             B
seed 2                   4/4/4  4.00   5/5/4  4.67
seed 3                   4/4/4  4.00   5/5/5  5.00
seed 4                   2/2/2  2.00   4/4/4  4.00
```

`scores.txt` holds each score after the draw is undone, and `means.txt` the means.

## What the raters found

- **`cases-at-once` scored one point above the next name, for each rater.** Each rater's guess before `MEANING.md` named the unit, the case. Each rater found that it does not tell that the cap holds for one module, or that a case is one call of a test and not the test.
- **`test-threads` names a wrong mechanism.** Each rater guessed threads in one process. purba forks a process for each case.
- **`numprocesses` names the right mechanism and carries pytest-xdist's model.** Each rater read it as a pool of workers for the whole suite. The modules of a run go in turn. Raters 1 and 2 found the word hard to split.
- **`parallel` reads as a switch.** Each rater read it as on or off, and was unsure that a number is its value.
- **`jobs` names no unit.** Each rater gave it more than one meaning, and each named the jobs of CI.
- **B scored above A on each seed, for each rater, except seed 2 of rater 3, where both scored 4.** Seed 4 differs most: A gives no reason and no place to go.
- **On seed 4, neither line fits the tester's goal, "each of their runs on this machine".** Each rater found that `pyproject.toml` sets the count for each tester of the project, and that no line says whether `PURBA_CASES_AT_ONCE` may set it. Raters 1 and 3 found that the flag holds for one run.
- **On seed 2, B's example of 4 sends a tester who typed 0 for "off" to 4, and not to 1.** Each rater said so. pytest-xdist reads 0 as off ([`plugin.py` L187 at v3.9.0](https://github.com/pytest-dev/pytest-xdist/blob/v3.9.0/src/xdist/plugin.py#L187)).
- **On seed 3, B does not say that purba has no `auto`.** Raters 1 and 2.
- **Each rater found "project error" odd for the tester's own file.** [The record of configuration, L75](https://github.com/kalonji-tools/purba/blob/4c36a63e/docs/decisions/purba-reads-configuration-from-six-levels.md?plain=1#L75) gives a key in a file a project error, because purba finds the file itself.

## Departures from the steps of a rating

[A form that a tester meets is rated blind before it is decided, L40-L48](https://github.com/kalonji-tools/purba/blob/4c36a63e/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L40-L48) lists the steps.

- **Step 2: no prototype runs a form.** Each form and each line is written. The person chose it in round 0.
- **Steps 3 and 6: no test is ported, and no rater runs a form or seeds a failure.** The form is the name of a dial, which no test holds. Each seed is written.
- **Step 7: no rater scored pytest or oxitest.** The names of pytest-xdist and cargo-nextest stand beside the candidates, in purba's three places, not in the form of their own runners.
- **The draw put `cases-at-once` first for raters 1 and 2.** `shuf` drew each order.
- **The lines spell `cases-at-once`.** Each rater scored the names before opening `LINES.md`.
- **`NAMES.md` says "one of three places", and seed 4 adds a fourth, the user's file.** Rater 2 found it.
- **Raters 2 and 3 wrote their scores of criterion 8 only in their reports.**

## Files

- `blind.sh`: writes `blind/rater1/` to `blind/rater3/` and `KEY.txt`.
- `RATER_PROMPT.md`: the prompt of each rater.
- `KEY.txt`: the draw.
- `blind/`: each rater's folder, with the scratch files of `_review/`.
- `ratings/`: each rater's report, as it came back.
- `scores.txt`, `means.txt`: the scores and their means.
