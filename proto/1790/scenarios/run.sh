#!/usr/bin/env bash
# run.sh <venv of purba>: purba on each module of this folder, each in a fresh copy, under the two forms that the person picked.
# test_stopped.py raises a SIGINT itself, in the fingerprint before a reading.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); venv=$(cd "$1" && pwd)
export PURBA_PROTO_CHANGED=names-the-moment PURBA_PROTO_RAISED=names-the-reading PYTHONPATH=.
for module in breach raises replay right odd edges suppressed stopped count_1 count_2 count_5 stops; do
    folder=$(mktemp -d); mkdir "$folder/in"; cp "$here"/*.py "$here/pyproject.toml" "$folder/in"; cd "$folder/in" || exit 1
    echo "== test_$module.py"
    env --default-signal=INT timeout 60 "$venv/bin/purba" "test_$module.py"
    echo "exit $?"
    for log in "$folder"/*.count; do [ -e "$log" ] && echo "$(basename "$log"): $(wc -l < "$log") calls"; done
    cd "$here" && rm -r "$folder"
done 2>&1 | grep -v -e '--random-seed' -e '^rerun' | sed "s#$venv#VENV#g; s#$HOME#HOME#g"
