# Rater 3

The final report of rater 3, as it gave it. [`KEY.txt`](KEY.txt) names the form behind each letter.

```text
All six versions ran with every seed they were scored on, each in its own copy with its own TMPDIR. Each output and exit code is in `/tmp/claude-1551-b1/eval/blind/rater3/_review/out/<V>-s<N>.txt` (V = P for ORIGINAL_pytest, K, M, Q, T, W).

The main finding: the four form versions (M, Q, T, W) have byte-identical FORM.md, cases.py, tests and NOTES.md. Their run.py files differ only in the wording of the stock messages (run.py near L909–949 and L2883). So all four catch the same faults at the same moment, and their scores differ only in what the words say:
- Q gives a file:line and a fix.
- W gives a file:line only.
- T gives a fix only.
- M gives neither.

pytest and oxitest pass seed 1 silently (exit 0), and the shared database is left holding `(1, 'other')` (I probed it after `pytest …::test_create`). On an async fixture both stop with a readable line, but pytest buries 11 of its 12 errors under its own internal AssertionError.

How I scored. Start at 5 and take 1 off for each gap:
- no file:line for the faulty stock or method
- no fix stated, where the runner can know the fix
- a stated fix that is partly wrong for this seed
- a line that misses part of the fault, so a second run is needed
- compared values without labels
- misleading noise on most cases

A silent pass scores 1.

Choices I made.
- Seed 7 keeps the `discard` method, so the yield is the only fault.
- pytest seed 6 is an `async def app` that returns, with its teardown dropped. Seed 8 is the original yielding fixture with `async` added.
- The pytest `users` fixture lives in test_blog.py.
- oxitest's `users` is a yield fixture in `tests/flaskr/__fixtures__.py`. Its seed 8 is `async def app(...) -> AsyncIterator[Flask]` with a bare `yield app`, because TempDir handles cleanup there.

## 1. Table

| seed | ORIGINAL_pytest | PORT_K | PORT_M | PORT_Q | PORT_T | PORT_W |
|---|---|---|---|---|---|---|
| 1 | 1 | 1 | 4 | 5 | 4 | 5 |
| 2 | not scored | not scored | 3 | 5 | 4 | 4 |
| 3 | not scored | not scored | 3 | 5 | 4 | 4 |
| 4 | not scored | not scored | 3 | 4 | 3 | 4 |
| 5 | not scored | not scored | 3 | 5 | 4 | 4 |
| 6 | 2 | 3 | 3 | 5 | 4 | 4 |
| 7 | not scored | not scored | 3 | 5 | 4 | 4 |
| 8 | 2 | 3 | 2 | 5 | 4 | 3 |

There is no "no fault" cell: every scored seed produced a real fault.

## 2. Evidence

ORIGINAL_pytest (exit codes: s1 0, s6 1, s8 1)
- s1 (score 1): it prints `32 passed in 0.63s` and exits 0. After a single `test_create` run the database holds `[(1, 'other')]`. Nothing is told.
- s6 (score 2): the first error reads `'test_index' requested an async fixture 'app', with no plugin or hook that handled it. This is an error, as pytest does not natively support it.`, plus a link to the docs.
  - The other 11 errors read `ERROR …::test_create - AssertionError`, each a ~120-line trace ending in `_pytest/fixtures.py:1290 assert not self._finalizers`. The output is 1428 lines.
  - Run alone, a test does show the clear line.
  - The line names fixture `app` but not its file:line, and the fix is only reachable through the link.
- s8 (score 2): the output is identical to s6 apart from rootdir. Removing `async` is the whole fix in pytest, so the first line is enough, but it carries the same noise.

PORT_K (oxitest) (exit codes: s1 0, s6 1, s8 1)
- s1 (score 1): `32 passed`, exit 0.
- s6 (score 3): every one of the 12 errors reads `Error in fixture 'client': sync fixture 'client' cannot depend on async fixture 'app'`.
  - Each comes with `Hint: check the fixture function body for the exception above. If using a yield fixture, the error is in setup (before yield).` There is no such exception.
  - It also prints `oxitest/_bridge/executor.py:257: RuntimeWarning: coroutine 'app' was never awaited`.
  - Both fixtures are named, but neither has a file:line, and the fix reads two ways: make `app` sync, or make `client` async.
- s8 (score 3): the same line, without the RuntimeWarning. A yield fixture is legal in oxitest, so this line is enough.

PORT_M (every seed exits 1; seeds 2–8 refuse all 12 flaskr cases)
- s1 (score 4): `⚠ project error: [stock-left-changed] UsersDb after restore at tests/flaskr/test_blog.py:46: [(1, 'other')] != [(1, 'test')]`, then `⊘ test_update  blocked: test_create (tests/flaskr/test_blog.py:170) left UsersDb changed`.
  - It names the stock, the case, the restore line and the row.
  - The two values are not labelled, and the rename at :180 is never named.
- s2 (score 3): `App subclasses Samples and Checkpoints`. No location, no fix.
- s3 (score 3): `App subclasses Fingerprints, and neither Samples nor Checkpoints`.
- s4 (score 3): `[stock-without-fingerprints] App subclasses Samples and no Fingerprints`.
- s5 (score 3): `App lacks discard of Samples`. `dicard` is never mentioned.
- s6 (score 3): `App.sample is async`.
- s7 (score 3): `App.sample yields`.
- s8 (score 2): `App.sample is async`. The yield is not named, so fixing only async gets a second refusal.

PORT_Q
- s1 (score 5): same as M, but the values are on labelled lines: `expected  [(1, 'test')]` and `reading   [(1, 'other')]`.
- s2 (score 5): `App at tests/flaskr/test_blog.py:22 subclasses Samples and Checkpoints: drop one of them`.
- s3 (score 5): `…:22 subclasses Fingerprints, and neither Samples nor Checkpoints: add Samples or Checkpoints`.
- s4 (score 4): `…:22 subclasses Samples and no Fingerprints: add Fingerprints and def fingerprint(self, value, /)`. That def already exists at :44, so half the fix does nothing.
- s5 (score 5): `App at …:22 lacks discard of Samples: add def discard(self, value, /)`. It points at the class, not at `dicard` (:39).
- s6 (score 5): `App.sample at …:25 is async: make sample a plain def`.
- s7 (score 5): `App.sample yields at …:37: return the value, and undo it in discard`.
- s8 (score 5): `App.sample at …:25 is async and yields: make sample a plain def that returns the value`. Both faults in one run.

PORT_T
- s1 (score 4): the same unlabelled `[(1, 'other')] != [(1, 'test')]` as M.
- s2 (score 4): `App subclasses Samples and Checkpoints: drop one of them`.
- s3 (score 4): `…: add Samples or Checkpoints`.
- s4 (score 3): `…: add Fingerprints and def fingerprint(self, value, /)`. No location, and it asks for a def that already exists.
- s5 (score 4): `App lacks discard of Samples: add def discard(self, value, /)`.
- s6 (score 4): `App.sample is async: make sample a plain def`.
- s7 (score 4): `App.sample yields: return the value, and undo it in discard`.
- s8 (score 4): `App.sample is async and yields: make sample a plain def that returns the value`.

PORT_W
- s1 (score 5): labelled expected and reading lines, as in Q.
- s2 (score 4): `App at …:22 subclasses Samples and Checkpoints`.
- s3 (score 4): `App at …:22 subclasses Fingerprints, and neither Samples nor Checkpoints`.
- s4 (score 4): `[stock-without-fingerprints] App at …:22 subclasses Samples and no Fingerprints`.
- s5 (score 4): `App at …:22 lacks discard of Samples`.
- s6 (score 4): `App.sample at …:25 is async`.
- s7 (score 4): `App.sample yields at …:37`.
- s8 (score 3): `App.sample at …:25 is async`. The yield is not named.

I checked every printed line number against the seeded file: :22 is the `class App` line, :25 is `def sample`, :37 is `yield app`, and in seed 1 :46 is `def restore` and :170 is `def test_create`.

## 3. Strong and weak points

- ORIGINAL_pytest
  - Strong: the async error is plain words and links to a page that explains the fix.
  - Weak: seed 1 passes silently, with the changed row left behind. 11 of the 12 async errors are pytest's own `assert not self._finalizers`, which points away from the fixture.
- PORT_K
  - Strong: the same precise line appears on all 12 errors, and it names both fixtures.
  - Weak: seed 1 passes silently. No file:line. The generic hint refers to "the exception above", which does not exist. The RuntimeWarning is located in oxitest's own executor.py:257.
- PORT_M
  - Strong: seed 1 names the stock, the case, the restore line, the row, and the later case it blocked.
  - Weak: no locations and no fixes. Seed 8 hides the yield. The `!=` values on seed 1 are unlabelled.
- PORT_Q
  - Strong: every refusal has a file:line and a fix. Seed 8 names both faults at once. Seed 1 labels its values.
  - Weak: on seed 4 it asks for a `fingerprint` def that is already there. On seed 5 it gives no hint at `dicard`. None of the forms name the act line (:180) that changed the stock.
- PORT_T
  - Strong: every refusal has a fix, and seed 8 names both faults.
  - Weak: no file:line on any stock refusal. Unlabelled `!=` on seed 1. The redundant def on seed 4.
- PORT_W
  - Strong: every refusal has a file:line, pointing at the class, the def or the yield. Seed 1 labels its values.
  - Weak: no fix text anywhere, and seed 8 hides the yield.

## 4. No sum, ranking or weighting is given.

## 5. Bugs and rough edges (not scored)

1. The forms report only one stock fault per run. I ran a variant of seed 7 with `discard` deleted (`_review/out/*-s7b.txt`). All four forms print only `lacks discard`, and `yields` appears 0 times. FORM.md says "A refusal names every fault at once". M and W on seed 8 show the same thing.
2. One class fault is repeated 12 times. Each stock refusal prints once per case that takes the stock, and the count line reads `12 refused`.
3. The FORM.md table is narrower than the runner. It limits `stock-without-fingerprints` to "a Checkpoints stock", but seed 4, a Samples stock, raised it.
4. pytest 9.2.0 trips its own assertion. After the first async-fixture error, `_pytest/fixtures.py:1290` fails for every later test.
5. oxitest rough edges:
   - `-vv` prints only dots for passing tests.
   - Its warning points into its own internals.
   - PORT_K's NOTES.md cites `tests/__fixtures__.py`, but the file is `tests/flaskr/__fixtures__.py`.
6. The seed 1 databases were left in /tmp. The runs left `/tmp/users-<key>.db` files, and the forms leave the row changed on disk. I removed exactly the six paths the runs created; they are listed in `_review/made_dbs.txt`.

Files:
- seeded files: `/tmp/claude-1551-b1/eval/blind/rater3/_review/seeds/`
- run scripts: `/tmp/claude-1551-b1/eval/blind/rater3/_review/run_forms.sh` and `/tmp/claude-1551-b1/eval/blind/rater3/_review/run_others.sh`
- outputs: `/tmp/claude-1551-b1/eval/blind/rater3/_review/out/`

Not checked: I did not run the type checkers, and I did not test oxitest's single-test rerun. Risk: whether 4 or 5 is right on seeds 1, 4 and 5 depends on my rubric for unlabelled values and for redundant or untargeted fix text; another rater may draw that line differently.
```
