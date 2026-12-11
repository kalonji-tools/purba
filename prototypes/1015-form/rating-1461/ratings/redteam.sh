#!/usr/bin/env bash
# Re-run rater 3's seeded copies, each in a fresh copy with a TMPDIR of its own, and print each
# named line, the count line and the exit code. Rater 3's key: picked=M weighed=Q oxitest=K.
# $1 = the eval folder.
set -uo pipefail
E="$1"
R="${E}/blind/rater3/_review"
for d in "${R}"/*.s[0-9]*/; do
  d="${d%/}"
  name="${d##*/}"
  w="$(mktemp -d)"
  (cd "${d}" && tar --exclude=__pycache__ --exclude=.pytest_cache --exclude=.oxitest_cache -cf - .) | (cd "${w}" && tar -xf -)
  mkdir -p "${w}/tmp"
  case "${name}" in
    PORT_K*) out="$(cd "${w}" && TMPDIR="${w}/tmp" "${E}/.venv/bin/oxitest" -vv --color=never 2>&1)" ;;
    PORT_[MQ]*) out="$(cd "${w}" && TMPDIR="${w}/tmp" "${E}/.venv/bin/python" run.py tests 2>&1)" ;;
    *) out="$(cd "${w}" && TMPDIR="${w}/tmp" "${E}/.venv/bin/pytest" -p no:cacheprovider 2>&1)" ;;
  esac
  code=$?
  printf '== %s  exit %s\n' "${name}" "${code}"
  grep -E '\[[a-z]+(-[a-z]+)+\]|suppresses|passed|══' <<<"${out}" | grep -v '✓' |
    sed -E "s#${w}#\$W#g; s/case-[a-z0-9_]{8}/case-X/g" | sort -u | cut -c1-200 | head -6
  chmod -R u+w "${w}" && rm -rf "${w}"
done
