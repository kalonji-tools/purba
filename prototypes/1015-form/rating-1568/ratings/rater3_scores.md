Rater 3 report, criterion 8: what the printed line tells

I ran all five versions on the three seeds, each in its own copy, with TMPDIR set under `_review/tmp/`. The three form runners (K, M, W) refuse only the bad case. Each one prints the case name and its exact line, and lets the other 33 cases run. Their run.py files differ only in the hint after "unpacks its inputs with **" (K run.py:1108, M/W run.py:1115-1119). K's hint is a broken template. M and W say what to change and quote the exact text to drop. Only M also says why `**config` does not take the key. No form runner can name the key TESTING, because it reads only the source text, not what the dict holds. pytest names TESTING and the test, but gives no line and no fix, and it stops the whole run. oxitest names the case and TESTING, but points at its own internal frame. In seed 2 it runs with no fault.

Every version passed its baseline run (exit 0). The seeded files are at `/tmp/claude-1568/eval/blind/rater3/_review/s{1,2,3}/<version>/tests/flaskr/test_factory.py`. The full output is at `_review/s{N}-<version>.out` and each exit code at `_review/s{N}-<version>.exit`.

**1. Scores (criterion 8, "What the line tells")**

| version | seed 1 | seed 2 | seed 3 |
|---|---|---|---|
| ORIGINAL_pytest | 4 | 3 | 4 |
| PORT_K | 2 | 2 | 2 |
| PORT_M | 4 | 4 | 4 |
| PORT_T (oxitest) | 3 | no fault | 3 |
| PORT_W | 4 | 3 | 4 |

The scale I used:
- **5:** tells what went wrong, which case and line, and the exact change.
- **4:** tells all three, but one of them is only partial.
- **3:** tells two clearly; the third is missing or confusing.
- **2:** tells where, but what to change is wrong or broken.
- **1:** misleading.

**2. Evidence for each score**

ORIGINAL_pytest (exit 2 on every seed; "collected 32 items / 1 error", then "Interrupted: 1 error during collection")
- S1 (4): `In tests/flaskr/test_factory.py::test_config: function uses no argument 'TESTING'`.
  - It names the key and the test exactly.
  - The fix (add the parameter or drop it from parametrize) follows from the line, but the line does not say it.
  - There is no line number.
  - The summary line is cut off: `ERROR tests/flaskr/test_factory.py - Failed: In tests/flaskr/test_factory.py:...`.
- S2 (3): the same line, word for word, although the function takes `**config`.
  - A reader looking at `def test_config(**config)` is not told why `**config` does not count.
  - "function uses no argument" contradicts what the reader sees in the code.
- S3 (4): the same single line. That is right, because the fault is in one decorator. It tells as much as in S1.

PORT_K (exit 1; "34 cases: 33 passed · 0 failed · 1 refused", and 35 cases with 2 refused in S3)
- S1 (2): `testing_on (line 51) unpacks its inputs with **: name each input, as case(test_config, )`.
  - The case and its line are exact.
  - The template is empty, because test_config has no inputs. "Name each input" and an empty example contradict each other.
  - The line does not say that test_config takes no such input.
  - Probe: I wrote the template as printed, `case(test_config, )`. The run then passed ("2 cases: 2 passed", exit 0), and TESTING was silently gone.
- S2 (2): the same line. It does not mention `**config`, and it gives the same empty template.
- S3 (2): one line for each case, `testing_on (line 52)` and `testing_off (line 53)`. Both lines are correct, and both have the same empty template.

PORT_M (exit 1; the same counts as K)
- S1 (4): `testing_on (line 51) unpacks its inputs with **: add each input to test_config, or drop **settings from testing_on`.
  - It gives the case, the line, and two fixes, and it quotes the exact text to drop.
  - It cannot name TESTING ("each input").
  - Probe: I added `TESTING` to test_config and kept `**settings`. The case was refused again: `name each input, as case(test_config, TESTING=…)`. So the "add" fix takes two rounds, but the second line guides it well.
- S2 (4): the same line, plus `; **config takes no key of a case`. This answers the question the reader has in seed 2. It keeps the same two gaps as S1.
- S3 (4): `... or drop **on from testing_on` and `... or drop **off from testing_off`. Each line quotes its own dict.

