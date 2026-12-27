All four unmodified copies pass (24 passed, exit 0). I ran every seed, probe and new test in copies under `_review/`.

## 1. Scores on `tests/pyinstrument/test_processors.py`

| Version | 2 Clarity | 1 Readability | 3 Ease of use | 4 Tester complexity | 5 Implementation complexity | 6 Minimum test | 7 Fidelity |
|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 3 | 5 | 4 | 5 | 3 | 5 | reference |
| PORT_F | 4 | 3 | 4 | 2 | 2 | 4 | 4 |
| PORT_M | 3 | 3 | 4 | 2 | 2 | 4 | 4 |
| PORT_Q | 4 | 4 | 3 | 4 | 3 | 4 | 5 |

## 2. Criterion 8, what the line tells

| Version | Seed 1 | Seed 2 | Seed 3 | Seed 4 | Seed 5 |
|---|---|---|---|---|---|
| ORIGINAL_pytest | 4 | no fault | 4 | 4 | no fault |
| PORT_F | 5 | 5 | 5 | 2 | 5 |
| PORT_M | 5 | 5 | 5 | 2 | 5 |
| PORT_Q | 3 | no fault | no fault | 3 | no fault |

## 3. Evidence

### ORIGINAL_pytest, seeds
- **Seed 1, exit 1:** `At index 0 diff: ('work…', 0.35) != ('work…', 0.3 ± 3.0e-07)`. It gives the row, both values and the tolerance. It does not compute the gap, and then prints `Full output truncated, use '-vv'`.
- **Seed 2, no counterpart:** `approx(0.3)` already names no tolerance (line 67). Nearest thing: a bare `0.3`. Exit 1, `0.30000000000000004) != (… 0.3)`.
- **Seed 3, exit 1:** `0.30000000000000004) != (… 0.3 ± 1.0e-20)`. The tiny tolerance is visible beside the reading; no gap.
- **Seed 4, exit 1:** `At index 2 diff: ('work\x00…', 0.5) != ('<module>\x00…', 0.5 ± 5.0e-07)`. It points at the right row, and the wrong name is easy to see.
- **Seed 5, exit 0:** 24 passed, as the tester meant. With seed 1 added, it still explains itself: `0.04999999999999999 = abs((0.35 - 0.3))`.

### PORT_F, seeds
- **Seed 1, exit 1:** `why  [0][1]: 0.05 apart`, under full `expected` and `reading` lines. The second check of the test also ran and reported `0.05 apart`.
- **Seed 2, exit 4:** `project error: [piece-arguments] the approx at line 75 takes no tolerance, and an approx takes one, abs= or rel=`. It gives the line and the cure. pyright and ty also catch it (`No overloads for "approx" match`).
- **Seed 3, exit 1:** `0.3 ± 1.0e-20`, reading `0.30000000000000004`, `why [0][1]: 5.55e-17 apart`. The gap beside the tolerance shows that the tolerance is wrong.
- **Seed 4, exit 1:** only the whole `expected` and `reading` lists, one long line each, and **no `why`**. The reader must find `<module>` against `work` by eye. I wrote `root` as its literal, since the form refuses a name there.
- **Seed 5, exit 4:** `[tolerance-by-hand] line 73 checks a gap and hides the reading: write tree.children[0].time == approx(0.3, abs=1e-9)`. The cure can be pasted, but a check that would hold is refused.

### PORT_M, seeds
- **Seed 1, exit 1:** the same `why [0][1]: 0.05 apart`, and the second check too.
- **Seed 2, exit 4:** the same message, at line 74, where the list's `approx(` opens. Both type checkers catch it.
- **Seed 3, exit 1:** `why [0][1]: 5.55e-17 apart`. All four rows show `± 1.0e-20`, as the one tolerance covers the list.
- **Seed 4, exit 1:** as PORT_F, no `why`.
- **Seed 5, exit 4:** the same `[tolerance-by-hand]` line with the same cure.

