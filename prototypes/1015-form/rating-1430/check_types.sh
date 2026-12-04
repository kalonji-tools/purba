#!/usr/bin/env bash
# Which mistake in a deep TUNE each type checker flags, and which only the runner refuses: nest's
# probe with nest's cases.py, tune's probe with B's. Writes ../runs/rating-1430_types.txt. Needs uvx.
set -u
here="$(cd "$(dirname "$0")" && pwd)"
form="${here}/.."
py="${PY:-${form}/.venv/bin/python}"
scratch="$(mktemp -d)"
mkdir -p "${scratch}/nest" "${scratch}/tune"
cp "${form}/run.py" "${form}/cases.py" "${here}/probes-types/probe_nest.py" "${scratch}/nest/"
cp "${form}/run.py" "${here}/probes-types/probe_tune.py" "${scratch}/tune/"
"${py}" -I "${here}/form_b.py" "${form}/cases.py" "${scratch}/tune/cases.py"

# probe <form>: pyright (strict), ty, then the runner, each in the form's own folder
probe() {
  local dir="${scratch}/$1"
  printf '{"include": ["probe_%s.py"], "pythonVersion": "3.12", "typeCheckingMode": "strict"}\n' "$1" \
    >"${dir}/pyrightconfig.json"
  echo "\$ pyright $(uvx pyright --version | tail -n 1 | cut -d' ' -f2) (strict) probe_$1.py"
  (cd "${dir}" && uvx pyright -p .)
  echo
  echo "\$ ty $(uvx ty --version | cut -d' ' -f2) check probe_$1.py"
  (cd "${dir}" && uvx ty check --python "${form}/.venv" --output-format concise "probe_$1.py")
  echo
  echo "\$ python run.py probe_$1.py"
  (cd "${dir}" && env TMPDIR="${scratch}" PYTHONDONTWRITEBYTECODE=1 "${py}" run.py "probe_$1.py")
  echo "exit $?"
  echo
}
{
  probe nest
  probe tune
} 2>&1 | sed -E "s#${scratch}/(nest|tune)/##g; s/seed [0-9]+/seed N/; s/ [0-9]+\.[0-9]+ s$/ T s/" \
  >"${form}/runs/rating-1430_types.txt"
grep -E '^\$|errors|diagnostics|All checks|══' "${form}/runs/rating-1430_types.txt"
rm -rf "${scratch}"
