# The blind rating of a reset at the top of the module, beside `@before` on each test. Never merge.

Three raters, each in a fresh context, scored both forms beside pytest and oxitest.
In the form "before", `@before(fn)` on a test runs `fn()` at the start of each of its cases, as the 1015 form has it.
In the form "top", a module resets what its import left with one call at its top, and each case starts from a process forked after that import.
Each rater ran each version, ported from loguru's `test_add_option_format.py` and freezegun's `test_configure.py`, and did each task of [the prompt](ratings/RATER_PROMPT.md).
Both originals reset a global state before each test: loguru's from an autouse fixture of its conftest, and freezegun's from `setup_function`.

**A round compares only with itself.**

## The scores

5 is best. On criteria 4 and 5, 5 is simplest. Each cell is the mean of the three raters, then each rater's score ([`ratings/KEY.txt`](ratings/KEY.txt)).
[The spec](https://github.com/kalonji-tools/purba/issues/1493) puts criterion 2 first.

| criterion | pytest | oxitest | before | top |
|---|--:|--:|--:|--:|
| 1. readability | 4.00 (4 · 4 · 4) | 3.67 (4 · 3 · 4) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) |
| **2. clarity** | 3.33 (3 · 3 · 4) | 4.33 (4 · 4 · 5) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |
| 3. ease of use | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 3.00 (3 · 3 · 3) |
| 4. complexity for the tester | 4.00 (4 · 4 · 4) | 3.00 (3 · 3 · 3) | 2.00 (2 · 2 · 2) | 2.00 (2 · 2 · 2) |
| 5. complexity of the implementation | 3.33 (4 · 2 · 4) | 2.67 (3 · 2 · 3) | 2.33 (2 · 3 · 2) | 2.33 (2 · 3 · 2) |
| 6. minimum working test | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 3.33 (3 · 4 · 3) | 3.33 (3 · 4 · 3) |
| 7. fidelity | reference | 5.00 (5 · 5 · 5) | 4.00 (4 · 4 · 4) | 4.00 (4 · 4 · 4) |
| 8a. what the line tells: loguru's reset raises | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 5.00 (5 · 5 · 5) | 2.33 (2 · 2 · 3) |
| 8b. what the line tells: freezegun's reset raises | 5.00 (5 · 5 · 5) | 3.00 (3 · 3 · 3) | 5.00 (5 · 5 · 5) | 2.33 (2 · 2 · 3) |

Each rater gave "before" and "top" the same score on each of criteria 1 to 7. The two forms differ only on 8a and 8b, where "before" holds 5.00 and "top" 2.33.
On criterion 2, which the spec puts first, both forms hold 4.00, and oxitest holds the top mean, 4.33.
On criterion 6, the smallest test of either form needed no reset (raters 1 and 3). In both forms the runner refused `DEFAULT_IGNORE_LIST + ["x"]` in the check (3 of 3). Raters 1 and 3 wrote the 13 strings out, and rater 2 moved the sum into a default of the test, which the runner accepts.

## The seeded breaches

The seed makes the reset of one file raise `RuntimeError("seeded")` as its first line. A ✓ marks a claim that a fresh probe confirmed, in fresh copies of the ports ([`ratings/redteam.txt`](ratings/redteam.txt), [`ratings/redteam.sh`](ratings/redteam.sh), [`ratings/seed.py`](ratings/seed.py)).

| the seed | pytest | oxitest | before | top |
|---|---|---|---|---|
| (a) loguru's reset raises | `ERROR at setup of test_format[…]`, a traceback to `conftest.py:10`, "5 passed, 20 errors", exit 1 ✓ (3 of 3) | `Error in fixture 'reset_logger': seeded`, with no type and no line, and a hint to "the exception above", which it does not print; "20 errors · 5 passed", exit 1 ✓ (3 of 3) | `✗ … › before … @before(reset_logger) raised RuntimeError: seeded` and `at tests/loguru/test_add_option_format.py:15  raise RuntimeError("seeded")`, each check `⊘ blocked: a @before raised`; "5 passed · 20 failed", exit 1 ✓ (3 of 3) | `! the file is refused: importing it raised RuntimeError: seeded` and `so none of its tests runs`, with no line and no function; the file's 20 cases leave the count: "5 cases … 1 file refused", exit 1 ✓ (3 of 3) |
| (b) freezegun's reset raises | `ERROR at setup of …`, a traceback to `test_configure.py:10`, "20 passed, 5 errors", exit 1 ✓ (3 of 3) | `Error in fixture 'reset_freezegun_config': seeded`, "5 errors · 20 passed", exit 1 ✓ (3 of 3) | `@before(seeded_reset) raised RuntimeError: seeded at tests/freezegun/test_configure.py:17`, "20 passed · 5 failed", exit 1 ✓ (3 of 3) | the same line as (a), for the freezegun file: "20 cases … 1 file refused", exit 1 ✓ (3 of 3) |

In oxitest, a public function of the rater's own at the module's level stopped the run under `strict = "abort"`: `module-level-def seeded_reset line 18`, exit 3 (3 of 3).

## The strong and the weak points

As the raters wrote them, with the number of raters who named each.

- **before**
  - strong: the line of a reset that raises names the hook, the type, the file and line, and the source line (3 of 3)
  - strong: the reset shows on each test (raters 2 and 3)
  - weak: a new test without `@before` runs with no reset, and nothing reports it (raters 1 and 2)
  - weak: `@before` repeats on each test (raters 1 and 2)
- **top**
  - strong: a new test needs nothing, as the call at the top covers it (3 of 3)
  - weak: a reset that raises refuses the whole file, with no line and no function, and its cases leave the count (3 of 3)
  - weak: only a comment, or the fork model of `FORM.md`, says that the one call covers each case (raters 1 and 3)
  - weak: `FORM.md` refuses `@before`, and the runner still runs it (3 of 3)
