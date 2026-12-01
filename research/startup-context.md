# What fills the startup context of a session on this machine

Research for [What fills the startup context of a session on this machine, and which setting
shrinks each part?](https://github.com/kalonji-tools/purba/issues/1367), measured on 2026-12-01 with
Claude Code 2.1.330 and `claude-opus-5-5` (1M window).

Four parts fill most of the start of a main session, and three of them also start every
subagent. The skill listing (about 10K tokens) is the largest, and it is half of what an
Explore subagent starts with. The `Artifact` tool definition comes next (about 8K tokens in the
main session, about 12K in a general-purpose subagent). Then comes the auto-memory index
`MEMORY.md` (8.2K tokens), which a general-purpose subagent loads too, although the
documentation says that subagents do not. The fourth part is the set of other built-in tools
that load in full (about 13K tokens). Each part has a documented setting that removes or shrinks
it. The skill listing and the `Artifact` tool can shrink with little loss for purba work, but that
is a judgement and no run measures it. Purba's `AGENTS.md` is not in the startup context at all.
It loads (about 4K tokens) the first time the session touches a file in a purba checkout, and
again for each other worktree it touches.

## How it was measured

- **`/context` headless.** `claude -p "/context all"` under a scratch `HOME` returns Claude Code's
  own token count per category, and it calls no model (`num_turns: 0`, cost 0). Tokens marked
  *(/context)* below come from it. The appendix has its category table.
- **Two live sessions.** [`probe.sh`](startup-context/probe.sh) (`claude -p`) and
  [`probe-interactive.sh`](startup-context/probe-interactive.sh) (a terminal session) each spawn
  an Explore and a general-purpose subagent, and then read one file in a worktree.
  `OTEL_LOG_RAW_API_BODIES=file:<dir>` ([env vars](https://code.claude.com/docs/en/env-vars))
  wrote each request body to disk. The response of each request gives its exact input tokens.
- **The split.** [`split-body.sh`](startup-context/split-body.sh) cuts a body into its parts and
  counts characters. Tokens marked *(estimate)* are characters ÷ 3.1. `/context` counts the skill
  listing at 3.08 characters per token. Two pairs of requests whose exact totals differ by known
  parts give 3.13 and 3.19. The estimates add up to 10% less than the measured total. One
  cause is `MEMORY.md`, at 2.1 characters per token.
- **Hooks.** [`hook-context.sh`](startup-context/hook-context.sh) runs each `SessionStart` and
  `SubagentStart` hook with `{}` on stdin and counts what it injects.
- **Isolation.** The scratch `HOME` held copies of `settings.json`, `CLAUDE.md`, the plugins, the
  skills, the `MEMORY.md` index and the credentials. The plugin manifests pointed at the copies.
  The credentials were deleted after the runs. The sessions started in
  `/home/snregales/Projects/kalonji-tools`, where a main session starts.

| start of | probe, measured | transcripts (issue) |
|---|---:|---:|
| main session, interactive | 52,360 | 57-62K |
| main session, `claude -p` | 41,343 | — |
| general-purpose subagent | 42,320 | 43K |
| Explore subagent | 19,445 | 20K |

The subagents match the transcripts. The interactive main session reads about 5-10K less than
the transcripts. Two parts were not in its first request (a judgement, not measured). The claude.ai
connectors were still connecting, and they arrived in the second request (+4,506 tokens,
together with two tool results). The real first prompt was also absent. A `-p` session differs:
it has no `Artifact`, `AskUserQuestion` or `SendFeedback` tool, and it has a shorter system
prompt.

## The parts, and the setting that shrinks each

Main = an interactive main session. GP = a general-purpose subagent. Ex = an Explore subagent.

| part | tokens | where | setting that shrinks it (documented) | what the session loses |
|---|---:|---|---|---|
| Skill listing: 96 skills | 9.9K *(/context)*: 33 user skills 4.3K, 35 plugin skills 2.9K, 15 bundled 2.2K, 13 claude.ai 0.7K | main, GP, Ex (Ex: half of its start) | `skillOverrides` per skill: `"off"` or `"name-only"`, for user and bundled skills, not plugin skills ([skills][sk-ovr]). `enabledPlugins: false` for plugin skills ([measure][pl-meas]). `skillListingBudgetFraction` (default `0.01`) or `SLASH_COMMAND_TOOL_CHAR_BUDGET`, and `skillListingMaxDescChars` (default 1536) ([skills][sk-cut]). `disableBundledSkills` ([settings][set-ref]) | With `"off"`, the skill cannot run. `"name-only"` lists the name without its description. A smaller budget drops the descriptions of the least-used skills, so Claude is "less likely to choose one on its own" ([settings][set-ref]). Most of the 33 user skills (art, slides, copywriting, spreadsheets) are outside purba work: a judgement |
| `Artifact` tool | main 25,198 chars ≈ 8.1K *(estimate)*, plus 2,075 chars of instructions ≈ 0.7K; GP 36,897 chars ≈ 11.9K *(estimate)* | main, GP | `"enableArtifact": false`, `CLAUDE_CODE_DISABLE_ARTIFACT=1`, or `Artifact` in `permissions.deny` ([artifacts][art-off]) | Publishing a page to claude.ai |
| Auto-memory index `MEMORY.md`: 133 lines, 17,503 chars | 8.2K *(/context)* | main, GP | `autoMemoryEnabled: false` or `CLAUDE_CODE_DISABLE_AUTO_MEMORY=1` ([memory][mem-auto]). Or a shorter file: Claude Code loads "the first 200 lines or 25KB" ([memory][mem-limit]) | All of the index: the person's standing rules and the triggers to the topic files. A shorter index keeps them, but fewer |
| Other built-in tools in full | main ≈ 13.1K *(estimate)*: `Workflow` 1.8K, `SendFeedback` 1.8K, `AskUserQuestion` 1.7K, `Agent` 1.5K, `ScheduleWakeup` 1.5K, `Bash` 1.1K, `ReportFindings` 0.8K, `ListAgents` 0.6K, `Read` `Skill` `ToolSearch` `Edit` `Write` 2.2K; GP ≈ 5.1K; Ex ≈ 3.1K | main, GP, Ex | A bare tool name in `permissions.deny` "removes the tool from Claude's context entirely" ([permissions][perm]). `disableWorkflows` / `CLAUDE_CODE_DISABLE_WORKFLOWS`, `CLAUDE_CODE_SEND_FEEDBACK=0` ([env vars][env]) | That tool. Whether `CLAUDE_CODE_DISABLE_CRON` also removes `ScheduleWakeup` is unmeasured |
| System prompt | main 9,768 chars ≈ 3.2K *(estimate)*; `-p`: 2.6K *(/context)*; GP ≈ 1.0K, Ex ≈ 1.2K | main, GP, Ex | `--system-prompt` "Replace[s] the entire system prompt" ([CLI][cli]) | Claude Code's own instructions for how to work. No lever worth pulling: a judgement |
| `ponytail` hooks | `SessionStart` 4,967 chars ≈ 1.6K *(estimate)*, of which a 2.1K-char "Codebase map" of the launch directory; `SubagentStart` 2,858 chars ≈ 0.9K *(estimate)* | main; GP and Ex (`SubagentStart`) | `enabledPlugins` `"ponytail@ponytail": false` ([settings][set-ref]); `disableAllHooks` turns off every hook ([hooks][hooks]). The map's size is the plugin's `PONYTAIL_MAP_CHARS`, default 2000 (`hooks/ponytail-map.js` of ponytail 5.3.3, not a Claude Code setting) | The ponytail ruleset, and its 6 skills (0.6K of the listing). The map lists every folder under `kalonji-tools`, which includes other worktrees and archived repos |
| `superpowers` hook | `SessionStart` 3,405 chars ≈ 1.1K *(estimate)* | main | `enabledPlugins` `"superpowers@superpowers-marketplace": false`, or `disableAllHooks` | The `using-superpowers` text, and its 15 skills (1.0K of the listing) |
| Agent-type listing: 7 types | 4,776 chars ≈ 1.5K *(estimate)*; `web-fetch` alone is 2,070 chars, `claude-code-guide` 1,066 | main | `CLAUDE_CODE_DISABLE_EXPLORE_PLAN_AGENTS=1` removes Explore and Plan ([env vars][env]). `Agent(<name>)` in `permissions.deny` will "disable specific agents" ([permissions][perm-agent]). Whether a denied type leaves the listing is unmeasured | That subagent type |
| claude.ai connectors: Gmail, Drive, Calendar, Claude Docs | 1.1K instructions + 0.7K for 3 loaded tools *(/context)*, plus the names of about 60 deferred tools. They arrive when the connectors connect | main, GP, Ex | `"disableClaudeAiConnectors": true` or `ENABLE_CLAUDEAI_MCP_SERVERS=false` ([MCP][mcp-off]). `disabledMcpServers` turns off one connector | Mail, Drive, calendar and Docs access from the session |
| Deferred tool names | main 514 chars ≈ 0.2K; GP, Ex ≈ 0.9K *(estimate)* | main, GP, Ex | None: this is already the small form. `ENABLE_TOOL_SEARCH=false` "loads all tools upfront" ([env vars][env]), which would add the 15.4K + 52.4K deferred tokens that `/context` lists | — |
| `~/.claude/CLAUDE.md`: 17 lines | 434 *(/context)* | main, GP | Edit the file, or `claudeMdExcludes` ([memory][mem-excl]) | The person's global rules |
| Environment, date, commit attribution, task text | ≈ 1.1K *(estimate)* | main, GP, Ex | — | — |
| **Later:** purba's `CLAUDE.md` → `@AGENTS.md` | 143 + 12,489 chars ≈ 4.1K *(estimate)*, once for each checkout the session touches | main, after the first read or write in a checkout; seen in the probe after one `Read`, and in this research's own context after one `Write` | `claudeMdExcludes` skips it ([memory][mem-excl]) | Every agent rule of purba. Not a lever: a judgement |

Notes on the table:

- **A general-purpose subagent loads `MEMORY.md`.** The block that holds `~/.claude/CLAUDE.md` and
  `MEMORY.md` is 19,462 characters, and it is the same in the main session and in the
  general-purpose subagent, in both probes. The documentation says otherwise: "Auto memory: the
  main conversation's auto memory isn't loaded" ([subagents][sub-start]). Explore loads neither
  file, as documented. `omitClaudeMd` applies only to custom subagents ([subagents][sub-start]).
- **Why `AGENTS.md` loads again.** A main session starts in `kalonji-tools`, which has no
  `CLAUDE.md`. Each purba checkout (`purba`, `purba.<branch>`) is a subdirectory of the launch
  directory, so each one is a separate on-demand load: "Claude Code loads each one once Claude
  reads, writes, or edits another file in that subdirectory" ([memory][mem-sub]). Whether a session
  that starts inside one checkout also loads the sibling worktrees' copies is unmeasured.
- **`claude plugin details` misses the hooks.** It labels the hooks "harness-only — no model
  context cost". But `SessionStart` and `SubagentStart` stdout is added as context
  ([hooks][hooks-ctx]), 2-5K characters each here. Its always-on figures for the skills
  (superpowers ~706, ponytail ~430, worktrunk ~184, mattpocock-skills ~1,169,
  property-based-testing ~223 tokens) differ from the `/context` rows by 29-36%.
- `rust-analyzer-lsp` adds nothing at the start. Its `LSP` tool is deferred. `worktrunk` hooks
  inject no text.

## Appendix: `/context` of a headless main session

`claude -p "/context all"`, scratch `HOME`, launch directory `kalonji-tools`. The two deferred
rows are not sent to the model. The total, 27.1K, leaves them out.

| category | tokens |
|---|---:|
| System prompt | 2.6K |
| System tools | 929 |
| MCP tools | 675 |
| MCP server instructions | 1.1K |
| MCP tools (deferred) | 52.4K |
| System tools (deferred) | 15.4K |
| Memory files | 8.6K (`~/.claude/CLAUDE.md` 434, `MEMORY.md` 8.2K) |
| Skills | 9.9K |
| Messages | 3.3K |

"System tools 929" does not match the 11 tools in full in the `-p` request body (about 25K
characters). This research does not explain the gap. Hooks are counted under "Messages".

[sk-ovr]: https://code.claude.com/docs/en/skills#override-skill-visibility-from-settings
[sk-cut]: https://code.claude.com/docs/en/skills#skill-descriptions-are-cut-short
[pl-meas]: https://code.claude.com/docs/en/plugins/measure#lower-the-always-on-figure
[set-ref]: https://code.claude.com/docs/en/settings-reference
[art-off]: https://code.claude.com/docs/en/artifacts#disable-artifacts
[mem-auto]: https://code.claude.com/docs/en/memory#enable-or-disable-auto-memory
[mem-limit]: https://code.claude.com/docs/en/memory#how-it-works
[mem-excl]: https://code.claude.com/docs/en/memory#exclude-specific-claude-md-files
[mem-sub]: https://code.claude.com/docs/en/memory#how-claude-md-files-load
[perm]: https://code.claude.com/docs/en/permissions
[perm-agent]: https://code.claude.com/docs/en/permissions#agent-subagents
[env]: https://code.claude.com/docs/en/env-vars
[cli]: https://code.claude.com/docs/en/cli-reference
[hooks]: https://code.claude.com/docs/en/hooks#disable-or-remove-hooks
[hooks-ctx]: https://code.claude.com/docs/en/hooks#exit-code-0
[mcp-off]: https://code.claude.com/docs/en/mcp#disable-claude-ai-connectors
[sub-start]: https://code.claude.com/docs/en/sub-agents#what-loads-at-startup
