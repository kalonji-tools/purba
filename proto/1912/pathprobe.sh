#!/usr/bin/env bash
# Does a query that names a case and a file that does not parse keep both errors on the screen?
# Usage: pathprobe.sh <venv of purba>
here=$(cd "$(dirname "$0")" && pwd); at=$(mktemp -d); cp -r "$here/ends/purba" "$at/p"; cd "$at/p" || exit 1
export PATH="$1/bin:$PATH" PYTHONPATH=. PYTHONDONTWRITEBYTECODE=1 PURBA_PROTO_FIXES=1 PURBA_PROTO_FILTERS=import \
    PURBA_PROTO_DEATH=guard PURBA_PROTO_SEED=feed PURBA_PROTO_GIVEN=asked PURBA_PROTO_RERUN=count
sed -i 's/Start: \.\.\.\./Start: ...../' tests/loguru/test_add_option_format.py
printf 'def test_new(:\n    pass\n' >tests/test_new.py
both='tests/test_shelf.py::test_a_lent_book_is_out | tests/test_new.py'
run() { echo "\$ purba '$1'"; purba "$1"; echo "[exit $?]"; }
echo "# both are broken"; run "$both"
sed -i 's/in self.out:/in list(self.out):/' shop/shelf.py
echo "# shop/ is mended, the file is not"; run "$both"; run 'tests/test_shelf.py::test_a_lent_book_is_out'
printf 'def test_new() -> None:\n    value = 1 + 0\n    assert value == 1\n' >tests/test_new.py
echo "# both are mended"; run "$both"
