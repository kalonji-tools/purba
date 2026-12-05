#!/usr/bin/env bash
# Today's pass trials repriced as if each subagent response ran on sonnet or haiku with the same tokens (M, Opus units).
F=~/.local/share/purba-1378-fixture/trials/today
for t in p1371-1 p1371-2 p1371-3 p1376-1 p1376-2 p1376-3; do
	a=$(cat $F/$t/start)
	find $F/$t/claude/projects -path '*/subagents/*.jsonl' -newer $F/$t/start -exec cat {} + |
		jq -nc --arg t $t --arg a "$a" --argjson m 0 '[inputs|select(.type=="assistant" and .message.usage and .timestamp>=$a)|.message|{id,u:.usage}]|group_by(.id)|map(.[0].u)|
   map({p:(.input_tokens+.cache_creation_input_tokens+.cache_read_input_tokens),
        w:(.input_tokens+1.25*(.cache_creation.ephemeral_5m_input_tokens//0)+2*(.cache_creation.ephemeral_1h_input_tokens//0)+0.05*.cache_read_input_tokens+5*.output_tokens)/1e6})|
   {t:$t,opus:((map(.w)|add)+$m),sonnet:((map(.w)|add)*0.5+$m),haiku:((map(.w*(if .p>100000 then 0.125 else 0.025 end))|add)+$m)}|
   .+{s_save:(1-.sonnet/.opus),h_save:(1-.haiku/.opus)}|map_values(if type=="number" then (.*1000|round/1000) else . end)'
done
