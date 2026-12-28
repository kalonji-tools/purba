**1. Scores, criterion 8**

| | till | basket | label | queue | mine |
|---|---|---|---|---|---|
| W | 3 | 3 | 4 | 3 | 2 |
| X | 5 | 5 | 3 | 3 | 5 |
| Y | 5 | 5 | 4 | 4 | 5 |
| Z | 1 | 1 | 3 | 1 | 1 |

| | criterion 8 |
|---|---|
| L1 | 5 |
| L2 | 4 |
| L3 | 4 |

**2. Each letter**

**W**
- Strong: every run prints `Using --randomly-seed=2029181682`, which is a flag you can type. I built `pytest --randomly-seed=… test_till.py` myself. The values came back for till (91), basket (259) and queue ('Cas').
- Weak: no line says what the seed is for, or that it helps you repeat a failure. It sits in the header, far from the failure, and no command is given.
- mine: the seed did not bring the values back (`[18, 62]`, then `[39, 28]`, then a pass). The screen makes no promise, but gives no warning either.
- label: not misled. The seed line is the same on every run and claims nothing about the failure. The FAILED line gives a test name to rerun.
- Not needed: platform, rootdir, configfile, plugins.

**X**
- Strong: `rerun 1 failed: purba @.purba/failed.q --random-seed 3280084741` can be copied as it is. The next line says why: `repeats the random values of this run`. Till, basket and mine came back with the same values.
- Weak, queue: after Ctrl-C there is no command, only `--random-seed 1199313542 repeats the random values of this run`. I reused the `@.purba/failed.q` form from an earlier screen, and it ran test_label instead. An interrupted run had not updated that file. `purba test_queue.py --random-seed 1199313542` was my own guess, and it gave 'Fay' again.
- Weak, label: "the random values of this run" says that there were some. There were none, so it mildly misled me into suspecting chance.

**Y**
- Strong: the same copyable command on till, basket and mine, and the same values came back.
- Strong, queue: after Ctrl-C it still gives a full command, `rerun: purba test_queue.py --random-seed 3054408812`. It gave 'Dee' again.
- Weak, queue: that command repeats the whole file, so I went back into the one-minute wait. I needed the failed test alone. `purba test_queue.py::test_ann_is_first --random-seed 3054408812` works, but the screen does not offer it.
- `repeats any random values of this run` can be read two ways: "if there are any" (right for label) or "every kind of random value" (not true, see 6). On label I read it the first way, and it did not mislead me. The line is still noise there.

**Z**
- Strong: clear path and line (`test_till.py:6`), and a caret under the first difference. On label nothing misled me.
- Weak: no seed, no rerun command, and no word about chance. Till went 93, 97, 92 on three runs. `--help` shows no seed option. `oxitest run --lf` ran only the failed test, but with new values, and then it passed.
- Queue: Ctrl-C is shown as `ERROR … KeyboardInterrupt`, as if the test were at fault.
- Not needed: `tip 1 assertions without messages`. Needed: anything that says the value may change.

**3. Letters with almost the same screen: X and Y**
- The last line says `the random values` (X) or `any random values` (Y). On till, basket and mine this told me nothing different. On label, X suggests chance and Y leaves it open.
- After Ctrl-C, Y adds the `rerun:` line and X does not. Under X this cost me one wrong run and one guess.
- I found no other difference. `(int)` after 98 appears under both when the two values print alike.

**4. Refusals**
- **L1**: right on what, where, why and what to type: `would give each run the same random values: remove it, and pass --random-seed 81 to repeat one run`. It leaves out the line number. It does not say that the flag alone is not enough: with the setting still there, I got the same refusal.
- **L2**: right on the variable, the range, the bad value and two ways out (`set the seed that a run printed, or unset it for a new one`). It leaves out a command to type, and where a run prints its seed. A run that passed printed none.
- **L3**: the same strengths, for the flag. `or no --random-seed for a new one` is clipped but clear. It also leaves out an example command.

**5. My own test**
- `shop/raffle.py` draws tickets from its own `random.Random()`, made at import, and not from the shared generator. The failing test asserts that no drawn ticket is printed with fewer than three digits; the passing test prints 123.
- X: same failure, 3 of 3 (`[15]`). Y: same failure, 3 of 3 (`[54]`). W: no, new values or a pass. Z: no, `[3, 23]` then `[19]`, and no seed to try.

**6. Rough edges (not scored)**
- X and Y: `secrets`, `uuid4` and the order of a set did not come back with the same seed, yet the last line still claims that the seed repeats them. W's seed did not repeat them either, but W claims nothing.
- X and Y: `@.purba/failed.q` is overwritten by later failed runs. An old rerun command from the scrollback then runs other tests, without a warning (tried under X; the command form is the same in Y).
- X and Y: my first draft had a computed expected value and was refused: `project error: [computed-expected]`. Below that they still printed `rerun 1 blocked: … --random-seed …`, where a seed cannot help.
- X and Y: `purba` with two test arguments gives only `usage: purba [<query>]` (tried under Y).
- W: with `-q` the seed line is gone, so a failure cannot be repeated.
- No screen shows the drawn prices in basket, only their effect (`reading 76`).

Not checked: a file with many failures, and the seed on another machine or Python version. I deleted my extra probe files. `test_mine.py` and `shop/raffle.py` remain in W, X, Y and Z, and the scores are in /tmp/claude-rate-1913/rater3/_review/scores.txt.
