I ran all four versions, the five seeds, two added tests, and about 20 extra probes, each in its own copy under `/tmp/eval-frames-k3/blind/rater3/_review/runs/<version>_<name>/` (output in `RESULT.txt`). The unchanged copies all pass 24 of 24 with exit 0. "TP" below is `tests/pyinstrument/test_processors.py`.

## 1. Scores on criteria 2, 1, 3, 4, 5, 6, 7

| Version | 2 Clarity | 1 Readability | 3 Ease of use | 4 Tester complexity | 5 Implementation complexity | 6 Minimum test | 7 Fidelity |
|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 4 | 5 | 4 | 5 | 3 | 5 | reference |
| PORT_B | 4 | 3 | 3 | 2 | 2 | 4 | 4 |
| PORT_H | 4 | 4 | 3 | 4 | 3 | 4 | 5 |
| PORT_K | 5 | 3 | 3 | 2 | 2 | 4 | 4 |

## 2. Scores on criterion 8, per seed

| Version | Seed 1 | Seed 2 | Seed 3 | Seed 4 | Seed 5 |
|---|---|---|---|---|---|
| ORIGINAL_pytest | 4 | no fault | 4 | 4 | no fault |
| PORT_B | 5 | 5 | 5 | 2 | 5 |
| PORT_H | 2 | no fault | no fault (see note) | 2 | no fault |
| PORT_K | 5 | 5 | 5 | 2 | 5 |

Note on PORT_H, seed 3: the seed as written passes, because the larger of `rel` and `abs` wins and `rel` stays at 1e-6. The tester's 1e-20 is ignored without a word. The nearest thing that fails, `rel=0, abs=1e-20`, would score 2.

## 3a. Evidence of the seeds

**ORIGINAL_pytest**
- Seed 1, exit 1: `At index 0 diff: ('work…', 0.35) != ('work…', 0.3 ± 3.0e-07)`. It names the row and both values, but not the gap. The full diff is truncated at `-v`.
- Seed 2: no fault, since `approx(0.3)` (TP:67) already names no tolerance. Probe with `rel=None, abs=None`: 24 passed, exit 0.
- Seed 3, exit 1: `0.30000000000000004) != (…, 0.3 ± 1.0e-20)`. The tiny tolerance is visible. `abs=` alone switches the default `rel` off.
- Seed 4, exit 1: `At index 2 diff: ('work…', 0.5) != ('<module>…', 0.5 ± 5.0e-07)`. It names the right row, and the two names sit side by side.
- Seed 5, exit 0: 24 passed, as the tester meant. With seed 1 added, the hand check prints `assert 0.04999999999999999 < 1e-09` and `where 0.35 = Frame(…).time`, so the reading is still shown.

**PORT_B**
- Seed 1, exit 1: `why [0][1]: 0.05 apart`, under one-line `expected` and `reading` lists. The second list check is also reported, with the same gap.
- Seed 2 (the list loses its tolerance), exit 4: `[piece-arguments] the approx at line 74 takes no tolerance, and an approx takes one, abs= or rel=`. It gives the line, the fault and the cure.
- Seed 3 (whole list), exit 1: `0.3 ± 1.0e-20` against `0.30000000000000004`, `why [0][1]: 5.55e-17 apart`. All four rows show `± 1.0e-20`.
- Seed 4, exit 1: only `expected […]` and `reading […]`, with **no `why` line**. I had to compare four tuples by eye, and the harmless `0.30000000000000004` draws the eye first.
- Seed 5, exit 4: `[tolerance-by-hand] line 73 checks a gap and hides the reading: write tree.children[0].time == approx(0.3, abs=1e-9)`. It gives the exact replacement.

