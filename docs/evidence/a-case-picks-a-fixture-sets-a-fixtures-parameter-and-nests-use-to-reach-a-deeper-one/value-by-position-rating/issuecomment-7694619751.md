## Resolved

**The records name the check `value-by-position`, and the line of a case that passes its inputs by position names each key. The person picked both on 2026-12-14.** On criterion 8, which the spec puts first, the line that names each key holds the top mean, 5.00. The name `value-by-position` holds the top mean on criterion 9, 4.00. Each version changed one thing of the sketch, so the raters scored each change alone. No rater scored the two changes together as one form.

The two lines of the pick, put together from the two versions; no run printed them together:

```text
[value-by-position] use(incomplete_frame, …) gives 1 value by position; name it: simulate=… (line 183)
[value-by-position] enable_no_frame_available passes 2 inputs by position: name each: writer=…, incomplete_frame_context=…
```

5 is best. Each cell is the mean of the three raters, then each rater's score. Criterion 8 comes first.

| criterion | pytest | oxitest | the sketch | a second name | a line of a case that names each key |
|---|--:|--:|--:|--:|--:|
| **8, what the line tells** | 2.67 (3 · 2 · 3) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 9, letting a case run on purpose | 2.33 (2 · 2 · 3) | 1.67 (2 · 1 · 2) | 3.33 (3 · 3 · 4) | 4.00 (4 · 4 · 4) | 3.33 (3 · 3 · 4) |

A round compares only with itself.

- **The sketch, strong:** the run refuses each seed before the case runs, and the line of `use(…)` names the key to write (3 of 3).
- **The sketch, weak:** the line of a case says only "name each", so the tester opens the test to learn the names (3 of 3). `parameter-by-position` reads as a rule about the parameters of the test's `def` (3 of 3).
- **A second name, strong:** `value-by-position` repeats the line's own words, so a suppression names what it lets pass (3 of 3).
- **A line of a case that names each key, strong:** each line lists the exact `name=…` to write, in the order of the test's parameters (3 of 3).
- **A line of a case that names each key, weak:** a case with 5 values for 4 parameters lists 4 names, and no "(takes 4)" as the line of `use(…)` gives (rater 2).
- **pytest:** nothing marks a value by position, and a swap shows only through the failure that it causes (3 of 3).
- **oxitest:** each seed passed with no line, and no text lets a case run with a reason (3 of 3).

Each rater found with `diff` that the three versions run one runner, so each knew which change it scored (3 of 3).

Found, and about the runner, not a form:

- No line of a refusal says that the check can be suppressed, or how (3 of 3), as [How do raters who know nothing of the design score the names in brackets of the six strict checks of fixtures?](https://github.com/kalonji-tools/purba/issues/1461#issuecomment-7628619306) found too.
- A suppression above the `case(…)` that the refusal names is ignored, with no line (raters 1 and 3). [The record of a suppression, L63](https://github.com/kalonji-tools/purba/blob/0c7fc264/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L63) already makes a `suppress[…]` above no test a fault.
- Under a suppression, a value by position after the last parameter is dropped, with no line (rater 2). A call would raise.

The port of `test_activation.py` picks one of two fixtures in each case, and sets no parameter. So the prompt gave each rater a fixture with a parameter to paste for seed 1, as [the spec's step 5](https://github.com/kalonji-tools/purba/issues/1526) says.

The [scores, strong and weak points, and faults](https://github.com/kalonji-tools/purba/blob/65daae96/prototypes/1015-form/rating-1526/README.md), each rater's scores ([1](https://github.com/kalonji-tools/purba/blob/65daae96/prototypes/1015-form/rating-1526/ratings/rater1_scores.md), [2](https://github.com/kalonji-tools/purba/blob/65daae96/prototypes/1015-form/rating-1526/ratings/rater2_scores.md), [3](https://github.com/kalonji-tools/purba/blob/65daae96/prototypes/1015-form/rating-1526/ratings/rater3_scores.md)), [the prompt](https://github.com/kalonji-tools/purba/blob/65daae96/prototypes/1015-form/rating-1526/ratings/RATER_PROMPT.md) and [the ports](https://github.com/kalonji-tools/purba/tree/65daae96/prototypes/1015-form/rating-1526/benchmark) are on the branch `proto/1526-value-by-position` at `65daae96`.

[Write the records of use, case and the bases of a stock as pieces of the kit](https://github.com/kalonji-tools/purba/issues/1527) writes the name and the two lines into the records.

Assisted-by: Claude:claude-opus-5-5
