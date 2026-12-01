#!/usr/bin/env bash
# One row for each trial of an arm, unrounded, with the spread of each step. usage: table.sh ARM
cd "/home/snregales/.local/share/purba-1378-fixture/trials/$1" || exit 1
pr() { cat "$@" 2>/dev/null | jq -nc --arg a "$a" '[inputs|select(.type=="assistant" and .message.usage and .message.model!="<synthetic>" and .timestamp>=$a)|.timestamp as $t|.message|{id,t:$t,u:.usage}]
 | group_by(.id)|map({t:.[0].t,i:(map(.u.input_tokens//0)|max),cc:(map(.u.cache_creation_input_tokens//0)|max),cr:(map(.u.cache_read_input_tokens//0)|max),o:(map(.u.output_tokens//0)|max),h:(map(.u.cache_creation.ephemeral_1h_input_tokens//0)|max),f:(map(.u.cache_creation.ephemeral_5m_input_tokens//0)|max)})
 | map(. + {w:(.i+(if .h+.f==0 then 1.25*.cc else 1.25*.f+2*.h end)+0.05*.cr+5*.o)})|sort_by(.t)
 | {n:length,w:(map(.w)|add//0),adj:(if length>0 then .[0].h*1.95+.[0].f*1.2 else 0 end)}'; }
for d in b1300-? b1346-? p1371-? p1376-?; do
	a=$(cat "$d/start")
	m=$(pr $(find "$d/claude/projects" -maxdepth 2 -name '*.jsonl' -newer "$d/start"))
	s=$(pr $(find "$d/claude/projects" -path '*/subagents/*.jsonl'))
	jq -nr --arg d "$d" --argjson m "$m" --argjson s "$s" '[$d,$m.n,$s.n,(if $d[0:1]=="b" then $m.w-$m.adj+$s.w else $s.w end),($m.w+$s.w)]|@tsv'
done | awk -F'\t' '{split($1,x,"-"); printf "%s\tmain=%d sub=%d\tprice=%.3fM\tspent=%.3fM\n",$1,$2,$3,$4/1e6,$5/1e6; k=x[1]; l=log($4); n[k]++; S[k]+=l; Q[k]+=l*l; P[k]+=$4; T+=$5; A+=$4}
 END{for(k in n){v=(Q[k]-S[k]^2/n[k])/(n[k]-1); printf "%s\tmean=%.2fM\tsd(log)=%.3f\n",k,P[k]/n[k]/1e6,sqrt(v); V+=v; c++; if(k!="b1300"){V3+=v;c3++}}
 sd=sqrt(V/c); th=1.645*sd*sqrt(2/12); sd3=sqrt(V3/c3); printf "pooled sd(log) of 4 steps=%.3f  least saving that passes=%.1f%%  price total=%.2fM spent=%.2fM\nwithout b1300 sd=%.3f (9 per arm) least=%.1f%%\n",sd,100*(1-exp(-th)),A/1e6,T/1e6,sd3,100*(1-exp(-1.645*sd3*sqrt(2/9)))}'