**PORT_H**
- Seed 1, exit 1: a diff with `-` on all four read rows and `+` on all four expected rows, so three correct rows look wrong. No index, no gap. The message says what the check is about.
- Seed 2: no fault, since `oxi.approx(0.3)` (TP:81) names no tolerance. Probe with `None, None`: exit 1, `TypeError: must be real number, not NoneType`, raised inside `oxitest/_bridge/_approx.py:80`.
- Seed 3, exit 0: 24 passed (note above). With `rel=0`, exit 1: the same all-rows diff, containing `0.3 ± 1.0e-20`.
- Seed 4, exit 1: the same all-rows diff. Nothing marks the row with the wrong name.
- Seed 5, exit 0: 24 passed. With seed 1 added, it prints `- left: 0.04999999999999999`, `+ right: 1e-09`, so the reading 0.35 is hidden.

**PORT_K**
- Seed 1, exit 1: `why [0][1]: 0.05 apart`. Both list checks are reported, as in PORT_B.
- Seed 2, exit 4: `[piece-arguments] the approx at line 75 takes no tolerance, …`. The line is that of the row itself.
- Seed 3, exit 1: `why [0][1]: 5.55e-17 apart`. Only the first row shows `± 1.0e-20`, so it stands out.
- Seed 4, exit 1: no `why` line, the same gap as PORT_B.
- Seed 5, exit 4: the same `[tolerance-by-hand]` line as PORT_B, with the replacement.

## 3b. Evidence of the criteria

**2 Clarity**
- ORIGINAL: `(work, approx(0.3))` (TP:67) shows which value may be off, but not by how much.
- PORT_K: `("work…", approx(0.3, rel=1e-6))` (TP:75) shows which value, by how much, and that the name is exact.
- PORT_B: one `rel=1e-6` for the list (TP:81) names the size. The reader must know that strings stay exact and that ints do not. Probe: `1000001` passed against `1000000` in a list with `abs=2`.
- PORT_H: messages state intent (`"the merged frame holds both times"`, TP:55), but the tolerance is hidden and a list failure is unclear.

**1 Readability**
- Non-blank lines: ORIGINAL 139, PORT_B 150, PORT_H 152, PORT_K 147.
- PORT_B and PORT_K open with a `with warnings.catch_warnings():` import (TP:7). They add three `cast(Frame, …)` calls and move the first time check away from its step (`time_before`).
- PORT_B's list is cleaner; PORT_K repeats `rel=1e-6` on each row but looks like pytest.
- PORT_H reads as the original with messages.

**3 Ease of use**
- The required test and my own both passed in all four. My own test: no samples give `None`, and one sample gives one exact self-time row.
- With the expected 0.3 changed to 0.4 in the required test:
  - ORIGINAL prints `Differing items: {'strip_newlines': 0.30000000000000004} != {… 0.4 ± 4.0e-07}`.
  - PORT_B and PORT_K print `why ['strip_newlines']: 0.1 apart`.
  - PORT_H marks both rows.
- Type checkers: TP has no diagnostics in any version, also after my tests. The 9 pyright errors and 9 ty diagnostics in ORIGINAL, PORT_B and PORT_K are all in the loguru files; PORT_H is fully clean.
- Pyright and ty flag a missing tolerance in PORT_B and PORT_K (`No overloads for "approx"…`).
- PORT_B and PORT_K refuse common pytest habits: `assert tree`, a check in mid-act, and a constant as an expected value.
- PORT_K's error for a wrapped list is clear: `takes a list, and an approx takes one number`. PORT_B's error for an inner `approx` misleads: `computes approx(…), and an expected value is a literal`.
- PORT_H aborts with exit 3 on a missing message (`bare-assert line 78`) or a public helper (`module-level-def`).

**4 Complexity for the tester**
- ORIGINAL: `assert` and `approx`.
- PORT_H: adds a message per assert, the underscore helper rule, and the `oxi` name.
- PORT_B and PORT_K: one comparison per check, literal expected values, the act ends at the first check, a mandatory tolerance, `cast`, and the filter guard. They differ only in where `approx` goes.

