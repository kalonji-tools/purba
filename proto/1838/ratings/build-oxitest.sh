#!/usr/bin/env bash
# Build the oxitest 4.0.0 wheel into $1/oxitest/, from the archived checkout $2
# at 731c2b3f, in a fresh clone under mktemp: a wheel that holds its Python
# files, so that no path in a run names the checkout. oxitest pins no maturin
# in mise, so purba's pinned maturin builds it.
set -euo pipefail
out=${1:?the folder of the wheels}
top=${2:?the archived oxitest checkout}
here="$(git rev-parse --show-toplevel)"
src="$(mktemp -d)"
git clone -q --shared --no-checkout "${top}" "${src}"
git -C "${src}" checkout -q 731c2b3f
(cd "${here}" && mise exec -- maturin build --release --quiet -m "${src}/Cargo.toml" --out "${out}/oxitest")
rm -rf "${src}"
