Rater 2 report, criterion 8: what the printed line tells

All three `case` ports (K, M, T) refuse every seed before it runs, and they point at the exact case and line. None of them names the key `TESTING`, although the runner holds it at run time. They differ only in the fix they print when the test takes no input:
- K prints an empty template, `case(test_config, )`.
- M names the dict to drop.
- T does what M does, and also says why `**config` does not take the key.

pytest stops collection with one line that names the test and `TESTING`, but no line number. oxitest gives each case a `TypeError` that names `TESTING`, but the error points into oxitest's own code. oxitest runs seed 2 with no fault.

I ran every seed with the RUN.md command (exit codes are below). I also ran follow-up probes that apply each printed fix, to see whether the fix leads to a passing run.

**1. Scores (criterion 8)**

| version | seed 1 | seed 2 | seed 3 |
|---|---|---|---|
| ORIGINAL_pytest | 4 | 3 | 4 |
| PORT_K | 2 | 2 | 2 |
| PORT_M | 4 | 3 | 4 |
| PORT_T | 4 | 4 | 4 |
| PORT_W | 3 | no fault | 3 |

**2. Evidence for each score**

ORIGINAL_pytest (exit 2 on all three seeds):
- **Seed 1:** `In tests/flaskr/test_factory.py::test_config: function uses no argument 'TESTING'`.
  - It names the file, the test and the key. It gives no line.
  - The fix is implied, not stated. Adding the argument (`def test_config(TESTING)`) gave "34 passed" in one step.
- **Seed 2:** the line is the same, word for word, although `test_config` takes `**config`.
  - It does not say why `**config` does not count. A tester who wrote `**config` to catch the key gets no answer.
- **Seed 3:** the same single line covers both values. The fault is at the test level, so one line is correct.

PORT_K (exit 1; the other 33 cases still ran):
- **Seed 1:** `testing_on (line 53) unpacks its inputs with **: name each input, as case(test_config, )`.
  - The case and line are exact. It hides that `TESTING` is no input of `test_config`.
  - "Name each input" and the empty template contradict each other.
  - Followed literally, `case(test_config)` passes (exit 0). Read as "name TESTING", `case(test_config, TESTING=True)` gives a second refusal: `gives TESTING, which is no input of test_config: add the input TESTING to test_config, or drop TESTING from testing_on`.
- **Seed 2:** the line is identical to seed 1. It ignores `**config` and gives the same empty template.
  - Naming the key gives a second refusal that ends `; **config takes no key of a case`. That reason comes one run late.
- **Seed 3:** two lines, one for each case, with the right lines (54 and 55). Both carry the same empty template `case(test_config, )`.

PORT_M (exit 1):
- **Seed 1:** `testing_on (line 53) unpacks its inputs with **: add each input to test_config, or drop **settings from testing_on`.
  - It gives the case, the line, the test, and two concrete fixes. It quotes the exact text to drop.
  - "Drop" passes in one step (exit 0).
  - "Add each input" alone, `def test_config(TESTING: bool)` with `**settings` kept, gives a second refusal: `name each input, as case(test_config, TESTING=…)`. Adding the input and naming it both passes.
  - It does not name `TESTING`.
- **Seed 2:** the line is the same as seed 1. "Add each input to test_config" is unclear for a test that already has `**config`, and no reason is given. "Drop" passes (exit 0).
- **Seed 3:** `testing_on (line 54) … drop **on from testing_on` and `testing_off (line 55) … drop **off from testing_off`. Each case gets its own dict name.

PORT_T (exit 1):
- **Seed 1:** the same line as M, with the same follow-up behaviour. It does not name `TESTING`.
- **Seed 2:** `testing_on (line 53) unpacks its inputs with **: add each input to test_config, or drop **settings from testing_on; **config takes no key of a case`.
  - It is the only version that tells the tester why `**config` does not catch the key.
  - "Drop" passes (exit 0). It still does not name `TESTING`, and the "add" path still needs a second run.
- **Seed 3:** the same as M, with a dict name for each case.

