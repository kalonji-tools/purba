## Findings: `approx` on each float scores one point higher on clarity than `approx` around the whole value

Three raters, each in a fresh context, scored A (`approx` on each float), B (`approx` around the whole expected value), pytest and oxitest on four tests of pyinstrument's `test_processors.py`.

**A round compares only with itself.**

5 is best; on criteria 4 and 5, 5 is the simplest. Each cell is the mean, then rater 1 · rater 2 · rater 3.

| criterion | A: on each float | B: whole value | pytest | oxitest |
|---|--:|--:|--:|--:|
| **2. clarity (first)** | **4.33** (4 · 4 · 5) | 3.33 (3 · 3 · 4) | 3.33 (3 · 3 · 4) | 4.00 (4 · 4 · 4) |
| 1. readability | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) |
| 3. ease of use | 3.67 (4 · 4 · 3) | 3.33 (4 · 3 · 3) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) |
| 4. complexity for the tester | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) |
| 5. complexity of the implementation | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) |
| 6. minimum working test | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) |
| 7. fidelity | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) | reference | 5.00 (5 · 5 · 5) |

| criterion 8, by seed | A | B | pytest | oxitest |
|---|--:|--:|--:|--:|
| 1. a sum in the list is wrong | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 2.33 (3 · 2 · 2) |
| 2. no tolerance | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | no fault (3 of 3) | no fault (3 of 3) |
| 3. a tolerance of `1e-20` | 4.67 (5 · 4 · 5) | 4.67 (5 · 4 · 5) | 3.67 (4 · 3 · 4) | no fault · 1 · no fault |
| 4. a name beside a float is wrong | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) | 4.00 (4 · 4 · 4) | 2.33 (3 · 2 · 2) |
| 5. a gap checked by hand | 5.00 (5 · 5 · 5) | 5.00 (5 · 5 · 5) | no fault (3 of 3) | no fault (3 of 3) |

**A.** Strong: each float carries its own tolerance, and each value beside it is exact (3 of 3). Weak: `rel=1e-6` stands on every float (3 of 3).

**B.** Strong: the expected list is a plain table, with its tolerance written once (3 of 3). Weak: the tolerance also loosens an int, so `1000001` passes for `1000000` (3 of 3, and [a probe repeats it](https://github.com/kalonji-tools/purba/blob/52bb9e5714319be12a9b4ed5a8378a3e67c150ea/proto/1869/ratings/probe-int.txt)).

**A and B.** Strong: `why  [0][1]: 0.05 apart`, and refusals that name the cure (3 of 3). Weak: a wrong name beside a float gets no `why` (3 of 3).

**Two departures from the spec bear on these scores:**

- The prototype's `why` names the first number that broke, and the spec asks for the first item. That is why a wrong name gets none, and why seed 4 scores 2. A and B share the fault.
- B's port has A's text everywhere but in its two `approx` lists. Its porter wrote no `cast`, and got three type errors that have nothing to do with B.

[The report](https://github.com/kalonji-tools/purba/blob/52bb9e5714319be12a9b4ed5a8378a3e67c150ea/proto/1869/README.md) holds the strong and weak points of pytest and oxitest, and each other departure. Also there: [the ports](https://github.com/kalonji-tools/purba/tree/52bb9e5714319be12a9b4ed5a8378a3e67c150ea/proto/1869/ports), [the exact prompt](https://github.com/kalonji-tools/purba/blob/52bb9e5714319be12a9b4ed5a8378a3e67c150ea/proto/1869/ratings/RATER_PROMPT.md), the scores of [rater 1](https://github.com/kalonji-tools/purba/blob/52bb9e5714319be12a9b4ed5a8378a3e67c150ea/proto/1869/ratings/rater1_scores.md), [rater 2](https://github.com/kalonji-tools/purba/blob/52bb9e5714319be12a9b4ed5a8378a3e67c150ea/proto/1869/ratings/rater2_scores.md) and [rater 3](https://github.com/kalonji-tools/purba/blob/52bb9e5714319be12a9b4ed5a8378a3e67c150ea/proto/1869/ratings/rater3_scores.md), and [what each seed printed](https://github.com/kalonji-tools/purba/blob/52bb9e5714319be12a9b4ed5a8378a3e67c150ea/proto/1869/ratings/probe.txt).
