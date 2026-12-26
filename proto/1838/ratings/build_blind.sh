#!/usr/bin/env bash
# Build three blind rater folders under $1/blind/: pytest's original, and the
# ports of oxitest and of the purba versions A and B under letters that `shuf`
# draws for each rater; KEY.txt keeps the draw. Each purba letter gets a venv of
# its own, and the original and oxitest share one.
# $1 = the eval folder; $2 = the wheels of build-wheel.sh; $3 = the oxitest wheel.
set -euo pipefail
E=$1 W=$2 OX=$3
H="$(cd "$(dirname "$0")/.." && pwd)" # proto/1838
P="${H}/ports"

copy() { # $1 = the folder, $2 = the target
  mkdir -p "$2"
  (cd "$1" && tar --exclude=__pycache__ --exclude=.purba --exclude=.oxitest_cache -cf - .) | (cd "$2" && tar -xf -)
}
output() { # $1 = the folder, $2 = the run command; run a copy, so the folder stays clean
  local w code=0
  w="$(mktemp -d)"
  copy "$1" "${w}"
  (cd "${w}" && eval "$2") >"$1/OUTPUT.txt" 2>&1 || code=$?
  sed -i "s#${w}#.#g" "$1/OUTPUT.txt"
  printf '\nexit %s\n' "${code}" >>"$1/OUTPUT.txt"
  rm -rf "${w}"
}
version() { # $1 = the folder, $2 = the port, $3 = the venv, $4 = the run command, $5 = a note
  copy "${P}/$2" "$1"
  # the raters run at the same time, so each gets a server port of its own
  grep -rl --include='*.py' 60123 "$1" | xargs -r sed -i "s/60123/${PORT}/g"
  printf 'Run from this folder:\n\n    %s\n%b' "$4" "$5" >"$1/RUN.md"
  output "$1" "$4"
}
purba() { # $1 = the folder, $2 = the version (A or B), $3 = the venv
  local d="${E}/wheel-${3##*/}"
  mkdir -p "${d}"
  cp "${W}/$2"/*.whl "${d}/"
  rm -rf "$3"
  bash "${H}/ratings/mkvenv.sh" "$3" "${d}"/*.whl
  # the SBOM and direct_url.json name the folders of the build and of the wheel
  rm -rf "${d}" "$3"/lib/python*/site-packages/purba-*.dist-info/{direct_url.json,sboms}
  version "$1" candidate "$3" "$3/bin/purba" \
    '\n`FORM.md` names a runner `run.py` and a module `cases.py`: here the runner is the command above, and a test imports from `purba`.\n'
  cp "${H}/rules/FORM_$2.md" "$1/FORM.md"
}

: >"${H}/ratings/KEY.txt"
for r in 1 2 3; do
  R="${E}/blind/rater${r}" V="${E}/venv-rater${r}" PORT=$((60123 + (r - 1) * 1000))
  rm -rf "${R}" "${V}"
  mkdir -p "${R}/_review"
  bash "${H}/ratings/mkvenv.sh" "${V}" "${OX}"
  drawn=$(printf '%s\n' C D F H K M Q R T W | shuf | head -3)
  mapfile -t letters <<<"${drawn}"
  version "${R}/ORIGINAL_pytest" pytest "${V}" "${V}/bin/pytest -v -p no:cacheprovider" ''
  version "${R}/PORT_${letters[0]}" oxitest "${V}" "${V}/bin/oxitest -vv --color=never" ''
  purba "${R}/PORT_${letters[1]}" A "${V}-${letters[1]}"
  purba "${R}/PORT_${letters[2]}" B "${V}-${letters[2]}"
  echo "rater${r} oxitest=${letters[0]} A=${letters[1]} B=${letters[2]}" >>"${H}/ratings/KEY.txt"
done