PORT_W (oxitest):
- **Seed 1 (exit 1, "2 errors · 33 passed"):** `testing_on - test_config`, then `TESTING = True`, then `fn(**all_kwargs)`, then `TypeError: test_config() got an unexpected keyword argument 'TESTING'`, with the location `…/site-packages/oxitest/_bridge/_runners.py:160`.
  - The fault is clear, and the case, test, key and value are named.
  - There is no location in the tester's own file or at the `@oxi.parametrize`.
  - The fix is implied. Adding `TESTING: bool` passed in one step ("35 passed").
- **Seed 2:** no fault. "35 passed", exit 0. `**config` takes `TESTING` silently, and both cases pass.
- **Seed 3:** the code is the same as seed 1 here, because both seeds have two dataclass cases. The output is the same as seed 1: two blocks, one per case.

**3. Strong and weak points**

ORIGINAL_pytest:
- Strong:
  - It names the real mismatch, `TESTING`, in one line.
  - Its implied fix is one step to green.
- Weak:
  - There is no line number, and the fix is not stated.
  - It gives no reason why `**config` does not count (seed 2).
  - One collection error stops the whole run: "Interrupted: 1 error during collection", so none of the other 32 items ran.

PORT_K:
- Strong:
  - It refuses before the run, with the exact case name and line.
  - It gives one line for each case (seed 3), and the rest of the suite still runs.
- Weak:
  - The empty template `case(test_config, )` comes from `PORT_K/run.py:1108`, which joins an empty parameter list.
  - It does not say that the test takes no input.
  - The real mismatch (`TESTING` is no input) surfaces only on a second run.
  - `**config` is not addressed until a later run.

PORT_M:
- Strong:
  - It offers two concrete fixes, and quotes the exact unpacked text (`**settings`, `**on`, `**off`).
  - The "drop" fix passes in one step.
  - "Add each input to test_config" tells the tester that the test lacks the inputs.
- Weak:
  - It does not name `TESTING`.
  - The "add" option alone leads to a second refusal.
  - Seed 2 gives no reason why `**config` does not take the key.

PORT_T:
- Strong:
  - Everything M has.
  - `; **config takes no key of a case` (`PORT_T/run.py:1119`) answers the seed-2 question in the first run.
- Weak:
  - It does not name `TESTING`.
  - The "add" option alone leads to a second refusal (the same probe result as M).

PORT_W:
- Strong:
  - It names the key, its value and each case. Its implied fix is one step to green.
  - The rest of the suite runs.
- Weak:
  - The only location it prints is inside oxitest's own code (`_runners.py:160`), not the tester's code.
  - The fault counts as an "error", not a refusal. There is no collection-time check that the case fields match the test's parameters, even under `strict = "abort"`.
  - Seed 2 passes silently.

**4.** No sum, ranking or weighting is given.

**5. Bugs and rough edges (not scored)**
- **K: empty template.** For a test with no parameters, K prints `name each input, as case(test_config, )` (`PORT_K/run.py:1108`).
- **K/M/T: the key is never named.** `cases.py:72-75` stores `dict(kwargs)` at run time, so the runner holds `{"TESTING": True}`. Still, the line says only "each input". The comment at `run.py:1091` claims that the source "cannot say what `**` unpacks", but the runtime data can.
- **M/T: the first fix is incomplete.** "Add each input to test_config, or drop …" treats "add" as a full fix. It is only the first of two steps.
- **K/M/T are near copies.** The runners differ only at `run.py:1107-1119`. FORM.md, NOTES.md, cases.py and the ported tests are byte-identical.
- **W: silent pass.** Seed 2 runs with no fault, and `strict = "abort"` does not catch a parametrize field that only `**config` takes.
- **W: `-vv` prints only dots.** It shows no test names.
- **pytest: truncated summary.** The short summary line is cut: `Failed: In tests/flaskr/test_factory.py:...`.

Every run's output and exit code is kept in `/tmp/claude-1568/eval/blind/rater2/_review/full_*.txt` (the RUN.md command on the whole `tests/` folder) and `_review/out_*.txt` (`test_factory.py` alone). The follow-up probes are in `_review/probes/`, with their outputs in `_review/probes/out_*.txt`; `_review/probes/make.py` builds the K/M/T probes, while `probes/ORIG_fix` and `probes/W_fix` were edited by hand.

I did not run the type checkers on the seeds, so I cannot say whether pyright or ty would flag `**settings` before a run. I placed the seed lines after `test_config`'s body, with two blank lines between, so the line numbers depend on that placement.
