# Bash results

Most of what Bash returns to a session is the text of files.
The calls that read or search files (`cat`, `sed`, `grep`, `ls`, `head`, `tail`, `find` and `git show <rev>:<path>`) return 58% of the Bash characters, and the rest of `git` and `gh` return most of the remainder.
Rework is small: the turns after a refused commit or a failed command that runs again hold 1.1% of the context tokens.
The output limit already acts: no valid result reaches the model above 30,000 characters, and 892 larger outputs went to a file.
A lower limit could cut more, but each cut result costs a read of its file, and that cost is unmeasured.
It answers [Which commands fill the Bash results that a session reads, and how many turns go to rework?](https://github.com/kalonji-tools/purba/issues/1368).

## Source

The transcripts and window of [the token audit](token-audit/README.md): each result from 2026-10-01 to 2026-12-01T11:30:05Z, the last result that the audit extracted.
The first transcript is from 2026-10-25.
The totals match the audit: 109,798 tool results, 292.1M characters, of which Bash is 84,705 calls and 241.3M characters.

- **One call, one count.** A tool result is deduplicated on `tool_use_id`, as the audit does.
- **Kind of command.** The first program of the command, after the script drops `cd X &&`, `export X=.. &&`, `X=..` assignments, `mise exec .. --`, `timeout N`, and an `echo` or `printf` header.
  A `for` or `while` loop takes the kind of its body: 5,704 calls, 24.1M characters.
  [`lib.jq`](bash-results/lib.jq) holds the rules, and [`00_selfcheck.sh`](bash-results/00_selfcheck.sh) checks them.
- **Characters, not tokens.** No tokenizer runs here.

## Which commands fill the Bash results

[`report/1_kinds.txt`](bash-results/report/1_kinds.txt). `p90` is the 90th-percentile size of one result.

| group | calls | M chars | % of Bash chars | K chars per call | % failed | p90 K chars |
|---|---:|---:|---:|---:|---:|---:|
| `cat`, `sed`, `head`, `tail`, `awk` | 23,006 | 100.2 | 42 | 4.4 | 5 | 11.8 |
| `git` | 18,266 | 56.7 | 24 | 3.1 | 3 | 8.8 |
| `grep`, `rg`, `find`, `ls` | 13,092 | 30.0 | 12 | 2.3 | 2 | 5.5 |
| `gh` | 12,394 | 26.1 | 11 | 2.1 | 6 | 6.2 |
| other | 14,181 | 21.5 | 9 | 1.5 | 3 | 3.5 |
| `mise run` | 1,973 | 4.2 | 2 | 2.1 | 1 | 5.7 |
| `jq` | 299 | 1.2 | 1 | 4.1 | 5 | 10.8 |
| `cargo` | 824 | 0.6 | 0 | 0.8 | 1 | 1.8 |
| `mise`, not `run` | 377 | 0.6 | 0 | 1.6 | 1 | 3.4 |
| `wt` | 293 | 0.2 | 0 | 0.7 | 2 | 1.2 |

The kinds inside the groups:

| kind | calls | M chars | % of Bash chars | K chars per call | % failed | p90 K chars |
|---|---:|---:|---:|---:|---:|---:|
| `cat` | 10,027 | 53.9 | 22 | 5.4 | 6 | 14.8 |
| `sed`, not `-i` | 9,346 | 37.1 | 15 | 4.0 | 3 | 8.8 |
| `grep` | 10,798 | 25.0 | 10 | 2.3 | 1 | 5.4 |
| `git show` | 5,757 | 22.8 | 9 | 4.0 | 4 | 9.7 |
| `git diff` | 2,379 | 14.9 | 6 | 6.3 | 2 | 16.5 |
| `git`, other subcommands | 6,712 | 12.3 | 5 | 1.8 | 2 | 4.8 |
| `gh api` | 4,992 | 12.2 | 5 | 2.4 | 7 | 7.6 |
| `gh issue` | 2,944 | 7.5 | 3 | 2.5 | 9 | 7.2 |
| `git log` | 1,808 | 5.3 | 2 | 2.9 | 2 | 8.1 |
| `gh pr` | 2,605 | 4.2 | 2 | 1.6 | 6 | 5.2 |
| `mise run list:records` | 484 | 2.9 | 1 | 6.0 | 2 | 16.1 |
| `gh run` | 1,696 | 2.0 | 1 | 1.2 | 1 | 2.8 |
| `git status` | 776 | 1.1 | 0 | 1.4 | 2 | 3.1 |
| `git commit` | 337 | 0.2 | 0 | 0.5 | 1 | 1.9 |
| `git push` | 497 | 0.1 | 0 | 0.3 | 6 | 0.6 |

- 4,848 of the 5,757 `git show` calls print a file at a revision (`git show <rev>:<path>`): 17.9M characters.
- `mise run list:records` is the only task above 1M characters. Every other task returns 1.3K characters or less for each call.
- The largest kinds of "other" are loops whose body is "other" (4.4M), `wc` (2.7M) and `mkdir` (2.6M).

## The largest results

[`report/2_largest.txt`](bash-results/report/2_largest.txt). Each of the 20 largest results holds 29.6K to 30.0K characters: the inline limit.
Twelve of them print a file (`sed`, `cat`, `git show`), three print a diff, three print an issue or a pull request through `gh`, and two run `awk` or `wc` over files.

## Turns of rework

[`report/3_rework.txt`](bash-results/report/3_rework.txt). Two events count as rework:

- **A refused commit**: a call that runs `git commit` and fails, or prints a failed `prek` hook (`- hook id:` or `...Failed`), followed by another `git commit` within the next 10 Bash calls of the same transcript.
- **A failed re-run**: any other failed call whose command, after `cd` and assignments are dropped, shares its first 40 characters with one of the next 3 Bash calls.

The price is the context tokens (input, cache write and cache read) of the responses, deduplicated on the message id, against 99,971 responses and 19,368M context tokens.
"The retry" counts the response that issued the retry. "From failure to retry" counts each response after the failed call, up to and including the retry.

| event | events | M context tokens, the retry | responses, from failure to retry | M context tokens, from failure to retry | % of context tokens | % of API price |
|---|---:|---:|---:|---:|---:|---:|
| refused commit | 334 | 90.4 | 586 | 155.9 | 0.8 | 0.7 |
| failed re-run | 299 | 43.6 | 388 | 64.3 | 0.3 | 0.3 |
| both | 633 | 134.1 | 973 | 220.0 | 1.1 | 1.0 |

- 348 of 2,225 calls that run `git commit` are refused (16%). A `prek` hook refuses 326 of the 334 that run again.
- 321 refusals have `is_error` false. At least 163 of them follow the commit with `|`, `;` or `||` in the first 200 characters, so the exit code of another command replaces that of `git`.
- `gh api` makes 114 of the 299 failed re-runs. 52 re-runs follow a permission denial.
- 3,024 Bash calls have `is_error` true (3.6%).

## Calls that search or read

[`report/4_search_read.txt`](bash-results/report/4_search_read.txt). The Grep and Glob tools make no call: on Linux the Grep tool is "Absent by default on macOS, Linux, and WSL" ([tools reference](https://code.claude.com/docs/en/tools-reference#grep-tool-behavior)).
The target is a heuristic on the text of the command or path: a path under `/tmp/` or `$S/` is scratch, a path under `.claude/` is `~/.claude`, and the rest is the tree.

| source | calls | M chars | % of all tool chars | tree M | scratch M | `~/.claude` M |
|---|---:|---:|---:|---:|---:|---:|
| Bash `cat` | 10,027 | 53.9 | 18 | 42.9 | 8.2 | 2.8 |
| Read tool | 3,348 | 42.9 | 15 | 3.5 | 24.1 | 15.3 |
| Bash `sed`, not `-i` | 9,346 | 37.1 | 13 | 31.0 | 4.9 | 1.2 |
| Bash `grep` | 10,798 | 25.0 | 9 | 20.9 | 3.6 | 0.5 |
| Bash `git show <rev>:<path>` | 4,848 | 17.9 | 6 | 17.9 | 0 | 0 |
| Bash `ls`, `head`, `tail`, `find`, `rg` | 2,988 | 6.5 | 2 | 4.9 | 1.2 | 0.5 |
| **all** | 41,355 | 183.4 | 63 | 121.1 | 41.9 | 20.4 |

A graph of the tree could replace at most the tree column: 121.1M characters, 41% of all tool characters.
The Read tool reads the tree little (3.5M): it reads scratch files and `~/.claude`.

## The output limit

Claude Code has the setting. [`bashOutputMaxChars`](https://code.claude.com/docs/en/settings-reference#bashoutputmaxchars):

> Set how many characters of a successful Bash or PowerShell command's output Claude receives inline. When output passes the limit, Claude Code saves it to a file and Claude receives a short preview plus the file's path.

Its default is "unset, so Claude receives up to 30,000 characters inline", and Claude Code clamps a value "into the range `4000` to `128000`". It needs v2.1.261. This machine runs v2.1.330, and no settings file or environment sets it or `BASH_MAX_OUTPUT_LENGTH`.
For a failed command, the [tools reference](https://code.claude.com/docs/en/tools-reference#output-limits) says Claude gets "Inline up to roughly 10,000 characters; past that, a head-and-tail excerpt of that size cut from the read-back window, with no file path".

The transcripts show both limits ([`report/5_ceiling.txt`](bash-results/report/5_ceiling.txt)):

- The largest valid result is 30,000 characters. 892 valid outputs went to a file. Their 113.3M characters reached the model as 1.9M characters of preview.
- The largest failed result is 11,017 characters, and 238 failed results sit between 9,500 and 10,500 characters.

An estimate, not a measurement: a lower limit turns each valid result above it into a preview of about 2,000 characters.

| limit | valid results above it | M chars cut | % of Bash chars |
|---:|---:|---:|---:|
| 4,000 | 17,089 | 131.7 | 55 |
| 10,000 | 6,031 | 84.0 | 35 |
| 20,000 | 1,230 | 27.5 | 11 |

Each cut is an upper bound: a session that needs the output then reads the file, and that read is unmeasured.

## Run

Set `D`, `ROOT` and `AUDIT` to the paths of the machine.
`04_rework.sh` reads `dedup.jsonl` from `research/token-audit/04_dedup.sh`.

1. `00_selfcheck.sh` checks the rules of `lib.jq`.
2. `01_extract.sh` reads the transcripts.
3. `02_calls.sh` joins each call to its result.
4. `03_report.sh` writes tables 1, 2, 4 and 5.
5. `04_rework.sh` writes table 3.

## Not measured

- The tokens of a result. The tables count characters.
- How many times a result is read again from the cache in later responses.
- Rework that is not a failed Bash call: a wrong edit, a red CI run, a round of review.
- Whether a lower `bashOutputMaxChars` saves tokens once the reads of the saved files are counted.
