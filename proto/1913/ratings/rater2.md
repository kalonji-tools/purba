**1. Scores, criterion 8**

| | till | basket | label | queue | mine |
|---|---|---|---|---|---|
| W | 5 | 5 | 4 | 4 | 5 |
| X | 5 | 5 | 3 | 3 | 5 |
| Y | 3 | 3 | 3 | 2 | 3 |
| Z | 1 | 1 | 3 | 1 | 1 |

| | criterion 8 |
|---|---|
| L1 | 5 |
| L2 | 5 |
| L3 | 4 |

**2. Each letter**

**W**
- Strong: it gives a full command to paste, "rerun 1 failed: purba @.purba/failed.q --random-seed 183810903". The next line says why: "--random-seed 183810903 repeats any random values of this run". Values came back at the first try: till 93, basket 254, queue 'Dee'.
- Strong: after Ctrl-C it still gives a command, "rerun: purba test_queue.py --random-seed 3773001996".
- Weak (queue): that command runs the whole file, so I waited in the one-minute test again. `purba test_queue.py::test_ann_is_first --random-seed …` also gave 'Dee', in no time, but the screen does not offer it.
- Label: I did not need the seed. "any random values" can mean "if there are any" or "every one, whatever its source". The first reading is why label did not mislead me.

**X**
- Strong: same command and reason on till, basket and mine. Values came back: 92, 265.
- Weak (label): "repeats the random values of this run" says that there were random values. There were none, so it misled me about the cause. The command itself is fine.
- Weak (queue): after Ctrl-C there is no command, only "--random-seed 3523202339 repeats the random values of this run". I had to add `purba test_queue.py` myself. 'Ben' then came back.

**Y**
- Strong: "Using --randomly-seed=1932990565" is spelled as the flag to type, and "FAILED test_till.py::test_discount_is_small" can be pasted. I joined them as `pytest <id> --randomly-seed=…`. Values came back: till 96, basket 76, queue 'Cas'.
- Weak: no line says that the seed repeats the failure, and no command is shown. The seed is in the header, far from the failure.
- Queue: the only advice at the end is "to show a full traceback on KeyboardInterrupt use --full-trace", which is about something else.
- Label: the seed line claims nothing, and it is there on passing runs too, so it did not mislead me.
- Not needed: the platform, rootdir and plugins lines.

**Z**
- Strong: file and line are shown, and usually both values, e.g. "- left: 185".
- Weak: no seed, no command, and no hint that a value was random. Basket gave 185, then 82, then 161. I could not repeat any random failure on purpose.
- Label: silence is correct there, and it did not mislead me.
- One till failure showed only "assert price > 98", with no values.
- Not needed: "tip 1 assertions without messages (--tips to expand)".

**3. Almost the same screen: W and X**
- "any random values" (W) against "the random values" (X). On till, basket and mine the difference told me nothing extra. On label, X's wording cost me a wrong idea of the cause.
- After Ctrl-C, W prints a "rerun:" line and X does not. That cost me composing the command. In X, `.purba/failed.q` still held the label test from an earlier run, so the command I had learned from other screens would have run the wrong test.

**4. Refusals**
- **L1**: names the variable, the range, the bad value and both ways out: "set the seed that a run printed, or unset it for a new one". It leaves out an example, and that runs print the seed as a flag, not as this variable.
- **L2**: same quality for the flag: "pass the seed that a run printed, or no --random-seed for a new one". It leaves out a full command. "a new one" can mean a new seed or a new run; both work.
- **L3**: names the file, table and key, and what to type: "remove it, and pass --random-seed 81 to repeat one run". It leaves out the line number. Its reason, "would give each run the same random values", is what someone who set it probably wanted; it does not say why that is bad.

**5. My own test**
- `draw(5)` returns five random tickets. A passing test draws first and checks the count; the second draws from the same generator and fails if a ticket wins twice.
- W, X and Y repeated it, both for the whole file and for the failed test alone: W [2, 2, 4, 4], X [20, 20], Y [12, 12]. Z did not: [15, 15], then a pass, then [8, 8, 15, 15].

**6. Rough edges (not scored)**
- Extra probe, since deleted: a value from `secrets`. The seed did not bring it back under W (47, then 20), X (49, then 30) or Y (89, then 77). W and X still printed their "repeats … random values of this run" line, which is false there. Y promises nothing.
- My first `test_mine.py` compared to a computed name. W and X refused it with a clear "[computed-expected]" error, but added "rerun 1 blocked: … --random-seed …". A rerun just refuses again.
- When I passed the flag and number as one word by mistake, W and X said only "usage: purba [<query>]", which does not mention `--random-seed`.
- A bare `--random-seed` gives "must be a whole number from 0 to 4294967295, not nothing", which reads oddly.
- W and X print the seed twice on neighbouring lines.
- Long W, X and L lines break in the middle of a word at 120 columns ("an exp / ected value").

**Not checked:** I did not type the fixes inside L1 or L2. In W, `PURBA_RANDOM_SEED=81` and `--random-seed 81` both worked and gave the same value. In L3 I passed the flag without removing the setting; it was still refused, as its text implies. The scores are in /tmp/claude-rate-1913/rater2/_review/scores.txt.
