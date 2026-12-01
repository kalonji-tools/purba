# Token audit

Where the tokens of the Claude Code sessions on one machine went, from 2026-10-25 to 2026-12-01.
It is the measurement behind [Wayfinder: a session that does the same work for fewer tokens](https://github.com/kalonji-tools/purba/issues/1364).

## Source

Each transcript under `~/.claude/projects/`: the `<session>.jsonl` of a main session, and the `<session>/subagents/*.jsonl` of its subagents.
Each assistant line carries `message.usage`.

The transcripts before 2026-10-25 are gone: `cleanupPeriodDays` was unset, and its default is 30 days.

## Rules

- **One response, one count.** One response is written as several lines with the same `message.id`. Their usage differs only in `output_tokens`, so the audit keeps the largest value of each field for each id. A sum of every line counts 2.22 times too many tokens (`report/dedupe_verify.txt`).
- **API price.** The column `w` weights input ×1, cache write ×1.25 (5 minutes) or ×2 (1 hour), cache read ×0.1, and output ×5. Whether the usage limit of a subscription weights them the same way is unmeasured.
- **Kind of session.** The kind is the first prompt after `/clear`: a slash command, or a regex over plain text. The regex can misfile a session.
- **Tool output** is counted in characters, because no tokenizer runs here.

## Run

The paths in the scripts are those of the machine that ran them. Set `ROOT`, `OUT`, `D` and `R` before a run.

1. `01_extract.sh`, which calls `01c_prompts.sh`
2. `04_dedup.sh`
3. `04b_agent_meta.sh`
4. `05_report.sh` writes `report/1_weekly.txt` to `report/5_kinds.txt`

The committed `report/2_sessions.txt` leaves out the column of session ids, which `typos` refuses.

The checks: `02_dedupe_check.sh`, `03b_cache_ttl.sh`, `06_dedupe_verify.sh`, `07_query_sources.sh`.

## Not measured

- What makes up the startup context. A transcript does not store the system prompt.
- The text that a hook injects, and how often a session was compacted.
- About 1.8K requests that have a request record and no response.
