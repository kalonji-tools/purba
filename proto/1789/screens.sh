#!/usr/bin/env bash
# screens.sh <blind folder>: each test file under each letter of rater 1, named by its form, into screens/
set -uo pipefail
cd "$(dirname "$0")" && mkdir -p screens; letters=(U V W X Y)
read -ra form <<<"$(sed -n 's/^rater1 .* = //p' KEY.txt)"
for i in 0 1 2 3 4; do for t in report settings orders thumbs; do
  "$1/runners/1" "${letters[i]}" "test_$t.py" >"screens/$t.${form[i]}.txt" 2>&1 &
done; done
wait
