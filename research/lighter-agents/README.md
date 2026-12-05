# How many tokens does a post pass save when its subagents are lighter, with the same breaches found?

This directory answers [#1399](https://github.com/kalonji-tools/purba/issues/1399), on the map [#1364](https://github.com/kalonji-tools/purba/issues/1364). It is never merged. Twelve trials ran, three of each fixture post pass in each arm, on Claude Code 2.1.330, on 2026-12-05.

| file | what it is |
|---|---|
| `sonnet.sh`, `haiku.sh` | the arms: each writes the model of the post-pass agents to the trial's copy |
| `run.sh` | the fixture's `bin/run.sh`, with the model added to the message when an arm sets one |
| `score.sh` | the fixture's `bin/score.sh`, with each response priced at its model's API price over Opus 5.5 |
| `ceil.sh` | today's trials repriced on each model with the same tokens, from [the plan](https://github.com/kalonji-tools/purba/issues/1399#issuecomment-7437028319) |
| `price.sh`, `price.out` | the agents' price of each arm trial at full precision, and its ratio to today's mean |
| `judge/reports/` | the reports of the 18 pass trials (today, Sonnet, Haiku), under blind names |
| `judge/ticks-2.md`, `judge/key-2.txt` | the judge of all 18 reports at once, by the rubric only, and the key from blind name to trial |
| `judge/ticks-1.md`, `judge/key-1.txt` | the first judge, of the 12 arm reports only; its prompt added "be strict", so its ticks do not compare with today's |
| `ticks.txt`, `guard.sh` | the ticks of the second judge, and the script that maps them to the arms and applies the guard |
| `trials/<arm>/<step>-<n>/` | `score.json`, start, end and version of each trial |

The fixture is `~/.local/share/purba-1378-fixture`, from [the fixture's issue](https://github.com/kalonji-tools/purba/issues/1378).
