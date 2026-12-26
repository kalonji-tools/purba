#!/usr/bin/env bash
# Build one porter's folder for each purba version, sync and async, and one for
# oxitest. Each purba porter gets its version's rules as FORM.md, the port of
# loguru's format file, and the originals; the oxitest porter gets oxitest's
# port of that file, its user docs with the files they include, and the
# originals. Each porter has a venv of its own.
# $1 = the eval folder; $2 = the wheels of build-wheels.sh; $3 = the oxitest wheel;
# $4 = the archived oxitest checkout.
set -euo pipefail
E=$1 W=$2 OX=$3 OXSRC=$4
H="$(cd "$(dirname "$0")/.." && pwd)" # proto/1817
P="${H}/ports"
tree() { # $1 = from, $2 = to
  mkdir -p "$2"
  (cd "$1" && tar --exclude=__pycache__ --exclude=.purba --exclude=.oxitest_cache -cf - .) | (cd "$2" && tar -xf -)
}
configs() { # $1 = the folder, $2 = the venv
  printf '{"venvPath": "%s", "venv": "%s", "extraPaths": ["."], "include": ["tests"]}\n' "${2%/*}" "${2##*/}" \
    >"$1/pyrightconfig.json"
  printf '[environment]\nextra-paths = ["."]\n' >"$1/ty.toml"
}

for v in sync async; do
  F="${E}/porter-${v}" V="${E}/venv-porter-${v}"
  rm -rf "${F}" "${V}"
  bash "${H}/ratings/mkvenv.sh" "${V}" "${W}/${v}"/*.whl
  tree "${P}/pytest" "${F}/ORIGINAL_pytest"
  tree "${P}/${v}" "${F}/form"
  cp "${H}/rules/FORM_${v}.md" "${F}/form/FORM.md"
  configs "${F}/form" "${V}"
done

O="${E}/porter-oxitest" V="${E}/venv-porter-oxitest"
rm -rf "${O}" "${V}" "${E}/oxitest-docs"
bash "${H}/ratings/mkvenv.sh" "${V}" "${OX}"
tree "${P}/pytest" "${O}/ORIGINAL_pytest"
tree "${P}/oxitest" "${O}/port"
configs "${O}/port" "${V}"
tree "${OXSRC}/docs/user" "${E}/oxitest-docs/docs/user"
tree "${OXSRC}/python/tests/docs" "${E}/oxitest-docs/python/tests/docs"
