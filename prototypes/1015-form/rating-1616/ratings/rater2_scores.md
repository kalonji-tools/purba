All 16 seed runs (4 versions × 4 seeds) failed with exit code 1, as the tester meant. Every version has a direct counterpart for each seed, and no seed run passed.

The main differences:
- **K and T** (the two forms with a `FORM.md` and `run.py`) print the clearest message mismatches. They also carry a much larger in-folder runner and many more rules for the tester.
- **M** (oxitest) is the most faithful port and states its intent best. Its failure lines start in oxitest's own frames, and every test that takes a fixture costs one error in each type checker.
- **The original pytest** is the easiest to extend. Its seed-2 diff is unlabeled.

All runs used `TMPDIR` under `_review/tmp`. Everything I made is under `/tmp/claude-rating-1616-68dc11/blind/rater2/_review/`: the seed copies, the `out_seed*` files, and the `ease_*`, `min_*` and `probe_*` folders.

## 1. Scores

| | S1 | S2 | S3 | S4 | C1 Read | C2 Clar | C3 Ease | C4 Tester | C5 Impl | C6 Min | C7 Fid |
|---|---|---|---|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 4 | 3 | 4 | 5 | 5 | 4 | 5 | 4 | 5 | 5 | ref |
| PORT_K | 4 | 5 | 4 | 5 | 4 | 4 | 4 | 2 | 2 | 5 | 4 |
| PORT_M | 3 | 4 | 3 | 4 | 3 | 5 | 3 | 3 | 3 | 5 | 5 |
| PORT_T | 5 | 5 | 3 | 4 | 4 | 3 | 3 | 2 | 2 | 4 | 3 |

## 2. Evidence

### ORIGINAL_pytest
**Criterion 8**
- **S1:** exit 1. `Failed: DID NOT RAISE ValueError` under the `with pytest.raises(ValueError, match=r".* most likely a mistake")` line. Clear, but the `logger.add(...format=format)` statement is not printed.
- **S2:** exit 1, 5 failures. Each prints `AssertionError:` then `- …are not balanced` / `+ …could not be parsed correctly`. The diff is unlabeled, nothing says "regex did not match", and the anchors are gone; you infer the meaning from the source line. It does show `format = '<red>'`.
- **S3:** exit 1. `DID NOT WARN. No warnings of type (<class 'UserWarning'>,) were emitted. Emitted warnings: [].`, with the whole test source.
- **S4:** exit 1. `Regex pattern did not match any of the 2 warnings emitted. Regex: "'target' is used by an argument"`, both warnings listed, and the warnings summary points at `app/click/core.py:1371` and `:1364`.

**Criteria 1–7**
- **C1:** 85 non-blank test lines plus 29 in the conftests. The parametrize tuples (loguru file lines 6–17) scan at once.
- **C2:** inputs and expectations are plain. The weak spots are auto IDs (`test_format[e-<lambda>-e]`, `test_invalid_format[format2]`) and a type-only `pytest.raises(TypeError)` (line 61).
- **C3:**
  - The None case was one token: `[-1, 3.4, object(), None]`.
  - The click test was 11 lines; nothing new to learn.
  - 25 passed. pyright/ty findings were unchanged (9+2 / 9, all in the conftest).
  - A misspelled fixture gives `fixture 'runer' not found` plus the list of available fixtures.
- **C4:** fixtures injected by name, conftest discovery, autouse, yield teardown, parametrize, raises/warns. Widely known, but implicit.
- **C5:** published API only; nothing worked around.
- **C6:** see section 4.

### PORT_K
**Criterion 8**
- **S1:** exit 1. `the raises at line 154 expects ValueError matching '.* most likely a mistake', and the statement did not raise it`. Names the pattern, not the statement.
- **S2:** exit 1. `expects ValueError matching '^Invalid…$', and it raised 'Invalid format, color markups are not balanced'`, plus `inputs … format='<red>'`. Fully labeled.
- **S3:** exit 1. `the warns at line 24 expects UserWarning matching "'target' is used by an argument", and the statement did not warn it`. The two later checks show `⊘ blocked: the act did not end as the test says`.
- **S4:** exit 1. `…and it warned "The name 'target' is shared by an argument…"` twice, plus `⚠ app/click/core.py:1371: UserWarning…` notes.

**Criteria 1–7**
- **C1:** the test bodies are identical to the original. Cases are module-level `name = case(test, …, writer=use(writer))` (lines 40–67). That means `writer=use(writer)` repeated 18 times and `@before(reset_logger)` 9 times; 141 lines in all.
- **C2:** named cases with keyword inputs (`markup_crossed`), explicit setup, and a comment explaining the added `match=` (line 111). No assert messages, and the writer is still a function with attributes.
- **C3:**
  - The None case was one line: `invalid_none = case(test_invalid_format, writer=use(writer), format=None)`.
  - The click test was the same 11 lines as pytest.
  - My own "no warning" test first used `simplefilter("always")` and got `✗ hook … the act replaced warnings.filters`. It passed without the filter. 25 passed.
  - Checkers: no new findings.
  - Probes: pyright `Argument missing for parameter "writer"`; ty `unknown-argument writr`; the runner `gives 'writr', which is no input of test_invalid; did you mean 'writer'?`.
  - `with raises(TypeError):` is refused with the fix: add `match=r"…"`. A literal port of the original's type-only raise would therefore be refused.
