#!/usr/bin/env bash
# overlap.sh <log>: for each case, which others ran during it
awk '{s=substr($0,1,1); n=substr($0,2)} s=="+"{for (o in on) {with[n]=with[n]" "o; with[o]=with[o]" "n} on[n]=1; order[++k]=n} s=="-"{delete on[n]} END{for(i=1;i<=k;i++) print "  " order[i] ": " (with[order[i]] ? "beside" with[order[i]] : "alone")}' "$1"