PORT_T, oxitest (S1 and S3 exit 1 with "2 errors · 33 passed"; S2 exit 0 with "35 passed")
- S1 (3): there is one block for each case, `testing_on - test_config`, holding `TESTING = True`, then `fn(**all_kwargs)`, then `TypeError: test_config() got an unexpected keyword argument 'TESTING'`.
  - The fault, the case and the value are clear.
  - The only location given is `oxitest/_bridge/_runners.py:160`, which is the runner's own code. No test file or line is given.
  - No fix is given.
- S2 (no fault): both cases passed (35 passed, against 34 at baseline). `**config` silently takes TESTING, and nothing reads it.
- S3 (3): by the brief, this seed has the same source as S1, and the output is the same, with two identical blocks.

PORT_W (exit 1; the same counts as K)
- S1 (4): the same text as M: `... add each input to test_config, or drop **settings from testing_on`.
- S2 (3): `testing_on (line 51) unpacks its inputs with **: add each input to test_config, or drop **settings from testing_on`.
  - It has no `**config` clause, although W's run.py:1130 has that clause on the named-key path.
  - "Add each input to test_config" is confusing when test_config already takes `**config`.
- S3 (4): the same as M S3.

**3. Strong and weak points**

ORIGINAL_pytest
- Strong: it is the only version whose line names the key TESTING, together with `file::test`.
- Weak:
  - There is no line number and no fix.
  - The S2 message ignores `**config`.
  - One bad decorator stops the whole run: 32 items were collected and 0 ran.
  - The summary line is cut off.

PORT_K
- Strong:
  - It refuses before the run and names the case variable with its exact line (51, 52, 53, all checked against the file).
  - The other 33 cases still run.
- Weak:
  - The hint `case(test_config, )` is malformed. When a test has no inputs, run.py:1108 fills the template with an empty list.
  - The hint never says that the test lacks the input, or that `**config` takes no key.

PORT_M
- Strong:
  - It refuses before the run and gives the exact line.
  - It quotes the source text to drop (`**settings`, `**on`, `**off`).
  - It is the only version that says why `**config` does not help (S2).
  - When TESTING is written as a named key, the line names it: probe line `gives TESTING, which is no input of test_config: add the input TESTING to test_config, or drop TESTING from testing_on`.
- Weak:
  - It cannot name the unpacked key.
  - "Add each input" alone does not clear the refusal; a second round is needed (probe b).

PORT_T
- Strong:
  - Each case is named with its value (`TESTING = True`).
  - The Python TypeError is familiar, and the other tests still run.
- Weak:
  - The only location shown is the runner's internal frame.
  - It finds the fault only at call time, as an "error", although `strict = "abort"` is set (PORT_T/pyproject.toml).
  - Seed 2 runs and passes with the case's value thrown away.

PORT_W
- Strong: the same as M on seeds 1 and 3.
- Weak: on seed 2, the `**config` explanation is missing on the unpack path, although the same runner prints it for a named key.

**4.** As asked, there is no sum, ranking or weighting.

**5. Bugs and rough edges (not scored)**
- K: the hint `name each input, as case(test_config, )` is malformed when the test has no parameters. Followed literally, the case passes and TESTING is silently lost (probe a, exit 0). M and W gave the same pass when I dropped `**settings` as they say. So a case with no inputs, of a test with no inputs, is accepted with no line.
- K/M/W: FORM.md says "A failed or refused case says how to repeat its values of random: python run.py --seed N file". No refused case printed that line. A refusal before the run may not need it.
- oxitest: RUN.md gives `-vv`, but the output is only dots and a count. No case names appear unless a case fails.
- oxitest: strict mode let a parametrize field that the test does not take reach call time (S1/S3), and let it pass silently into `**config` (S2).
- pytest: the short summary line cuts off the only useful text.

I did not run the type checkers (pyright or ty) on the seeds, because `uvx` may download, which the brief forbids. Their lines might add information that this report does not cover. The oxitest seeds 1 and 3 are the same source by the brief's definition, so their two scores are one measurement.
