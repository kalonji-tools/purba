# Prototype of #1855: the fixed lines of a wrong count of cases at once

Throwaway. Nothing here is built, and nothing here merges.

**Question.** How do raters who know nothing of the design score the lines of a wrong count of cases at once, with the fixes that the first rating asked for?

## What was rated

Criterion 8, "what the line tells", on seeds 2 and 3 of #1854, each in two versions. A is the words B of #1854, as its raters read them. B is A with the fix that round 0 chose.

- **Seed 2:** `purba --cases-at-once 0` (invocation error, exit 3).
  - A: `purba: invocation error: --cases-at-once must be a whole number of 1 or more, not 0: pass --cases-at-once 4 to run 4 cases at once`
  - B: `purba: invocation error: --cases-at-once must be a whole number of 1 or more, not 0: pass --cases-at-once 1 to run one case at a time, or 4 to run 4 at once`
- **Seed 3:** `cases-at-once = "auto"` under `[tool.purba]` (project error, exit 4).
  - A: `pyproject.toml project error: cases-at-once in [tool.purba] must be a whole number of 1 or more, not "auto": write cases-at-once = 4`
  - B: `pyproject.toml project error: cases-at-once under [tool.purba] must be a whole number of 1 or more, not "auto": purba has no "auto"; write cases-at-once = 4`

Each rater read `MEANING.md`, the same file as in #1854, and then `LINES.md`. The prompt is in `RATER_PROMPT.md`. `blind.sh` wrote each rater's folder, under `blind/`, and the draw, in `KEY.txt`.

## Means

```text
criterion 8      A              B
seed 2           3/4/3  3.33    4/5/5  4.67
seed 3           4/3/4  3.67    4/4/5  4.33
```

`scores.txt` holds each score after the draw is undone, and `means.txt` the means.

## What the raters found

- **B scored above A on each seed, for each rater, except seed 3 of rater 1, where both scored 4.**
- **On seed 2, B's fix covers both readings of 0.** Each rater said so. Each rater found that A sends a tester who typed 0 for "off" to 4.
- **On seed 2, B does not say that 1 is the default.** Each rater found it. Round 0 chose these words, because with `cases-at-once = 4` under `[tool.purba]`, a run without the flag runs 4 cases at once. Raters 1 and 3 found that no line tells a tester who meant 0 as "no limit" that purba has no such value.
- **On seed 2, B's "4 to run 4 at once" leaves out the word "cases".** Rater 3.
- **On seed 3, `purba has no "auto"` stops a tester from trying another spelling.** Each rater said so. Rater 1 found that the rule already rules `auto` out, and scored both versions 4.
- **No line says why 4, and no line of seed 3 gives a line number in `pyproject.toml`.** Each rater found both.
- **The lines of seed 2 start with `purba:`, and the lines of seed 3 with `pyproject.toml`.** Each rater found it. A and B share it.
- **"under" and "in" `[tool.purba]` tell the same.** Raters 1 and 3.
- **No line says that the cap holds for one module** (rater 1). **No line explains its exit code** (raters 1 and 2). **No line tells whether `"4"`, with quotes, is taken** (rater 2). **The colons of each line chain, so the fix is slow to find** (rater 1).

## Departures from the steps of a rating

[A form that a tester meets is rated blind before it is decided, L40-L48](https://github.com/kalonji-tools/purba/blob/4c36a63e/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L40-L48) lists the steps.

- **Step 2: no prototype runs a line.** Each line is written. The person chose it in round 0.
- **Steps 3 and 6: no test is ported, and no rater seeds a failure.** Each seed is written.
- **Step 7: no form of another runner stands beside A and B.** pytest-xdist reads `-n 0` as off ([`plugin.py` L443 at v3.9.0](https://github.com/pytest-dev/pytest-xdist/blob/v3.9.0/src/xdist/plugin.py#L443)) and takes `-n auto` ([L136-L137](https://github.com/pytest-dev/pytest-xdist/blob/v3.9.0/src/xdist/plugin.py#L136-L137)), so it prints no line for either seed. The person chose no anchor in round 0.
- **The first draw gave X = A to each rater, so `blind.sh` drew again, once.** The second draw gave X = A to raters 1 and 2, and X = B to rater 3.
- **On seed 3, B changes two things:** it adds `purba has no "auto"`, and it says `under` for `in`. The score does not tell which change moved it. Raters 1 and 3 found that `under` and `in` tell the same.
- **A scored lower here than in #1854:** 3.33 beside 4.67 on seed 2, and 3.67 beside 5.00 on seed 3. Each rating scores two versions side by side, and in #1854 A stood beside lines that gave no fix.

## Files

- `blind.sh`: writes `blind/rater1/` to `blind/rater3/` and `KEY.txt`.
- `RATER_PROMPT.md`: the prompt of each rater.
- `KEY.txt`: the draw.
- `blind/`: each rater's folder, with the scratch files of `_review/`.
- `ratings/`: each rater's report, as it came back.
- `scores.txt`, `means.txt`: the scores and their means.
