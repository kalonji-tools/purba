# The blind rating of `approx` on each float and around the whole value. Never merge.

Three raters, each in a fresh context, scored four versions of four tests of pyinstrument's `test_processors.py` at 5.1.4, on the seven criteria, and on criterion 8, "what the line tells", for each of five seeds.
A puts an `approx` on each float, and runs on a wheel of `49f98f5e`. B puts one around the whole expected value, and runs on a wheel of `1fee2fae`. The two commits differ in one constant.
pytest is the original, and oxitest 4.0.0 is a port.

**A round compares only with itself.**

## The scores

5 is best; on criteria 4 and 5, 5 is the simplest. Each cell is the mean of the three raters, then rater 1 · rater 2 · rater 3 ([`ratings/means.sh`](ratings/means.sh), [`ratings/means.txt`](ratings/means.txt)).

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

## Strong and weak points

- **A.** Strong: each float carries its own tolerance, and each value beside it is exact, in the code and on the screen (3 of 3). Weak: `rel=1e-6` stands on every float, 17 times in the file (3 of 3 name the repeat; rater 1 counted).
- **B.** Strong: the expected list is a plain table, with its tolerance written once (3 of 3). Weak: the tolerance also loosens an int, so `1000001` passes for `1000000` (3 of 3; [`ratings/probe-int.txt`](ratings/probe-int.txt) repeats it). One value cannot give two floats two tolerances, or keep one float exact (rater 1), and a 0 in it makes the tolerance `abs=` for all of it (rater 2).
- **A and B.** Strong: `why  [0][1]: 0.05 apart` gives the place and the gap, and seeds 2 and 5 are refused with a line that names the cure (3 of 3). Weak: a wrong name beside a float gets no `why` (3 of 3), and when the name and a float are both wrong, `why` names the float alone (3 of 3). The `catch_warnings` around the import, the `cast` and the literal in place of a constant are noise (3 of 3).
- **pytest.** Strong: the least to learn, and `At index 2 diff` finds a wrong name (3 of 3). Weak: the code does not show the tolerance, and the report gives no gap (3 of 3).
- **oxitest.** Strong: a message on each assert, and the closest port (3 of 3). Weak: its diff marks equal rows as different, and an `abs=1e-20` does nothing, without a word, as the default `rel=` still holds (3 of 3).

A and B differ on two criteria alone: clarity, by one point for each rater, and ease of use, by one point for rater 2.
Rater 2 ran seven broken processors on each version, and each version caught all seven.

## Where the rating departs from the spec

- **`why` names the first number that broke, and not the first item.** [The spec](https://github.com/kalonji-tools/purba/issues/1869) asks for the first item. So a wrong name has no `why` in A or in B, and seed 4 scores a line that the spec does not describe. A and B share the fault, so it moves neither against the other.
- **B's port has A's text everywhere but in its two `approx` lists** (`5a273b4d`). Its porter wrote no `cast`, and got three type errors that A's porter did not, and the raters score the type checkers. `22183919` holds both ports as their porters wrote them.
- **The rules sheets change one false line, the same in both.** `FORM.md` says that `1.0` is never `1`, and the wheels let `1 == 1.0` hold ([`rules/build-form.sh`](rules/build-form.sh)).
- **The two helpers sit in `helpers/frame_util.py`,** and each version runs with `PYTHONPATH=helpers`, as purba does not put the root of the project on the import path.

## Found, and not about a form

- **`import pyinstrument` adds a warning filter, and purba refuses the module with `[hook-replaced]`.** The line names neither the import nor a cure (3 of 3). [#1831](https://github.com/kalonji-tools/purba/issues/1831) is open on it.
- **`FORM.md` describes a report that purba does not print:** `✓`, `✗`, a seed and the slowest case (3 of 3).
- **A list with a 0 inside A's `approx` prints two refusals,** and the second is off the point (rater 2).
- **An input inside an `approx`, such as `approx(want, abs=1e-9)`, is refused as `computed-expected`.** A case gives the whole `approx` to an input instead.

## How it ran

| what | where |
|---|---|
| the runner | purba: wheels of `49f98f5e` and `1fee2fae`, each built in a fresh clone ([`ratings/build-wheel.sh`](ratings/build-wheel.sh)); oxitest: a wheel of `731c2b3f` ([`ratings/build-oxitest.sh`](ratings/build-oxitest.sh)) |
| the rules | [`rules/FORM_each.md`](rules/FORM_each.md) and [`rules/FORM_whole.md`](rules/FORM_whole.md) |
| the ports | [`ports/`](ports), by a fresh context for each of A, B and oxitest ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md), [`ratings/build_porter.sh`](ratings/build_porter.sh)); loguru's file is [the port of an earlier rating](https://github.com/kalonji-tools/purba/tree/c8f7d91e862f9989987e87ece684ba481c34a3b7/proto/1732/ports), and gets no score |
| the venv | CPython 3.12.15, pytest 9.2.0, loguru 0.8.0 and pyinstrument 5.1.4 ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the seeds | [`ratings/seed.py`](ratings/seed.py); [`ratings/probe.sh`](ratings/probe.sh) runs each on each version, and [`ratings/probe.txt`](ratings/probe.txt) holds what it printed |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), which each rater got as `TASK.md` in its folder, [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh), [`ratings/leakcheck.txt`](ratings/leakcheck.txt); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
