#!/usr/bin/env bash
# Read the score table of each rater's report, name each letter by KEY.txt,
# and print, for each version and seed, the mean of the three raters and each
# rater's score in the order rater 1 · rater 2 · rater 3.
set -euo pipefail
cd "$(dirname "$0")"
for r in 1 2 3; do
  key=$(grep "^rater${r} " KEY.txt)
  grep -E '^\| *(ORIGINAL|PORT_)' "rater${r}_scores.md" | head -4 |
    awk -F'|' -v r="${r}" -v key="${key}" '
      BEGIN { n = split(key, kv, " "); for (i = 2; i <= n; i++) { split(kv[i], p, "="); name[p[2]] = p[1] } }
      { v = $2; gsub(/ /, "", v); if (v ~ /^ORIGINAL/) v = "pytest"; else { sub(/^PORT_/, "", v); v = name[substr(v, 1, 1)] }
        for (i = 1; i <= 3; i++) { s = $(i + 2); gsub(/^ +| +$/, "", s); gsub(/ /, "_", s); print v, "s" i, r, s } }'
done | sort -k1,1 -k2,2 -k3,3n |
  awk '{ k = $1 " " $2; s[k] = s[k] (s[k] == "" ? "" : " · ") $4; if ($4 ~ /^[0-9]+$/) { t[k] += $4; n[k]++ } }
       END { for (k in s) printf "%s\t%s\t%s\n", k, (n[k] ? sprintf("%.2f", t[k] / n[k]) : "-"), s[k] }' |
  sort -k2,2 -k1,1
