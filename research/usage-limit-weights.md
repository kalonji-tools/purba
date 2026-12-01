# How a subscription's usage limit counts each kind of token

Research for [#1366](https://github.com/kalonji-tools/purba/issues/1366), a child of the map [#1364](https://github.com/kalonji-tools/purba/issues/1364).
Sources were read on 2026-12-01.
Each answer below links the quotes it rests on, under [Sources](#sources).

## Answers

### Does a cache read cost a tenth of an input token, or the full token?

A cache read counts less than a new input token. The help centre says so ([S1](#s1)).
No primary source gives the ratio for the 5-hour limit or the weekly limit. The ratio is unmeasured.
The Claude Code docs explain plan usage in a long session by a re-read "at the cached token rate", and they link the API price page ([S2](#s2)).
That is the closest a primary source comes to a ratio. Reading it as the API ratio is a judgement.

The API ratio itself is not always 0.1 ([S3](#s3)):

| Model | Cache read, times base input |
| :- | :- |
| Opus 5.5, Sonnet 5.5 | 0.05 |
| Fable 5.1, Fable 5.2, Mythos 5.1, Mythos 5.2 | 0.025 |
| Every other model | 0.1 |

The API rate limits do not count a cache read at all ([S4](#s4)).
That rule covers the API's per-minute limits, not a subscription's limits.

Users report that cache reads drain the plan as if at full rate (`secondary`, [S10](#s10)).
These reports are estimates from local transcripts. No maintainer confirmed or denied a ratio there.

### Does a 1-hour cache write cost more of the limit than a 5-minute one?

At API price, yes: a 1-hour write is 2 times base input, and a 5-minute write is 1.25 times ([S5](#s5)).
For the plan limits, no primary source says. The answer is unmeasured.
Claude Code picks the 1-hour lifetime for the main conversation only while a subscription is within its included usage ([S6](#s6)).
It drops to 5 minutes once usage credits are billed, "which charges a lower rate for cache writes" ([S6](#s6)).
Requests outside the main conversation, such as subagents, get 5 minutes by default, even on a subscription ([S6](#s6), [S7](#s7)).
Only some server-controlled helper requests among them get 1 hour ([S6](#s6)).

### Does a subagent count against the limit as the main session does?

Yes. A subagent's requests count toward the same usage limits as the main conversation ([S7](#s7)).
Its cache is its own: its first request does not read the parent's cache ([S7](#s7)).
Its cache writes default to the 5-minute lifetime, not the main conversation's 1 hour ([S6](#s6)).

### Does the model change the count?

Yes. The help centre names the model as a factor ([S8](#s8)), and says Opus costs "several times more per turn than Sonnet, and Sonnet more than Haiku" ([S8](#s8)).
The per-model ratio for the plan limits is not published. It is unmeasured.
The model also decides which limit a request draws on.
The session limit and the weekly limit cover all models.
A separate Opus limit, Sonnet limit, or Fable weekly limit applies only to that family ([S9](#s9)).
Each model has its own prompt cache, so a switch re-reads the whole conversation uncached ([S9](#s9)).

## What this means for the map's weights

Judgement: the map's API weights are the best weights a primary source supports.
One weight is wrong for the newest models: a cache read on Opus 5.5 or Sonnet 5.5 is 0.05, not 0.1 ([S3](#s3)).
Output at 5 times, a 5-minute write at 1.25 times, and a 1-hour write at 2 times hold for every model in the price table ([S3](#s3)).

The cache-read weight decides the ranking, and it is unmeasured for the plan.
This is arithmetic on the map's two figures only: cache reads are 98% of raw tokens and about 70% of the cost at 0.1.

| Cache-read weight | Cache reads' share of the weighted count |
| :- | :- |
| 0.05 (Opus 5.5 at API price) | about 54% |
| 0.1 (the map today) | about 70% |
| 1 (the full token, as users suspect) | about 96% |

Cache reads stay the largest single share under every row.
Input, cache writes and output together hold about 46% at 0.05, and about 4% at 1.

The ratio can be measured, but no probe has run.
The status line gets `rate_limits.five_hour.used_percentage` on Pro, Max and Ultra ([S11](#s11)).
`claude -p --output-format json` reports a run's token counts under `usage` ([S6](#s6)).
Runs that change one kind of token at a time, read against the percentage, would give the plan's weights.

## Sources

### S1

Help centre, "Usage limit best practices", dated October 30, 2026.
<https://support.claude.com/en/articles/9797557-usage-limit-best-practices>

> Our system also includes caching that helps you optimize your limits:
> Content in projects is cached and counts less against your limits when reused.

> When you reference that content again while it's still cached, cached portions count less against your limits than new content.

> Caches expire after a period of inactivity. If you come back to a project after a long break, your first message counts that content in full again.

The same limits cover Claude and Claude Code, from "Use Claude Code with your Pro, Max, or Ultra plan".
<https://support.claude.com/en/articles/11145838-use-claude-code-with-your-pro-max-or-ultra-plan>

> These limits are shared across Claude and Claude Code, meaning all activity in both tools counts against the same limits.

### S2

Claude Code docs, "Manage costs effectively", section "Why usage climbs in a long session".
<https://code.claude.com/docs/en/costs#why-usage-climbs-in-a-long-session>

> A session that has been open for hours can use far more of your plan limits than your activity suggests, usually for one of these reasons:

> **Long context**: Claude Code sends your full conversation with every request, and each time Claude uses tools it sends another request carrying that batch of tool results. With [prompt caching](https://code.claude.com/docs/en/prompt-caching.md), Claude Code re-reads that history at the [cached token rate](https://platform.claude.com/docs/en/about-claude/pricing), so a one-line question in a session that has been open all day still draws usage for the whole conversation.

> **Cache misses**: your first message after a break longer than the [cache lifetime](https://code.claude.com/docs/en/prompt-caching.md#cache-lifetime) misses the cache and reprocesses your full context.

Help centre, "Models, usage, and limits in Claude Code", dated October 27, 2026. It speaks of the dollar cost, not the plan limit.
<https://support.claude.com/en/articles/14552983-models-usage-and-limits-in-claude-code>

> Prompt caching means turns after the first are billed at the much cheaper cache-read rate, so the dollar cost is lower than the raw line count suggests, but it still occupies context-window space on every message.

### S3

API docs, "Pricing", section "Model pricing".
<https://platform.claude.com/docs/en/about-claude/pricing#model-pricing>

> | Claude Opus 5.5 | $4 / MTok | $5 / MTok | $8 / MTok | $0.20 / MTok<sup>2</sup> | $20 / MTok |

> | Claude Sonnet 5.5 | $2 / MTok | $2.50 / MTok | $4 / MTok | $0.10 / MTok<sup>2</sup> | $10 / MTok |

> 1 Cache hits and refreshes on Claude Fable 5.2, Claude Mythos 5.2, Claude Fable 5.1, and Claude Mythos 5.1 are priced at 0.025x the base input price.

> 2 Cache hits and refreshes on Claude Opus 5.5 and Claude Sonnet 5.5 are priced at 0.05x the base input price.

> All other models use the standard 0.1x multiplier.

The table's columns are base input, 5-minute write, 1-hour write, cache hit, and output.

### S4

API docs, "Rate limits", section "Cache-aware ITPM".
<https://platform.claude.com/docs/en/api/rate-limits#cache-aware-itpm>

> **The API's default ITPM rate limits count only uncached input tokens.**

> `cache_read_input_tokens` (tokens read from cache) ✗ **Do NOT count toward ITPM**

### S5

API docs, "Pricing", section "Prompt caching".
<https://platform.claude.com/docs/en/about-claude/pricing#prompt-caching>

> | 5-minute cache write | 1.25x base input price | Cache valid for 5 minutes |
> | 1-hour cache write | 2x base input price | Cache valid for 1 hour |
> | Cache read (hit) | 0.1x base input price on most models | Same duration as the preceding write |

### S6

Claude Code docs, "How Claude Code uses prompt caching", section "Cache lifetime".
<https://code.claude.com/docs/en/prompt-caching#which-ttl-each-request-gets>

> The API offers two: a five-minute TTL, and a [one-hour TTL](https://platform.claude.com/docs/en/build-with-claude/prompt-caching#1-hour-cache-duration) that keeps the cache warm through longer breaks but [charges a higher rate for cache writes](https://platform.claude.com/docs/en/build-with-claude/prompt-caching#pricing).

> **Everything else**: the requests Claude Code makes outside that conversation, such as [subagents](https://code.claude.com/docs/en/sub-agents.md), [workflows](https://code.claude.com/docs/en/workflows.md), in-process [teammates](https://code.claude.com/docs/en/agent-teams.md), forks, compaction, and session titles

> Unless you choose a TTL yourself, Claude Code requests the one-hour TTL only on a Claude subscription within your plan's included usage.

> | Main conversation | One hour | Five minutes |
> | Everything else | Five minutes, except the server-controlled helper requests, which get one hour | Five minutes |

> Once you go over your plan's usage limit and Claude Code draws on [usage credits](https://support.claude.com/en/articles/12429409-extra-usage-for-paid-claude-plans), you are billed for that usage, so Claude Code drops the main conversation to the five-minute TTL, which charges a lower rate for cache writes.

> To confirm which TTL your main conversation's cache writes used, run `claude -p "hello" --output-format json` and read `usage.cache_creation` in the result.

### S7

Claude Code docs, "Create custom subagents".
<https://code.claude.com/docs/en/sub-agents>

> Each subagent runs in its own context window with a custom system prompt, specific tool access, and independent permissions. It also sends its own requests, which count toward the same [usage limits](https://code.claude.com/docs/en/costs.md#plan-usage-breakdown) as your main conversation.

Claude Code docs, "Manage costs effectively", section "Delegate verbose operations to subagents".
<https://code.claude.com/docs/en/costs#delegate-verbose-operations-to-subagents>

> The subagent's own requests still draw on your usage.

Claude Code docs, "How Claude Code uses prompt caching".
<https://code.claude.com/docs/en/prompt-caching>

> Its first request doesn't read the parent's cache, because the two prefixes differ, and it warms a cache of its own across its turns. Subagents fall outside the main-conversation [TTL bucket](https://code.claude.com/docs/en/prompt-caching#which-ttl-each-request-gets), so they get five minutes even on a subscription until you [choose a longer one](https://code.claude.com/docs/en/prompt-caching#choose-the-ttl-yourself).

### S8

Help centre, "How do usage and length limits work?", modified 2026-11-04.
<https://support.claude.com/en/articles/11647753-how-do-usage-and-length-limits-work>

> Your usage is affected by several factors, including the length and complexity of your conversations, the features you use, which Claude model you're chatting with, and the effort level you've selected.

> Weekly limits apply across all models, and some plans also have a separate weekly limit for Fable.

Help centre, "Models, usage, and limits in Claude Code", dated October 27, 2026.
<https://support.claude.com/en/articles/14552983-models-usage-and-limits-in-claude-code>

> Opus costs several times more per turn than Sonnet, and Sonnet more than Haiku. Spending Opus on routine work is the fastest way to drain a daily limit.

> It uses meaningfully more of your quota, so consider switching to Sonnet for routine work.

### S9

Claude Code docs, "Error reference", section "You've hit your session limit".
<https://code.claude.com/docs/en/errors#youve-hit-your-session-limit>

> The session and weekly limits are shared across all models, so switching models doesn't restore access. The Opus and Sonnet limits each apply only to requests to that model family, so switching to a model outside the family with `/model` keeps you working.

> Each model has its own prompt cache, so the next request re-reads the whole conversation with no cache hits

### S10

`secondary`: user reports on the Claude Code repository, not Anthropic documentation.

- <https://github.com/anthropics/claude-code/issues/45756>, open:

  > Investigation reveals the likely root cause: **cache_read tokens appear to count at full rate against the rate limit**, negating the cost benefit of prompt caching for quota purposes.

- <https://github.com/anthropics/claude-code/issues/24147>, open: "Cache read tokens count against the usage quota."
- <https://github.com/anthropics/claude-code/issues/75290>, closed as not planned.

A Claude Code maintainer replied on #45756 and named cache misses and many agents as causes.
The reply states no cache-read ratio.
<https://github.com/anthropics/claude-code/issues/45756#issuecomment-4231739206>

> Since Claude Code uses a 1 hour prompt cache window for the main agent, if you leave your computer for over an hour then continue a stale session, it's often a full cache miss.

### S11

Claude Code docs, "Customize your status line".
<https://code.claude.com/docs/en/statusline>

> | `rate_limits.five_hour.used_percentage`, `rate_limits.seven_day.used_percentage` | Percentage of the 5-hour or 7-day rate limit consumed, from 0 to 100 |

> `rate_limits`: appears only for claude.ai Pro, Max, and Ultra subscribers, or behind a Claude apps gateway that sets a spend limit for you.
