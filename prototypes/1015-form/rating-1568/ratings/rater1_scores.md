Rater 1 report: criterion 8 ("What the line tells"), three seeds in tests/flaskr/test_factory.py

Every seed failed in every version, with one exception: PORT_W ran seed 2 with no fault. Its **config took TESTING without a word, and the run gave "35 passed", exit 0. PORT_K and PORT_M print a line that names the case, its line number, the cause (unpacking with **) and two fixes. I followed the "drop" fix and the case passed. But neither version names the key TESTING. On seed 2, only PORT_M says why **config does not help. PORT_T names the case and line, but its fix is an empty template, "case(test_config, )". When I followed it, a second refusal came up. ORIGINAL_pytest and PORT_W name TESTING and the test, but they give no fix. PORT_W also points at oxitest's own source, not at the test file.

Method: I copied each version 4 times into _review/ (a baseline and one copy per seed), with a TMPDIR of its own under _review/tmp/. I ran the RUN.md command through _review/runall.sh. All baselines exit 0. In K, M and T, the seed lines sit after the body of test_config, at lines 51-52 (seeds 1 and 2) and 51-54 (seed 3), and the import is `from cases import case, use`. In W, seeds 1 and 3 are the same code, as the brief defines them: `@oxi.parametrize(testing_on=Config(TESTING=True), testing_off=Config(TESTING=False))` with a frozen dataclass `Config`.

1. Scores

| Version | Seed 1 | Seed 2 | Seed 3 |
|---|---|---|---|
| ORIGINAL_pytest | 3 | 2 | 3 |
| PORT_K | 4 | 3 | 4 |
| PORT_M | 4 | 4 | 4 |
| PORT_T | 2 | 1 | 2 |
| PORT_W | 3 | no fault | 3 |

2. Evidence per score

ORIGINAL_pytest (exit 2 on each seed, a collection error)
- S1 (3): "In tests/flaskr/test_factory.py::test_config: function uses no argument 'TESTING'". It tells what is wrong, names the key and the test. It gives no line of the decorator and does not say what to change (add a TESTING parameter, or remove it from parametrize).
- S2 (2): the same line, word for word. The test now has `**config`, so "uses no argument 'TESTING'" looks false to the reader. Nothing says that pytest does not feed **kwargs, and no fix is given.
- S3 (3): the same line again. One line covers both values, which is correct, because both have the same fault. Its gaps are those of S1.

PORT_K (exit 1; only the seeded case is refused, 33 others pass)
- S1 (4): "testing_on (line 52) unpacks its inputs with **: add each input to test_config, or drop **settings from testing_on". It names the case, the exact line, the cause and two fixes. Probe: with `case(test_config)`, the case passed ("✓ testing_on › …", exit 0). Probe: with `def test_config(TESTING)`, the next line gave the full form, "name each input, as case(test_config, TESTING=…)". The line does not name TESTING, so "add each input" leaves the reader to look up which input.
- S2 (3): the same line as S1, with nothing about `**config`. "add each input to test_config" reads as already done, because **config is there. The "drop" fix is still right.
- S3 (4): one line per case, each with its own line and dict: "testing_on (line 53) … drop **on from testing_on" and "testing_off (line 54) … drop **off from testing_off". Probe: when I followed "drop" in both cases, a new refusal came up: "[same-inputs] testing_off gives the inputs of testing_on (line 53)". The two fixes, each right alone, collide.

PORT_M (exit 1; 33 pass)
- S1 (4): identical to K S1.
- S2 (4): "… add each input to test_config, or drop **settings from testing_on; **config takes no key of a case". This is K's S1 line plus the reason why **config does not take TESTING (run.py:1119). Its only gap is the one K S1 has: TESTING is not named. Probe: `def test_config(TESTING, **config)` led to "name each input, as case(test_config, TESTING=…)".
- S3 (4): identical to K S3.

PORT_T (exit 1; 33 pass)
- S1 (2): "testing_on (line 52) unpacks its inputs with **: name each input, as case(test_config, )". It names the case, the line and the ** cause. The fix template is empty because test_config has no input, and the line never says so. Probe: when I followed it with `case(test_config, TESTING=True)`, the run refused again, with "gives TESTING, which is no input of test_config: add the input TESTING to test_config, or drop TESTING from testing_on". So it takes two rounds to reach the real fault.
- S2 (1): the same empty template, and nothing about **config. Probe: after I followed it, the second round first says "; **config takes no key of a case". The first line gives the reader nothing to act on except the location.
- S3 (2): "testing_on (line 53) … as case(test_config, )" and the same for testing_off (line 54). Each case is located, and each fix is empty.

