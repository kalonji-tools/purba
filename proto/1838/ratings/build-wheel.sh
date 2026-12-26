#!/usr/bin/env bash
# Build the purba wheel $3 of the rating into $1/$3/, from the commit $2 of
# this branch, in a fresh clone under mktemp, so that no path in a compiled
# module names the rating.
set -euo pipefail
out=${1:?the folder of the wheels}
commit=${2:?the commit of the wheel}
name=${3:?the name of the wheel}
top="$(git rev-parse --show-toplevel)"
src="$(mktemp -d)"
git clone -q --shared --no-checkout "${top}" "${src}"
git -C "${src}" checkout -q "${commit}"
(cd "${src}" && MISE_TRUSTED_CONFIG_PATHS="${src}" mise exec -- maturin build --release --quiet --out "${out}/${name}")
rm -rf "${src}"
