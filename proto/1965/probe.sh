#!/usr/bin/env bash
# probe.sh <bin folder of a purba>: each scenario on that purba, eight at a time, and what each run prints.
# `site/` of a scenario stands for site-packages: it is on Python's path before purba adds a folder.
set -u
bin=$(cd "$1" && pwd); work=$(mktemp -d); trap 'rm -rf "${work}"' EXIT; mkdir "${work}/s" "${work}/out"; cd "${work}/s" || exit 2
export PATH="${bin}:${PATH}" PURBA_RANDOM_SEED=1 PYTHONHASHSEED=1; unset PYTHONPATH
w() { mkdir -p "$(dirname "$1")"; cat > "$1"; }           # write stdin to a file
new() { mkdir -p "$1"; printf '%s\n' "${2:-[tool.purba]}" > "$1/pyproject.toml"; }
P=$'def test_one() -> None:\n    got = 1\n    assert got == 1\n'
V=$'def value() -> int:\n    return 1\n'
uses() { w "$1" <<<"$2"$'\n\n\ndef test_one() -> None:\n    got = value()\n    assert got == 1\n'; }
src='[tool.purba]
pythonpath = ["src"]'; dot='[tool.purba]
pythonpath = ["."]'

# --- a file that hides a module
new h-calendar; w h-calendar/tests/calendar.py <<<"$V"; w h-calendar/tests/test_a.py <<<$'import http.cookiejar\n\n\ndef test_one() -> None:\n    got = http.cookiejar.time2isoz(0)\n    assert got == "1970-01-01 00:00:00Z"\n'
new h-unimported; w h-unimported/tests/calendar.py <<<"$V"; w h-unimported/tests/test_a.py <<<"$P"; w h-unimported/tests/test_b.py <<<"$P"; w h-unimported/other/test_c.py <<<"$P"
new h-package; w h-package/tests/email/__init__.py </dev/null; w h-package/tests/test_a.py <<<"$P"
new h-several; for m in ast token inspect; do w h-several/tests/$m.py <<<"$V"; done; w h-several/tests/test_a.py <<<"$P"
new h-builtin; for m in sys time os; do w h-builtin/tests/$m.py <<<"$V"; done; w h-builtin/tests/test_a.py <<<"$P"
new h-no-init; w h-no-init/tests/email/data.py <<<"$V"; w h-no-init/tests/test_a.py <<<"$P"
new h-inside-package; w h-inside-package/tests/__init__.py </dev/null; w h-inside-package/tests/calendar.py <<<"$V"; w h-inside-package/tests/test_a.py <<<"$P"
new h-no-module; for f in json.txt calendar.md; do w h-no-module/tests/$f <<<x; done; w h-no-module/tests/test_a.py <<<"$P"
new h-pythonpath "$src"; w h-pythonpath/src/json.py <<<"$V"; w h-pythonpath/tests/test_a.py <<<"$P"; w h-pythonpath/tests/test_b.py <<<"$P"
new h-test-file; w h-test-file/tests/test.py <<<"$P"; w h-test-file/tests/test_a.py <<<"$P"
new h-test-package; w h-test-package/test/__init__.py </dev/null; w h-test-package/test/test_a.py <<<"$P"
new h-test-module '[tool.purba]
test-files = ["test.py"]'; w h-test-module/tests/test.py <<<"$P"
new h-mirror; w h-mirror/site/shop/__init__.py </dev/null; w h-mirror/site/shop/cart.py <<<"$V"; w h-mirror/tests/shop/__init__.py </dev/null; uses h-mirror/tests/shop/test_a.py 'from shop.cart import value'
new h-mirror-src "$src"; w h-mirror-src/src/shop/__init__.py </dev/null; w h-mirror-src/src/shop/cart.py <<<"$V"; w h-mirror-src/tests/shop/__init__.py </dev/null; uses h-mirror-src/tests/shop/test_a.py 'from shop.cart import value'
new h-installed-copy "$src"; w h-installed-copy/site/shop/__init__.py <<<"$V"; w h-installed-copy/src/shop/__init__.py <<<"$V"; uses h-installed-copy/tests/test_a.py 'from shop import value'
new h-installed-tests; w h-installed-tests/site/tests/__init__.py </dev/null; w h-installed-tests/tests/__init__.py </dev/null; w h-installed-tests/tests/test_a.py <<<"$P"
new h-flat-copy; w h-flat-copy/site/shop/__init__.py <<<"$V"; w h-flat-copy/shop/__init__.py <<<"$V"; w h-flat-copy/tests/__init__.py </dev/null; uses h-flat-copy/tests/test_a.py 'from shop import value'
new h-namespace; w h-namespace/site/google/protobuf.py <<<"$V"; w h-namespace/tests/google/__init__.py </dev/null; w h-namespace/tests/test_a.py <<<"$P"
new h-link "$src"; w h-link/code/shop/__init__.py <<<"$V"; ln -s code h-link/src; ln -s code h-link/site; uses h-link/tests/test_a.py 'from shop import value'
new h-above/proj; w h-above/json.py <<<"$V"; w h-above/proj/__init__.py </dev/null; w h-above/proj/test_a.py <<<"$P"
new h-thread; w h-thread/tests/calendar.py <<<"$V"; w h-thread/tests/test_a.py <<<$'import threading\n\nthreading.Thread(target=threading.Event().wait, args=(0.3,)).start()\n\n\n'"$P"

