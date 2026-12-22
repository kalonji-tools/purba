> ⚠️ **Superseded in part, 2026-12-15.** Two spans died: the line of a case in the first sentence, and "Raters 1 and 2 did not cite the sheet". [The replacement](https://github.com/kalonji-tools/purba/issues/1554#issuecomment-7750587195) replaces them.

> ⚠️ **Breach C6 of [post pass 1](https://github.com/kalonji-tools/purba/pull/1565#issuecomment-7748343895), 2026-12-15.** "(confirmed by a fresh probe)" links no probe, and `redteam.txt` does not check the table of the rules sheet. Its `--seed` check ran on seed 3 alone.

## Resolved

**A line of a case that leaves out an input, unpacks its inputs, gives a key that its test does not take, or is a case of a test of another module names the line of the name that binds the case, after the name of the case. The line of an input left out ends with `give <input>=… in <case>`. The line of a key ends with a near name, `did you mean <input>?`, or, where no name is near, with each input of the test, `<test> takes <input>, …`. The line of `computed-expected` in a case and the line of a case that a default blocks keep `main`'s words. The line of a case of another module names the module as its import names it. The person picked these words, the version "both", on 2026-12-15.** On criterion 8, the only criterion, "both" holds the top mean on each of the seven seeds, 5.00 on each, from each rater. "Where" ties it on seeds 2 and 7, where the way out changes no line, and each version ties on seeds 5 and 6, where no version changes a line.

The lines of the pick, as the version "both" printed them:

```text
login_required_delete (line 95) gives no path, an input of test_login_required with no default: give path=… in login_required_delete
format_level_twice (line 50) unpacks its inputs with **: name each input, as case(test_format, message=…, format=…, expected=…, writer=…)
exists_required_update (line 125) gives no path, an input of test_exists_required with no default: give path=… in exists_required_update
exists_required_update (line 125) gives pth, which is no input of test_exists_required: did you mean path?
format_no_field (line 43) gives level, which is no input of test_format: test_format takes message, format, expected, writer
[computed-expected] format_message gives expected the value "Message: {}\n".format("a") (line 41), and an expected value is a literal
format_message  blocked: test_format keeps a default beside its cases
[case-of-another-module] format_question (line 4) is a case of test_format, a test of the module test_add_option_format: a case sits in the module of its test, so move it beside test_format
```

The runner of the prototype prints each line in its own layout. It puts each fault of a case on a line of its own, where `main` joins them by `; ` on one line, and it names a case by its name, where `main` names it by its id. In each version, the heading of a refused case gives no file and line, as `main` gives none.

5 is best. Each cell is the mean of the three raters, then each rater's score. "Not scored" marks a seed that the spec does not score in pytest or oxitest.

| seed | pytest | oxitest | the sketch | where | way out | both |
|---|--:|--:|--:|--:|--:|--:|
| 1, a case leaves out `path` | 3.33 (3 · 3 · 4) | 4.00 (4 · 4 · 4) | 4.33 (4 · 4 · 5) | 4.67 (5 · 4 · 5) | 4.67 (4 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 2, a case unpacks a dict with `**` | not scored | not scored | 4.67 (4 · 5 · 5) | 5.00 (5 · 5 · 5) | 4.67 (4 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 3, a case gives `pth` for `path` | 3.33 (3 · 3 · 4) | 4.00 (4 · 4 · 4) | 3.67 (3 · 4 · 4) | 4.00 (4 · 4 · 4) | 4.67 (4 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 4, a case also gives `level` | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 3.67 (3 · 4 · 4) | 4.00 (4 · 4 · 4) | 4.67 (4 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 5, an expected value is a call | not scored | not scored | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 6, `test_format` keeps a default | not scored | not scored | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 7, a case of `test_format` in another module | not scored | not scored | 4.67 (4 · 5 · 5) | 5.00 (5 · 5 · 5) | 4.67 (4 · 5 · 5) | 5.00 (5 · 5 · 5) |

A round compares only with itself.

- **The sketch, strong:** each line names the case, its test and the fault, and only that case is refused, so the other 31 run (3 of 3).
- **The sketch, weak:** no line of seeds 1 to 4 and 7 gives a location, seed 3 prints two faults for one misspelled key, and seed 4 does not list the inputs of the test (3 of 3).
- **Where, strong:** each line of seeds 1 to 4 and 7 gives the line of the case, and rater 2 checked each number.
- **Way out, strong:** seed 3 says `did you mean path?`, seed 4 lists the inputs of the test, and seed 1 says `give path=…` (3 of 3).
- **Both, strong:** each line gives a location and what to change (3 of 3).
- **pytest and oxitest:** one error stops the whole run (3 of 3). pytest names the test and gives no line, and a row that drops its one value is no case, so the run passes 31 with exit 0 (raters 1 and 2). oxitest gives the line of the case in Python's traceback, and names no test (3 of 3).

Each rater found with `diff` that the four versions differ only in the words of the runner, so each knew which change it scored (3 of 3).

**The person kept the scores of a flawed rules sheet.** The rules sheet of the prototype, the same in each version, says that a misspelled or missing input gets a hint (confirmed by a fresh probe). So the sketch and "where", which print no hint, break their own sheet, and rater 3 said so. Raters 1 and 2 did not cite the sheet, and they too scored the versions with a hint higher on seeds 3 and 4.

**The person kept the rated words where a version leaves a gap:**

- One misspelled key gives two faults, `gives no path` and `gives pth` (raters 1 and 3). `main` joins each fault of a case on one line ([the record of a case, L108](https://github.com/kalonji-tools/purba/blob/f8b65c58/docs/decisions/a-case-picks-a-fixture-sets-a-fixtures-parameter-and-nests-use-to-reach-a-deeper-one.md?plain=1#L108)).
- The line of a case is the first line of the case, and a key may sit on a later line (rater 2, confirmed by a fresh probe). The line of a case that unpacks a dict is that of `case(…)`, and not that of the dict (rater 3).
- The error of a test that keeps a default gives no line of the default, and only the heading of the test gives the line of its `def` (3 of 3). That line is no line of this rating.

The pull request of this issue puts the first two gaps in the Downside of the record of a case, and the third in the Downside of the record of a test with cases. Since "both" holds 5.00 on each seed, the person filed no issue to rate them.

Found, and about the prototype, not a form:

- The rules sheet says that a refused case prints `python run.py --seed N file`, and no refused case of seeds 1 to 4 prints it. It says that seven checks put a name in brackets, and its table holds neither `computed-expected` nor `case-of-another-module` (confirmed by a fresh probe).
- The error of seed 6 says `refused`, and the count gives `0 refused · 6 blocked · 1 project error`. The case of seed 7 counts as no case (3 of 3).

The [scores, strong and weak points, and faults](https://github.com/kalonji-tools/purba/blob/bb38b4ed/prototypes/1015-form/rating-1554/README.md), each rater's scores ([1](https://github.com/kalonji-tools/purba/blob/bb38b4ed/prototypes/1015-form/rating-1554/ratings/rater1_scores.md), [2](https://github.com/kalonji-tools/purba/blob/bb38b4ed/prototypes/1015-form/rating-1554/ratings/rater2_scores.md), [3](https://github.com/kalonji-tools/purba/blob/bb38b4ed/prototypes/1015-form/rating-1554/ratings/rater3_scores.md)), [the prompt](https://github.com/kalonji-tools/purba/blob/bb38b4ed/prototypes/1015-form/rating-1554/ratings/RATER_PROMPT.md), [the seeds](https://github.com/kalonji-tools/purba/blob/bb38b4ed/prototypes/1015-form/rating-1554/ratings/seed.py) and [the probe](https://github.com/kalonji-tools/purba/blob/bb38b4ed/prototypes/1015-form/rating-1554/ratings/redteam.txt) are on the branch `proto/1554-case-lines` at `bb38b4ed`. The ports are those of [the rating of a test with cases that keeps no default](https://github.com/kalonji-tools/purba/tree/bb38b4ed/prototypes/1015-form/rating-1457/benchmark).

The pull request of this issue makes `main` print the picked words, checks them in `tests/case_refused.bats` and `tests/strictness.bats`, and writes them and each gap into the records.

Assisted-by: Claude:claude-opus-5-5


