## Resolved

**Yes, for a check in the practice tier, on a line of its own under the line of the check: `a test can suppress it above its first decorator: # purba: suppress[<check>] <reason>`, or `above its def` when the test has no decorator.** The person decided this on 2026-12-14, in three rounds on this issue, after two blind ratings: of [where the line tells it](https://github.com/kalonji-tools/purba/issues/1541#issuecomment-7700645764), and of [the words that say where the suppression goes](https://github.com/kalonji-tools/purba/issues/1543#issuecomment-7701774604).

```
   ! enable_no_frame_available refused   tests/test_activation.py:176
       [value-by-position] enable_no_frame_available passes 2 inputs by position: name each: writer=…, incomplete_frame_context=…
       a test can suppress it above its first decorator: # purba: suppress[value-by-position] <reason>
```

The lines are those of the rated form ([the runs of each seed, L87-L90](https://github.com/kalonji-tools/purba/blob/e1ffab67/prototypes/1015-form/rating-1543/ratings/seeds.txt#L87-L90)). On `main`, the words go under the line `<file>::<test> project error: [<check>] <words>`.

1. **Only a check in the practice tier gets the words.** A check that is never suppressed gets none, and nor does a reason with no name. A line that names two such checks gets one line of words for each.
2. **The words sit on a line under the line of the check,** indented by four spaces. This form scored 4.00 on letting a case run on purpose (4 · 4 · 4), the top mean of four forms, as the words at the end of the line did.
3. **The words name the site.** "above its first decorator" scored 5.00 (5 · 5 · 5), as "above line <N>" did. Each rater put the comment right at the first try.

The options that the person rejected:

- **No words, as on `main`.** It scored 2.33, as pytest did.
- **The words at the end of the line, after `; `.** It scored 4.00. Its line of the first seed is 214 characters long (3 of 3).
- **The words once in a run, under the count line.** It scored 3.33. The tester fills in the name, and the line names no test (3 of 3).
- **"above its def".** It scored 3.00. Each rater put the comment between the decorator and the `def` (3 of 3), and the runner refused the file, as `main` does.
- **"above line <N>".** It scored 5.00. The number is right only for the file as it was (3 of 3, unprobed).

The costs that the person accepted:

- **The fault of a suppression above no test does not say where the suppression goes** (3 of 3), and it blocks each test of the module. The person kept this as a cost, with no issue of its own.
- **The words name only a test's site.** A module's `suppress-module[…]` goes unnamed.
- **For a file left in the tree, the words offer a suppression where the fix is to write the file under the case's temporary directory** (2 of 3).
- **Each refused or failed case gets one more line** (3 of 3).

Not checked:

- The words on `main`'s own report. Both ratings ran the prototype runner.
- A test with two decorators. Each test of the ports carries one.

## What comes next

- [Write the record that the refused line of a check in the practice tier says where a test suppresses it](https://github.com/kalonji-tools/purba/issues/1545) writes 1 to 3 into a record.
- [The record of a suppression lets a test's suppression sit between its decorator and its def, where main refuses it](https://github.com/kalonji-tools/purba/issues/1544): [the record of a suppression, L48](https://github.com/kalonji-tools/purba/blob/10a428fc/docs/decisions/a-suppression-is-an-outcome-and-not-a-switch.md?plain=1#L48), says that a suppression may sit directly above the `def`, where `main` refuses it.

Assisted-by: Claude:claude-opus-5-5
