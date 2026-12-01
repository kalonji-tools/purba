#!/usr/bin/env bash
# After the raters: probe each claim of theirs that decided a score of
# criterion 8 or 9, or that names a fault of purba, on a fresh copy of the port.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -uo pipefail
E="$1"
V="$E/.venv/bin"
K="$(cd "$(dirname "$0")/../benchmark" && pwd)"
D="$E/redteam"
rm -rf "$D"

fresh() { # $1 = the probe; prints the copy's folder
  local C="$D/$1"
  mkdir -p "$C"
  (cd "$K/purba" && tar --exclude=CHECKERS.txt.gz -cf - .) | (cd "$C" && tar -xf -)
  echo "$C"
}

run() { # $1 = the folder, then the command
  local C="$1" out code
  shift
  printf '\n$ %s\n' "${*//$E/<eval>}"
  out="$(cd "$C" && env "$@" 2>&1)"
  code=$?
  # Each line but the line of a passed test and its notices.
  printf '%s\n' "$out" | grep -v -E '::[^ ]+ passed$|^    ⚠'
  printf '[exit %s]\n' "$code"
}

echo "== r1. tag(smoke), with smoke registered and on no test (each rater, and the porter: exit 4, where QUERY.md:29 says 3)"
C="$(fresh r1)"
sed -i '/# purba: tag\[smoke\]/d' "$C/tests/test_internals.py"
run "$C" "$V/purba" 'tag(smoke)'
echo "-- the same, with the table judged on no run: a query that reaches one file"
run "$C" "$V/purba" 'tests/test_internals.py & tag(smoke)'

echo
echo "== r2. rater 1's misspelling, # purab:, in each wording"
C="$(fresh r2)"
sed -i '0,/# purba: tag\[smoke\]/s//# purab: tag[smoke]/' "$C/tests/test_internals.py"
for words in 1 2; do
  run "$C" PURBA_WORDS="$words" "$V/purba" tests
done

echo
echo "== r3. tag(smoke) drops the test whose prefix is misspelled, and exits 0 (each rater)"
run "$C" "$V/purba" 'tag(smoke)'
