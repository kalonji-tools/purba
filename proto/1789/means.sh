#!/usr/bin/env bash
# means.sh [round-2]
# Reads the tables of ratings/rater<n>.md, turns each letter into its form with KEY.txt, and prints the means.
set -euo pipefail
files="report settings orders thumbs mine"; [ "${1:-}" = round-2 ] && files="report settings orders thumbs drafts mine"
cd "$(dirname "$0")/${1:-.}/ratings"
for n in 1 2 3; do
    key=$(sed -n "s/^rater$n .* = //p" ../KEY.txt)
    awk -F'|' -v n="$n" -v key="$key" -v files="$files" '
        BEGIN { split(key, form, " "); split("U V W X Y", letter, " "); for (i in letter) of[letter[i]] = form[i]; many = split(files, seed, " ") }
        { for (i = 1; i <= NF; i++) gsub(/^[ *`]+|[ *`]+$/, "", $i) }
        $2 ~ /^[U-Y]$/ && $3 ~ /^[1-5]$/ { for (i = 1; i <= many; i++) print of[$2], seed[i], n, $(i + 2) }
    ' "rater$n.md"
done | sort -k2,2 -k1,1 -k3,3n | awk '
    { at = $2 " " $1; if (!(at in sum)) order[++count] = at; sum[at] += $4; each[at] = each[at] " " $4; many[at]++ }
    END { print "file form mean (rater 1, 2, 3)"; for (i = 1; i <= count; i++) printf "%s %.2f (%s)%s\n", order[i], sum[order[i]] / many[order[i]], substr(each[order[i]], 2), many[order[i]] == 3 ? "" : " INCOMPLETE" }'
