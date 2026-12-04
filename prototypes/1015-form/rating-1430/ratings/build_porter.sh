#!/usr/bin/env bash
# Build the two porters' folders. The form's porter gets both variants of the form, `nest/` and
# `tune/`, each with its rules, its runner and an empty `tests/`; the oxitest porter gets the
# oxitest port of loguru's file, to which it adds platformdirs' test. Both get the originals.
# $1 = the eval folder; it holds the venv at $1/.venv.
set -euo pipefail
E="$1"
H="$(cd "$(dirname "$0")/.." && pwd)" # rating-1430/
F="$(cd "${H}/.." && pwd)"            # the form: FORM.md, run.py, cases.py
K="${H}/benchmark"
[ -x "$E/.venv/bin/python" ] || {
  echo "make $E/.venv first" >&2
  exit 1
}
scrub() {
  sed -E -e 's/ ?A throwaway form for a blind( rating)?\.?//g' -e 's/^rating\. //' \
    -e 's/ ?Never merge\.//g' -e 's/purba-form/form/g' -e 's|1015-form|form|g' "$@"
}
originals() { # $1 = the folder
  mkdir -p "$1"
  (cd "${K}/pytest" && tar --exclude=__pycache__ -cf - .) | (cd "$1" && tar -xf -)
}
variant() { # $1 = the folder, $2 = A's or B's cases.py, $3 = its FORM.md
  mkdir -p "$1/tests"
  scrub "${F}/run.py" >"$1/run.py"
  scrub "$2" >"$1/cases.py"
  cp "$3" "$1/FORM.md"
  printf '{"venvPath": "%s", "venv": ".venv", "extraPaths": ["."], "include": ["tests"]}\n' "$E" \
    >"$1/pyrightconfig.json"
  printf '[environment]\nextra-paths = ["."]\n' >"$1/ty.toml"
}

P="$E/porter-form"
rm -rf "$P"
mkdir -p "$P"
originals "$P/ORIGINAL_pytest"
(cd "${F}" && tar --exclude=__pycache__ -cf - examples) | (cd "$P" && tar -xf -)
b="$(mktemp -d)"
"$E/.venv/bin/python" -I "${H}/form_b.py" "${F}/cases.py" "$b/cases.py" "${F}/FORM.md" "$b/FORM.md"
variant "$P/nest" "${F}/cases.py" "${F}/FORM.md"
variant "$P/tune" "$b/cases.py" "$b/FORM.md"
rm -rf "$b"

O="$E/porter-oxitest"
rm -rf "$O"
mkdir -p "$O/port"
originals "$O/ORIGINAL_pytest"
(cd "${K}/oxitest" && tar --exclude=__pycache__ --exclude=.oxitest_cache -cf - .) | (cd "$O/port" && tar -xf -)
printf '{\n  "venvPath": "%s",\n  "venv": ".venv",\n  "include": ["tests"]\n}\n' "$E" \
  >"$O/port/pyrightconfig.json"
