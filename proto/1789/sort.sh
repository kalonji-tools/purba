#!/usr/bin/env bash
# sort.sh <out>: of the failed tests, how many show a line of the walk, by file
cat "$1"/*.tap | awk '/^(not )?ok /{ if (bad) print (hit ? "walk" : "other") "\t" name; bad = /^not ok/; name = $0; hit = 0; next } /file-changed-in-tree/{hit = 1} END { if (bad) print (hit ? "walk" : "other") "\t" name }' > "$1/sorted"
cut -f1 "$1/sorted" | sort | uniq -c
grep '^other' "$1/sorted" | cut -c1-170
