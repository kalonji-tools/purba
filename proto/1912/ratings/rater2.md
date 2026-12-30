Reviewer 2

**1. Scores, criterion 8**

| | both | one left | and a broken file |
|---|---|---|---|
| V | 2 | 1 | 2 |
| W | 4 | 4 | 3 |
| X | 3 | 3 | 2 |
| Y | 3 | 3 | 4 |
| Z | 5 | 5 | 3 |

| | older command |
|---|---|
| L1 | 3 |
| L2 | 1 |
| L3 | 1 |
| L4 | 3 |
| L5 | 3 |
| L6 | 4 |

**2. V to Z**

**V**
- Strong: the loguru failure is easy to read: line, left and right, a caret, the reason.
- Weak: the `shop/` fault is only `1 warning  (--warnings to expand)`, which reads like a harmless Python warning. No rerun is offered.
- Step 2: I typed `--warnings`. It ran everything: `22 passed`, exit 0, with `fixture 'shelf' teardown failed` below. I repeated the step with `--lf` (my idea): `1 passed`, exit 0, no warning. Both read as done; both false.
- One left: `22 passed`, exit 0, `1 warning`. This screen misled me most.
- Broken file: good line and caret, but `collected 0 items`, `1 collection error`. It does not say that 22 tests did not run, and the shop fault is gone from the screen.

**W**
- Strong: both faults are shown, and the offer covers both: `rerun 1 failed, 1 passed with a project error`. It explains why a passed test runs again.
- Weak: `rerun 1 passed with a project error` can be read as the result of a rerun, or as what to run again. The second is meant.
- Step 2: `2 cases: 2 passed; 1 project error`, exit 4. Not done; true. After the shop mend: `1 case: 1 passed`, true.
- Broken file: `2 project errors`, but the offer covers one. With only `shop/` mended, the offered run said `1 case: 1 passed`, exit 0, while `test_new.py` was still broken. False done.

**X**
- Strong: `FAILED ...test_progressive_format` and `ERROR tests/test_shelf.py::test_a_lent_book_is_out - RuntimeError` name both faults at the very end.
- Weak: it offers nothing for running again. I typed `pytest --lf` from memory.
- Step 2: `2 passed, 1 error`, exit 1. Not done; true.
- Broken file: `Interrupted: 1 error during collection` says that the run stopped, but the shop fault is not mentioned. `--lf` gave the same screen.

**Y**
- Strong: both faults are shown, and `rerun 1 failed` is honest about its count.
- Weak: on both, that offer leaves out the project error and does not say so.
- Step 2: `1 case: 1 passed`, exit 0, nothing about the shelf. It reads as done; false. Only `1 case` hints at it.
- One left: `rerun: purba --random-seed 313285599`, no count, no reason. It runs all 22; you must know that no file means the whole project. Its result was true before and after the mend.
- Broken file: the same whole rerun. With only `shop/` mended it still said `22 passed; 1 project error`, exit 4. True.

**Z**
- Strong: `rerun 1 failed, 1 project error` uses the words of the line above it, `1 failed; 1 project error`, so I saw at a glance that nothing was left out.
- Step 2: `2 cases: 2 passed; 1 project error`, `rerun 1 project error`, exit 4. Not done; true. After the shop mend: `1 case: 1 passed`, true.
- Broken file: `2 project errors` against `rerun 1 project error`. The counts show that one is left out, not which or why. With only `shop/` mended: `1 case: 1 passed`, exit 0. The same false done as W.

**3. Almost the same screens: W, Y, Z**

They differ only in the rerun line.
- **Both:** W and Z rerun two tests, Y one. That cost me a false "done" in Y.
- **One left:** W and Z rerun one test, Y all 22. W and Z differ only in words: Z's match the count line; W's name the test's own result, but start with "1 passed".
- **Broken file:** the order turns round. Y's rerun keeps the broken file in view; W's and Z's drop it. W's words suggest slightly better that only a test is covered; Z's could mean either project error.
- With only the broken file left, all three print `rerun: purba --random-seed N`.

**4. L1 to L6**

First command = the first screen's offer, word for word, after the dice run.

- **L1**: refused: `holds the failures of another run, with --random-seed 2942386497, not 68252267: pass --random-seed 2942386497 to run those`. True, but the one command that it gives brings back the dice (289824). My own `purba test_raffle.py --random-seed 68252267` gave 484367, the same ticket. 3 commands (2 if you ignore the hint).
- **L2**: no offer, no seed. `oxitest run --serial --lf` ran the dice, with a new value; `oxitest run --serial test_raffle.py` gave 375709, not 592520. `--help` has no seed option. Gave up after 2.
- **L3**: ran without a word: `test_dice.py::test_a_throw_is_at_most_6 failed`, reading 593570. The wrong test under the raffle's seed, so not even the earlier throw (587001). Only the test's name gives it away. My own `purba test_raffle.py --random-seed 1398570617` gave 717668, the same. 2 commands.
- **L4**: refused: `holds the failures of another run, with --random-seed 3244581734, not 3344307161`. Clear, not misleading, but no next step. My own `purba test_raffle.py --random-seed 3344307161` gave 994151, the same. 2 commands.
- **L5**: no offer, but the top shows `Using --randomly-seed=2291268592`, spelled as the option. `pytest test_raffle.py --randomly-seed=2291268592` gave 447958, the same. 1 command (first typed with a needless `-p randomly`; same result).
- **L6**: refused as L1, plus `or give the id of a test in place of @.purba/failed.q to keep 1194257434`. With the id from the first screen, `purba test_raffle.py::test_a_ticket_is_at_most_1000 --random-seed 1194257434` gave 894710, the same. 2 commands. The only refusal that leads to the raffle. It leaves out which id, and puts the other run first.

**5. Rough edges (not scored)**

- W, Y, Z: the broken file's message has no line number: `SyntaxError: Expected a parameter or the end of the parameter list`. It stands at the top, far above the end.
- L1, L3, L4, L6: no first screen says that the next run replaces `.purba/failed.q`.
- W, Z: after a clean run, an older command gives `cannot read .purba/failed.q: No such file or directory (os error 2)`, not that nothing is left to rerun.
- L4: the refusal wraps in the middle of the seed (`334430716` / `1`).

Not checked: a test that both fails and has a project error, and a failed test together with a broken file.
