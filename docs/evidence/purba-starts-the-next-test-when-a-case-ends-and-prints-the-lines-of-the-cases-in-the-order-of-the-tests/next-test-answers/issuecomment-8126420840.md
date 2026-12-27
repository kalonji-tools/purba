## The answers of the grilling

The person answered three rounds on 2026-12-27, with "agree" to each.
Round 1 decided D1 and D2.
Round 2 decided D3 and D4.
Round 3 decided D5, which the draft of the spec raised.

| | the decision | weighed and not chosen | where it lands |
|---|---|---|---|
| D1 | When a case ends, purba starts the next test in the order of the tests. A test that takes a stock still starts only once each earlier case ends ([the record of a case that takes a stock, L46 at `cad75910`](https://github.com/kalonji-tools/purba/blob/cad75910/docs/decisions/a-case-that-takes-a-stock-runs-alone.md?plain=1#L46)). | test k starts when test k−N ends, as [the side-by-side prototype](https://github.com/kalonji-tools/purba/issues/1802#issuecomment-8066871512) did ([`README.md` L3 at `e169c440`](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/README.md?plain=1#L3)): a slow test holds back each test that waits for it. A first test of 1 s and 39 tests of 50 ms took 1,531 ms that way at N=4, beside 1,044 ms when the next test starts as a case ends ([`places.txt` L3-L4](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/places.txt#L3-L4)) | the record of this issue |
| D2 | The line of a case prints after the line of each case before it, in the order of the tests. So each run prints the same order, and a run at N=4 gives the screen of N=1 ([the answer of the prototype, L3](https://github.com/kalonji-tools/purba/issues/1812#issuecomment-8089310632)). | the lines print as the cases end: no line waits, but the order changes from run to run, and the screen at N=4 differs from the screen at N=1; that order picks a form of the report of a run, which a blind rating scores first ([a form that a tester meets is rated blind before it is decided, L34 at `cad75910`](https://github.com/kalonji-tools/purba/blob/cad75910/docs/decisions/a-form-that-a-tester-meets-is-rated-blind-before-it-is-decided.md?plain=1#L34)) | the record |
| D3 | No line says that purba waits for a case. A case that hangs holds the line of each later case until the time limit stops it ([the record of the time limit, L32-L33 at `cad75910`](https://github.com/kalonji-tools/purba/blob/cad75910/docs/decisions/purba-stops-a-test-that-runs-past-a-time-limit.md?plain=1#L32-L33)). At N=1, a case that hangs holds the run in the same way. | a line such as `purba: waiting on test_0 (12 s), 300 cases ended`: a new form, which a blind rating scores first, and the screen at N=4 then differs from the screen at N=1 | the record |
| D4 | A second interrupt prints nothing more, as [the record of an interrupted run, L55 at `cad75910`](https://github.com/kalonji-tools/purba/blob/cad75910/docs/decisions/an-interrupted-run-prints-its-count-and-dies-by-the-signal.md?plain=1#L55) says. Where a case still runs, the line of each later case that ended is lost. At N=1, no line waits, so none is lost. | purba prints the lines that it holds, and then dies: a write can block, so the second interrupt may not exit at once (a judgement), and the lines are a new form, which a blind rating scores first | the record |
| D5 | A refused write reaches each case that still runs as a first interrupt does: the case stops, and its cleanup runs ([the interrupt record, L51-L52, L57 at `cad75910`](https://github.com/kalonji-tools/purba/blob/cad75910/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md?plain=1#L51-L57)). purba starts no test, and exits 3, or 125 when the run met an internal error ([the record of reporting, L55, L67 at `cad75910`](https://github.com/kalonji-tools/purba/blob/cad75910/docs/decisions/reporting-writes-each-line-as-dispatch-hands-it-the-test.md?plain=1#L55-L67)). [Which cases does an interrupt reach while cases run side by side?](https://github.com/kalonji-tools/purba/issues/1807) decides how the interrupt reaches each case. | each case that still runs goes on to its end: a case that hangs holds purba, and the run does not stop at once, as L55 asks · purba ends each case at once, as a second interrupt does: the cleanup is skipped, and the case leaves built what the cleanup would tear down ([the interrupt record, L57, L70](https://github.com/kalonji-tools/purba/blob/cad75910/docs/decisions/an-interrupt-stops-the-run-and-a-second-one-exits-at-once.md?plain=1#L57-L70)) | the record |
| D6 | This issue closes through a pull request of its record, as [Which cases may run beside a case that takes a stock?](https://github.com/kalonji-tools/purba/issues/1805) did. | | this issue |

The options under D1 and D2 are the two under "Weighed and not chosen" in the body of this issue.

### What the prototype gave

From the prototype of [Are the cases of a module side by side worth building, once execution follows their rules?](https://github.com/kalonji-tools/purba/issues/1812#issuecomment-8089245929), on the wheel of `078d703f`, CPython 3.13.13, Linux, 22 cores ([`README.md` L4, L6 at `e169c440`](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/README.md?plain=1#L4-L6)).
Its commit `21c6097e` starts the next test as a case ends ([L16](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/README.md?plain=1#L16)).

| a first test of 1 s and 39 tests of 50 ms, the median of 5 runs | N=1 | N=4 | N=16 | source |
|---|--:|--:|--:|---|
| the next test starts as a case ends | | 1,044 ms | 1,044 ms | [`places.txt` L1, L4-L5](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/places.txt#L1-L5) |
| test k starts when test k−N ends | 3,168 ms | 1,531 ms | | [L2-L3](https://github.com/kalonji-tools/purba/blob/e169c440/proto/1812/raw/places.txt#L2-L3) |

> [Post pass 1 of #1862](https://github.com/kalonji-tools/purba/pull/1862#issuecomment-8127070228) found four breaches in these answers, after they posted. The record links the line that decides each.

> [Post pass 2 of #1862](https://github.com/kalonji-tools/purba/pull/1862#issuecomment-8127508833) found two more breaches in these answers. No line of the record decides the breach on the three rounds, so the mark above claims too much.
