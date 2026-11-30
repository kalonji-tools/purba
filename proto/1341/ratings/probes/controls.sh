#!/usr/bin/env bash
# Print what pytest and oxitest say for each task of the round, on the
# versions of benchmark/, before the raters ran.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -uo pipefail
E="$1"
K="$(cd "$(dirname "$0")/../../benchmark" && pwd)"
run() {
  echo "\$ $*"
  "$@" 2>&1 | grep -v -E '^(platform|rootdir|configfile|cachedir|plugins)' | tail -n 25
  echo "exit ${PIPESTATUS[0]}"
  echo
}
fresh() { # $1 = the version; prints the copy's folder
  local C="$E/probe-controls/$1"
  rm -rf "$C"
  mkdir -p "$C"
  (cd "$K/$1" && tar --exclude=__pycache__ --exclude=CHECKERS.txt.gz -cf - .) | (cd "$C" && tar -xf -)
  echo "$C"
}
for v in pytest oxitest; do
  if [ "$v" = pytest ]; then
    runner=("$E/.venv/bin/pytest" -p no:cacheprovider -q)
    by=(-m)
    mod=pytest
    as='import pytest'
    mark='pytest.mark.smoke'
  else
    runner=("$E/.venv/bin/oxitest" --color=never)
    by=(-E)
    mod=oxitest
    as='import oxitest as oxi'
    mark='oxi.mark.smoke'
  fi
  T=tests/test_internals.py
  echo "######## $v"

  echo "== the import of the mark dropped"
  C="$(fresh "$v")"
  sed -i "/^$as\$/d" "$C/$T"
  (cd "$C" && run "${runner[@]}")

  echo "== the mark imported by name, and that import dropped"
  C="$(fresh "$v")"
  sed -i -e "s/^$as\$//" -e "s/^@$mark\$/@mark.smoke/" "$C/$T"
  (cd "$C" && run "${runner[@]}")
  sed -i "1i from $mod import mark" "$C/$T"
  echo "(control: with from $mod import mark)"
  (cd "$C" && run "${runner[@]}" "${by[@]}" "$([ "$v" = pytest ] && echo smoke || echo 'mark(smoke)')")

  echo "== the mark from a name"
  C="$(fresh "$v")"
  sed -i -e "s/^@$mark\$/SMOKE = $mark\n\n\n@SMOKE/" "$C/$T"
  (cd "$C" && run "${runner[@]}" "${by[@]}" "$([ "$v" = pytest ] && echo smoke || echo 'mark(smoke)')")
  C="$(fresh "$v")"
  sed -i -e "s/^@$mark\$/SMOKE = \"smoke\"\n\n\n@getattr(${mark%.smoke}, SMOKE)/" "$C/$T"
  (cd "$C" && run "${runner[@]}" "${by[@]}" "$([ "$v" = pytest ] && echo smoke || echo 'mark(smoke)')")

  echo "== the same mark twice"
  C="$(fresh "$v")"
  sed -i -e "s/^@$mark\$/@$mark\n@$mark/" "$C/$T"
  (cd "$C" && run "${runner[@]}")

  echo "== a query of a misspelled mark"
  C="$(fresh "$v")"
  (cd "$C" && run "${runner[@]}" "${by[@]}" "$([ "$v" = pytest ] && echo smkoe || echo 'mark(smkoe)')")
done