### PORT_Q, seeds
- **Seed 1, exit 1:** a diff in which **all four rows** are marked `-` and `+`, for example `- ('[self]', 0.7),` and `+ ('[self]', 0.7 ± 7.0e-07),`. Both values are there, but nothing points to the row or gives the gap. The message closes the block.
- **Seed 2, no counterpart:** `oxi.approx(0.3)` names no tolerance (line 81). Nearest thing: a bare `0.3`. Exit 1, the same four-row diff.
- **Seed 3, exit 0:** 24 passed. `abs=1e-20` is silently ignored, because the default `rel=1e-6` still applies (`_approx.py`: `math.isclose(…, rel_tol=self._rel, abs_tol=self._abs)`). The test stays right, but the tester never learns that the number did nothing. Nearest thing: `rel=0, abs=1e-20`. Exit 1, and it shows `0.3 ± 1.0e-20`.
- **Seed 4, exit 1:** the four-row diff again. The rows line up, so the third pair can be compared, but equal rows are marked too.
- **Seed 5, exit 0:** 24 passed. With seed 1 added it shows only `left: 0.04999999999999999`, `right: 1e-09` and the message; the reading 0.35 is hidden.

### Criterion 2, clarity
- **ORIGINAL:** `(work, approx(0.3))` marks which value may be off, but not by how much. Names are reused (`work`, `SELF_TIME_FRAME_IDENTIFIER`). Few comments.
- **PORT_F:** `("[self]", approx(0.7, rel=1e-6))` (line 76) states on the value itself what may be off and by how much. Everything else is plainly exact.
- **PORT_M:** the tolerance is stated once per list (line 81), but what stays exact is a rule to know. In a probe, `1000001` passed against `approx([("work", 0.3, 1000000)], rel=1e-5)`; PORT_F failed the same data. This file has no int in such a list.
- **PORT_Q:** each assert says its intent, for example `"merging must not change the total time"` (line 47). The tolerance is given only in the module docstring. Line 176 says why `== 0.2` is exact.

### Criterion 1, readability

| Version | Non-blank lines | `approx(` calls | `rel=` |
|---|---|---|---|
| ORIGINAL_pytest | 139 | 17 | 0 |
| PORT_F | 147 | 17 | 17 |
| PORT_M | 150 | 14 | 14 |
| PORT_Q | 152 | 17 | 0 |

- **PORT_F and PORT_M** open with a `warnings.catch_warnings()` import. They use `cast(Frame, …)` three times, `time_before`, and the literal `"work\x00/app/main.py\x005"` where the original says `work`.
- PORT_M's expected list is a cleaner table (lines 76–79) than PORT_F's. That is two statements of the file, so it did not move the score.
- **PORT_Q** reads like the original with longer asserts.

### Criterion 3, ease of use
I added the requested test, and my own: `remove_irrelevant_nodes` drops a call under 1%, while the other calls and the root's time stay. Both passed on the first run in every version (26 passed, exit 0).
- **Type checkers:** none reports anything in the pyinstrument file of any version. Over the whole project, PORT_Q is clean. The other three keep 9 pyright errors and 9 ty diagnostics, all from the loguru side.
- **PORT_F and PORT_M:** a new variable (`result = …`) made `cast` needless in my tests. Refusals are specific, for example `[tolerance-by-hand] line 26 rounds its reading: write x == approx(0.3, abs=5e-10)`. A plain check failure gives no line number.
- **PORT_Q:** each assert needs a message; without one the whole run aborts: `bare-assert  line 5`, exit 3. The list diff is noisy, and seed 3 passes in silence.

### Criterion 4, tester complexity
- **ORIGINAL:** `approx`, `assert`, `test_`.
- **PORT_Q:** adds a message on every assert and a private name for helpers (their note; I did not probe the helper rule).
- **PORT_F and PORT_M:** a 211-line sheet. This file needs: act before checks, one comparison per assert, no bare assert, literal expected values, one explicit tolerance, where `approx` goes, and no warning filter left at import. I confirmed refusals for a bare assert, a computed value, a constant's name, an act after a check, and two tolerances.

### Criterion 5, implementation complexity
- **ORIGINAL:** 39,730 lines of Python in `_pytest`, of which `approx.py` is 1,142. No workaround.
- **PORT_Q:** 18,657 lines of Python (`_approx.py` is 193) plus a 14 MB compiled module. No workaround in this file.
- **PORT_F and PORT_M:** a 52-line stub (byte-identical in both) and a 7.4 MB compiled module that I could not read. The sheet demands path watching, a fork per case, checks rewritten and read alone, and refusals before, after and during the run. The file works around the import filter, `Optional` narrowing, the constant's name, and the end of the act.