**5 Complexity of the implementation**
- pytest: `_pytest` is 39,730 lines, `approx.py` 1,142, and the assertion package 2,482.
- oxitest: 18,667 lines of Python; its `approx` is about 200.
- purba is compiled, so I could not read its runner. Its stub is only 52 lines and identical in both ports.
- Its sheets demand much: code checks before the run, a fork per case, each check read alone, path watching, and filter watching. The ports work around the filter watch and the lack of narrowing.

**6 Minimum working test:** see section 5.

**7 Fidelity**
- PORT_H: same checks, order, values and defaults; only messages and annotations were added.
- PORT_B and PORT_K: the same values and an equal tolerance here, but:
  - `time_before` is checked after the processor has run.
  - `assert frame is not None` can never fail, because `self_check()` runs first.
  - `SELF_TIME_FRAME_IDENTIFIER` became `"[self]"`, which also pins the constant's text.

## 4. Strong and weak points

**ORIGINAL_pytest**
- Strong: shortest file, fewest rules, and `At index N diff` finds the row for a wrong float and a wrong name alike.
- Strong: a hand-written gap still shows its reading on failure.
- Weak: the tolerance is invisible in the code, and no gap is printed.
- Weak: the diff is cut at `-v`; `-vv` marks every float line.

**PORT_B**
- Strong: one stated tolerance per list, rows stay plain data, and `why` gives position and gap.
- Strong: seeds 2 and 5 are refused with the cure.
- Weak: a wrong name gets no `why` (seed 4).
- Weak: the tolerance also loosens ints in the list, and the inner-`approx` error misleads.
- Weak: the `cast`, filter guard and literal rules add noise.

**PORT_H**
- Strong: closest to the original, every check says its purpose, and both type checkers are clean.
- Weak: list diffs mark every row (seeds 1 and 4), with no index or gap.
- Weak: `abs=1e-20` is silently overruled (seed 3).
- Weak: `approx` around a list with strings gives `TypeError: approx() expects a number, sequence, or mapping`, which does not name the string.

**PORT_K**
- Strong: each float carries its tolerance and everything beside it is exact, in the code and on the screen.
- Strong: the same good `why`, and refusals that name the cure; the line number points at the row.
- Weak: `rel=1e-6` is repeated on every float.
- Weak: a wrong name gets no `why` (seed 4), and it has the same `cast`, guard and literal overhead as PORT_B.

## 5. Minimum working test

Files are in `/tmp/eval-frames-k3/blind/rater3/_review/mwt/<version>/tests/test_sum.py`. All four pass with exit 0.

| Version | Non-blank lines | Imports | Names to know |
|---|---|---|---|
| ORIGINAL_pytest | 3 | 1 | `approx` |
| PORT_B | 3 | 1 | `approx`, `abs=` (or `rel=`) |
| PORT_H | 3 | 1 | `oxi.approx`, plus a message under this project's strict mode |
| PORT_K | 3 | 1 | `approx`, `abs=` (or `rel=`) |

PORT_B and PORT_K also need a `pyproject.toml` holding `[tool.purba]`. Without it: `invocation error: no pyproject.toml holds [tool.purba]`, exit 3.

## 6. Bugs and rough edges (not scored)

- **PORT_B and PORT_K, misleading `why`:** when the name and the float of one row are both wrong, `why [1][1]: 0.1 apart` names only the float.
- **PORT_B and PORT_K, no `why`** for a list of the wrong length, or for a float with no `approx`.
- **PORT_B and PORT_K, tags:** with the port's own `pyproject.toml`, the one-test project exits 4, although its test passed: `no test carries the tag "network"`.
- **PORT_B and PORT_K, filter guard:** without it, all four tests are blocked by `[hook-replaced]`, which names neither the import nor a cure.
- **PORT_B and PORT_K, sheet and runner differ:** `FORM.md` shows `✓`, `!` and a seed line; the runner prints `passed` and `project error`.
- **PORT_H, piped `-vv`** prints dots, not test names.

Not checked: the source of the compiled runners, and the ports' claims about the loguru file. The boundary calls are mine: PORT_H seed 3 as "no fault", and a passing seed 5 as "no fault".
