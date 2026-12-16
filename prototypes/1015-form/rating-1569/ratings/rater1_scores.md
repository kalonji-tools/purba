Rater 1 report, criterion 8: what the printed line tells

All six form-style and runner versions caught seeds 1 and 2. They differ mainly in two things: whether the line says what to change, and whether it names every wrong key in one run. The five `case` ports (K, M, Q, R, T) use the same test files, `cases.py` and `FORM.md`, with md5 checked. Their `run.py` files differ only in the tail of one message (`run.py` about line 1096). Each of the five names the case, its line, the key and the test, and lists every bad key at once. Only the tail differs: two remedies (K, T), one remedy (Q), a fact with no remedy (M), or nothing (R). T alone explains seed 3's `**config`. pytest and oxitest name only the first bad key, and a fix and a rerun are needed to see the second (I tested this). oxitest runs seed 3 with no fault.

**1. Scores (1–5, 5 = best)**

| version | seed 1 | seed 2 | seed 3 |
|---|---|---|---|
| ORIGINAL_pytest | 3 | 2 | 2 |
| PORT_K | 5 | 5 | 4 |
| PORT_M | 4 | 4 | 2 |
| PORT_Q | 4 | 4 | 3 |
| PORT_R | 3 | 3 | 2 |
| PORT_T | 5 | 5 | 5 |
| PORT_W | 3 | 2 | no fault |

How I scored:
- 5: says what went wrong, which case to change (with its line), a concrete change, and every fault in one run.
- 4: one of those is partial.
- 3: what and which are clear, but the change is only implied.
- 2: misses a fault, or leaves out or contradicts the tester's actual mistake.

**2. Evidence (each run used the exact command in RUN.md, with TMPDIR set under `_review/tmp/`)**

The case ports all show a header `test_config  (tests/flaskr/test_factory.py:43)` and then `! testing_on refused`. Every case-port seed run exits 1 and ends `34 cases: 33 passed · 0 failed · 1 refused`.

ORIGINAL_pytest (exit 2 on all three seeds; collection is interrupted and no other test runs: "Interrupted: 1 error during collection", "1 error in 0.13s"):
- Seed 1 (3): `In tests/flaskr/test_factory.py::test_config: function uses no argument 'testing'`. It names the file, the test and the key. It gives no decorator line and no remedy.
- Seed 2 (2): the same line, naming only `'testing'`. In a test copy with `def test_config(testing)`, a rerun then printed `function uses no argument 'expected'`. So the second fault shows only after a fix and a rerun.
- Seed 3 (2): `function uses no argument 'TESTING'`. The tester can see `**config` in the signature, and the line does not say why `**config` does not receive the key.

PORT_K:
- Seed 1 (5): `testing_on (line 49) gives testing, which is no input of test_config: add the input testing to test_config, or drop testing from testing_on`. I tested both remedies, and each gave `34 passed`, exit 0.
- Seed 2 (5): two lines, one for `testing` and one for `expected`, each with both remedies.
- Seed 3 (4): `gives TESTING, … add the input TESTING to test_config, or drop TESTING from testing_on`. The remedy works: `def test_config(TESTING, **config)` passed. It does not explain why `**config` did not take the key.

PORT_M:
- Seed 1 (4): `gives testing, which is no input of test_config: test_config takes no input`. This rules out a misspelling and makes the fix easy to infer, but it names no change.
- Seed 2 (4): both keys are named, each ending `test_config takes no input`.
- Seed 3 (2): `gives TESTING, … test_config takes no input`. This conflicts with the visible `def test_config(**config)`. It is correct only under the rule in FORM.md that `**kwargs` take no key of a case. It gives no remedy.

PORT_Q:
- Seed 1 (4): `… : add the input testing to test_config`. The change is concrete but goes one way only, and the other valid fix (drop the key) is not offered.
- Seed 2 (4): both keys, each with `add the input … to test_config`.
- Seed 3 (3): `add the input TESTING to test_config`. One remedy, and no word on `**config`.

