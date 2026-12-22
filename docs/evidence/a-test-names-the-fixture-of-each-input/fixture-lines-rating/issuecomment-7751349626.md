> ⚠️ **Breach C4 of [post pass 1](https://github.com/kalonji-tools/purba/pull/1567#issuecomment-7752324332), 2026-12-16.** "The spec names neither `open` nor `checkpoint`" is false. The spec names both, and gives neither a way out.

## Resolved

**An async fixture, and a fixture that gives a coroutine, name the file and line of the fixture's function after its name. A method of a stock that gives a coroutine names the file and line of the method after `<stock>.<method>`, and ends with what to change: `make <method> return the value`, or, for `discard` and `restore`, `make <method> do its work with no coroutine`. A key that a fixture does not take ends with a near parameter, `did you mean <parameter>?`, or, where none is near, with each parameter, `<fixture> takes <parameter>, …`, or with `<fixture> takes no parameter`. The line of `stock-parameter-set` ends with `give each value a stock of its own, as a subclass of <stock>`. The line of a deeper fixture that yields and the line of a value by position keep `main`'s words, and the faults that one case meets join by `; ` in the order of the walk. The person picked these words, the version "both", on 2026-12-15.** On criterion 8, the only criterion, "both" holds the top mean on each of the nine seeds. "Way out" ties it on seeds 5 to 9, "where" ties it on seeds 1, 2, 8 and 9, and each version ties on seeds 8 and 9, where no version changes a line.

The lines of the pick, as the version "both" printed them ([`redteam.txt` L37-L69](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/ratings/redteam.txt?plain=1#L37-L69), each fourth line), where `main` says "purba" for "the runner":

```text
client at tests/flaskr/test_blog.py:52, the fixture of client, is async, and the runner runs no async fixture yet: make client a sync function
client at tests/flaskr/test_blog.py:56, the fixture of client, gave a coroutine, and the runner runs no async fixture yet: make client return the value
App.sample at tests/flaskr/test_blog.py:34 gave a coroutine, and the runner runs no async method yet: make sample return the value
App.discard at tests/flaskr/test_blog.py:44 gave a coroutine, and the runner runs no async method yet: make discard do its work with no coroutine
use(client, …) gives ap, which is no parameter of client (line 93): did you mean app?
[stock-parameter-set] use(App, …) sets config, a parameter of the stock App (line 137): give each value a stock of its own, as a subclass of App
[value-by-position] use(App, …) gives 1 value by position; name it: config=… (line 137); [stock-parameter-set] use(App, …) sets config, a parameter of the stock App (line 137): give each value a stock of its own, as a subclass of App
database, the fixture of client through client → App, yields at tests/flaskr/test_blog.py:25, and the runner runs nothing after a yield: return the value, or make database a class of Samples and Fingerprints, with the rest in discard
[value-by-position] use(client, …) gives 1 value by position; name it: app=… (tests/flaskr/fixtures.py:70)
```

The spec says that the line of seed 7 reads the same in each version. Its second fault is the line of seed 6, so in "way out" and "both" it ends with the way out of seed 6 too.

No seed showed `open`, `checkpoint`, `fingerprint` or `restore` giving a coroutine, so their words are unrated. They follow the spec: `fingerprint` ends as `sample` does, `restore` as `discard` does, and a fingerprint after `restore` says `gave a coroutine after restore` ([`run.py` L2448](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/forms/both/run.py#L2448), [L3000](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/forms/both/run.py#L3000)). The spec names neither `open` nor `checkpoint`, and the prototype ends each as `sample` does.

The runner of the prototype prints each line in its own layout. It prints the faults of the walk, seeds 1 and 5 to 9, as a refusal of the case or of the test ([`run.py` L3565](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/run.py#L3565), [L3620](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/run.py#L3620)), and seeds 2 to 4 as a project error ([L2831-L2839](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/run.py#L2831-L2839)). `main` prints each as a project error.

5 is best. Each cell is the mean of the three raters, then each rater's score. "Not scored" marks a seed that the spec does not score in pytest or oxitest.

| seed | pytest | oxitest | the sketch | where | way out | both |
|---|--:|--:|--:|--:|--:|--:|
| 1, `client` is async | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 2, `client` gives a coroutine | 2.33 (3 · 2 · 2) | 2.00 (2 · 2 · 2) | 3.67 (4 · 4 · 3) | 4.67 (5 · 5 · 4) | 3.67 (4 · 4 · 3) | 4.67 (5 · 5 · 4) |
| 3, `App.sample` gives a coroutine | 2.67 (3 · 2 · 3) | 2.00 (2 · 2 · 2) | 2.67 (3 · 3 · 2) | 3.67 (4 · 4 · 3) | 3.67 (4 · 4 · 3) | 4.67 (5 · 5 · 4) |
| 4, `App.discard` gives a coroutine | 3.00 (3 · 3 · 3) | 2.67 (3 · 2 · 3) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) |
| 5, `use(client, ap=…)` | 3.33 (3 · 3 · 4) | no fault (3 of 3) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 6, `use(App, config=…)` | not scored | not scored | 3.67 (3 · 4 · 4) | 3.67 (3 · 4 · 4) | 4.67 (4 · 5 · 5) | 4.67 (4 · 5 · 5) |
| 7, `use(App, {…})` | not scored | not scored | 3.33 (3 · 3 · 4) | 3.33 (3 · 3 · 4) | 4.33 (4 · 4 · 5) | 4.33 (4 · 4 · 5) |
| 8, `database` yields | not scored | not scored | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |
| 9, `use(client, use(App))` in another file | not scored | not scored | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) |

A round compares only with itself.

- **The sketch, weak:** no line of seeds 1 to 4 gives a location, seeds 3 and 4 do not say what to change, seed 5 names no near parameter, and seed 6 does not say what to do instead (3 of 3).
- **Where, strong:** each line of seeds 1 to 4 gives the line of the `def` (3 of 3), and rater 2 checked each number.
- **Way out, strong:** each line says what to change (3 of 3). **Weak:** no line of seeds 1 to 4 gives a location (3 of 3).
- **Both, strong:** each line gives a location and what to change (3 of 3).
- **pytest:** seeds 2 and 3 fail at the test or the fixture that took the coroutine, 11 of 12 items of seed 1 fail on pytest's own assert, and seed 4 passes 32 with exit 0 and leaves 12 database files (3 of 3). The locals of a traceback name `open_client` or `load_data` (3 of 3).
- **oxitest:** it calls a plain `def` that returns a coroutine an async fixture, its way out points at the test, no line gives a location, and seed 4 passes with exit 0 (3 of 3). Seed 5 is no fault, since oxitest finds a fixture by its type (3 of 3).

Each rater found with `diff` that the four versions differ only in the words of the runner, so each knew which change it scored (3 of 3).

**The person kept the rated words of `stock-parameter-set`, which are half of the fix.** Rater 1 followed them: with `test_create` on a subclass of `App`, `client` and `auth` still take `App`, and `count == 2` reads 1 ([rater 1, L58](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/ratings/rater1_scores.md?plain=1#L58)). A fresh probe gives the same failure ([`redteam.txt` L19-L26](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/ratings/redteam.txt?plain=1#L19-L26)), and the run passes once `client` takes the subclass too ([L27-L32](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/ratings/redteam.txt?plain=1#L27-L32)). The pull request of this issue puts this gap in the Downside of [the record that gives `stock-parameter-set` its kind](https://github.com/kalonji-tools/purba/blob/99deeb05/docs/decisions/purba-checks-a-stocks-undo-gives-each-case-a-temporary-directory-of-its-own-and-watches-the-tree.md?plain=1#L81).

Found, the same in each version:

- `database, the fixture of client through client → App` names `client` twice ([rater 2, L92](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/ratings/rater2_scores.md?plain=1#L92)), and reads as if `database` were the fixture of `client` ([rater 3, L100](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/ratings/rater3_scores.md?plain=1#L100)).
- No version names the async function that a fixture calls, `open_client`, `load_data` or `close_database` (raters 2 and 3).
- The two faults of seed 7 share one long line (raters 1 and 2).

Found, about the prototype, not a form:

- A fixture or a method of a stock that gives a coroutine marks its case `!`, says "project error", counts it twice, `12 refused · 0 blocked · 12 project errors`, and prints a line that repeats the random seed (3 of 3, [`redteam.txt` L13-L18](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/ratings/redteam.txt?plain=1#L13-L18)).
- The rules sheet names a project error only for an undo that raises and for a suppression that suppresses nothing, and lists no async fixture (raters 1 and 2). It promises a hint for a misspelled input, which the sketch and "where" do not print (rater 2, [`redteam.txt` L8-L12](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/ratings/redteam.txt?plain=1#L8-L12)).
- oxitest keeps the temporary directories of a fixture whose downstream fixture fails (raters 1 and 2).

The [scores, strong and weak points, and faults](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/README.md), each rater's scores ([1](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/ratings/rater1_scores.md), [2](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/ratings/rater2_scores.md), [3](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/ratings/rater3_scores.md)), [the prompt](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/ratings/RATER_PROMPT.md), [the seeds](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/ratings/seed.py) and [the probe](https://github.com/kalonji-tools/purba/blob/9a30fdfa/prototypes/1015-form/rating-1558/ratings/redteam.txt) are on the branch `proto/1558-async-key-lines` at `9a30fdfa`. The ports are those of [the rating of a test with cases that keeps no default](https://github.com/kalonji-tools/purba/tree/9a30fdfa/prototypes/1015-form/rating-1457/benchmark).

The pull request of this issue makes `main` print the picked words, checks them in `tests/use_refused.bats` and `tests/strictness.bats`, and writes them and the gap into the records.

Assisted-by: Claude:claude-opus-5-5
