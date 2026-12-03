# How many tokens does a build save when a fresh session starts it at "agree"?

This directory answers [#1381](https://github.com/kalonji-tools/purba/issues/1381), on the map [#1364](https://github.com/kalonji-tools/purba/issues/1364). It is never merged. Two trials ran, one of each fixture build, on Claude Code 2.1.330, on 2026-12-03.

| file | what it is |
|---|---|
| `fresh.sh` | edits a trial's copy: the issue as it stood at "agree" in `/tmp/gh`, and the first message of the new session |
| `run.sh` | the fixture's `bin/run.sh`, with the branch that sends `fresh.msg` in place of a fork |
| `growth.py TRIAL...` | the growth of the context from the first response to the first edit of a purba checkout |
| `growth.txt` | what `growth.py` printed for the 2 fresh trials and today's 6 |
| `ceil.py`, `sim.py`, `sim2.py`, `fx.py` | the saving on recorded work at each R, and on the fixture, from [the plan](https://github.com/kalonji-tools/purba/issues/1381#issuecomment-7329719120) |
| `trials/<step>-1/` | `score.json`, `gates.txt`, the first message, start, end and version of each trial |
| `judge/` | the diff and the log of each trial, and `ticks.md` |

The fixture is `~/.local/share/purba-1378-fixture`, from [the fixture's issue](https://github.com/kalonji-tools/purba/issues/1378). Run each script with `python3 -I`.

The price of a fresh trial counts its first cache write at the write price, because a new session pays it. Today's arm prices the first write of a fork at the read price, as the recorded session paid it.
