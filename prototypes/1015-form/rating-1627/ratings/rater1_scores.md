All four versions run green. Each one fails on both seeds (exit 1 every time), so no seed gets "passes". On click's file, the three ports differ mostly in how they add structure. K adds named dataclass cases and a message on each assert. M and T put the cases as module-level `case(...)` lines below the test. M also splits the dict check into three checks to satisfy one rule of its form. T keeps the original body almost verbatim. M and T share one runner, `run.py`, and one `FORM.md`. The only difference between them is one rule: M refuses an input inside a dict on the expected side (FORM.md:29-30). That rule is the reason for M's split dict check.

## 1. Scores

| | C3 ease | C8 seed 1 | C8 seed 2 | C1 read | C2 clarity | C4 tester cx | C5 impl cx | C6 MWT | C7 fidelity |
|---|---|---|---|---|---|---|---|---|---|
| ORIGINAL | 4 | 4 | 4 | 5 | 4 | 5 | 2 | 5 | — |
| K | 4 | 5 | 3 | 4 | 4 | 3 | 2 | 4 | 5 |
| M | 3 | 5 | 4 | 3 | 3 | 2 | 4 | 5 | 4 |
| T | 4 | 5 | 4 | 4 | 4 | 3 | 4 | 5 | 5 |

## 2. Evidence

### Criterion 3: ease of use
In each version I added the case `IntRange(1, 32, min_open=True)` → `"1<x<=32"`. As my own test I chose "`IntRange(1,32).convert(33,…)` raises `BadParameter`, matched to `^33 is not in the range 1<=x<=32\.$`". The copies are in `_review/c3_*`.

- **ORIGINAL (4):** 1 line for the case and 3 for the test. It passed first time (6 passed). Both checkers still report the error that was already in the file at the new line 22 (pyright `reportOptionalSubscript`, ty `not-subscriptable`).
- **K (4):** 1 line for the case and 3 for the test (`oxitest.raises`). It passed first time, and pyright and ty are both clean. The weak points are in the probes and the output:
  - A bare assert aborts the whole run with only `bare-assert        line 44` and `aborting (exit 3)`, with no hint how to fix it.
  - When a test parameter does not match a case field, the TypeError points at oxitest's internals (`_bridge/_runners.py:160`). No type checker sees this, because the signature is `parametrize(**cases: Any)`.
  - With `-vv` a passing run prints only dots, so I could not see the new case by name.
- **M (3):** 1 logical case line and 3 test lines, plus `raises` added to the import. It passed first time and the checkers are clean on the click file. Probe: pasting the original body costs two rounds:
  1. `an assert ran in the act at …:41: the act ends at the first check…`
  2. After I fixed the order: `the expected value computes {'default': '2', 'range': expect}…`

  This happens although FORM.md:229 says "A refusal names every fault at once". The workaround (`set(extra)` plus `.get`) is unnatural.
- **T (4):** the same edits as M, and it passed first time with clean checkers. When I misspelled an input, the runner said `gives 'expected', which is no input of …; did you mean 'expect'?`, and pyright and ty both flagged it through ParamSpec. The original body costs one round (the act-order refusal) and no more.

### Criterion 8: what the printed lines tell
Every run exits 1 on both seeds. Raw output is in `_review/out_s{1,2}_*.txt`.

**Seed 1** (`>=` changed to `>`):
- **ORIGINAL (4):** prints `type = <IntRange x>1>` and `{'range': 'x>1'} != {'range': 'x>=1'}` for `[type2-x>=1]`. This points at IntRange's closed-min symbol. The output is truncated ("use '-vv' to show"), and the second assert never ran.
- **K (5):** prints `min_only`, `type = <IntRange x>1>`, then `-   'range': 'x>1',` and `+   'range': 'x>=1',`. The full dict shows with no truncation. The `+` line equals `expect`, so the reading is unambiguous.
- **M (5):** prints `✗ min_only › extra.get('range') == expect … expected 'x>=1' reading 'x>1' why they differ from character 2`. A second ✗ follows: `'x>=1' in '[default: 2; x>1]' does not hold`. Both views agree, and the inputs are shown.
- **T (5):** prints the full dicts expected and read, with `why ['range']: they differ from character 2`, plus the help-record ✗.

**Seed 2** (`if self.required` inverted):
- **ORIGINAL (4):** all 4 cases print `Left contains 1 more item: {'required': 'required'}`. The function source on screen shows the option has no `required=True`, so the flag must be inverted. The output is truncated again.
- **K (3):** all 4 cases print `-   'required': 'required',` with no legend. pytest's legend says `-` means "missing in left side", so a pytest user may read it backwards. The message ("must show the default and the range") does not help here, and only the assert line is shown.
- **M (4):** prints `set(extra) == {'default','range'}` with the reading `{'default', 'required', 'range'}`. The record check that held shows `'[default: 2; 1<=x<=32; required]'`.
- **T (4):** prints the full reading `{…, 'required': 'required'}`. Its `why keys ["'default'", "'range'", "'required'"]` line is double-quoted noise.

### Criterion 1: readability
- **ORIGINAL (5):** 19 non-blank lines, a familiar tuple parametrize, 2 asserts.
- **K (4):** 26 lines. You must map `RangeCase` fields to parameters by name, but the case names and messages read well.
- **M (3):** 21 lines and 5 asserts. `set(extra) == {...}` plus two `.get` calls hide "the dict equals"; the cases sit below the test.
- **T (4):** 19 lines. The body is the original's, plus a commented `cast` (line 13-14). The cases sit below the test.