PORT_W (oxitest; seeds 1 and 3 exit 1, seed 2 exit 0)
- S1 (3): "testing_on - test_config / ┌ …/site-packages/oxitest/_bridge/_runners.py:160 / TESTING = True / fn(**all_kwargs) / └ TypeError: test_config() got an unexpected keyword argument 'TESTING'". The same block follows for testing_off. It names the test, each case, the case's value and the key. The only location shown is oxitest's internals. tests/flaskr/test_factory.py appears nowhere, and no fix is given. The summary counts it as "2 errors", so it reads like a crash, not a refused case.
- S2 (no fault): "35 passed", exit 0, under `strict = "abort"`. **config takes TESTING, so both cases run the same unchanged test.
- S3 (3): byte-identical output to S1, because the seed is the same code.

3. Strong and weak points

ORIGINAL_pytest
- Strong: it names the exact key, 'TESTING', and the test id. One line covers the fault.
- Weak: it does not say what to change, and gives no line of the decorator. S2 does not explain **config. The summary line is cut off ("Failed: In tests/flaskr/test_factory.py:..."). "Interrupted: 1 error during collection" means none of the other 32 items ran.

PORT_K
- Strong: it gives the case name, the exact line ("line 52/53/54") and the dict that was unpacked ("**settings", "**on", "**off"). It gives two fixes, and the "drop" fix passes when followed. A refused case does not stop the rest (33 passed).
- Weak: it never names TESTING. In S2 it says nothing about **config. The hint exists in run.py:1130, but only on the path for a named key, not on the unpack path (1117). In S3, the two "drop" fixes together cause [same-inputs].

PORT_M
- Strong: all of K's strong points, and S2 adds "**config takes no key of a case" (run.py:1119). On every seed, the first line was enough to reach a passing case.
- Weak: it never names TESTING. The S3 "drop" collision is the same as in K.

PORT_T
- Strong: case name, exact line and the ** cause on every seed. The rest of the run continues.
- Weak: the fix is an empty template, "case(test_config, )" (run.py:1108 builds it from an empty parameter list). The line never says that test_config takes no input, and it is silent on **config. Each seed needs a second run to show the real fault.

PORT_W
- Strong: it names each case and its value ("TESTING = True"), and the exact TypeError with the key. The other 33 items still run.
- Weak: seed 2 passes without a word. The location is oxitest/_bridge/_runners.py:160, not the test file, and there is no fix. The fault is an error at call time, not a refusal at collection.

4. No sum, ranking or weighting is given.

5. Bugs and rough edges (not scored)
- K/M/T: the runtime knows the unpacked keys. cases.py:76 stores `Case(test, args, dict(kwargs), …)`, so case.inputs == {"TESTING": True}. Yet run.py:1091 says "read from the source alone, which cannot say what `*` or `**` unpacks", and run.py:1120 (`if star != "**":`) skips the unknown-key check. So no K/M/T line names TESTING, though it could.
- T: run.py:1108 prints "as case(test_config, )" with a trailing comma and no inputs when the test has no parameter.
- K: the "**config takes no key of a case" hint (run.py:1130) is missing on the unpack path. M adds it there (1119). T has it only at 1120.
- W: the strict "abort" mode does not flag parametrize fields that `**kwargs` takes and that the test never reads (seed 2).
- pytest: the short-summary line is cut off at terminal width.

Files: /tmp/claude-1568/eval/blind/rater1/_review/<VERSION>_s{0..3}.out (output plus "exit=N"); probes in PORT_K_f1drop, PORT_K_f1add, PORT_K_f3drop, PORT_M_f2drop, PORT_T_f1name, PORT_T_f2name (.out beside each); runner script /tmp/claude-1568/eval/blind/rater1/_review/runall.sh.

Not checked: the type checkers (pyright, ty) on the seeds, because the criterion asks only for what the runner prints. I ran each seed once; the output has no timing-dependent parts except the seed number and the durations.
