# Rater 1's report

Word for word, as the rater returned it. Rater 1's key: K = nest, M = oxitest, Q = tune ([`KEY.txt`](KEY.txt)).

Rater 1 report. I ran every claim below; all scratch work is under `<eval>/blind/rater1/_review/`.

**Summary.** All four versions run 24 items green. The two case-form ports (PORT_K and PORT_Q) have identical test files and an identical `run.py`. They differ only in how a case reaches a fixture the test does not name: PORT_K nests a `use(...)` inside another `use(...)`, and PORT_Q lists it in `case(..., tune=[...])`. Both forms gave the clearest refusals for mistakes, and the type checkers backed them up. PORT_M (oxitest) keeps the original's checks most faithfully. It could not do the criterion 8 task as specified, and it said nothing when a fixture was given cases. The original pytest is short and well known, but neither type checker reads its fixtures and parametrize, and its conftest has 9 checker errors.

## 1. Scores (5 = best; for both complexity rows, 5 = simplest)

| | Read | Clarity | Ease | Cx tester | Cx impl | Min test | Fidelity | C8 | C9 |
|---|---|---|---|---|---|---|---|---|---|
| ORIGINAL_pytest | 4 | 4 | 4 | 3 | 2 | 5 | ref | 4 | 4 |
| PORT_M (oxitest) | 3 | 4 | 3 | 2 | 2 | 4 | 5 | 2 | 2 |
| PORT_K (form, nest) | 4 | 4 | 4 | 2 | 3 | 5 | 4 | 4 | 5 |
| PORT_Q (form, tune) | 4 | 4 | 4 | 2 | 3 | 5 | 4 | 5 | 4 |

## 2. Per version

**ORIGINAL_pytest**
- Strongest: least code. 67 + 42 non-blank test lines.
  - Adding case g took 1 line, and a new test took 5. Both passed first time.
  - The failure diff on the unix test shows the real modes: `{'foo': '0o700'} != {'foo': '0o750'}`.
- Weakest: no checker help.
  - The conftest already has 9 pyright errors and 9 ty diagnostics (`w.written`, `Core()`).
  - Neither checker reads the parametrize tuples: a 2-value tuple was caught only at collection ("number of names (3) … must be equal to the number of values (2)").
  - `uid`'s value is hidden in `indirect=True` decorators.

**PORT_M (oxitest)**
- Strongest: fidelity and failure text.
  - Every assert carries a message.
  - A failure prints locals, a diff and the message, for example `└ uid 1000 places the config file's new dirs with mode 0o750`.
- Weakest: indirect parametrize does not exist in oxitest.
  - `uid` became two fixtures (`uid_root`, `uid_user`) plus a `FixtureRef` field. The port also needed `TYPE_CHECKING` aliases for `Fixture`/`FixtureRef` and a runtime stand-in for `FormatFunction`.
  - With `-vv`, a passing run prints only dots, with no item ids.
  - On failure the locals show `uid = <function uid_user at 0x…>`, not 1000 (confirmed).
  - Longest file: 142 non-blank lines vs 67 in the original.

**PORT_K**
- Strongest: refusals that state the fix.
  - `gives 'expect', which is no input of test_format; did you mean 'expected'?`
  - `the expected value computes msg; … write a literal`
  - pyright and ty also flag misspelled inputs and fixture keys.
- Weakest: unix failures lose information.
  - A failure shows `reading {'foo': False, 'sub': False}`, not the modes.
  - The inputs line shows `uid=use(uid, value=…)`, which hides the value.
  - Before using it, a tester must learn the 202-line FORM.md: one comparison per check, no computed expected value, the one-path rule, stocks.

**PORT_Q**
- Same as K, with one difference: `tune=[use(uid, value=0)]` is the flattest way to set a fixture the test does not name.
- Weaknesses:
  - `tune` is a reserved keyword of `case()`.
  - When a tuned case fails, its inputs line omits the tune altogether: `inputs expected='/xdg/home/foo'`.

## 3. Criteria 8 and 9, one line each

**C8: a `dirs` fixture that uses `uid`; the test never names `uid`**
- **ORIGINAL 4:** `indirect=["uid"]` works through the fixture closure. 12 lines, 2 passed, checkers silent. A reader must look 3 lines up at `("uid","expected")` to know that the `0` in `pytest.param(0, "/xdg/site/foo", id="root")` is the uid.
- **PORT_M 2:** the first attempt (case field `uid: FixtureRef[int]`, `dirs(uid: Fixture[int])`) errored with `AmbiguousFixtureError: … 2 fixtures provide type 'int' … Use the fixture name as the parameter name`.
  - The only working shape is one `dirs` fixture per uid (`dirs_root`, `dirs_user`): 20 lines.
  - That fails the spec: no case sets `uid`'s input, and a reader of one case sees only `dirs=dirs_root`.
- **PORT_K 4:** `dirs=use(dirs, uid=use(uid, value=0))`, 16 lines, passes.
  - Both checkers and the runner caught a misspelled `valu=`; the runner added `did you mean 'value'?`.
  - The uid is visible in the case, but the case must name `dirs` even though only `uid` varies.
