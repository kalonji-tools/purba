**1. Scores**

Criterion 8

| | till | basket | label | queue | mine |
|---|---|---|---|---|---|
| W | 5 | 5 | 3 | 4 | 5 |
| X | 4 | 4 | 4 | 2 | 4 |
| Y | 3 | 3 | 3 | 3 | 3 |
| Z | 1 | 1 | 3 | 1 | 1 |

Criterion 9

| | score |
|---|---|
| N1 | 3 |
| N2 | 2 |
| N3 | 4 |
| N4 | 1 |

Criterion 8, refusals

| | score |
|---|---|
| L1 | 3 |
| L2 | 5 |
| L3 | 5 |

**2. Each letter**

W
- Strong: it prints a full command to paste, `rerun 1 failed: purba @.purba/failed.q --seed 2723423750`. The next line says why: `--seed 2723423750 repeats the random values of this run`. Pasted at once, it gave the same values on till (98), basket (88) and mine ([221]).
- Queue, stopped by Ctrl-C: no rerun command, only the `--seed 391150661 repeats…` line. The flag and the reason are there, but I added `purba test_queue.py` myself. 'Cas' came back.
- Label, misleading: the same `repeats the random values` line prints, though nothing random is involved. It reads two ways: "this run drew random values" or "if any were drawn". I would look for randomness first.

X
- Strong: the same command to paste, and the same values came back on till (95), basket (78) and mine ([2]).
- Weak: nothing says what `--seed` is for. A tester who drops it gets other values (basket 78, then 173).
- Queue: the last line is `seed 3290370241`. It has no dashes, reason or command. I knew to type `--seed` only from earlier screens. With it, 'Fay' came back.
- Label: `--seed` in the command is not needed, but it claims nothing, so it misled me little.

Y
- Strong: `Using --randomly-seed=530817099` can be pasted as a flag, and it prints even when Ctrl-C ends the run. All values came back: till 97, basket 181, queue 'Eve', mine [147, 239]. It also shows the test source.
- Weak: the seed is in the header, far from the failure. Nothing says that it repeats values, and there is no rerun command. I built `pytest --randomly-seed=… test_till.py` from the parts.
- Label: "Using" a random seed is a mild false hint. The caret under the wrong letter soon corrects it.
- Not needed: platform, pluggy, rootdir and plugins lines.

Z
- It prints no seed and no command on any screen. `oxitest run --help` lists no seed option either.
- Till gave 92, then 97, then a failure with no values shown. Mine gave [181], then passed three times, then gave [57, 65]. I could not repeat a random failure on purpose.
- Label: it did not mislead me, and the caret is good. But it is equally silent when values are random, so the silence tells nothing.
- Not needed: `tip 2 assertions without messages`.

**3. Near twins: W and X**
- After a failure, the only difference is W's extra last line. It told me why to keep the seed. It cost a line on every failure, and a false hint on label.
- After Ctrl-C, W prints `--seed N repeats the random values of this run` and X prints `seed N`. That cost the most in X, because no command stands above it.
- Both print the seed line after Ctrl-C even when nothing failed, and no seed after a run that passes.

**4. Names**
- N1: I guessed the start value for random values, but was unsure if it also covers test order. "Seed" is right, but it does not say of what.
- N2: I guessed a plugin that shuffles test order, which is wrong. "Randomly" names no thing, and `PYTEST_ADDOPTS` says nothing.
- N3: I guessed the seed of the random values that tests draw, which is right. Order and range stay open. A weak second reading is "pick a random seed".
- N4: I guessed the seed for the Hypothesis library only. I would not try it for `random`, numpy or Faker, so it misleads.

**5. Refusals**
- L1: it names the option, the bad value and what is allowed (`'abc' is not an integer or the string 'last'`). It leaves out what the number is for, where to find one, and the range. It offers `last`, but typing that crashed with a long INTERNALERROR.
- L2: it gives the file, the key, the reason (`would give each run the same random values`) and the fix (`remove it, and pass --seed 81`). The fix worked. It leaves out the line number, and the terminal breaks `--seed` across two lines.
- L3: it gives the range, the bad value, where a number comes from (`pass the seed that a run printed`) and the way out (`or no --seed for a new one`). It leaves out a full command to type.

**6. My own test**
- `test_mine.py` draws 24 ticket numbers with `random.getrandbits(8)` and expects no number twice. A second test checks a fixed prize and passes.
- The same failure came back under W, X and Y at the first try, and not under Z.

**7. Rough edges**
- The W and X command points to a file that the next failure overwrites. I ran label, then pasted basket's older command, and it ran label with basket's seed, without a warning. Fresh basket runs, pasted at once, repeated.
- After Ctrl-C, W and X had still saved the failed list: `purba @.purba/failed.q` ran the failed test. Neither screen says so.
- My first `test_mine.py` had an `if` inside the test. W and X refused it only when no duplicate was drawn (`[second-path] line 6 went one way only`), so it changed from run to run. I moved the `if` to `shop/`, and scored only that version.
- W and X add `(int)` only when both values print the same (98 and 98). It is not a difference between them.

**Limits**
- This was not fully blind. The commands show the tool names, and my session had loaded background notes on the purba project. I saw no stated preference for a letter or a name in them.
- I edited L2's `pyproject.toml` to test its advice, then restored it.
- I did not try the environment variables, numpy or Faker.
