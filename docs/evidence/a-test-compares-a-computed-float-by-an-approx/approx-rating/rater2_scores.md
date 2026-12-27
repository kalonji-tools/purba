All scores are on `tests/pyinstrument/test_processors.py`. I ran everything on copies under `_review/`. "TP" below is that file.

## 1. Scores by criterion (5 = best; on 4 and 5, 5 = simplest)

| Version | 2 Clarity | 1 Readability | 3 Ease of use | 4 Tester complexity | 5 Implementation complexity | 6 Minimum test | 7 Fidelity |
|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 3 | 5 | 4 | 5 | 3 | 5 | reference |
| PORT_M | 4 | 4 | 3 | 4 | 3 | 4 | 5 |
| PORT_R | 3 | 3 | 3 | 2 | 2 | 4 | 4 |
| PORT_T | 4 | 3 | 4 | 2 | 2 | 4 | 4 |

## 2. Criterion 8, what the line tells, per seed

| Version | Seed 1 | Seed 2 | Seed 3 | Seed 4 | Seed 5 |
|---|---|---|---|---|---|
| ORIGINAL_pytest | 4 | no fault | 3 | 4 | no fault |
| PORT_M | 2 | no fault | 1 | 2 | no fault |
| PORT_R | 5 | 5 | 4 | 2 | 5 |
| PORT_T | 5 | 5 | 4 | 2 | 5 |

Seed 5 is "no fault" where the framework accepts the hand comparison and the run passes, as the tester meant. PORT_M on seed 3 gets a 1, not "no fault": the tolerance is there, but it is silently not applied.

## 3. Evidence of the seeds

**ORIGINAL_pytest**
- S1, exit 1: `At index 0 diff: ('work…', 0.35) != ('work…', 0.3 ± 3.0e-07)`. It gives the row and both values. It computes no gap, the full diff is cut ("use '-vv' to show"), and it stops at the first assert.
- S2: `approx(0.3)` already names no tolerance (TP:67), so there is nothing to seed.
- S3, exit 1: `At index 0 diff: (…, 0.30000000000000004) != (…, 0.3 ± 1.0e-20)`. The tiny tolerance is visible; the reader subtracts to find the gap.
- S4, exit 1: `At index 2 diff: ('work…', 0.5) != ('<module>…', 0.5 ± 5.0e-07)`. It names the right row. Only `-vv` puts carets under the name.
- S5, exit 0: 24 passed, nothing printed. With seed 1 added, it prints `0.04999999999999999 < 1e-09 … where 0.35 = Frame(…).time`, so the reading is still visible.

**PORT_M**
- S1, exit 1: all four rows print as `-` and again as `+`, equal rows included (`- ('[self]', 0.7),` / `+ ('[self]', 0.7 ± 7.0e-07),`). There is no index and no gap. The message states the intent.
- S2: no tolerance is named (TP:81), so there is no fault to seed.
- S3, **exit 0, 24 passed**: `abs=1e-20` has no effect. `approx` keeps `rel=1e-6` as a default beside it (`_approx.py`, `math.isclose(rel_tol=self._rel, abs_tol=self._abs)`), and nothing says so.
- S4, exit 1: the same 4 + 4 marked rows. The wrong name must be found by eye.
- S5, exit 0: passes. With seed 1 added, it prints only `left: 0.04999999999999999`, `right: 1e-09`, and the message; the reading 0.35 is not shown.

**PORT_R**
- S1, exit 1: `expected […0.3 ± 3.0e-07…]`, `reading […0.35…]`, `why [0][1]: 0.05 apart`. The second list check is also reported.
- S2, exit 4: `[piece-arguments] the approx at line 74 takes no tolerance, and an approx takes one, abs= or rel=`. Pyright and ty also flag it (`No overloads for "approx"`).
- S3, exit 1: all four values show `± 1.0e-20`; `why [0][1]: 5.55e-17 apart`. It gives the cause, with no advice to loosen.
- S4, exit 1: `expected` and `reading` are long one-line lists, and there is **no `why` line**. The name is found by eye.
- S5, exit 4: `[tolerance-by-hand] line 74 checks a gap and hides the reading: write tree.children[0].time == approx(0.3, abs=1e-9)`. The cure can be pasted in.