PORT_R:
- Seed 1 (3): `testing_on (line 49) gives testing, which is no input of test_config`. It states the fault and gives no remedy.
- Seed 2 (3): two lines, the fault only.
- Seed 3 (2): `gives TESTING, which is no input of test_config`. No remedy, and no hint about the `**config` mistake.

PORT_T:
- Seed 1 (5): the same line as K, with both remedies.
- Seed 2 (5): the same as K, both keys with both remedies.
- Seed 3 (5): `… add the input TESTING to test_config, or drop TESTING from testing_on; **config takes no key of a case`. It names the mistake itself and gives two working changes.

PORT_W, oxitest (exit 1 on seeds 1 and 2, exit 0 on seed 3):
- Seed 1 (3): `testing_on - test_config` / `│ testing = True` / `│ fn(**all_kwargs)` / `└ TypeError: test_config() got an unexpected keyword argument 'testing'`. The same block is printed again for `testing_off`, and the summary is `2 errors · 33 passed`. It names the case, the values and the key. The frame shown is oxitest's own `…/oxitest/_bridge/_runners.py:160`, and no test file or line is printed anywhere. It gives no remedy.
- Seed 2 (2): it shows `testing = True, expected = True`, but the error names only `'testing'`. In a test copy with `def test_config(testing: bool)`, the next run printed `unexpected keyword argument 'expected'`.
- Seed 3 (no fault): `35 passed`, exit 0. `**config` takes `TESTING` and ignores it without a word.

**3. Strong and weak points**

ORIGINAL_pytest
- Strong: names the test with its file path.
- Weak: one key per run. No decorator line, no remedy, no word on `**`. One wrong case stops collection, so the run reports 0 tests.

PORT_K
- Strong: case name, line and key, with two remedies that I confirmed work. All faults are listed at once, and the other 33 cases still run.
- Weak: seed 3 leaves the `**config` question open. On seed 2 the remedies repeat on each line.

PORT_M
- Strong: "takes no input" is a complete diagnosis on seeds 1 and 2.
- Weak: no remedy. On seed 3 the line conflicts with the signature the tester can see.

PORT_Q
- Strong: a concrete change on every seed.
- Weak: it steers one way only, and following it can add an input that the test never reads. Nothing on `**config`.

PORT_R
- Strong: precise location (case, line, key).
- Weak: when the test has no named inputs, the remedy is dropped (`run.py:1098`, `end = … if params else ""`). That is exactly the situation in all three seeds.

PORT_T
- Strong: the only version that explains the `**config` misconception, and it keeps K's two remedies.
- Weak: the `**` hint only appears in the branch for a test with no named inputs (see section 5).

PORT_W
- Strong: names each case ID and prints its values.
- Weak: a raw Python `TypeError` whose frame is in the runner's internals. No test file or line, one key per run, and the same block printed for each case. Seed 3 is not caught at all.

**4.** No sum, ranking or weighting is given.

**5. Bugs and rough edges (not scored)**
- PORT_T: with `def test_config(debug, **config)` and `case(test_config, debug=False, TESTING=True)`, the line is `… gives TESTING, which is no input of test_config: test_config takes debug`. The `**config` hint is gone (test copy `_review/probe_T_named`).
- Case ports: the remedy "add the input testing" gives a green run (`34 passed`) even though the test never reads `testing`. Nothing flags a case value that has no effect.
- PORT_W: `RUN.md` passes `-vv`, but the run prints only dots, with no line for each test.
- pytest: the short summary cuts the message off: `ERROR tests/flaskr/test_factory.py - Failed: In tests/flaskr/test_factory.py:...`.

All outputs, with exit codes, are in `/tmp/claude-1569/eval/blind/rater1/_review/out_<VERSION>_s<N>.txt`, and the test copies are in `out_probe_*.txt` and `out_*_probe2.txt`.

I did not run the type checkers: this criterion scores only what the runner prints.
