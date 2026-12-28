# A blind rating of a fix for each gap in the screens of a test past its time limit

Three raters, each in a fresh context, scored each screen on criterion 8, "what the line tells", and each value of the setting on criterion 9, "what the key tells". The issue is [#1901](https://github.com/kalonji-tools/purba/issues/1901).

## The forms

Each screen is a real run on Linux with CPython 3.14.4, a limit of 2 s, and a kill 1 s later. The six forms of purba are one wheel, of `77a9ad8f`, with another word in `PURBA_PROTO_WORDS`.

| form | the word | what it changes |
|---|---|---|
| `as-picked` | none | nothing: the form that the person picked after [#1900](https://github.com/kalonji-tools/purba/issues/1900) |
| `why-killed` | `why` | the line of a kill says why purba killed |
| `tests-line` | `test` | the line of the test itself, under the innermost call |
| `each-call` | `each` | each call of the project's own code, from the innermost to the test |
| `exit` | `exit` | `Python's exit` in place of `its end` |
| `setting` | `setting` | `(timeout)` after the limit |
| `pytest`, `oxitest` | | as in #1900 |

## How

The tests are those of [`proto/1900`](../1900/README.md), and `blind.sh` copies them. `KEY.txt` holds the draw of the letters, `RATER_PROMPT.md` the prompt, `ratings/` each report word for word, `own-seeds/` the test file of each rater, and `screens/` each screen, from rater 1's folder. `means.sh` prints `means.txt`.

## Limits

- No form joins two fixes, so no rater saw them together.
- No runner reads the values of the setting yet, so the raters judged them on paper.
- Raters 1 and 2 say that their context held notes of the purba project. The index of those notes named the two picks of #1900, and no form of this rating.
- The screens print the names of the runners. The six forms of purba differ only in the rated words.
- The agent wrote the seeds. No real suite is ported.
- The raters are one model with one prompt, so their agreement is not the agreement of three people.
