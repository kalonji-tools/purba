## Resolved

The rating of the line of part 2 of [the spec](https://github.com/kalonji-tools/purba/issues/1300#issuecomment-7278437127) is on [`proto/1300-wait-never-invents` at `b3493356`](https://github.com/kalonji-tools/purba/tree/b349335613004dfc0be7e96681404080279c213a/proto/1300), which is never merged. It was built from `main` at [`b110d3a5`](https://github.com/kalonji-tools/purba/commit/b110d3a5). [`README.md`](https://github.com/kalonji-tools/purba/blob/b349335613004dfc0be7e96681404080279c213a/proto/1300/README.md) holds the report.

**A round compares only with itself.**

Three builds of purba differ only in the line of a case whose process purba forked and cannot wait for, because a hook of the test or of its module waited for any child first. 5 is best. Each cell is the mean of three raters, then each rater's score.

| form | pytest | oxitest | purba A | purba B | purba C |
|---|--:|--:|--:|--:|--:|
| the line of a case whose process purba cannot wait for | **5.00** (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 2.00 (2 · 2 · 2) | **4.00** (4 · 4 · 4) | 3.00 (3 · 3 · 3) |

```text
A  tests/test_fork_hook.py::test_sum project error: purba cannot wait for the process that read an expectation alone: No child processes (os error 10)
B  tests/test_fork_hook.py::test_sum project error: [reaped] a wait in the test took the process that purba forked to read assert sum(counted) == 6 alone; leave purba's children unwaited
C  tests/test_fork_hook.py::test_sum project error: purba cannot wait for the reader of assert sum(counted) == 6: No child processes (os error 10); something in the test waited for it first
```

- A names no cause and no remedy (3 of 3). C names the cause, and no remedy (3 of 3). B names the cause and a remedy (3 of 3).
- Each rater ranked B above C, and C above A.
- On each build, once the hooks changed, the seeded failures ran, and `purba @.purba/failed.q` ran them again (3 of 3).
- pytest and oxitest ran both small tests with no change, since neither forks a process that a hook can take (3 of 3).

[A fresh probe](https://github.com/kalonji-tools/purba/blob/b349335613004dfc0be7e96681404080279c213a/proto/1300/ratings/redteam.txt) confirmed each claim above.
The two small tests were made for this round: no real test that this round found reaches the line once part 1 holds `SIGCHLD` at its default.

One finding bears on where the line falls in the order, not on its words, and a fresh probe confirmed it: while a hook takes the reader, a failure of the first expectation does not print, and the run exits 4, not 1 (the porter, and 3 of 3).
[Row 7 of the order](https://github.com/kalonji-tools/purba/blob/b110d3a5/docs/decisions/a-failures-kind-is-what-the-part-that-first-sees-it-observes.md?plain=1#L64) puts a fork refused before an expectation that did not hold, so this follows the record.

The scores of each rater: [rater 1](https://github.com/kalonji-tools/purba/blob/b349335613004dfc0be7e96681404080279c213a/proto/1300/ratings/rater1_scores.md.gz), [rater 2](https://github.com/kalonji-tools/purba/blob/b349335613004dfc0be7e96681404080279c213a/proto/1300/ratings/rater2_scores.md.gz) and [rater 3](https://github.com/kalonji-tools/purba/blob/b349335613004dfc0be7e96681404080279c213a/proto/1300/ratings/rater3_scores.md.gz). [The exact prompt](https://github.com/kalonji-tools/purba/blob/b349335613004dfc0be7e96681404080279c213a/proto/1300/ratings/RATER_PROMPT.md). [The ported tests](https://github.com/kalonji-tools/purba/tree/b349335613004dfc0be7e96681404080279c213a/proto/1300/benchmark).

The person decides, and the rating does not. The person picked B.

Assisted-by: Claude:claude-opus-5-5
