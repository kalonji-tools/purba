# How many tokens does a session save when its commands return less text?

This directory answers [#1373](https://github.com/kalonji-tools/purba/issues/1373), on the map [#1364](https://github.com/kalonji-tools/purba/issues/1364). It is never merged. No trial ran: each number is computed from recorded transcripts.

| file | what it is |
|---|---|
| `ceiling.py window\|trials` | the price that Bash results hold, and the most that a limit saves |
| `reread.py` | how often a later call reads the saved file of a result that the limit of 30,000 cut |
| `net.py window\|trials` | the saving of a limit, at the rates that `reread.py` prints (typed into `R`) |
| `report/` | what each script printed on 2026-12-02 |

`window` is every `*kalonji*` transcript under `~/.claude/projects`, from 2026-10-25 to 2026-12-01T12. `trials` is the 12 trials of today's arm in `~/.local/share/purba-1378-fixture`.

The price of a result is its write, plus its read by each later response of the same file until the context shrinks. Run each script from this directory, with `python3 -I`.
