**1. Scores (criterion 8)**

| | till | basket | label | queue | mine |
|---|---|---|---|---|---|
| W | 1 | 1 | 4 | 1 | 1 |
| X | 3 | 3 | 4 | 3 | 3 |
| Y | 5 | 5 | 4 | 5 | 5 |
| Z | 5 | 5 | 3 | 4 | 5 |

| | 8 |
|---|---|
| L1 | 4 |
| L2 | 5 |
| L3 | 5 |

**2. Per letter**

W
- Weak: no seed, no rerun command, and no word that a value was random. I could only run the file again. After `left: 95`, five more till runs gave 94, no value, 93, 91 and 95; that 95 was luck.
- Weak: when the price is 98, the till screen shows only `assert price > 98`, with no value at all.
- Strong: on label nothing misled me. The caret marks the wrong letter, and `test_label.py:6` says where. But its silence proves nothing, because it is just as silent on till.
- Not needed: `tip 1 assertions without messages (--tips to expand)`.

X
- Strong: `Using --randomly-seed=1412512271` is spelled as an option. I typed `pytest test_till.py --randomly-seed=1412512271` and got 91 again. Basket (159) and queue ('Dee') also came back.
- Weak: the line is in the header, far from the failure. It does not say what the seed is for, and no full command is shown. I had to infer both.
- Strong: `FAILED test_queue.py::test_ann_is_first` can be pasted. With the seed it repeated 'Dee' without the slow test.
- On label the seed is noise, but it claims nothing, so it did not mislead.
- Not needed: platform, plugins and rootdir lines.

Y
- Strong: `rerun 1 failed: purba @.purba/failed.q --random-seed 1530746196` can be pasted, and the next line says why. Values came back on till (98), basket (242), queue ('Ben') and mine.
- Strong: after Ctrl-C it still gives a full command: `rerun: purba test_queue.py --random-seed 1397375426`. That command runs the slow test again, so I needed a second Ctrl-C.
- Two readings: `repeats any random values of this run` can mean "if there were any" or "every kind of random value". On label the first reading is honest. The second is false (see 6).
- Missing: whether anything random was drawn. Label gets a seed that it does not need.

Z
- Strong: the same rerun command as Y on till (94), basket (253) and mine. All came back.
- Weak on label: `repeats the random values of this run` says that there were random values. There were none, so a tester could look for randomness that does not exist.
- Weak on queue: after Ctrl-C there is only `--random-seed 1935032987 repeats the random values of this run`, with no command. I built `purba test_queue.py --random-seed 1935032987` myself, and 'Ben' came back.

**3. Letters with almost the same screen: Y and Z**
- "any" against "the": no difference on till, basket and mine. On label, "any" leaves room for none, and "the" does not.
- The stopped run: Y prints a `rerun:` line and Z does not. It cost me one step of guessing. There is also a trap: after the stopped run, `.purba/failed.q` in Z still held the basket test. A tester who reuses the usual `@.purba/failed.q` command would run the wrong test.
- `98 (int)` appeared in Y only because its value equalled the bound. I did not see that case in Z, so I do not count it as a difference.

**4. Refusals**
- L1: right on the variable's name, the range, the bad value (`not abc`) and two ways out (`set the seed that a run printed, or unset it`). It leaves out that the variable comes from the shell or CI, and that `--random-seed` exists.
- L2: right on the option, the range, the bad value and both ways out. It leaves out an example. "The seed that a run printed" is loose, because the passing till runs of Y and Z printed none.
- L3: names the file, the table and the reason (`would give each run the same random values`). It gives the fix with my own number: `remove it, and pass --random-seed 81 to repeat one run`. It leaves out the line number and a whole command. I typed `--random-seed 81` under Y and Z, and it gave 91 in both.

**5. My test**
- `shop/deal.py` shuffles a deck and sorts the hand as text, so '10' comes before '7'. A passing test draws first, then the failing test checks `drops == []`.
- Same failure again: X yes (`('13', '2')`), Y yes (`('13', '6')`), Z yes (`('11', '6')`). It also came back when the failing test ran alone. W no: the hands differed, and one run passed.

**6. Rough edges (not scored)**
- Y and Z: the rerun line is good only until the next failing run. I ran label after basket, then pasted basket's line. It ran the label test, with no warning.
- The seed promise is too wide. In a temporary probe with a fixed seed, `secrets.randbelow` and the order of a set of strings changed between runs under X, Y and Z. `random.Random()` without a seed repeated under Y and Z, but not under X. No screen says so.
- My first draft had a computed expected value. Y and Z refused it (`[computed-expected]`), yet still printed `rerun 1 blocked: … --random-seed …`, where a seed cannot help.
- Lines of L1 and L2 break in the middle of a word or phrase at 120 columns (`pr` / `inted`).
- The review was not blind to names. The screens and `pyproject.toml` show pytest, purba and oxitest, and my session's background notes mention purba as the user's own project. I scored only on what I ran.

Not checked: other terminal widths, and more than one failing file in a run. I did not edit L3 to follow its "remove it" advice. The scores are in `/tmp/claude-rate-1913/rater1/_review/scores.txt`.
