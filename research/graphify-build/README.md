# Does a Graphify graph of the tree cut the tokens of a session that works an issue?

This directory answers [#1370](https://github.com/kalonji-tools/purba/issues/1370), on the map [#1364](https://github.com/kalonji-tools/purba/issues/1364). It is never merged.

No. The arm stopped at its gate: 4 trials cost 12% more than today's, and the gate asked for a saving of 5%.

| file | what it is |
|---|---|
| `arms/graphify.sh` | edits a trial's copy for the arm |
| `bin/graphify`, `bin/graphify-guard`, `bin/post-checkout` | the pinned command, the wrapper of the nudge hook, and the hook that builds the graph of a new worktree |
| `claude-md.md` | the section that the arm adds to `CLAUDE.md` |
| `bin/ceil.py`, `bin/ceil2.py` | the strict and the loose share of today's price that reads hold |
| `prices.txt` | the price of each trial |

`../fixture` holds the trials' own scripts. Venv: `uv venv --python 3.13`, then `uv pip install graphifyy==0.9.124 --exclude-newer 2026-11-30`.
