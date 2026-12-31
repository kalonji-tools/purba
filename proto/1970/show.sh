#!/usr/bin/env bash
# show.sh <out>: prints each file of <out> under its name, as one text
for file in "$1"/*.txt; do printf '######## %s\n' "$(basename "$file" .txt)" && cat "$file"; done