- **C4:** `FORM.md` is 247 lines. Rules a tester must learn:
  - cases need named inputs and no defaults
  - `use`, `@before`
  - match is mandatory
  - one comparison per assert, with a literal expected value
  - the act ends at the first check
  - one-path branches, and the shape of a `try`
  - callbacks are free of the path rule
  - no warning-filter changes
- **C5:** `run.py` is 3,565 lines (3,142 non-blank, non-comment), with 163 defs and 13 classes. It uses ast rewriting, dis, fork, signal and mmap. `cases.py` adds 322 lines.
- **C7:** same values and 21 cases. `raises`/`warns` use `re.search`, and `warns` catches any matching warning under `simplefilter("always")` (`cases.py` 179–235), as pytest does.
  - Stricter: `test_invalid_format` adds a message-prefix match (line 112).
  - Looser: none.
  - The teardown is dropped, which a fork per case makes up for.

### PORT_M
**Criterion 8**
- **S1:** exit 1. The first frame shown is `oxitest/_bridge/_raises.py:40 raise AssertionError(msg)`, then the test line, then `Expected ValueError to be raised`. The pattern is not named.
- **S2:** exit 1. `Pattern '^Invalid…$' not found in 'Invalid format, color markups are not balanced'`, with `fmt = '<red>'` and case `unclosed_tag`. Clear, behind a framework frame.
- **S3:** exit 1. `No warning of type 'UserWarning' was raised`, after two irrelevant frames (`_warns.py:44`, `contextlib.py:144 next(self.gen)`).
- **S4:** exit 1. `Pattern "'target' is used by an argument" not found in any 'UserWarning' warning messages. Got: ["…shared by…", …]`. Clear; no code location.

**Criteria 1–7**
- **C1:** 194 lines in all. Weighing it down:
  - four frozen dataclasses (`FormatCase`, …)
  - the `TYPE_CHECKING` runtime stand-in (lines 15–23)
  - line 137, with two pragma comments
  - the autouse fixture hidden in `__fixtures__.py`
- **C2:** the best statement of intent. Messages such as `"a format function that omits {exception} must not get the traceback appended"`, named cases, and comments (line 60: "A format *function* gets no implicit trailing newline").
- **C3:**
  - The None case was one line: `none=InvalidFormatCase(fmt=None),`.
  - The click test needs `runner: oxi.Fixture[CliRunner]`. Each such test adds one pyright error (`Cannot access attribute "invoke" for class "Fixture"`) and one ty error (`invalid-type-form`); with my two tests that went from 1 to 3 of each.
  - My own test with a bare assert was refused: `STRICT VIOLATIONS … bare-assert line 194 … aborting (exit 3)`.
  - Errors are helpful: `fixture 'runer' not found (did you mean 'runner'?)`; `must be a frozen dataclass. Hint: use @dataclass(frozen=True)`; `UnannotatedFixtureParamError … annotate it: runner: Fixture[<type>]`.
  - A new parametrized test needs a new dataclass.
- **C4:** `oxi.parametrize` with frozen dataclasses, `oxi.fixture(lifetime=…, autouse=…)`, the `__fixtures__.py` naming, `Fixture[T]` annotations, mandatory assert messages under strict mode, and `Iterator` in place of `Yields`.
- **C5:** an external package, judged by its API and what the port works around. I verified the three forced workarounds in NOTES:
  - removing the stand-in gives `NameError: name 'FormatFunction' is not defined` at collection;
  - `oxi.Yields[None]` gives pyright "Return type of generator function must be compatible…" and ty `invalid-type-form`;
  - the per-checker ignores.

  The `Fixture[T]` clash with both checkers is left unresolved (CHECKERS.txt).
- **C7:** the same checks with the same semantics: `oxi.raises(TypeError)` type-only as in the original, `re.search`, and any matching `UserWarning`. Only cosmetic changes: `fmt` and `_ = 1/0`. Looser: I verified that a raising teardown prints a notice for each test, `21 passed`, exit 0.

### PORT_T
**Criterion 8**
- **S1:** exit 1. `the try at line 161 expects ValueError, and the statement did not raise it / at …:162 logger.add(writer, format=format)`, plus `⊘ 'most likely a mistake' in got blocked`. Shows the call (`format=format`), the type and the expected text.
- **S2:** exit 1. `expected 'Invalid format, color markups could not be parsed correctly' / reading '…are not balanced' / why they differ from character 30`, plus inputs.
- **S3:** exit 1. `len(seen) >= 1 … expected 1 (int) reading 0 (int)`, then `reading it raised IndexError: list index out of range`. It never says "UserWarning", and the IndexError is noise.
- **S4:** exit 1. `expected "'target' is used by an argument" / reading "The name 'target' is shared by an argument…"`. Clear; no location in click.

