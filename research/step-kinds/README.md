# Price by step kind

Where the price of the Claude Code sessions on purba went, by the kind of step, from 2026-10-25 to 2026-12-01.
It is the measurement behind [Which bar must a lever clear, and on which recorded work is it measured?](https://github.com/kalonji-tools/purba/issues/1369).

## Source and rules

- Each transcript under `~/.claude/projects/` whose folder name holds `kalonji-tools`: the `<session>.jsonl` of a main session, and the `<session>/subagents/*.jsonl` of its subagents.
- One response, one count: the largest value of each usage field for each `message.id`, as in [the token audit](https://github.com/kalonji-tools/purba/tree/62406f60a5a465bfafdb225750774fc2b5d1e68c/research/token-audit).
- Price: input ×1, cache write ×1.25 (5 minutes) or ×2 (1 hour), cache read ×0.05, output ×5.
- A segment is the responses of a main session from one prompt that the person typed to the next. Its class is the first that matches: build (a commit, a `mise run` test, check, lint or build, `cargo`, or an edit in a purba checkout), write-up (a `gh` write), round (the last text holds `❓` or `**Q1**`), other.
- A subagent's kind is a regex over the description and type in its `.meta.json`.

## Run

The paths in the scripts are those of the machine that ran them.
`01_extract.sh`, `02_dedup.sh`, `03_subagents.sh`, `04_segments.sh`, `05_report.sh`, then `08_build_split.sh`.
`01t_regex_selfcheck.sh` checks the regexes. `06` to `09` are the checks, and `00*` survey the shapes of the prompts.

## Result

`out_A.txt` (subagents), `out_B.txt` (segments, stretches, samples) and `out_build_split.txt`.
The committed `out_B.txt` cuts one sample a word short, at a cut word that `typos` refuses.
The total is 1,750M, 375 main sessions. At a cache read of ×0.1 over every folder, it is 2,736M against the audit's 2,722M.

## Not measured

- Build is any segment that commits, so it also holds rounds of review fixes and the turns after a merge.
- Round is a floor: 296 segments of other end on a looser marker. With them, rounds hold 3.3% of the price, not 1.1%.
- A post pass is priced per subagent, not per pass.
