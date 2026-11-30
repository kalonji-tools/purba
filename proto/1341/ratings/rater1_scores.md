The original pytest version ranks first overall, narrowly. PORT_R (purba) is a close second and wins on tag safety: it names every tag fault in a line precise enough to fix it, and it blocks only the tests involved. PORT_T (oxitest) is the clearest to read and the best typed, but it ranks last. Its mark handling fails silently in 3 of the 4 tag probes. A misspelled mark query ran 0 tests and exited 0. Three valid Python spellings of a mark were dropped with no message.

All work is in `/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/107b1a96-82c2-4dec-8585-6448384186db/scratchpad/eval/blind/rater1/_review/`. The helpers are `run.sh` and `check.sh`, and each probe has its own copy, such as `c8aT` or `c9R`.

**1. Scores** (1–5, 5 = best; for 4 and 5, 5 = simplest)

| # | Criterion | ORIGINAL | PORT_R | PORT_T |
|---|---|---|---|---|
| 1 | Readability | 4 | 3 | 3 |
| 2 | Clarity | 4 | 4 | 5 |
| 3 | Ease of use | 5 | 3 | 4 |
| 4 | Complexity for the tester | 3 | 4 | 2 |
| 5 | Complexity of the implementation | 2 | 3 | 1 |
| 6 | Minimum working test | 5 | 4 | 4 |
| 7 | Fidelity | n/a | 4 | 5 |
| 8 | Tag whose import is gone | 3 | 5 | 2 |
| 9 | Tag from a name | 5 | 3 | 1 |
| 10 | Same tag twice | 4 | 3 | 4 |
| 11 | Misspelled tag query, wording K (`PURBA_WORDS=2`) | 2 | 5 | 1 |
| 11 | Misspelled tag query, wording M (`PURBA_WORDS=1`) | – | 5 | – |

**2. Per version**

- **ORIGINAL**
  - Strongest: it is compact. The new case was 1 tuple line and the new raises test was 3 lines; both passed first time with no new checker output. The minimum test also runs with no config.
  - Weakest: `-m smkoe` printed only `collected 21 items / 21 deselected / 0 selected`, exit 5, with no hint.
  - One NameError in `test_internals.py` gave `Interrupted: 1 error during collection`, and none of the 21 tests ran.
  - Parameter ids are opaque, for example `test_invalid_format[format2]`.
- **PORT_R**
  - Strongest: the refusal lines are precise and local. After the import was deleted, 20 tests still passed and only the 4 tagged tests were blocked, with "the decorator tag is not purba's; the file does not import it from purba". It resolves aliases: `import purba as pb` and `from purba import tag as t` both select correctly.
  - Weakest: bulk. The file is 244 lines with 20 near-copies, `reset_logger()` 21 times, and the try/except block 9 times. A new case costs a 7-line function.
  - ty and pyright both flag every `@purba.tag` ("Module `purba` has no member `tag`").
- **PORT_T**
  - Strongest: clarity and typing. Cases have names (`level_twice`) and asserts carry messages ("1999 is not a leap year"). A failure shows the case name, locals, a diff and the message. ty is clean, and a misspelled field (`expectd=`) was caught by ty, by pyright and at collection.
  - Weakest: the mark reader works on the file's text and diverges from Python:
    - `from oxitest import mark` / `@mark.smoke` drops the mark, although at runtime `mark is oxi.mark` is True.
    - `import oxitest as ox` / `@ox.mark.smoke` drops the mark.
    - `@getattr(oxi.mark, SMOKE)` drops the mark.
    - In all three, `oxitest query tests --jsonl` shows `"mark":""`.
  - A `TYPE_CHECKING` shim (lines 15–23) and ignore comments for both checkers (line 137, 132 characters) hurt scanning.

**3. Tag criteria, the deciding evidence**

- **8 (import gone)**
  - ORIGINAL, 3: `NameError: name 'pytest' is not defined`, 0 of 21 ran, exit 2. The line was enough. For the second form, `name 'mark' is not defined` does not say where `mark` comes from.
  - PORT_R, 5: "[foreign-decorator] the decorator purba.tag is not purba's; the file does not import purba". 20 passed, 4 blocked, exit 4. The lines were enough for both forms.
  - PORT_T, 2: `NameError: name 'oxi' is not defined`, `collected 0 items`, exit 3. The second form, `from oxitest import mark`, "fixes" the error, but the mark is lost silently.