**Criteria 1–7**
- **C1:** like K, plus 5–6 line `got = None / try / except … as e / got = str(e) / assert` blocks (lines 112–117, 127–132, 160–165); 154 lines. Plain Python, readable.
- **C2:** the loguru checks are explicit (`got == "…"`). The click test's `len(seen) >= 1` and `seen[0]` (lines 29–30) hide the intent: no category, and the choice of first warning is arbitrary.
- **C3:**
  - The None case was one line.
  - The click test needs three asserts (`len`, `isinstance`, `in`), 15 lines; 25 passed.
  - Checker counts unchanged (13 / 12). But the form's own idiom `got = None` produces errors: pyright `"startswith" is not a known attribute of "None"` (line 117) and ty `unsupported-operator` (line 165).
  - Errors are informative but long, for example the one-path paragraph for a two-statement `try`.
- **C4:** the same rule set as K (239-line `FORM.md`), with the try-shape and `catch_warnings` rules in place of `raises`/`warns`.
- **C5:** `run.py` is 3,546 lines (only 35 differ from K's), and `cases.py` is 242.
- **C7:**
  - Stricter: `test_invalid_format` adds a `startswith` check (line 117).
  - Equivalent: the markups check is an exact `==` (≈ `^…$`); the builtin check uses `in` (≈ the regex).
  - Looser on click: no `UserWarning` check, only `seen[0]` is read, and default filters apply rather than "always".

## 3. Strong and weak points

**ORIGINAL_pytest**
- Strong: shortest (114 lines), and nothing to learn for the new case or the new test.
- Strong: the S4 output even points into `core.py`.
- Weak: the S2 diff is unlabeled; auto IDs like `format2`.
- Weak: the conftest is opaque and type-checks badly (9 errors).

**PORT_K**
- Strong: the best mismatch lines (S2, S4: "expects … and it raised/warned …").
- Strong: checkers catch a missing or misspelled case input; the refusals carry a fix hint.
- Weak: 18× `writer=use(writer)`; a type-only raise is forbidden.
- Weak: a heavy rule sheet and a 3.5k-line runner.

**PORT_M**
- Strong: the most faithful port; assert messages state intent.
- Strong: clear framework errors with hints.
- Weak: every failure leads with an oxitest internal frame (`_raises.py:40`, `_warns.py:44`).
- Weak: `oxi.Fixture[T]` fails both checkers in every test that takes a fixture.
- Weak: workarounds and boilerplate (dataclasses, the `TYPE_CHECKING` stand-in); a teardown error still exits 0.

**PORT_T**
- Strong: the most explicit expected/reading/why output, and S1 shows the call that didn't raise.
- Strong: needs no form import for raises or warnings.
- Weak: the S3 output is indirect plus IndexError noise.
- Weak: the click port drops the category check; the `got = None` idiom trips both checkers.

## 4. Minimum working tests

All are in `_review/min_<version>/tests/`, and all pass.

| Version | loguru test | click test | Names a tester must know |
|---|---|---|---|
| pytest | 5 lines; `pytest`, `loguru.logger` | 10 lines; `click`, `pytest`, `CliRunner` | `pytest.raises`, `pytest.warns`, `match=` |
| K | 5 lines; `cases.raises`, `logger` | 10 lines; `cases.warns` | `raises`, `warns`, mandatory `match=` |
| M | 5 lines; `oxitest as oxi`, `logger` | 10 lines | `oxi.raises`, `oxi.warns`; passes strict with no assert |
| T | 7 lines; `logger` only | 12 lines; `warnings`, `click`, `CliRunner` | the one-path `try` shape, `catch_warnings(record=True)`, the `isinstance` check shape |

- In T, pyright adds `"got" is possibly unbound`.
- All four loguru tests get the expected pyright/ty error for passing the builtin `filter`.

## 5. Bugs and rough edges (not scored)

- **K and T, false failure on a fresh copy:** the first run of the click minimum test failed with `[file-left-in-tree] the case made or changed app/click/__pycache__/_textwrap.cpython-312.pyc`. Python's own bytecode cache for a module imported lazily during the case is counted as a test fault. The rerun passed.
- **K counts a test-authoring fault as a failure:** the hook violation is shown as `✗` and counted as "1 failed · 0 refused". `FORM.md` line 237 says a refusal is the test's fault and a failure is the code's.
- **M's `-vv` prints only dots,** no test names, and every path is absolute.
- **M's NOTES says the checkers are clean** for loguru only; the click file has one error in each checker (CHECKERS.txt is accurate).

I did not read the source of the published frameworks (pytest, oxitest), so C5 for pytest and M rests on their API and the port's workarounds only. I did not run each seed more than once.
