#!/usr/bin/env bash
# Price of a trial in M: main, subagents, and the first response re-priced (its 1h write at the cache-read rate).
T=$1
a=$(cat "$T/start")
p() { cat "$@" 2>/dev/null | jq -nc --arg a "$a" '
 [inputs|select(.type=="assistant" and .message.usage and .message.model!="<synthetic>" and .timestamp>=$a)|.timestamp as $t|.message|{id,t:$t,u:.usage,m:.model}]
 | group_by(.id)|map({t:.[0].t,m:.[0].m,i:(map(.u.input_tokens//0)|max),cc:(map(.u.cache_creation_input_tokens//0)|max),cr:(map(.u.cache_read_input_tokens//0)|max),o:(map(.u.output_tokens//0)|max),
   h:(map(.u.cache_creation.ephemeral_1h_input_tokens//0)|max),f:(map(.u.cache_creation.ephemeral_5m_input_tokens//0)|max)})
 | map(. + {w:((.i+(if .h+.f==0 then 1.25*.cc else 1.25*.f+2*.h end)+0.05*.cr+5*.o)
   # API price of the model over Opus 5.5 (#1399); Haiku 5.5 is dearer when its prompt is over 100K
   *(if (.m|test("sonnet")) then 0.5 elif (.m|test("haiku")) then (if .i+.cc+.cr>100000 then 0.125 else 0.025 end) else 1 end))}) | sort_by(.t)
 | {n:length,w:((map(.w)|add//0)/1e4|round/100),cr:(map(.cr)|add//0),o:(map(.o)|add//0),
    first:(if length>0 then .[0]|{cc,cr,h} else null end),
    adj:((if length>0 then (.[0].h*1.95+.[0].f*1.2) else 0 end)/1e4|round/100),models:(map(.m)|unique)}'; }
M=$(find "$T/claude/projects" -maxdepth 2 -name '*.jsonl' -newer "$T/start" | tr '\n' ' ')
S=$(find "$T/claude/projects" -path '*/subagents/*.jsonl' -newer "$T/start" | tr '\n' ' ')
# shellcheck disable=SC2086
jq -nc --arg t "${T##*/trials/}" --arg a "$a" --arg b "$(cat "$T/end" 2>/dev/null)" --argjson m "$(p $M)" --argjson s "$([[ -n $S ]] && p $S || echo null)" \
	'{trial:$t,start:$a,end:$b,main:$m,sub:$s}' | tee "$T/score.json"
grep -hoE 'api\.github\.com|curl [^"]{0,60}github|WebFetch' "$T"/out.jsonl 2>/dev/null | sort | uniq -c | head -3
