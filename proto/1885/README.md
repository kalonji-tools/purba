# A blind rating of the line about an exception that CPython ignored

The issue is [#1885](https://github.com/kalonji-tools/purba/issues/1885). This branch starts at `041fe17c`, and is never merged.

## The prototype

[`crates/execution/src/watch/ignored.rs`](../../crates/execution/src/watch/ignored.rs) keeps each exception that CPython hands to `sys.unraisablehook` in a case, and makes it a project error of that case. [`crates/execution/src/held.rs`](../../crates/execution/src/held.rs) holds what the case wrote, which prints under `wrote:`. `PURBA_PROTO_WORDS` picks the words.

| form | the line, after `[ignored-exception]` |
|---|---|
| `names-the-line` | `line 5 gave <error> (shop/post.py:18), and Python ignored it in Connection.__del__` |
| `names-the-raiser` | `Connection.__del__ raised <error> (shop/post.py:18) at line 5, and Python ignored it` |
| `says-way-out` | `Connection.__del__ raised <error> (shop/post.py:18) at line 5, where no code can catch it: fix that raise, or call that cleanup in the test` |

## The rating

Three raters, each in a fresh context, score each form on two criteria. pytest 9.2.0 and oxitest 4.0.0, with `--serial`, stand beside the three forms.

- Criterion 9 comes first: how surely the screen tells the tester that the test left a fault behind.
- Criterion 8 is what the line tells: what is wrong, whose fault it can be, and what to do next.

| file | what CPython ignores |
|---|---|
| `test_post.py` | a `__del__` that raises |
| `test_reader.py` | a generator that raises as it closes |
| `test_album.py` | a weakref callback that raises |
| `test_journal.py` | an `atexit` function that raises |
| `test_mine.py` | a cause that the rater picks |

## The files

`blind.sh` builds the folders and draws the letters, which `KEY.txt` holds. `RATER_PROMPT.md` is the prompt. `screens.sh` prints each screen into `screens/`. `means.sh` reads `ratings/`. Each ran on Linux with CPython 3.14.4.

## The scores

`means.sh` prints these means, and `means.txt` holds the score of each rater. `ratings/` holds each report, and `own/` the notes and the tests that each rater wrote. A round compares only with itself.

| criterion 9 | post | reader | album | journal | mine | all |
|---|---|---|---|---|---|---|
| `names-the-line` | 5.00 | 5.00 | 5.00 | 5.00 | 5.00 | 5.00 |
| `names-the-raiser` | 5.00 | 5.00 | 5.00 | 5.00 | 5.00 | 5.00 |
| `says-way-out` | 5.00 | 5.00 | 5.00 | 5.00 | 5.00 | 5.00 |
| pytest | 3.00 | 3.00 | 3.00 | 2.00 | 3.00 | 2.80 |
| oxitest | 2.00 | 2.00 | 2.00 | 2.00 | 2.33 | 2.07 |

| criterion 8 | post | reader | album | journal | mine | all |
|---|---|---|---|---|---|---|
| `names-the-line` | 4.00 | 3.67 | 3.67 | 3.00 | 3.67 | 3.60 |
| `names-the-raiser` | 4.00 | 4.00 | 4.00 | 4.00 | 3.33 | 3.87 |
| `says-way-out` | 3.67 | 3.67 | 3.00 | 2.67 | 2.67 | 3.13 |
| pytest | 3.00 | 3.33 | 3.00 | 2.00 | 3.00 | 2.87 |
| oxitest | 2.00 | 2.00 | 2.00 | 2.00 | 2.00 | 2.00 |

## What the raters found

- `names-the-raiser` is false where C code raises. In rater 3's test CPython flushes a file to a full disk, and the line says that the test raised.
- `(shop/post.py:18) at line 5` puts two line numbers side by side, and each rater said that the second one can be read as a line of `shop/`.
- The advice of `says-way-out` often does not fit. Each rater followed it on `test_journal.py`: the test then failed, and the project error stayed.
- `line 5 gave` puts the test's line first, and `the end of its process gave` reads as odd English.
- `[ignored-exception]` can also be read as an exception that the code under test swallowed.
- Where the test's own call raises too, all three forms hide that raise.

## The limits

- The screens name purba, pytest and oxitest, so only the three forms of purba are blind to each other.
- The context of each rater loaded the notes of the person who decides, and rater 2 saw their request for this rating. Rater 3 says that the notes name no preferred form.
- Each rater ran each file once for each letter.

## After the rating

`names-raiser-or-step` mends the first two findings on `names-the-raiser`. [A second rating](round2/README.md) scored it.
`mended/` holds its screens on CPython 3.14.4 and 3.12.14.

- `at line 5 of the test` names the file of the second line number.
- Where no function in Python raised, the line says what CPython did: `OSError: [Errno 28] No space left on device came at line 5 of the test, while finalizing file <…>, and Python ignored it`.

On CPython 3.12.14 that test gives `[unexpected-warning]` instead, for the file that nobody closed.
