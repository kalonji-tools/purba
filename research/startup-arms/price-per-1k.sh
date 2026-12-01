#!/usr/bin/env bash
jq -nc --slurpfile A $D/agent_meta.jsonl '
($A|map({key:.f,value:.type})|from_entries) as $am
| [inputs|select(.f|test("kalonji-tools"))|select(.model!="<synthetic>" and .ts>="2026-10-25" and .ts<"2026-12-02")]
| group_by(.id)|map(sort_by(.ts)|{f:.[0].f,ts:.[0].ts,cc:(map(.cc)|max),cr:(map(.cr)|max),h:(map(.c1h)|max),m:(map(.c5m)|max)})
| map(. + {k:(if (.f|test("/subagents/")|not) then "MAIN" else ($am[.f]//"none") end)})
| map(. + {P:(if .k=="MAIN" then 57000 else 43000 end)})
| map(. + {r:([1,.cr/.P]|min), wr:(if .h>0 then 2 else 1.25 end)})
| group_by(.k)|map({k:.[0].k,n:length,
   M_per_1K_read:((length*0.05*1000)/1e6),
   M_per_1K_asrecorded:((map(.r*0.05+(1-.r)*.wr)|add)*1000/1e6), partial:(map(select(.r<1))|length)})[]' $D/usage.jsonl
