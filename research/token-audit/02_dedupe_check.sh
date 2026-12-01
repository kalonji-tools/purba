#!/usr/bin/env bash
# Check how message.id repeats: within a file, across files, and whether repeated usages agree.
set -euo pipefail
D=/tmp/claude-1000/-home-snregales-Projects-kalonji-tools/3661cb7d-c3aa-4034-80f1-4925248f8051/scratchpad/token-audit/data
U="$D/usage.jsonl"
echo "lines: $(wc -l <"$U")"
echo "null ids: $(jq -c 'select(.id==null)' "$U" | wc -l)"
echo "distinct ids: $(jq -r '.id' "$U" | sort -u | wc -l)"
echo "distinct (id,file): $(jq -r '[.id,.f]|@tsv' "$U" | sort -u | wc -l)"
echo "ids in >1 file: $(jq -r '[.id,.f]|@tsv' "$U" | sort -u | cut -f1 | sort | uniq -d | wc -l)"
echo "--- ids whose repeated lines carry DIFFERENT usage tuples (i,cc,cr,o):"
jq -r '[.id, .i, .cc, .cr, .o] | @tsv' "$U" | sort -u | cut -f1 | uniq -d | wc -l
echo "--- of those, sample of how they differ (field deltas only, first 5 ids):"
jq -r '[.id, .i, .cc, .cr, .o] | @tsv' "$U" | sort -u | awk -F'\t' '{c[$1]++; r[$1]=r[$1] " | " $2","$3","$4","$5} END{n=0; for(k in c) if(c[k]>1 && n<5){print substr(k,1,12) r[k]; n++}}'
echo "--- iterations: lines with nit>1, and lines where top-level != sum(iterations)"
jq -c 'select(.nit>1)' "$U" | wc -l
jq -c 'select(.nit>=1 and (.i!=.iti or .cc!=.itcc or .cr!=.itcr or .o!=.ito))' "$U" | wc -l
echo "--- sidechain lines in MAIN files (not /subagents/):"
jq -c 'select(.sc==true and (.f|test("/subagents/")|not))' "$U" | wc -l
echo "--- models:"
jq -r '.model' "$U" | sort | uniq -c | sort -rn
echo "--- timestamp range:"
jq -r '.ts' "$U" | sort | sed -n '1p;$p'
