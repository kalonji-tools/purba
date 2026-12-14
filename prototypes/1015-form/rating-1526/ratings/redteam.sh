#!/usr/bin/env bash
# Re-run rater 3's seeded copies, and rater 2's copy of a case with one value too many, each in a
# fresh copy with a TMPDIR of its own. Print each named line, the count line and the exit code.
# Rater 3's key: sketch=M second-name=T keyed-case-line=K oxitest=Q, and O is the original.
# Rater 2's key: sketch=K second-name=M keyed-case-line=Q oxitest=T.
# $1 = the eval folder.
set -uo pipefail
E="$1"
for d in "${E}"/blind/rater3/_review/[KMQTO]_*/ "${E}"/blind/rater2/_review/[KQ]_s3extra/; do
  d="${d%/}"
  name="${d##*/}"
  rater="${d#"${E}"/blind/}"
  rater="${rater%%/*}"
  w="$(mktemp -d)"
  (cd "${d}" && tar --exclude=__pycache__ --exclude=.pytest_cache --exclude=.oxitest_cache -cf - .) | (cd "${w}" && tar -xf -)
  mkdir -p "${w}/tmp"
  case "${rater}:${name}" in
    rater3:Q_*) out="$(cd "${w}" && TMPDIR="${w}/tmp" "${E}/.venv/bin/oxitest" -vv --color=never 2>&1)" ;;
    rater3:O_*) out="$(cd "${w}" && TMPDIR="${w}/tmp" "${E}/.venv/bin/pytest" -p no:cacheprovider -rx 2>&1)" ;;
    *) out="$(cd "${w}" && TMPDIR="${w}/tmp" "${E}/.venv/bin/python" run.py tests 2>&1)" ;;
  esac
  code=$?
  printf '== %s/%s  exit %s\n' "${rater}" "${name}" "${code}"
  grep -E '\[[a-z]+(-[a-z]+)+\]|suppresses|passed|failed|══|XFAIL|FAILED' <<<"${out}" | grep -v '✓' |
    sed -E "s#${w}#\$W#g; s/seed [0-9]+/seed N/" | sort -u | cut -c1-220 | head -6
  rm -rf "${w}"
done
