#!/usr/bin/env bash
# Per item: Y count per arm (of 3) from the one blind judge; guard = items Y in all 3 today trials.
D=$(dirname "$0")
K=$D/judge/key-2.txt
awk 'NR==FNR{split($1,a,"-"); split($2,b,"/"); arm[a[1]" "a[2]]=b[1]; next}
 {s=$1; it=$2; t=0; so=0; h=0
  for(i=1;i<=9;i++){ if($(i+2)=="Y"){ A=arm[s" "i]; if(A=="today")t++; else if(A=="sonnet")so++; else h++ } }
  g=(t==3)?"GUARD":"     "
  printf "%s %2s %s today %d  sonnet %d %s  haiku %d %s\n", s,it,g,t,so,(t==3?(so>=2?"✓":"✗"):" "),h,(t==3?(h>=2?"✓":"✗"):" ")}' "$K" "$D/ticks.txt"
