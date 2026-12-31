#!/usr/bin/env bash
# show.sh <out>: prints each file of <out> under its name, as one text with no home folder and no
# temporary one
for file in "$1"/*.txt; do
  printf '######## %s\n' "$(basename "$file" .txt)"
  sed -E "s,${HOME},~,g; s,[^ ]*/tmp\.[A-Za-z0-9]+/,,g" "$file"
done
