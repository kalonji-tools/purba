#!/usr/bin/env bash
# Reads the tables of ratings/rater<n>.md, turns each letter into its two forms with KEY.txt, and prints the means.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd); cd "$here/ratings"
for n in 1 2 3; do
    key=$(sed -n "s/^rater$n .* = //p" "$here/KEY.txt")
    awk -F'|' -v n="$n" -v key="$key" '
        BEGIN { split(key, form, " "); split("U V W X Y", letter, " "); for (i in letter) of[letter[i]] = form[i]; split("orders site feed ledger till mine mine", seed, " "); split("1 1 1 2 2 1 2", kind, " ") }
        { for (i = 1; i <= NF; i++) gsub(/^[ *`]+|[ *`]+$/, "", $i) }
        $2 ~ /^[U-Y]$/ && $3 ~ /^[1-5]$/ { for (i = 1; i <= 7; i++) { two = split(of[$2], half, "+"); print (kind[i] == 1 ? "changed" : "raised"), (two == 2 ? half[kind[i]] : of[$2]), seed[i], n, $(i + 2) } }
    ' "rater$n.md"
done | sort -k1,1 -k3,3 -k2,2 -k4,4n | awk '
    { at = $1 " " $3 " " $2; if (!(at in sum)) order[++count] = at; sum[at] += $5; each[at] = each[at] " " $5; many[at]++; whole = $1 " all " $2; if (!(whole in total)) wholes[++kinds] = whole; total[whole] += $5; of_all[whole]++ }
    END {
        print "line file form mean (rater 1, 2, 3)"
        for (i = 1; i <= count; i++) printf "%s %.2f (%s)%s\n", order[i], sum[order[i]] / many[order[i]], substr(each[order[i]], 2), many[order[i]] == 3 ? "" : " INCOMPLETE"
        for (i = 1; i <= kinds; i++) printf "%s %.2f (%d scores)\n", wholes[i], total[wholes[i]] / of_all[wholes[i]], of_all[wholes[i]]
    }'
