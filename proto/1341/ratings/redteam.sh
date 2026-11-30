#!/usr/bin/env bash
# Probe the claims of the raters that no probe of probes/ settled, on fresh
# copies of benchmark/, after the raters ran.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -uo pipefail
E="$1"
K="$(cd "$(dirname "$0")/../benchmark" && pwd)"
run() {
  echo "\$ $*"
  "$@" 2>&1 | grep -v -E '^(platform|rootdir|configfile|cachedir|plugins)' | tail -n 12
  echo "exit ${PIPESTATUS[0]}"
  echo
}
fresh() { # $1 = the version; prints the copy's folder
  local C="$E/redteam/$1"
  rm -rf "$C"
  mkdir -p "$C"
  (cd "$K/$1" && tar --exclude=__pycache__ --exclude=CHECKERS.txt.gz -cf - .) | (cd "$C" && tar -xf -)
  echo "$C"
}
T=tests/test_internals.py

echo "== purba: a run by the tag, when each test of the tag is refused (raters 2 and 3)"
C="$(fresh purba)"
sed -i -e 's/^import purba$/import purba\n\nSMOKE = "smoke"/' -e 's/^@purba.tag("smoke")$/@purba.tag(SMOKE)/' "$C/$T"
(cd "$C" && run "$E/.venv/bin/purba" 'tag(smoke)')
(cd "$C" && run "$E/.venv/bin/purba" tests)

echo "== purba: a run by the tag, when the import of the tag is gone"
C="$(fresh purba)"
sed -i '/^import purba$/d' "$C/$T"
(cd "$C" && run "$E/.venv/bin/purba" 'tag(smoke)')

echo "== oxitest: from oxitest import mark, and three queries (rater 2)"
C="$(fresh oxitest)"
sed -i -e 's/^import oxitest as oxi$/import oxitest as oxi\nfrom oxitest import mark/' -e 's/^@oxi.mark.smoke$/@mark.smoke/' "$C/$T"
for q in 'mark(smoke)' 'not mark(smoke)' 'mark(smoke) or not mark(smoke)'; do
  (cd "$C" && run "$E/.venv/bin/oxitest" --color=never -E "${q}")
done

echo "== oxitest: an unregistered mark in the from-import form (rater 2)"
sed -i 's/^@mark.smoke$/@mark.smokee/' "$C/$T"
(cd "$C" && run "$E/.venv/bin/oxitest" --color=never)

echo "== pytest: the original file's tests and items (rater 3)"
C="$(fresh pytest)"
grep -c '^def test' "$C/tests/test_add_option_format.py"
(cd "$C" && run "$E/.venv/bin/pytest" -p no:cacheprovider -q --co tests/test_add_option_format.py)

echo "== purba: a tag under an alias of its import (rater 1)"
C="$(fresh purba)"
sed -i -e 's/^import purba$/import purba\nimport purba as pb\nfrom purba import tag as t/' "$C/$T"
sed -i -e '0,/^@purba.tag("smoke")$/s//@pb.tag("smoke")/' -e '0,/^@purba.tag("smoke")$/s//@t("smoke")/' "$C/$T"
grep -n '^@' "$C/$T"
(cd "$C" && run "$E/.venv/bin/purba" 'tag(smoke)')

echo "== purba: a query's tag far from each registered tag, and two of them (rater 1)"
C="$(fresh purba)"
for w in 1 2; do
  (cd "$C" && run env PURBA_WORDS="${w}" "$E/.venv/bin/purba" 'tag(xyzzy)')
  (cd "$C" && run env PURBA_WORDS="${w}" "$E/.venv/bin/purba" 'tag(smkoe) & tag(smoek)')
done

echo "== purba: a passing run after a blocked one, then the rerun (rater 1)"
C="$(fresh purba)"
sed -i 's/^@purba.tag("smoke")$/@purba.tag("smoke")\n@purba.tag("smoke")/' "$C/$T"
(cd "$C" && run "$E/.venv/bin/purba" tests)
(cd "$C" && run "$E/.venv/bin/purba" tests/test_add_option_format.py)
(cd "$C" && run "$E/.venv/bin/purba" @.purba/failed.q)
