## Resolved

**"python" holds the top mean on seeds 1 to 5: 5.00 on seeds 1, 2, 3 and 5, and 4.67 on seed 4. "own" ties it there, and holds 2.33 on seed 6, where its way out turns Python's wrong guess into an order. "python" holds 3.33 on seed 6, as pytest does. "main", the words of `main`, holds 3.33 to 4.00, and holds 4.00 on seed 6.** The three versions run one runner and one port, and differ only in the words of an exception.

The rating is [`proto/1561-did-you-mean` at `3557256e`](https://github.com/kalonji-tools/purba/tree/3557256e/prototypes/1015-form/rating-1561): [the prompt](https://github.com/kalonji-tools/purba/blob/3557256e/prototypes/1015-form/rating-1561/ratings/RATER_PROMPT.md), [the ported tests](https://github.com/kalonji-tools/purba/tree/3557256e/prototypes/1015-form/rating-1457/benchmark), and the scores of [rater 1](https://github.com/kalonji-tools/purba/blob/3557256e/prototypes/1015-form/rating-1561/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/3557256e/prototypes/1015-form/rating-1561/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/3557256e/prototypes/1015-form/rating-1561/ratings/rater3_scores.md).

A round compares only with itself.

5 is best. Each cell is the mean of the three raters, then each rater's score.

| seed | pytest | oxitest | main | python | own |
|---|--:|--:|--:|--:|--:|
| 1, a fixture that raises | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 2, a stock's `sample` that raises | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 3, the act raised a `NameError` | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 4, a file whose import raised | 5.00 (5 · 5 · 5) | 2.00 (2 · 2 · 2) | 3.67 (4 · 4 · 3) | 4.67 (5 · 5 · 4) | 4.67 (5 · 5 · 4) |
| 5, a raise with a note | 5.00 (5 · 5 · 5) | 2.00 (2 · 2 · 2) | 3.33 (4 · 3 · 3) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 6, a suggestion that points the wrong way | 3.33 (3 · 3 · 4) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 3.33 (3 · 3 · 4) | 2.33 (2 · 2 · 3) |

Each rater found with `diff` or `md5` that the three versions differ only in `run.py` (3 of 3). So each rater knew which change it scored. Raters 1 and 2 drew the same letters.

The strong and the weak points, as the raters wrote them. A ✓ marks a claim that [the probes](https://github.com/kalonji-tools/purba/blob/3557256e/prototypes/1015-form/rating-1561/ratings/redteam.txt) confirm.

- **python**: seeds 1 to 4 give Python's suggestion, and seed 3 gives the suggestion of a `NameError`, which pytest drops (3 of 3) ✓. Seed 5 keeps the note (3 of 3) ✓. Seed 6 carries the wrong guess `Did you mean: 'patch'?` (3 of 3).
- **own**: `write test_client, not test_clint` is the most direct way out on seeds 1 to 4 (3 of 3). On seed 6, `write patch, not fetch` is an order: each rater followed it, and the run passes 32 with exit 0, with a check that reads a `405 Method Not Allowed` page (3 of 3) ✓.
- **main**: each line names what raised, its type and where (3 of 3). No line says what to change, and seed 5 drops the note (3 of 3) ✓. Nothing misleads on seed 6 (3 of 3).
- **pytest**: each raise shows its source, its line, the suggestion of an `AttributeError` or an `ImportError`, and the note (3 of 3). A fixture's raise prints 12 times, about 200 to 272 lines, and seed 4 stops the run (3 of 3).
- **oxitest**: a fixture's raise prints no type, file or line, and seed 5 prints only `'DATABSE'` (3 of 3).

Faults of the runner, not of a version: the line of a refused file gives no line number ✓, a raise in the act counts as `failed` though the rules sheet calls a failure the code's, and the check lines say `⊘ … blocked` while the count line says `0 blocked` ✓. [The README](https://github.com/kalonji-tools/purba/blob/3557256e/prototypes/1015-form/rating-1561/README.md) lists each fault, with the raters who named it.

Two changes after the spec was agreed: seed 3 writes `clinet` for `client`, as Python suggests nothing for the spec's first seed, `auht` for `auth` ✓; and "python" keeps the name of the type that `main` prints. The spec says both. The raters ran `266f92c2`, where the helper of "python" and "own" replaced the runner's helper of a near name; `3557256e` renames it, and each seed prints the same.

Unchecked: no seed rates `Did you forget to import`, a message of several lines, a type of a module other than `builtins`, or a `SyntaxError`.

## What comes next

The person picks "python", and keeps Python's wrong guess as a Downside. [Print the suggestion and the notes that Python gives an exception, in each line of a raise](https://github.com/kalonji-tools/purba/issues/1572) makes `main` print these words. The record of a failure's kind replaces the line that links this issue with that Downside.

Assisted-by: Claude:claude-opus-5-5
