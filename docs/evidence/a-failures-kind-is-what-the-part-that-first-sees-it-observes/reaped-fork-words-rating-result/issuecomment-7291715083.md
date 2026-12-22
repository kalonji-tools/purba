## Rating

The rating of the words that open the line of [the spec](https://github.com/kalonji-tools/purba/issues/1346#issuecomment-7291038603) is on [`proto/1346-rating` at `337603d4`](https://github.com/kalonji-tools/purba/tree/337603d466d287b19beb864f6bea55d13396bc62/proto/1346), which is never merged. It was built from `main` at [`5b865184`](https://github.com/kalonji-tools/purba/commit/5b865184). [`README.md`](https://github.com/kalonji-tools/purba/blob/337603d466d287b19beb864f6bea55d13396bc62/proto/1346/README.md) holds the report.

**A round compares only with itself.**

Three builds of purba differ only in the words that open the line of a fork that a hook of `os.register_at_fork` took, in the test or in its module. 5 is best. Each cell is the mean of three raters, then each rater's score.

| form | pytest | oxitest | purba A | purba B | purba C |
|---|--:|--:|--:|--:|--:|
| the line of a fork that a wait other than purba's took | 3.67 (4 · 4 · 3) | 3.00 (4 · 3 · 2) | 3.00 (3 · 3 · 3) | 4.00 (4 · 4 · 4) | **4.67** (5 · 4 · 5) |

```text
A  tests/test_fork_hook_module.py::test_join project error: [reaped] a wait in the test took the process that purba forked to read assert joined == "a-b" alone; leave purba's children unwaited
B  tests/test_fork_hook_module.py::test_join project error: [reaped] a wait other than purba's took the process that purba forked to read assert joined == "a-b" alone; leave purba's children unwaited
C  tests/test_fork_hook_module.py::test_join project error: [reaped] a wait in the test or its module took the process that purba forked to read assert joined == "a-b" alone; leave purba's children unwaited
```

- A, the words of `main`, names the test for a wait at module level (3 of 3).
- B is true, and names no place (3 of 3). C is true for both small tests, and says where to look (3 of 3).
- Each rater ranked C at or above B, and B above A.
- On each build, once the hooks waited for nothing, the seeded failures ran, and `purba @.purba/failed.q` ran them again (3 of 3).

[A fresh probe](https://github.com/kalonji-tools/purba/blob/337603d466d287b19beb864f6bea55d13396bc62/proto/1346/ratings/redteam.txt) confirmed each claim above.
It also found a case that no rater met: a hook that a library registers as the test's module imports it gives C's words, and the wait is in neither the test nor its module ([`README.md` L36-L39](https://github.com/kalonji-tools/purba/blob/337603d466d287b19beb864f6bea55d13396bc62/proto/1346/README.md?plain=1#L36-L39)). B's words hold there.

The scores of each rater: [rater 1](https://github.com/kalonji-tools/purba/blob/337603d466d287b19beb864f6bea55d13396bc62/proto/1346/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/337603d466d287b19beb864f6bea55d13396bc62/proto/1346/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/337603d466d287b19beb864f6bea55d13396bc62/proto/1346/ratings/rater3_scores.md.gz). [The exact prompt](https://github.com/kalonji-tools/purba/blob/337603d466d287b19beb864f6bea55d13396bc62/proto/1346/ratings/RATER_PROMPT.md). [The ported tests](https://github.com/kalonji-tools/purba/tree/337603d466d287b19beb864f6bea55d13396bc62/proto/1346/benchmark).

The person decides, and the rating does not. The person picked C.

Assisted-by: Claude:claude-opus-5-5
