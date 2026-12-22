## Resolved

The rating is on [`proto/rating-registered-tags` at `f37c73c4`](https://github.com/kalonji-tools/purba/tree/f37c73c49e0061efcd2dec648e3241435caa16b7/proto/1333), which is never merged. It was built from `main` at `dfef8bf6`. [`README.md`](https://github.com/kalonji-tools/purba/blob/f37c73c49e0061efcd2dec648e3241435caa16b7/proto/1333/README.md) holds the report.

**A round compares only with itself.**

5 is best. Each cell is the mean of three raters, then each rater's score.

| form | pytest | oxitest | purba |
|---|--:|--:|--:|
| the table that registers a tag: `slow = "takes over a second"` | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | **4.00** (4 · 4 · 4) |
| the line of a tag that the table does not hold | 2.33 (2 · 3 · 2) | 2.67 (3 · 2 · 3) | wording 1: **4.00** (4 · 4 · 4)<br>wording 2: **5.00** (5 · 5 · 5) |
| the line of a tag with no meaning | 1.00 (1 · 1 · 1) | 2.67 (3 · 2 · 3) | **5.00** (5 · 5 · 5) |

```text
1  tests/test_add_option_format.py::test_progressive_format project error: the tag "slwo" is not in [tool.purba.tags]; the nearest is "slow"
2  tests/test_add_option_format.py::test_progressive_format project error: [tool.purba.tags] holds no tag "slwo"; did you mean "slow"?
   pyproject.toml project error: the tag "slow" in [tool.purba.tags] has no meaning
```

- **The table.** purba takes one more edit than pytest, `import purba`. Without it, `purba 'tag(slow)'` runs 0 cases, exit 2, and names no cause. ty and pyright report `purba.tag` as unknown.
- **A tag that the table does not hold.** purba blocks only that test and names `slow`, exit 4. Each rater scored wording 2 higher, under either letter, since "did you mean" names the fix. oxitest aborts the run, and its hint registers the misspelling. pytest warns and runs the test, exit 0.
- **A tag with no meaning.** purba names the file, the table and the tag, and refuses a meaning of spaces too. oxitest aborts for `"slow"`, but `"slow:"` passes in silence. pytest prints nothing.

Each rater's own ranking of the whole port: rater 1 oxitest first, rater 2 pytest first, rater 3 oxitest first. Rater 1 adds that purba would come first if the three forms counted twice. The seven criteria of the earlier rounds are in the README, as context.

**The person chose wording 2.**

**Found, not rated:** a run that does not pick a test does not see its tag. With `slwo` on a test, `purba 'tag(slow)'` runs 0 cases, exits 2, and names nothing. oxitest's `-E 'mark(slow)'` does the same with exit 0. It joins the map's Not yet specified.

| what | link |
|---|---|
| the exact prompt | [`ratings/RATER_PROMPT.md`](https://github.com/kalonji-tools/purba/blob/f37c73c49e0061efcd2dec648e3241435caa16b7/proto/1333/ratings/RATER_PROMPT.md), with each change from the prompt of the 1231 rating |
| each rater's scores | [rater 1](https://github.com/kalonji-tools/purba/blob/f37c73c49e0061efcd2dec648e3241435caa16b7/proto/1333/ratings/rater1_scores.md.gz) (gzipped: it quotes two misspellings that `typos` rewrites), [rater 2](https://github.com/kalonji-tools/purba/blob/f37c73c49e0061efcd2dec648e3241435caa16b7/proto/1333/ratings/rater2_scores.md), [rater 3](https://github.com/kalonji-tools/purba/blob/f37c73c49e0061efcd2dec648e3241435caa16b7/proto/1333/ratings/rater3_scores.md) |
| the letters | [`ratings/KEY.txt`](https://github.com/kalonji-tools/purba/blob/f37c73c49e0061efcd2dec648e3241435caa16b7/proto/1333/ratings/KEY.txt) |
| the ported tests | [`benchmark/`](https://github.com/kalonji-tools/purba/tree/f37c73c49e0061efcd2dec648e3241435caa16b7/proto/1333/benchmark): `purba/`, `oxitest/` and `pytest/` |
| the rules | the porter read [`ratings/porter/rules/`](https://github.com/kalonji-tools/purba/tree/f37c73c49e0061efcd2dec648e3241435caa16b7/proto/1333/ratings/porter/rules); the raters read [`rules/`](https://github.com/kalonji-tools/purba/tree/f37c73c49e0061efcd2dec648e3241435caa16b7/proto/1333/rules) |
| the wheel | [`7971e447`](https://github.com/kalonji-tools/purba/commit/7971e447a537b5dd85ca2945000f8e3070058a9c): `@purba.tag`, the term `tag(…)`, `[tool.purba.tags]` and its two project errors, with `PURBA_WORDS` to pick a wording; built on a clean checkout |

**Changes to the scope:**
- The raters scored oxitest as well as pytest, as [step 7](https://github.com/kalonji-tools/purba/blob/dfef8bf6/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L48) of the record asks.
- The raters also did the tasks of step 6 of the record: a case, a test, the smallest test and a seeded failure. The seven criteria of the 1231 rating hold them, word for word.
- The switch of the wordings was `PURBA_PROTO_WORDS` in [`6117b92a`](https://github.com/kalonji-tools/purba/commit/6117b92ae9b23f9531cddcf7a364a32ef652c825). It was renamed before the raters ran, so that no name says prototype.
- dateutil registers `smoke` with no meaning, so the porter wrote one.
- The porter found three gaps in `TESTS.md`. They were fixed before the raters read it, so three items of the port's notes read stale.
- `shuf` drew purba first for each rater. Rater 2's letters were flipped by hand.

**Faults of the wheel and the kit, not of a form:** the wheel has no stub; `TESTS.md` says a raised case exits 1, and the wheel exits 4, as [the record of a failed line](https://github.com/kalonji-tools/purba/blob/dfef8bf6/docs/decisions/a-failed-line-quotes-the-last-assert-that-did-not-hold-without-its-comments.md?plain=1#L16) says; the `RUN.md` of purba's port names `PURBA_WORDS`, so a rater could tell which runner prints two wordings; purba does not capture output.

### Red team

Each probe ran on a fresh copy of `benchmark/`: [`ratings/redteam.txt`](https://github.com/kalonji-tools/purba/blob/f37c73c49e0061efcd2dec648e3241435caa16b7/proto/1333/ratings/redteam.txt). [`ratings/probes/`](https://github.com/kalonji-tools/purba/tree/f37c73c49e0061efcd2dec648e3241435caa16b7/proto/1333/ratings/probes) holds the probes of each form before the raters ran.

| claim | result |
|---|---|
| `tag(slow)` misses a test that carries `slwo`, in silence | `0 cases`, exit 2 |
| `tag(slow)` misses a tag in a file with no `import purba`, in silence | `0 cases`, exit 2 |
| a raised case exits 4 | `1 case: 1 raised`, exit 4 |
| purba refuses a meaning of spaces | `pyproject.toml project error: the tag "slow" in [tool.purba.tags] has no meaning`, exit 4 |
| oxitest's `mark(slow)` misses a test that carries `slwo`, in silence | `no tests ran`, exit 0 |
| oxitest takes `"slow:   "` | `21 passed`, exit 0 |
| a full run of a file with no `import purba` exits 3 (rater 2) | not reproduced: exit 4 |

The person decides, and the rating does not. [A test carries a tag with purba.tag, and tag(…) picks it](https://github.com/kalonji-tools/purba/issues/1272) takes the table, both lines and wording 2.

Assisted-by: Claude:claude-opus-5-5
