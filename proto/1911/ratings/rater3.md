**1. Scores**

| | till | basket | label | queue | mine |
|---|---|---|---|---|---|
| W | 5 | 5 | 3 | 4 | 5 |
| X | 1 | 1 | 4 | 1 | 1 |
| Y | 3 | 3 | 4 | 3 | 3 |
| Z | 4 | 4 | 4 | 2 | 4 |

| | criterion 9 |
|---|---|
| N1 | 5 |
| N2 | 4 |
| N3 | 2 |
| N4 | 3 |

| | criterion 8 |
|---|---|
| L1 | 5 |
| L2 | 3 |
| L3 | 5 |

**2. Each letter**

**W**
- Strong: it prints a command to copy and the reason for the number: "rerun 1 failed: purba @.purba/failed.q --seed 481868127", then "--seed 481868127 repeats the random values of this run". The same values came back (till 93, basket 83).
- Weak on label: the same sentence appears where nothing is random. It is a mild false lead, because it suggests random values exist.
- Weak on queue: after the Ctrl-C the rerun line is gone and only the "--seed … repeats" line stays. I built `purba test_queue.py::test_ann_is_first --seed 2106013460` myself; 'Fay' came back. `purba @.purba/failed.q --seed …` also worked there, but the screen did not offer it.
- Two readings: "rerun 1 failed" is an order, or the result of a rerun. It prints again after the rerun, where the second reading is natural.
- Needed, not printed: the line number of the assert.

**X**
- Strong: "test_label.py:6" and a caret under the wrong letter. On label nothing misleads.
- Weak: no seed and no rerun command. Three more till runs gave 96, 94, 94, and basket gave 91, 85, then a pass. `oxitest run --help` lists no seed option. I could not repeat any random failure on purpose.
- Queue: my Ctrl-C shows as "ERROR … KeyboardInterrupt" and "1 error", as if the test were broken.
- Not needed: "tip 1 assertions without messages".

**Y**
- Strong: "Using --randomly-seed=4139448995" is written as the option to type, and prints on every run, also after Ctrl-C. Source line and "test_till.py:6" are there. Same values each time (till 95, basket 88, queue 'Fay').
- Weak: the seed is the third line, far above the failure, and nothing says it matters. The last line, "FAILED test_till.py::test_discount_is_small - assert 95 > 98", omits it. I had to join the two and know to type `pytest`.
- Two readings: "Using --randomly-seed" could be about test order or about values.
- Not needed: platform, plugins, rootdir and configfile lines.

**Z**
- Strong: the same command to copy as W. Same values came back (till 95, basket 262).
- Weak: nothing explains `--seed`. When I left it off, till gave 94 and basket passed, with no warning that this would happen.
- Queue: the only hint is "seed 4185597908". It can be read as a fact or as something to type. Typed literally, it gave "invocation error: usage: purba [<query>]", which does not name `--seed`. I guessed `--seed`; then 'Ben' came back.
- Label: the unexplained seed misleads less than W's sentence, but still hints at randomness.
- Needed, not printed: the line number.

**3. Almost the same screen: W and Z**
- After a normal failure, the only difference is W's last line, "--seed N repeats the random values of this run". It told me why the number is there and that dropping it matters. It cost one line, and a false hint on label.
- After Ctrl-C the difference is larger: W's line contains the option to type, Z's "seed N" does not.

**4. The names**
- **N1** `--random-seed`: I guessed the start value for random draws, any whole number. Right. It says both what and which kind of number, but not the range.
- **N2** `--seed`: I guessed the same, less surely. It does not say seed of what: order, values or a database.
- **N3** `--hypothesis-seed`: I guessed it acts on the Hypothesis library only. Against the meaning, that is too narrow; a tester with a plain `random` call would pass it by.
- **N4** `--randomly-seed`: I guessed shuffled order, perhaps also values. The order part is wrong. The adverb can also read as "pick a seed at random".

**5. The refusals**
- **L1**: gives file, key, table, reason and two ways on: "remove it, and pass --seed 81 to repeat one run". That option worked when I tried it in W. It leaves out the line number, and the 120-column wrap splits the option into "--" and "seed 81".
- **L2**: "'abc' is not an integer or the string 'last'" says what is wrong. It leaves out the range and where a good number comes from. It prints an "inifile:" path, but that file holds nothing wrong. The usage line is noise.
- **L3**: gives the range, the bad value and both ways on: "pass the seed that a run printed, or no --seed for a new one". Leaves out nothing I needed.

**6. My own test**
`shop/raffle.py` picks winners with `random.choices`, so one person can win twice. A passing test draws first, then `test_nobody_wins_twice` draws; this checks whether rerunning only the failed test keeps its values.
- W: yes, ['Kim', 'Kim', 'Hal', 'Hal'], with the printed command.
- Z: yes, ['Jet', 'Jet', 'Jet'], with the printed command.
- Y: yes, for the whole file and for the one test.
- X: no; three reruns gave three different lists.

**7. Rough edges (not scored)**
- W and Z: the printed command points to a file that later runs change. After a label run, my older basket command ran the label test instead, with no warning. In Z, after a passing run, the older command gave "cannot read .purba/failed.q: No such file or directory". `purba test_basket.py --seed N` still worked.
- Z: `--help` gives "--help names no test", so the option cannot be looked up there.
- X: the first till failure showed "assert price > 98" without the value; later runs showed it.
- Y: `--randomly-seed=last`, which L2 suggests, crashed with INTERNALERROR because this setup turns the cache plugin off.
- No runner showed the drawn prices for basket, only their effect.

Limits: the folders' pyproject.toml files and the commands name the tools, so I was not blind to which tool each letter is. I did not test numpy, Faker, or random sources that a seed may not reach, such as `secrets`, so I have not checked that W's sentence always holds.
