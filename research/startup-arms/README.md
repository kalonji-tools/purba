# What each part of the startup context saves when it goes

The evidence behind [Which parts of the startup context can a session go without, and how many tokens does dropping them save?](https://github.com/kalonji-tools/purba/issues/1372).

- `cap.sh <arm>` starts an interactive `claude` (2.1.330) in a `bwrap` sandbox with no network and a made-up login. `server.mjs` plays the API: it saves each request body, and answers the first with one call of a general-purpose agent. No token is spent. `cap-purba.sh` launches in `purba/` instead.
- `arms/` holds one edit of the settings for each arm. Run them with `skills-off.json` beside the working directory.
- `sizes.jsonl` is each arm's first request, in characters: tools, system, messages. Characters ÷ 3.1 is tokens; `/context` gives 3.0K for the 47 skills, where that rule gives 2.9K.
- `calls.txt` counts the tool calls of the recorded sessions.
- `price-per-1k.jsonl` prices 1K tokens of startup over the recorded responses: a read at ×0.05 where the response read its whole startup from the cache, and a write at its own rate on the rest. It reads the data of `research/step-kinds`.
- `agreed-settings.json` is the agreed bundle.

## Known gaps

- The made-up login gets the long definition of the Artifact tool (36.9K characters) in the main session. A real login gets 25.2K there, as `research/startup-context` measured. The answer uses 25.2K for the main session, and 36.9K for a general-purpose subagent.
- The offline sandbox has no connectors. `claude -p "/context all"` with the real login shows that `disableClaudeAiConnectors` in a project file drops 1.8K. Their size in a subagent is taken from `research/startup-context`.
- Sizes are today's, over responses of five weeks.
