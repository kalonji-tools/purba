#!/usr/bin/env bash
# Reads the tables of ratings/rater<n>.md, turns each letter into its form with KEY.txt, and prints the means.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); cd "${1:-$here/ratings}"
for n in 1 2 3; do
    key=$(sed -n "s/^rater$n .* = //p" "$here/KEY.txt")
    awk -F'|' -v n="$n" -v key="$key" '
        BEGIN { split(key, form, " "); split("V W X Y Z L1 L2 L3 L4 L5 L6", letter, " "); for (i in letter) of[letter[i]] = form[i]; split("1-both 2-one-left 3-broken-file", screen, " ") }
        { for (i = 1; i <= NF; i++) gsub(/^[ *`]+|[ *`]+$/, "", $i) }
        $2 ~ /^[V-Z]$/ && $3 ~ /^[1-5]$/ { for (i = 1; i <= 3; i++) print of[$2], screen[i], n, $(i + 2) }
        $2 ~ /^L[1-6]$/ && $3 ~ /^[1-5]$/ { print of[$2], "4-older-command", n, $3 }
    ' "rater$n.md"
done | sort -k2,2 -k1,1 -k3,3n | awk '
    { at = $2 " " $1; if (!(at in sum)) order[++count] = at; sum[at] += $4; each[at] = each[at] " " $4; many[at]++ }
    END { print "screen form mean (rater 1, 2, 3)"; for (i = 1; i <= count; i++) printf "%s %.2f (%s)%s\n", order[i], sum[order[i]] / many[order[i]], substr(each[order[i]], 2), many[order[i]] == 3 ? "" : " INCOMPLETE" }'
