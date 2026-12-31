#!/usr/bin/env bash
# Reads the two tables of each ratings/rater<n>.md, turns each letter into its form with KEY.txt, and prints the means.
set -euo pipefail
cd "$(dirname "$0")/ratings"
for n in 1 2 3; do
    key=$(sed -n "s/^rater$n .* = //p" ../KEY.txt)
    awk -F'|' -v n="$n" -v key="$key" '
        BEGIN { split(key, form, " "); split("U V W X Y", letter, " "); for (i in letter) of[letter[i]] = form[i]; many = split("post reader album journal report mine", file, " ") }
        tolower($0) ~ /criterion 9/ && $0 !~ /\|/ { at = 9 }
        tolower($0) ~ /criterion 8/ && $0 !~ /\|/ { at = 8 }
        { for (i = 1; i <= NF; i++) gsub(/^[ *`]+|[ *`]+$/, "", $i) }
        $2 ~ /^[U-Y]$/ && $3 ~ /^[1-5]$/ { for (i = 1; i <= many; i++) print at, of[$2], file[i], n, $(i + 2) }
    ' "rater$n.md"
done | sort -k1,1nr -k3,3 -k2,2 -k4,4n | awk '
    { at = $1 " " $3 " " $2; if (!(at in sum)) order[++count] = at; sum[at] += $5; each[at] = each[at] " " $5; many[at]++; whole = $1 " all " $2; if (!(whole in total)) wholes[++kinds] = whole; total[whole] += $5; of_all[whole]++ }
    END {
        print "criterion file form mean (rater 1, 2, 3)"
        for (i = 1; i <= count; i++) printf "%s %.2f (%s)%s\n", order[i], sum[order[i]] / many[order[i]], substr(each[order[i]], 2), many[order[i]] == 3 ? "" : " INCOMPLETE"
        for (i = 1; i <= kinds; i++) printf "%s %.2f (%d scores)\n", wholes[i], total[wholes[i]] / of_all[wholes[i]], of_all[wholes[i]]
    }'
