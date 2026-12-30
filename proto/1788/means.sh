#!/usr/bin/env bash
# Reads the tables of ratings/rater<n>.md, turns each letter into its two forms with KEY.txt, and prints the means.
# Usage: means.sh [round-2]
set -euo pipefail
here=$(cd "$(dirname "$0")/${1:-.}" && pwd); cd "$here/ratings"
for n in 1 2 3; do
    key=$(sed -n "s/^rater$n .* = //p" "$here/KEY.txt")
    awk -F'|' -v n="$n" -v key="$key" '
        BEGIN { split(key, form, " "); split("U V W X Y", letter, " "); for (i in letter) of[letter[i]] = form[i]; split("vault export report report ledger mine mine", seed, " "); split("1 1 1 2 2 1 2", kind, " ") }
        { for (i = 1; i <= NF; i++) gsub(/^[ *`]+|[ *`]+$/, "", $i) }
        $2 ~ /^[U-Y]$/ && $3 ~ /^[1-5]$/ { for (i = 1; i <= 7; i++) { two = split(of[$2], half, "+"); print (kind[i] == 1 ? "stays" : "assert"), (two == 2 ? half[kind[i]] : of[$2]), seed[i], n, $(i + 2) } }
    ' "rater$n.md"
done | sort -k1,1r -k3,3 -k2,2 -k4,4n | awk '
    { at = $1 " " $3 " " $2; if (!(at in sum)) order[++count] = at; sum[at] += $5; each[at] = each[at] " " $5; many[at]++ }
    END { print "line file form mean (rater 1, 2, 3)"; for (i = 1; i <= count; i++) printf "%s %.2f (%s)%s\n", order[i], sum[order[i]] / many[order[i]], substr(each[order[i]], 2), many[order[i]] == 3 ? "" : " INCOMPLETE" }'