**PORT_T**
- S1, exit 1: the same `why [0][1]: 0.05 apart`, on both list checks.
- S2, exit 4: the same refusal, at line 75, the exact row. Both type checkers flag it too.
- S3, exit 1: only the bad value shows `± 1.0e-20`, beside `± 7.0e-07` and others; `why [0][1]: 5.55e-17 apart`.
- S4, exit 1: the same as PORT_R, with no `why`.
- S5, exit 4: the same refusal and cure as PORT_R.

With seeds 1 and 4 together, PORT_R and PORT_T name only the float in `why`. ORIGINAL_pytest names only index 0. PORT_M names nothing.

## Evidence of the criteria

**2 Clarity**
- ORIGINAL_pytest: `(work, approx(0.3))` shows which value may be off, but not by how much. Few checks state a reason.
- PORT_M: every assert has a reason ("the two adjacent self-time frames become one", TP:48). The tolerance appears only in the module docstring (TP:3).
- PORT_R: the amount is written, once, at the end of the list (`rel=1e-6`, TP:81). Which values stay exact must be known from the rules. In my own test an exact count printed as `3 ± 3.0e-06`.
- PORT_T: each float carries its own tolerance and each bare value is exact (TP:75).
- PORT_R and PORT_T: both replace `work` with the raw `"work\x00/app/main.py\x005"`.

**1 Readability**
- ORIGINAL_pytest: 163 lines of plain Python.
- PORT_M: 178 lines. It has the same flow, with messages that wrap.
- PORT_R (174 lines) and PORT_T (171 lines): a newcomer meets `with warnings.catch_warnings():` around an import (TP:7), `cast(Frame, …)` (TP:43) and `time_before` checked far from where it was read (TP:41 and 46).
- Within the list, PORT_R's rows are cleaner; PORT_T repeats `rel=1e-6` per row.

**3 Ease of use**
- I added the given test, plus one of my own: `[(function, len(children), time)]` after aggregation, an exact count beside a float. Both passed in all four versions (26 passed).
- Type checkers: none reported anything in the pyinstrument file. The 9 pyright errors and 9 ty diagnostics in every version but PORT_M come from loguru code; PORT_M is fully clean.
- ORIGINAL_pytest: no new rule. A nested `approx` gives a clear error: `does not support nested data structures: ('a', 0.3) at index 0`.
- PORT_M:
  - A missing message aborts the whole run: `bare-assert line 226`, exit 3.
  - A nested `approx` gives only `expects a number, sequence, or mapping`.
  - Seed 3 is silent.
- PORT_R:
  - The given test is shortest here, with one tolerance.
  - The count cannot stay exact in the same check. A 0 in the value makes the one tolerance `abs=` for all of it.
- PORT_T: the count stayed exact (`3, 0.7 ± 7.0e-07`).
- PORT_R and PORT_T, slips I tried:
  - Clear refusals: `approx` in the wrong place, `assert rows`, a constant as the expected value, an act after a check.
  - No cure given: a plain pyinstrument import blocks the whole file with `[hook-replaced]`, naming neither the import nor a fix.
  - No hint: a bare `0.3` against `0.30000000000000004` only fails.

**4 Tester complexity**
- ORIGINAL_pytest: `test_`, `assert`, `approx`.
- PORT_M: the same, plus a message on each assert and private helper names.
- PORT_R and PORT_T: one act and then checks; one comparison per check; literal expected values; no bare assert; a required `abs=` or `rel=`; the place of `approx`; `abs=` for a 0; no change to the warning filters. The rules sheet has 211 lines.

