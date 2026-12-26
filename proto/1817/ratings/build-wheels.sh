#!/usr/bin/env bash
# Build the two purba wheels of the rating into $1/<version>/: "sync" from
# ec981eba, as main runs it, and "async" from the prototype at 396b7605. Each
# builds in a fresh clone under mktemp, so no path in a compiled module names
# the rating.
set -euo pipefail
out=${1:?the folder of the wheels}
top="$(git rev-parse --show-toplevel)"
while read -r version commit; do
  src="$(mktemp -d)"
  git clone -q --shared --no-checkout "${top}" "${src}"
  git -C "${src}" checkout -q "${commit}"
  (cd "${src}" && MISE_TRUSTED_CONFIG_PATHS="${src}" mise exec -- maturin build --release --quiet --out "${out}/${version}")
  rm -rf "${src}"
done <<'VERSIONS'
sync ec981eba
async 396b7605
VERSIONS
