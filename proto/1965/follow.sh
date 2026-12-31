#!/usr/bin/env bash
# follow.sh <bin folder of a purba>: does the test pass once the tester does what the line says?
# It builds the projects of probe.sh, adds the folder that the line names, and runs each again.
set -u
here=$(cd "$(dirname "$0")" && pwd); bin=$(cd "$1" && pwd); work=$(mktemp -d); trap 'rm -rf "${work}"' EXIT
export PATH="${bin}:${PATH}" PURBA_RANDOM_SEED=1 PYTHONHASHSEED=1; unset PYTHONPATH
# The part of probe.sh that builds the projects, and not the part that runs them.
sed -n '/^w()/,/^one()/p' "${here}/probe.sh" | sed '$d' > "${work}/build.sh"
mkdir "${work}/s"; cd "${work}/s" || exit 2; . "${work}/build.sh"
for s in m-*; do
  ( cd "$s" || exit
    folder=$(purba 2>&1 | sed -n 's/.*: add "\(.*\)" to pythonpath.*/\1/p'); [ -n "${folder}" ] || exit
    printf '[tool.purba]\npythonpath = ["%s"]\n' "${folder}" > pyproject.toml
    printf '%-10s %-20s %s\n' "$s" "${folder}" "$(purba 2>&1 | grep -E '^[0-9]+ case')" ) &
done | sort
wait
