## Answer

**Yes. A case that passed with a project error under it is in `.purba/failed.q`, and the `rerun` line counts it in the words of the count. The person agreed to it on 2026-12-30, in the agent's session, which no link reaches.**

```text
22 cases: 21 passed, 1 failed; 1 project error
rerun 1 failed, 1 project error: purba @.purba/failed.q --random-seed 81
```

- **Each case that keeps the run from exit 0 joins the file.**
- **A test file with an error of its own joins by its path,** such as one that does not parse. The query then reads `tests/test_shelf.py::test_a_lent_book_is_out | tests/test_new.py`, and the line reads `rerun 2 project errors: …`.
- **An error that no test file carries stays out,** such as a tag of `pyproject.toml` that no test carries.

**Why.** On a wheel of [`b8b7ecc9`](https://github.com/kalonji-tools/purba/commit/b8b7ecc9), a run with one failed case and one such passed case printed `rerun 1 failed`. After the failure was mended, that command exited 0, and the whole run still exited 4.

**This changes a line that the person agreed to on 2026-12-28:** ["A case that passed gets no `rerun` line"](https://github.com/kalonji-tools/purba/blob/b8b7ecc9/docs/decisions/a-test-that-does-not-repeat-is-a-breach-of-its-case.md?plain=1#L96). That record weighs no other option for it.

## The rating

Three raters, each in a fresh context, scored three screens on criterion 8, "what the line tells". Each cell is the mean, then the score of each rater. 5 is best. **A round compares only with itself.** ([scores](https://github.com/kalonji-tools/purba/blob/e33e3eb4/proto/1912/means.txt), [reports](https://github.com/kalonji-tools/purba/tree/e33e3eb4/proto/1912/ratings), [prompt](https://github.com/kalonji-tools/purba/blob/e33e3eb4/proto/1912/RATER_PROMPT.md), [tests](https://github.com/kalonji-tools/purba/tree/e33e3eb4/proto/1912/ends))

| the line | one failed, one passed with an error | only the one with an error | that one, and a file that does not parse |
|---|--:|--:|--:|
| `rerun 1 failed, 1 project error` | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 2.67 (3 · 3 · 2) |
| `rerun 1 failed, 1 passed with a project error` | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) |
| `rerun 1 failed`, as on `main` | 2.67 (2 · 3 · 3) | 3.33 (4 · 3 · 3) | 4.00 (4 · 4 · 4) |
| pytest 9.2.0 | 3.33 (3 · 3 · 4) | 3.33 (3 · 3 · 4) | 2.33 (2 · 2 · 3) |
| oxitest 4.0.0 | 2.00 (2 · 2 · 2) | 1.00 (1 · 1 · 1) | 2.00 (2 · 2 · 2) |

- **Strong:** the words match the line above, so a tester sees that nothing is left out (3 of 3).
- **With `rerun 1 failed`, the offered run read as done, and it was not** (3 of 3).
- **Weak, and the reason that a file joins:** in the third screen, both new lines left the broken file out. Once the case was mended, the offered run exited 0 with the file still broken (3 of 3).
- **pytest's own rerun takes such a case too.** `pytest --lf` ran the passed test whose teardown raised ([`pytest-lf.out`](https://github.com/kalonji-tools/purba/blob/e33e3eb4/proto/1912/pytest-lf.out)).

## Limits

- **No rater saw a file join by its path.** [A probe](https://github.com/kalonji-tools/purba/blob/e33e3eb4/proto/1912/pathprobe.out) typed that query: with the case mended, the run still named the file and exited 4. No run printed `rerun 2 project errors`.
- The agent wrote the seeded faults and `test_shelf.py`. Only loguru's `test_add_option_format.py` is a real test.
- The prompt asked what the offered run covers, which points at the gap of this question.
- The raters are agents of one model, on Linux with CPython 3.12.15.

[purba seeds each generator that a test leaves unseeded, and a run that fails prints its seed](https://github.com/kalonji-tools/purba/issues/1961) builds this in its pull request, which closes this question.

Assisted-by: Claude:claude-opus-5-6
