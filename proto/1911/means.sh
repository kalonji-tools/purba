#!/usr/bin/env bash
# Reads the tables of a folder of rater<n>.md, turns each letter into its form with KEY.txt, and prints the means.
# Usage: means.sh [folder]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); cd "${1:-$here/ratings}"
for n in 1 2 3; do
    key=$(sed -n "s/^rater$n .* = //p" "$here/KEY.txt")
    awk -F'|' -v n="$n" -v key="$key" '
        BEGIN { split(key, form, " "); split("W X Y Z N1 N2 N3 N4 L1 L2 L3", letter, " "); for (i in letter) of[letter[i]] = form[i]; split("till basket label queue mine", seed, " ") }
        { for (i = 1; i <= NF; i++) gsub(/^[ *`]+|[ *`]+$/, "", $i) }
        $2 ~ /^[W-Z]$/ && $3 ~ /^[1-5]$/ { for (i = 1; i <= 5; i++) print of[$2], seed[i], n, $(i + 2) }
        $2 ~ /^N[1-4]$/ && $3 ~ /^[1-5]$/ { print of[$2], "name", n, $3 }
        $2 ~ /^L[1-3]$/ && $3 ~ /^[1-5]$/ { print of[$2], "refusal", n, $3 }
    ' "rater$n.md"
done | sort -k2,2 -k1,1 -k3,3n | awk '
    { at = $2 " " $1; if (!(at in sum)) order[++count] = at; sum[at] += $4; each[at] = each[at] " " $4; many[at]++ }
    END { print "file form mean (rater 1, 2, 3)"; for (i = 1; i <= count; i++) printf "%s %.2f (%s)%s\n", order[i], sum[order[i]] / many[order[i]], substr(each[order[i]], 2), many[order[i]] == 3 ? "" : " INCOMPLETE" }'
