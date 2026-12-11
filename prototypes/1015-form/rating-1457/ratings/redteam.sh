#!/usr/bin/env bash
# Probe the seeded failures of the prompt in a fresh copy of each version of rater 1: a case that
# leaves out an input that a fixture fills, and one that leaves out a plain value. Each seed runs
# alone; the output goes to redteam.txt with each command.
# $1 = the eval folder; it holds the blind folders and the venv.
set -uo pipefail
E="$1"
V="${E}/.venv"
here="$(cd "$(dirname "$0")" && pwd)"
key="$(grep '^rater1 ' "${here}/KEY.txt")"
letter() { sed -E "s/.* $1=([A-Z]).*/\1/" <<<"${key}"; }
quote='["`]' # pyright quotes a parameter in "", ty in ``
probe() { # $1 = which, $2 = its run command, $3 = file, $4 = test, $5 = input
  local w
  w="$(mktemp -d)"
  cp -r "${E}/blind/rater1/$1/." "${w}/"
  echo "### $1, drop $5 from the first case of $4 in $3"
  (cd "${w}" && "${V}/bin/python" "${here}/seed.py" "$3" "$4" "$5")
  echo "\$ PYTHONPATH=app $2"
  (cd "${w}" && eval "PYTHONPATH=app PYTHONDONTWRITEBYTECODE=1 $2" 2>&1 | grep -E -A3 "$4|refused|ERROR|error|passed|failed" | head -20)
  echo "exit ${PIPESTATUS[0]}"
  echo '$ uvx pyright -p .   (the lines of the seeded file)'
  (cd "${w}" && uvx pyright -p . 2>&1 | grep -F "$3" | grep -E "${quote}$5${quote}" | sed "s#${w}/##")
  echo '$ uvx ty check tests   (the lines of the seeded file)'
  (cd "${w}" && uvx ty check --python "${V}/bin/python" --output-format concise tests 2>&1 | grep -F "$3" | grep -E "${quote}$5${quote}" | sed "s#${w}/##")
  echo
  rm -rf "${w}"
}
{
  for which in stay none; do
    p="PORT_$(letter "${which}")"
    echo "## ${p} (${which})"
    probe "${p}" "${V}/bin/python run.py tests" tests/loguru/test_add_option_format.py test_format writer
    probe "${p}" "${V}/bin/python run.py tests" tests/flaskr/test_blog.py test_exists_required client
    probe "${p}" "${V}/bin/python run.py tests" tests/loguru/test_add_option_format.py test_format expected
  done
} >"${here}/redteam.txt" 2>&1
