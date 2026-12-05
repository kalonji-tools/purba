#!/usr/bin/env bash
# Agents' price of each pass trial at full precision (M, Opus units, model ratio as in score.sh), and its ratio to today's mean.
F=~/.local/share/purba-1378-fixture/trials
pr() {
	local t=$F/$1 a
	a=$(cat "$t/start")
	find "$t/claude/projects" -path '*/subagents/*.jsonl' -newer "$t/start" -exec cat {} + |
		jq -n --arg a "$a" '[inputs|select(.type=="assistant" and .message.usage and .message.model!="<synthetic>" and .timestamp>=$a)|.message|{id,m:.model,u:.usage}]|group_by(.id)|map({m:.[0].m,i:(map(.u.input_tokens//0)|max),cc:(map(.u.cache_creation_input_tokens//0)|max),cr:(map(.u.cache_read_input_tokens//0)|max),o:(map(.u.output_tokens//0)|max),h:(map(.u.cache_creation.ephemeral_1h_input_tokens//0)|max),f:(map(.u.cache_creation.ephemeral_5m_input_tokens//0)|max)})
 |map((.i+(if .h+.f==0 then 1.25*.cc else 1.25*.f+2*.h end)+0.05*.cr+5*.o)*(if (.m|test("sonnet")) then 0.5 elif (.m|test("haiku")) then (if .i+.cc+.cr>100000 then 0.125 else 0.025 end) else 1 end))|add/1e6'
}
for s in p1371 p1376; do
	m=$(for n in 1 2 3; do pr today/$s-$n; done | jq -s 'add/length')
	echo "$s today mean $m"
	for arm in sonnet haiku; do
		for n in 1 2 3; do pr $arm/$s-$n; done | jq -sc --arg s $s --arg arm $arm --argjson m "$m" '{s:$s,arm:$arm,price:map(.*1000|round/1000),ratio:map(./$m*1000|round/1000)}'
	done
done
