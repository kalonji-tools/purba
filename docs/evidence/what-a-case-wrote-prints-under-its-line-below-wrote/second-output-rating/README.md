# A second blind rating: a heading over the text of a failing test, and the name `passed-output`

Three new raters, each in a fresh context, scored four screens on criterion 8, "what the line tells", and then three names on criterion 9, "what the key tells". The issue is [#1883](https://github.com/kalonji-tools/purba/issues/1883). It follows [the first rating](../1881/README.md), with the same test files.

| form | what it is |
|---|---|
| `indented` | the text of a case sits under its line, after four spaces, as in the first rating |
| `headed` | the same text, under a line `wrote:`, after six spaces |
| `pytest` | pytest 9.2.0 |
| `oxitest` | oxitest 4.0.0 |

The two forms of purba are the wheel of `proto/1878-held-output` at `8df77b1a`, with `PURBA_PROTO_OUTPUT` set to the form and `PURBA_PROTO_CPYTHON=1`, on CPython 3.12.15.

- `blind.sh`, `KEY.txt`, `RATER_PROMPT.md`, `NAMES.md`, `MEANING.md`, `ratings/`, `own-seeds/`, `means.sh` and `means.txt` are as in the first rating, for four letters and three names.
- `screens/` holds the screens of `indented` and `headed`. Those of pytest and oxitest are in `../1881/screens/`.

## Limits

- The screens give pytest away, and the forms of purba print `purba` in their last line. The two forms of purba differ only in the heading and the depth, so a rater sees what is compared.
- Two raters say that their context held the notes of the purba project, and the raters of the first rating started in the same way. The index of those notes names none of the forms, and none of the names.
- Each runner sends its output through a pipe.
- The agent wrote the test files, and no real suite is ported.
- The raters are one model with one prompt, so their agreement is not the agreement of three people.
