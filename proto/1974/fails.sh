#!/usr/bin/env bash
# fails.sh <run folder> [lines]: each failed test, with the first lines that it printed
awk -v n="${2:-14}" '/^not ok /{p=n; sub(/^not ok [0-9]+ /,""); print "\n### " $0; next} /^(ok |1\.\.)/{p=0} p>0{print substr($0,1,170); p--}' "$1/all"
