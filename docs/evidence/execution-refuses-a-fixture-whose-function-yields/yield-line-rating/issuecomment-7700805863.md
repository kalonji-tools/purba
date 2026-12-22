## Resolved

**The line of a fixture that yields names the line of the `yield`, and its way out names the bases of a stock. Each line of an undo that raises names the frame that raised, on a line under it. The person picked both on 2026-12-14.** On criterion 8, the only criterion, the bases hold the top mean on the fixture that yields, 4.67. The location holds the top mean on each undo that raises, 5.00, as pytest does. Each version changed one thing of the sketch, so the raters scored each change alone. No rater scored the two changes together as one form.

The lines of the pick, put together from the two versions; no run printed them together:

```text
app, the fixture of client through client, yields at tests/flaskr/test_blog.py:35, and the runner runs nothing after a yield: return the value, or make app a class of Samples and Fingerprints, with the rest in discard

⚠ project error: App.discard raised FileNotFoundError: [Errno 2] No such file or directory: '…'
      raised in discard() at tests/flaskr/test_blog.py:43
⚠ project error: UsersDb.restore raised OperationalError: no such table: user
      raised in restore() at tests/flaskr/test_blog.py:46
⚠ project error: UsersDb.fingerprint raised RuntimeError: seeded after restore
      raised in fingerprint() at tests/flaskr/test_blog.py:51
⊘ test_update  blocked: test_create (tests/flaskr/test_blog.py:171) left UsersDb unchecked
```

The runner of the prototype names itself "the runner" in each of its lines, so the records say "purba" in its place.

5 is best. Each cell is the mean of the three raters, then each rater's score. "No fault" marks a seed that ran with no fault in that version.

| seed | pytest | oxitest | the sketch | where | the bases |
|---|--:|--:|--:|--:|--:|
| 1, a fixture that yields | no fault | no fault | 3.67 (4 · 4 · 3) | 4.33 (5 · 4 · 4) | 4.67 (5 · 5 · 4) |
| 2, a `discard` that raises | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) |
| 3, a `restore` that raises | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) |
| 4, a fingerprint that raises after `restore` | 5.00 (5 · 5 · 5) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) |

A round compares only with itself.

- **The sketch, strong:** each undo line names the stock, the method and the exception type, the run exits 1, and the blocked line names the case that left the stock unchecked (3 of 3).
- **The sketch, weak:** no line gives a location, so the tester reads a `discard` with two identical `os.unlink` calls to find the one that raised (3 of 3). "The fixture of a stock" sends the tester to the rules (3 of 3).
- **Where, strong:** each line gives the file and line of the `yield`, or of the raise, and each points at that statement (3 of 3).
- **The bases, strong:** the way out names the bases and where the code after the `yield` goes, the shape of the port's own stock, which passes (3 of 3).
- **pytest:** each cleanup fault shows the source with `>` at the statement that raised, and exits 1 (3 of 3). Seed 2 printed 355 lines, the source once for each of 12 tests (3 of 3).
- **oxitest:** a fixture that yields runs its cleanup (3 of 3). A cleanup that raises prints a notice after `32 passed`, with no exception type and no line, and the run exits 0 (3 of 3).

Each rater found with `diff` that the three versions differ only in two printed lines, so each knew which change it scored (3 of 3).

**The person kept the rated words where each version shares a fault.** Each record lists its fault in its Downside, and no new words were rated:

- `app, the fixture of client through client` and `app, the fixture of app` read badly where an input and its fixture share a name (3 of 3). It is the shape of [the record of a fixture that yields, L54](https://github.com/kalonji-tools/purba/blob/78a647e0/docs/decisions/execution-refuses-a-fixture-whose-function-yields.md?plain=1#L54).
- `RuntimeError: seeded after restore` runs purba's words into the message of the exception (3 of 3).

Found, and about the runner, not a form:

- Seed 1 prints one refusal line for each route to the fixture that yields: 25 lines for one `yield` in 12 cases (3 of 3, confirmed by a fresh probe). [Refuse a fixture that yields or is async, a value by position in `use(…)`, and a key that a fixture does not take](https://github.com/kalonji-tools/purba/issues/1539) builds that refusal.
- "Return the value" passes, and drops the cleanup with no line (rater 3, confirmed by a fresh probe).

oxitest has no `Checkpoints` and no fingerprint, and pytest has no fingerprint. So each rater wrote the nearest fault of its own for oxitest on seeds 2 to 4, and for pytest on seed 4, and said what it wrote.

The [scores, strong and weak points, and faults](https://github.com/kalonji-tools/purba/blob/5e7282d4/prototypes/1015-form/rating-1534/README.md), each rater's scores ([1](https://github.com/kalonji-tools/purba/blob/5e7282d4/prototypes/1015-form/rating-1534/ratings/rater1_scores.md), [2](https://github.com/kalonji-tools/purba/blob/5e7282d4/prototypes/1015-form/rating-1534/ratings/rater2_scores.md), [3](https://github.com/kalonji-tools/purba/blob/5e7282d4/prototypes/1015-form/rating-1534/ratings/rater3_scores.md)), [the prompt](https://github.com/kalonji-tools/purba/blob/5e7282d4/prototypes/1015-form/rating-1534/ratings/RATER_PROMPT.md) and [the seeds](https://github.com/kalonji-tools/purba/blob/5e7282d4/prototypes/1015-form/rating-1534/ratings/seed.py) are on the branch `proto/1534-undo-lines` at `5e7282d4`. The ports are those of [the rating of a test with cases that keeps no default](https://github.com/kalonji-tools/purba/tree/5e7282d4/prototypes/1015-form/rating-1457/benchmark).

The pull request of this issue writes the picked words into [the record of a fixture that yields](https://github.com/kalonji-tools/purba/blob/78a647e0/docs/decisions/execution-refuses-a-fixture-whose-function-yields.md) and [the record of the undo](https://github.com/kalonji-tools/purba/blob/78a647e0/docs/decisions/fixtures-undoes-stocks-in-reverse-order-and-a-stocks-method-that-raises-is-a-project-error.md), and each shared fault into the Downside of its record.

Assisted-by: Claude:claude-opus-5-5