**5 Implementation complexity**
- ORIGINAL_pytest: 42,027 lines of Python in pytest and pluggy; `approx.py` has 1,142.
- PORT_M: 18,657 lines of Python plus a 13.8 MB compiled module; `_approx.py` has 193.
- PORT_R and PORT_T: a 52-line stub and a 7.4 MB compiled module, which I could not read. The sheet demands much: a forked process per case, each later check also read alone, path watching, source refusals, replay of stages. The port works around the import rule and the "one path" rule.
- The two `purba` builds differ by 512 bytes, so I see no cost difference between them.

**7 Fidelity**
- All versions have 31 asserts, and the inputs and values match.
- I ran seven broken processors in every version: returns `None`, no merge, no aggregation, wrong order, a drift of 2e-6, no removal, and `absorbed_time` one float step off 0.2. **All four versions caught all seven.**
- PORT_M: same order and same default tolerances; only messages added.
- PORT_R and PORT_T:
  - The pre-check runs after the processor.
  - A `None` result shows as `raised: AttributeError … 'self_check'` (exit 4), not as a failed check.
  - `"[self]"` is a literal, so a renamed constant would now fail the test.
  - They check more after a failure, because every check runs.

## 4. Strong and weak points

**ORIGINAL_pytest**
- Strong: least to learn; it names the differing row for floats and names alike (S1, S4).
- Strong: a failed hand comparison still shows the reading.
- Weak: the tolerance is invisible in the code, and no gap is computed.
- Weak: default output is cut, and it stops at the first failed assert.

**PORT_M**
- Strong: a reason on each assert, clean type checkers, closest port.
- Weak: `abs=1e-20` is silently ignored (S3, exit 0).
- Weak: the list diff marks every row, so neither S1 nor S4 points at the fault.

**PORT_R**
- Strong: `why [0][1]: 0.05 apart`; refusals that name the line and the cure (S2, S5).
- Strong: one tolerance keeps the rows clean and the given test short.
- Weak: the tolerance also covers ints that should be exact (`3 ± 3.0e-06`).
- Weak: no `why` for a wrong name (S4); import guard, casts and raw identifiers.

**PORT_T**
- Strong: each value shows whether it is exact or how far it may be off; S2 points at the exact row, and in S3 the odd tolerance stands out.
- Strong: the same `why` line and the same cures as PORT_R.
- Weak: `rel=1e-6` is repeated on every float.
- Weak: no `why` for a wrong name (S4); the same guard, casts and literals as PORT_R.

## 5. Minimum working test (all pass, exit 0)

| Version | Non-blank lines | Imports | Names to know | Also needed |
|---|---|---|---|---|
| ORIGINAL_pytest | 3 | 1 | `test_`, `approx` | nothing |
| PORT_M | 3 | 1 | `test_`, `approx` | a message, under the port's strict setting |
| PORT_R | 3 | 1 | `test_`, `approx`, `abs=` | a `pyproject.toml` with `[tool.purba]` |
| PORT_T | 3 | 1 | `test_`, `approx`, `abs=` | the same |

- The check is `assert sum([0.1, 0.2]) == approx(0.3)`, with `, "the sum is 0.3"` in PORT_M and `abs=1e-9` in PORT_R and PORT_T. The PORT_R and PORT_T tests are identical.
- Without the config file, `purba` stops: `no pyproject.toml holds [tool.purba]; add one`, exit 3.
- Without strict mode, PORT_M passes with no message and prints a tip.
- Files: `/tmp/eval-frames-k3/blind/rater2/_review/min/`.

## 6. Bugs and rough edges

- oxitest: an explicit `abs=` cannot tighten `approx` unless `rel=` is lowered too, and nothing warns.
- purba: a failed check prints its text but no line number; only refusals give one.
- purba: no `why` when a string or an exact int differs, even though floats get one.
- purba: `why` names only the first float.
- PORT_T: a list inside `approx` that also holds a 0 gives two refusals; the second (`give it abs=`) is off the point.
- purba: `FORM.md` describes a report with `✓` and `✗`, a seed and the slowest case; the real output has none of these.

**Limits:** I could not inspect the compiled runners, so criterion 5 for PORT_R and PORT_T rests on their sheet, stub, size and behaviour. I read the loguru file only through its run output and type-checker reports.

