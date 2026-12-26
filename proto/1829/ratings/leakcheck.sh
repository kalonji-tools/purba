#!/usr/bin/env bash
# Check that no rater folder or venv under $1 names a version or the design:
# print each hit, and exit 1 on any.
set -uo pipefail
E=$1 hits=0
words='1829|1828|1817|1814|1781|1780|proto|wayfinder|\bporters?\b|claude|prototype|PURBA_PROTO|_purba_proto|version 1|033f656c|16be9029|venv-porter|async-fixture-rating|candidate'
hit() { echo "HIT $*"; hits=1; }

# the text the raters read
grep -r -n -i -I -E "${words}" "${E}"/blind && hit 'a word of the design in a folder'

# the venvs: no record of the wheel's path, and no word of the design in purba's files
for V in "${E}"/venv-rater*-?; do
  site=$(echo "${V}"/lib/python*/site-packages)
  ls "${site}"/purba-*.dist-info/direct_url.json 2>/dev/null && hit "${V} records the wheel's path"
  ls -d "${site}"/purba-*.dist-info/sboms 2>/dev/null && hit "${V} keeps the SBOM"
  grep -r -l -i -I -E "${words}" "${site}"/purba "${site}"/purba-*.dist-info && hit "${V}: purba's text"
done
exit "${hits}"