# --- a module that Python does not find
new m-src; w m-src/src/shop/__init__.py <<<"$V"; uses m-src/tests/test_a.py 'from shop import value'
new m-flat; w m-flat/shop.py <<<"$V"; uses m-flat/tests/test_a.py 'from shop import value'
new m-deep; w m-deep/packages/shop/src/shop/__init__.py <<<"$V"; uses m-deep/tests/test_a.py 'from shop import value'
new m-nowhere; uses m-nowhere/tests/test_a.py 'from shop import value'
new m-in-package; w m-in-package/src/shop/__init__.py </dev/null; w m-in-package/src/shop/yaml.py <<<"$V"; uses m-in-package/tests/test_a.py 'from yaml import value'
new m-submodule "$src"; w m-submodule/src/shop/__init__.py </dev/null; uses m-submodule/tests/test_a.py 'from shop.cart import value'
new m-body; w m-body/src/shop/__init__.py <<<"$V"; w m-body/tests/test_a.py <<<$'def test_one() -> None:\n    from shop import value\n\n    got = value()\n    assert got == 1\n'
new m-helper; w m-helper/src/shop/__init__.py <<<"$V"; w m-helper/tests/helper.py <<<'from shop import value'; uses m-helper/tests/test_a.py 'from helper import value'
new m-init; w m-init/src/shop/__init__.py <<<"$V"; w m-init/tests/__init__.py <<<'from shop import value'; w m-init/tests/test_a.py <<<"$P"
new m-two; w m-two/lib/shop.py <<<"$V"; w m-two/src/shop.py <<<"$V"; uses m-two/tests/test_a.py 'from shop import value'
new m-build; w m-build/build/lib/shop.py <<<"$V"; w m-build/src/shop.py <<<"$V"; uses m-build/tests/test_a.py 'from shop import value'
new m-venv; for d in .venv/lib env/lib node_modules .tox; do w m-venv/$d/shop.py <<<"$V"; done; w m-venv/env/pyvenv.cfg </dev/null; uses m-venv/tests/test_a.py 'from shop import value'
new m-no-init; w m-no-init/src/shop/cart.py <<<"$V"; uses m-no-init/tests/test_a.py 'from shop.cart import value'
new m-caught; w m-caught/src/shop.py <<<"$V"; w m-caught/tests/test_a.py <<<$'try:\n    import shop\nexcept ImportError:\n    shop = None\n\n\n'"$P"
new m-no-name; w m-no-name/tests/test_a.py <<<$'raise ModuleNotFoundError("own words")\n\n\n'"$P"
new m-halted "$src"; w m-halted/src/shop.py <<<"$V"; w m-halted/tests/test_a.py <<<$'import sys\n\nsys.modules["shop"] = None\nimport shop\n\n\n'"$P"
new m-above; w m-above/tests/helper.py <<<"$V"; uses m-above/tests/unit/test_a.py 'from helper import value'
new m-notes; w m-notes/src/shop.py <<<"$V"; w m-notes/tests/test_a.py <<<$'try:\n    import shop\nexcept ImportError as err:\n    err.add_note("a note")\n    raise\n\n\n'"$P"

one() {
  out=$PWD/../out/$1; cd "$1" || exit; [ "$1" = h-above ] && cd proj; [ -e site ] && export PYTHONPATH="${PWD}/site"
  timeout 30 purba > "${out}" 2>&1; echo "exit $?" >> "${out}"
}
export -f one; printf '%s\n' * | xargs -P 8 -I{} bash -c 'one {}'
for s in "${work}"/out/*; do printf '== %s\n' "${s##*/}"; grep -vE '^rerun |--random-seed' "$s" | sed "s#${work}/s#<work>#g"; done
