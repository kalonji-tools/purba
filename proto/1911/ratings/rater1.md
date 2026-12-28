**1. Scores**

| Criterion 8 | till | basket | label | queue | mine |
|---|---|---|---|---|---|
| W | 5 | 5 | 3 | 4 | 5 |
| X | 4 | 4 | 4 | 2 | 4 |
| Y | 3 | 3 | 3 | 3 | 3 |
| Z | 1 | 1 | 3 | 1 | 1 |

| Criterion 9 | score |
|---|---|
| N1 | 4 |
| N2 | 3 |
| N3 | 5 |
| N4 | 2 |

| Criterion 8 | score |
|---|---|
| L1 | 3 |
| L2 | 5 |
| L3 | 5 |

**2. Per letter**

W
- Strong (till, basket, mine): a complete command, `rerun 1 failed: purba @.purba/failed.q --seed 1590865137`, and then the reason, `--seed 1590865137 repeats the random values of this run`. I pasted it and the same values came back each time (98, 98, ['Hal']).
- Queue (interrupted): no `rerun` line, but the second line stays and names the flag. I typed `purba test_queue.py --seed 4278053711` and 'Dee' came back. I had to add the file name myself.
- Weak (label): the same sentence claims "the random values of this run", but nothing random is behind that failure. It misled mildly. The visible 'Blue shirt' / 'Blue Shirt' corrects it.
- Two readings: "repeats" can mean "will repeat if you pass it" or "this run was a repeat". On a rerun, both are true.
- Not needed: the number printed twice, on two lines in a row.

X
- Strong (till, basket, mine): the same complete command. It gave the same values back (95, 178, ['Ivy', 'Jon']).
- Weak: nothing says what `--seed` is for. Without it, till gave 91 instead of 95, and no line warns of that.
- Queue: only `seed 2661382000`, with no flag, command or reason. It can be read as an order seed or a run number. Typed literally (`purba test_queue.py seed 2661382000`), it gave `usage: purba [<query>]`. With `--seed`, which I knew from the other screens, 'Fay' came back.
- Label: an unexplained `--seed`, but no false claim. The command is right and the number is harmless.

Y
- Strong: `Using --randomly-seed=2527578107` can be pasted, and it is there on every run: passed, failed or interrupted. I typed `pytest test_till.py --randomly-seed=2527578107`. The same values came back for till (91), basket (236), queue ('Ben') and mine (['Hal', 'Kim']).
- Weak: the seed is in the header, between the platform and `rootdir`, far from the failure. No line says that it repeats anything, and there is no rerun command.
- Two readings: "Using" can be a setting that somebody chose, or a number picked for this run.
- Label: the seed is printed, but not tied to the failure, so it did not mislead.
- Not needed: `platform`, `plugins`, `configfile`.

Z
- Strong: a clear failure box with the file and line.
- Weak: no seed, no rerun command, no hint that the value was random. Till gave 94, then 96. `oxitest run --lf` (found in the help, not on the screen) gave other values for queue and mine. I never got a failure back on purpose.
- Label: nothing misled me. But Z is equally silent when the failure is random, so its silence tells nothing.
- Not needed: `tip 1 assertions without messages`.

**3. Almost the same screen: W and X**
- After a normal failure, W has one more line, the reason. It told me why the number matters. It cost one line and the false claim on label.
- After an interrupt, W prints `--seed N repeats the random values of this run` and X prints `seed N`. This is the largest difference: W's line can be used as it stands, X's needs prior knowledge.

**4. Names**
- N1: I guessed the start number of the random generators. Right. The name does not say "random"; it could be seed data or an order seed.
- N2: I guessed a plugin's seed for values and also for test order. The order part is wrong. "randomly seed" reads as an instruction. The environment form is a wrapper around another option.
- N3: I guessed the seed of the random numbers tests draw. Right. It says both what it feeds and what the number is. It could briefly be read as "use a random seed".
- N4: I guessed the Hypothesis library only. Wrong for this setting, which covers `random`, numpy and Faker. The name points away from them.
- None of the four names shows the range.

**5. Refusals**
- L1: names the option, the bad value, and what is accepted (`an integer or the string 'last'`). It leaves out the range and where to get a number. `inifile:` points at a file that does not contain 'abc'.
- L2: gives the file, key, section, reason and fix (`remove it, and pass --seed 81 to repeat one run`), with my own number. It gives no line number.
- L3: gives the range, the bad value and two ways on (`pass the seed that a run printed, or no --seed for a new one`). It does not say what a seed does.

**6. My own test**
`shop/rota.py` shuffles staff into weeks, and the test fails when somebody works the last day of one week and the first day of the next. A passing test before it also draws random values.
Same failure again: W yes, X yes, Y yes (whole file, and the one test alone), Z no.

**7. Rough edges (not scored)**
- W: a value from `uuid4` does not come back, but the screen still says the seed "repeats the random values of this run".
- X: after an interrupted run, `.purba/failed.q` still held the previous run's failure. The screen does not suggest that file, but a tester with the habit would rerun the wrong test. I did not check this under W.
- W and X print no seed when all tests pass.
- X: `purba --help` gives `--help names no test`, so there is no way to look up the flag.
- Y: `--randomly-seed=last`, which L1 suggests, crashed with an INTERNALERROR in this setup, because its settings turn the cache off.

Not checked: the environment-variable forms, numpy and Faker.