### Criterion 7, fidelity
All three ports keep 31 asserts, the same inputs, the same numbers, the same effective tolerance (1e-6 relative) and the exact `== 0.2` pair.
- **PORT_F and PORT_M:** the time before the processor is read before it, but checked after. If a processor returns `None`, the case ends with `raised: AttributeError: 'NoneType' object has no attribute 'self_check'` (exit 4), so `assert frame is not None` can never fail there. `"[self]"` as a literal checks a little more: it pins the constant's value. All checks run after one fails.
- **PORT_Q:** the same order and checks. A `None` gives `value: None` with the message. It only adds messages and annotations.

## 4. Strong and weak points

**ORIGINAL_pytest**
- Strong: the shortest file, with the fewest names to learn.
- Strong: `At index 2 diff` finds a wrong name (seed 4); it explains a hand-made gap in full.
- Weak: the tolerance is invisible in the code.
- Weak: list diffs are truncated at `-v`; it stops at the first failed assert.

**PORT_F**
- Strong: each float carries its own tolerance; ints and names beside it stay exact.
- Strong: `why [0][1]: 0.05 apart`; seeds 2 and 5 name the cure.
- Weak: `rel=1e-6` appears 17 times.
- Weak: no pointer for a wrong name (seed 4).
- Weak: many rules, and visible workarounds at lines 3–8, 41–43 and 75.

**PORT_M**
- Strong: the expected list is a plain table with one tolerance.
- Strong: the same `why` line and the same cures as PORT_F.
- Weak: the tolerance also covers ints, so an int that is off can pass.
- Weak: one list cannot give two floats different tolerances, nor keep one float exact.
- Weak: the same seed 4 gap, rules and workarounds as PORT_F.

**PORT_Q**
- Strong: the closest port, and each assert says its intent.
- Strong: clean type checkers over the whole project.
- Weak: the diff marks equal rows as different (seeds 1 and 4).
- Weak: `abs=1e-20` is accepted and has no effect (seed 3).
- Weak: the message repeats the intent, not the fault.

## 5. Minimum working test
All four pass, exit 0. Files: `/tmp/eval-frames-k3/blind/rater1/_review/min_<version>/tests/test_sum.py`.

| Version | Non-blank lines | Imports | Names to know |
|---|---|---|---|
| ORIGINAL_pytest | 3 | 1 | `approx`, `test_` |
| PORT_F | 3 | 1 | `approx`, `abs=` or `rel=`, `test_`, and `[tool.purba]` in a `pyproject.toml` |
| PORT_M | 3 | 1 | the same as PORT_F |
| PORT_Q | 3 | 1 | `oxi`, `approx`, `test_`, and the message that strict mode wants |

The check is `== approx(0.3)` in the original, `== approx(0.3, abs=1e-9)` in PORT_F and PORT_M, and `== oxi.approx(0.3), "the parts add up"` in PORT_Q.

## 6. Bugs and rough edges (not scored)
- **PORT_F and PORT_M, mixed fault:** with a wrong name at `[0][0]` and a wrong float at `[1][1]`, `why` names only `[1][1]: 0.2 apart`. The first wrong item is not mentioned.
- **PORT_F and PORT_M, wrong length:** a list with one row too few also gets no `why`.
- **PORT_F and PORT_M, plain import:** without the `catch_warnings` wrapper (tried in PORT_F), the file does not load and its 4 tests are `blocked` (exit 4).
- **PORT_F and PORT_M, no config:** `invocation error: no pyproject.toml holds [tool.purba]; add one with it to .`, exit 3. The sheet does not say this.
- **PORT_F and PORT_M, sheet against output:** the sheet promises `✓`, `✗` and `!`; the runner prints `passed`, `failed` and `project error`.
- **PORT_M:** two misplaced `approx` on one line print the same refusal twice.
- **PORT_Q:** `-vv` prints dots and no test names when piped.

**Limits:** `purba`'s runner is compiled, so criterion 5 for PORT_F and PORT_M rests on the sheet, the stub and its behaviour. The differences between PORT_F and PORT_M come from two statements of this file and from my probes. Integer scores hide small differences, such as PORT_M's cleaner list.