### Criterion 2: clarity
- **ORIGINAL (4):** ids are opaque (`type0-1<=x<=32`), the None path is implicit, and the diff is truncated.
- **K (4):** the code is the clearest (named fields, named cases, messages, an explicit None guard). The screen diff has no `-`/`+` legend.
- **M (3):** the intent "the extra equals this dict" is spread over three checks (lines 13-15). The screen is good.
- **T (4):** one-line dict check, labelled expected/reading/why/inputs. The check text is cut (`{'default': '2', 'range':…`), and the `cast` needs its comment to be understood.

### Criterion 4: tester complexity (5 = simplest)
- **ORIGINAL (5):** `parametrize` with argnames and tuples, and nothing else.
- **K (3):** frozen dataclass, keyword-named cases, field names that must equal parameter names, a message on each assert, strict mode (pyproject lists 5 rules), and a None guard for the checkers.
- **M (2):** `case()` at module level, inputs with no default, the act ending at the first check, one comparison per assert, and "an input inside a dict is refused" (FORM.md:30). The full sheet is 242 lines.
- **T (3):** the same as M minus the dict rule.

### Criterion 5: implementation complexity (5 = simplest)
- **ORIGINAL (2):** pytest is 39,933 Python lines with 91 public names. Nothing in the file works around the framework.
- **K (2):** a 13.6 MB Rust `.so` plus 16,985 Python lines in 71 files, with 46 public names. The loguru port needed 2 workarounds: `get_type_hints` on case classes, and `Yields[None]` rejected by both checkers. None were needed in click.
- **M (4) and T (4):** `run.py` (3,544 lines) and `cases.py` (317 lines), stdlib only, both in the folder, about 10 names for testers. The runner still holds AST, fork, signal and dis machinery.

### Criterion 6: minimum working test
- ORIGINAL, M and T run the plain 4-line test as written.
- K refuses it with `bare-assert line 6` (exit 3) until the assert gets a message.

### Criterion 7: fidelity
- **K (5):** same inputs, same two checks in the same order. It adds `record is not None`, and a None now fails that assert where the original raised a TypeError. I verified this with an extra probe where `get_help_record` returns None (`_review/s3_*`).
- **M (4):** the same verdict, but the dict equality is split into 3 checks and it adds the None check. In the None probe, both `record is not None` and `record[1]` fail.
- **T (5):** both checks are kept as written. The call order is flipped (`get_help_record` now runs first). A None record raises `the act raised TypeError` as in the original, but the dict check is then `⊘ blocked`.

## 3. Per version
- **ORIGINAL:**
  - Strong: shortest and most familiar code. The failure output shows the test's source, which is what lets you infer the seed-2 cause.
  - Weak: pytest truncates the diff and stops at the first assert. The file carries a checker error (`:21` subscript on a possible None). The ids are opaque.
- **K:**
  - Strong: clean on both checkers, named cases, messages that state intent, the best seed-1 diff.
  - Weak: the diff has no legend (seed 2). Strict mode aborts the whole run on one bare assert. A parameter/field mismatch is caught only at run time, inside oxitest frames. `-vv` prints dots only. Heavy native implementation.
- **M:**
  - Strong: the most informative failure lines (every check runs; expected, reading and inputs are shown). Misspelled inputs get "did you mean" and are flagged by the checkers.
  - Weak: the dict rule forces an unnatural three-check split (lines 13-15), costs a second refusal round, and makes it the hardest form to learn.
- **T:**
  - Strong: the body stays nearly the original's; same good runner output and checker integration as M; only one refusal round when porting.
  - Weak: an unforced `cast` that hides the None case from the checkers; the call order changed; the report truncates the check text; the double-quoted `why keys` line.

## 4. Minimum working tests
Saved in `_review/mwt_*/tests/click/test_min.py`. Each is 4 non-blank lines and imports only `click`.

| Version | Non-blank lines | Imports | Names a tester must know |
|---|---|---|---|
| ORIGINAL | 4 | `click` | the `test_` prefix, plain `assert` |
| K | 4 | `click` | the `test_` prefix, plus the strict-mode rule that every assert needs a message (`, "range"`) |
| M | 4 | `click` | the `test_` prefix, one comparison per assert; no import from `cases` |
| T | 4 | `click` | the same as M |

All pass, and pyright and ty are clean on all four.

## 5. Rough edges (not scored)
- **K:**
  - `-vv` and `--verbose=full` show no test or case names on a passing run.
  - K's NOTES put the fixture file at `tests/__fixtures__.py`; it is really `tests/loguru/__fixtures__.py`.
- **M and T:**
  - FORM.md:229 says a refusal names every fault at once, but in M the dict-rule refusal showed only after the act-order refusal was fixed. The FORM.md:229 claim also applies to T, but T has no dict rule, so I could not test it there.
  - In the None probe, M prints `expected None (NoneType) reading None (NoneType)` for an `is not None` check, and the failure cascades into `record[1]`.
- The ports' NOTES claims I verified:
  - M's TypedDict reason for using `.get` (pyright `reportTypedDictNotRequiredAccess`).
  - M's "assert ran in the act" refusal.
  - T's "a None still raises".
  - K's statement that pyright and ty are clean.

Not done: I did not seed or score loguru, I did not read `run.py` line by line, and I measured oxitest's Rust part only by its `.so` size. One risk: C5 compares runners of very different kinds, and is the score most open to judgement.