- **9 (tag from a name)**
  - ORIGINAL, 5: `@getattr(pytest.mark, SMOKE)` gave `-m smoke` 1 passed and the full run 21 passed.
  - PORT_R, 3: the smoke run printed only `0 cases`, exit 2, with no reason. The full run printed "purba cannot read the tag SMOKE; a tag is one string, such as @purba.tag("slow")". That line was enough, but it forces a literal.
  - PORT_T, 1: the smoke run printed "collected 0 items … no tests ran", exit 0. The full run passed 21 with nothing printed, so there was no line to fix from.
- **10 (same tag twice)**
  - ORIGINAL, 4: accepted silently; the test ran.
  - PORT_R, 3: 'the tag "smoke" stands twice on the test'. The 4 tests were blocked (not run) and exit was 4. The line was enough, but a harmless repeat stops the tests.
  - PORT_T, 4: accepted silently; the test ran.
- **11 (misspelled query)**
  - ORIGINAL, 2: "21 deselected / 0 selected", exit 5. The line was not enough to fix the command.
  - PORT_R wording K, 5: `[tool.purba.tags] holds no tag "smkoe"; did you mean "smoke"?`, exit 3, 0 ran. Enough.
  - PORT_R wording M, 5: `tag(smkoe) names no tag of [tool.purba.tags]; the nearest is smoke`, exit 3, 0 ran. Enough. I score K and M the same; if forced, M by a small margin:
    - M matches purba's other query errors (`name(zzz) names no test; the nearest name is test_format_a`).
    - K still asks "did you mean "smoke"?" for `tag(xyzzy)`.
    - Both name only the first bad term in `tag(smkoe) & tag(smoek)`.
  - PORT_T, 1: "collected 0 items … no tests ran", **exit 0**. A smoke CI job would pass while running nothing.

**4. Ranking**

Weights: readability 10, clarity 10, ease 15, tester complexity 10, implementation complexity 5, minimum test 5, fidelity 15, and criteria 8–11 at 7.5 each. ORIGINAL has no fidelity score, so its total is renormalised over 85.

1. ORIGINAL: 3.82
2. PORT_R: 3.70
3. PORT_T: 3.20

On the tag criteria alone, the averages are R 4.0, O 3.5 and T 2.0. Weight tags higher and R overtakes O.

Fidelity detail behind the scores:
- **PORT_R** keeps all 11 dateutil asserts and every loguru check. The try/except raises check is equivalent: on no raise, purba prints "the try at line 124 expects TypeError, and the statement did not raise it". It loses the teardown reset, and adds `is True` on 4 asserts, which is stricter. It also splits one test into 4, so `smoke` now selects 4 tests.
- **PORT_T** keeps the checks and the teardown. I verified that `oxi.raises` uses `re.search`, fails when nothing is raised, and errors on the wrong type. A raising teardown exits 0 with only a notice; I confirmed the porter's claim.

**5. Minimum working test**

Each file is `_review/min/{O,R,T}/tests/test_min.py`. All three are 6 non-blank lines with 1 import (`from loguru import logger`), and all passed.

| Version | Names the tester must know | Notes |
|---|---|---|
| ORIGINAL | `test_` prefix, `logger` | Runs with no config. |
| PORT_R | the same two | Needs `[tool.purba]` in `pyproject.toml`; without it purba prints "purba: invocation error: no pyproject.toml holds [tool.purba]; add one with it to .", exit 3. |
| PORT_T | the same two, plus the rule that every assert needs a message | The port's own `strict = "abort"` setting stopped the first try: "bare-assert line 8 … aborting (exit 3)". |

**6. Bugs and rough edges (not scored)**

- **oxitest**
  - An unknown mark in `-E` exits 0. The mark parser drops 3 valid spellings, listed above.
  - With no `pyproject.toml`, `oxitest tests/test_min.py` printed "collected 0 items", exit 0. With `--no-use-gitignore` it collected the test.
  - `-vv` prints only dots, with no test names.
  - A collection error in one file runs 0 tests for the whole suite.
  - The port's NOTES say "ty and pyright are clean", but pyright reports 2 errors in `tests/test_internals.py`. The original has the same 2.
- **purba**
  - `purba.tag` has no type stub, so both checkers flag it.
  - A tag query on unreadable or unimported tags prints `0 cases` with no reason.
  - A passing partial run deletes `.purba/failed.q` while 4 tests are still blocked. Then `purba @.purba/failed.q` exits 3 with "cannot read".
  - There is no output capture: loguru's stderr line appeared in the run output.
  - When a `re.search(...) is not None` check fails, the output reads "expected is not None (NoneType)".
  - "the decorator purba.tag is not purba's" contradicts itself.
- **ORIGINAL**: `-m` with an unknown mark gives no warning.

I did not read the framework source, because it is outside the folder. Implementation scores come from the API (`dir()`), `--help`, behaviour and the port workarounds. Readability and complexity scores are judgment calls backed by the line counts above.