- **PORT_Q 5:** `tune=[use(uid, value=0)]`, 12 lines, passes. Same checker and runner catches as K. The uid is visible on the case line.

**C9: (a) uid's input set twice in one case; (b) a case written for the fixture `uid`**
- **ORIGINAL 4:**
  - (a) `duplicate parametrization of 'uid'`, exit 2.
  - (b) `Failed: Marks cannot be applied to fixtures.` at line 48, exit 2.
  - Each line was enough to fix the mistake, but each aborts the whole collection.
- **PORT_M 2:**
  - (a) `parametrize: field overlap between layers: ['uid']`, exit 3. Enough to fix.
  - (b) silent: `6 passed`, exit 0.
  - Once the fixture is actually reached, the error misleads: `Error in fixture 'uid': uid() missing 1 required positional argument: 'value'` plus "check the fixture function body". A tester finds the mistake only by noticing the fixture never got its value.
- **PORT_K 5:**
  - (a) `sets the inputs of uid twice, at test_unix.py:116 and test_unix.py:117; … keep one use(uid, …)`, exit 1.
  - (b) `uid_zero at line 125 is a case of uid, which is no test of this file … give it in a case of a test: case(test_…, x=use(uid, value=…))`, exit 1.
  - Each refuses only the bad case, and each line alone was enough. Checkers silent on both.
- **PORT_Q 4:**
  - (a) same message, but it reads `at test_unix.py:114 and test_unix.py:114`, because both settings sit on one line.
  - (b) same message as K. Its hint suggests the nest form, never `tune=[…]`, and Q's own rules refuse the nest form for a fixture the test does not name.
  - Exit 1 on both. Checkers silent.

## 4. Overall ranking

Weights:

| Criterion | Weight |
|---|---|
| Clarity | 20 |
| Ease of use | 15 |
| Fidelity | 15 |
| Readability | 10 |
| Complexity for the tester | 10 |
| C8 | 10 |
| C9 | 10 |
| Complexity of the implementation | 5 |
| Minimum test | 5 |

The original has no fidelity score, so its score is renormalised over the other 85 points.

| Rank | Version | Weighted score |
|---|---|---|
| 1 (tie) | PORT_K | 3.90 |
| 1 (tie) | PORT_Q | 3.90 |
| 3 | ORIGINAL_pytest | 3.82 |
| 4 | PORT_M | 3.20 |

I break the K/Q tie toward K, because of Q's reserved `tune` keyword: a test input named `tune` makes the file fail to import with an unrelated TypeError.

## 5. Minimum working test

The same body works in all four versions:

```python
from loguru import logger

def test_a():
    out = []
    logger.add(out.append, format="{message}")
    logger.debug("a")
    assert out == ["a\n"]
```

| Version | Non-blank lines | Imports | Names to know | Result |
|---|---|---|---|---|
| ORIGINAL | 6 | 1 | `test_` prefix, `assert` | 1 passed |
| PORT_M | 6 | 1 | the same, plus: strict mode requires an assert message (`, "writes the message and a newline"`). Without one: `bare-assert line …`, exit 3 | 1 passed |
| PORT_K | 6 | 1 (nothing from `cases`) | the same, plus the rule that an expected value is a literal | `✓ test_a › out == ['a\n']` |
| PORT_Q | 6 | 1 | same as K | `✓ test_a › out == ['a\n']` |

Using each version's own writer instead of `out.append`: pytest stays at 5 lines, because the conftest supplies `writer`. M, K and Q need an import of `Writer`, and K and Q also need `use(writer)`.

## 6. Bugs and rough edges (not scored)

**PORT_Q**
- `case(test, tune=3)` for a test whose input is named `tune` refuses the whole file: `importing it raised TypeError: 'int' object is not iterable`.

**PORT_K and PORT_Q**
- Failure lines hide fixture input values: `uid=use(uid, value=…)`, and in Q nothing at all for a tune.
- pyright warns about the 2 unused `1 / 0` lines (`test_add_option_format.py:95` and `:105`).
- The case-of-fixture hint is the same in both and never mentions `tune`.

**PORT_M (oxitest)**
- `@oxi.parametrize` on a fixture is accepted without a word (exit 0).
- The `AmbiguousFixtureError` hint steers the tester away from selecting by case.
- Locals show a function where the value should be, and `-vv` prints no item ids.
- Tracebacks show oxitest loaded from a local source checkout, not an installed wheel.

**ORIGINAL_pytest**
- The conftest carries 9 pyright errors and 9 ty diagnostics before any edit.

**Notes claims checked:** PORT_M notes items 3 and 5 (wrong locals, dots-only `-vv`), and PORT_K/Q's "Cost: a failure shows `False`".

**Not checked:** PORT_M's "teardown exception is only a notice" claim, and what happens when a `@before(reset_logger)` is missing in K/Q. I judged oxitest's implementation from its API, its errors and the port's workarounds, not from its source. Every implementation-complexity score is a judgement; I measured no framework's size except K/Q's `run.py` (3120 lines, 2754 non-blank non-comment; uses fork, AST rewriting and `sys.monitoring`).