- **both forms**
  - weak: a computed expected value is refused, so a freezegun case writes the 12 entries of the default list again, in 17 to 19 lines (3 of 3)
  - weak: `writer=use(writer)` in each of the 20 loguru cases (3 of 3)
- **pytest**
  - strong: a new case is one line, and the seed's traceback names the line that raised (3 of 3)
  - weak: the reset and `writer` sit in `conftest.py`, out of sight of the test file, and an id reads `ignorelist0` (3 of 3)
- **oxitest**
  - strong: the port keeps each original check, and the computed expected value; both checkers are clean (3 of 3)
  - weak: a fixture that raises prints no type and no line (3 of 3)
  - weak: a teardown that raises still gives exit 0 (3 of 3)

## Faults of this runner and this kit, not of a form

- **The runner forks the cases of every module from one process.** A call at the top of one module reaches the cases of a module that loads later (raters 1 and 3, and the porter of "top"). On `main`, [a zygote loads each module once and forks each of its tests](https://github.com/kalonji-tools/purba/blob/61b2e5e8/docs/decisions/each-test-runs-in-a-process-of-its-own.md?plain=1#L34). The runner stayed as it was, as the spec said.
- **The runner drops the cases of a refused file from the count.** On `main`, a module that fails to load gives one project error, and each of its tests prints as blocked ([the probe of `main`, 3](https://github.com/kalonji-tools/purba/issues/1484#issuecomment-7670080096)). That line on `main` names no line of the module either.
- **The runner and `cases.py` still hold `@before` under "top".** The rules of "top" leave it out. Each rater saw that the runner of the two forms is the same file (3 of 3), and the notes of the "top" port name `@before`. Rater 3 wrote that the form of "top" "exists only in its docs".
- **The first rules of "top" still listed `before` as an import.** The porter of "top" found it, [`rules/derive.py`](rules/derive.py) now leaves it out, and that porter rewrote the one finding of its notes before the raters began.
- **The runner accepts a computed expected value as a test's default,** and refuses it on a case line (rater 2).
- **`writer: Any = use(writer)` crashes the runner's type check** of an input, and the case counts as failed (3 of 3, as in [the rating of a test with cases that keeps no default](../rating-1457/benchmark/none/NOTES.md)).
- **A check's label cuts its expected value,** so the three checks of the mock call read alike on a pass (3 of 3).
- **The two forms' ports differ in more than the reset.** A fresh porter wrote each freezegun port, and the loguru port of "top"; the loguru port of "before" is that of the earlier rating. Both freezegun ports split `assert_called_once_with` into three checks and take the expected list as an input. A diff of their non-blank lines holds 115 changed lines for freezegun and 70 for loguru, in names, layout and annotations.
- **The notes of the oxitest port name `tests/__fixtures__.py`,** where the file sits under `tests/loguru/` (raters 1 and 3).
- **The eval folder's name holds the issue's number,** `eval1493.…`, in each path that a rater read.

## How it ran

| what | where |
|---|---|
| the forms | `run.py` of this folder's parent, as it is at `7d7d4d03`, and [the `cases.py` of the rating of a test with cases that keeps no default](../rating-1457/rules/cases_none.py). [`rules/derive.py`](rules/derive.py) writes the rules: [`rules/FORM_before.md`](rules/FORM_before.md) is [`../rating-1457/rules/FORM_none.md`](../rating-1457/rules/FORM_none.md), where each case names each input; [`rules/FORM_top.md`](rules/FORM_top.md) replaces its `@before` item with the reset at the top, and leaves `before` out of the imports and the decorators. The porter of "top" got the examples as [`rules/examples-top/`](rules/examples-top), where `test_give_back` checks the last notice in place of `@before(clear_notices)` |
| the venv | CPython 3.12.15, pytest 9.2.0, oxitest 4.0.0, loguru 0.8.0, freezegun 1.5.5 at `92d61b3f5c31942a1039713574487bdcfcdbbfff`; pyright 1.1.414 and ty 1.4.0 through `uvx` ([`ratings/mkvenv.sh`](ratings/mkvenv.sh)) |
| the originals | [`benchmark/pytest/`](benchmark/pytest): loguru's file and conftest, as the earlier ratings of this folder hold them, and freezegun's [`tests/test_configure.py`](https://github.com/spulec/freezegun/blob/92d61b3f5c31942a1039713574487bdcfcdbbfff/tests/test_configure.py) at `92d61b3f`; 25 items |
| the ports | [`benchmark/before/`](benchmark/before): the loguru port of "none" of the earlier rating, and freezegun by a fresh context that read only the rules of "before"; [`benchmark/top/`](benchmark/top): loguru and freezegun by a fresh context that read only the rules of "top"; [`benchmark/oxitest/`](benchmark/oxitest): the earlier oxitest port of loguru, and freezegun by a fresh context ([`ratings/PORTER_PROMPT.md`](ratings/PORTER_PROMPT.md), [`ratings/build_porter.sh`](ratings/build_porter.sh)). Each version passes 25 of 25 |
| the raters | [`ratings/RATER_PROMPT.md`](ratings/RATER_PROMPT.md), [`ratings/KEY.txt`](ratings/KEY.txt), [`ratings/build_blind.sh`](ratings/build_blind.sh); scores in [`ratings/rater1_scores.md`](ratings/rater1_scores.md), [`rater2_scores.md`](ratings/rater2_scores.md), [`rater3_scores.md`](ratings/rater3_scores.md) |
| the probes | [`ratings/redteam.sh`](ratings/redteam.sh), in fresh copies of the ports ([`ratings/redteam.txt`](ratings/redteam.txt)) |
