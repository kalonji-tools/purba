#!/usr/bin/env bash
# probe.sh <bin folder of a purba>: each scenario on that purba, eight at a time, and what each run prints.
set -u
here=$(cd "$(dirname "$0")" && pwd); bin=$(cd "$1" && pwd); work=$(mktemp -d); trap 'rm -rf "${work}"' EXIT; mkdir "${work}/s" "${work}/out"; cd "${work}/s" || exit 2
export PATH="${bin}:${PATH}" PURBA_RANDOM_SEED=1 PYTHONHASHSEED=1; unset PYTHONPATH
w() { mkdir -p "$(dirname "$1")"; cat > "$1"; }           # write stdin to a file
new() { mkdir -p "$1"; printf '%s\n' "${2:-[tool.purba]}" > "$1/pyproject.toml"; }
T=$'def test_one() -> None:\n    got = value()\n    assert got == 1\n'
V=$'def value() -> int:\n    return 1\n'
new beside;    w beside/tests/helper.py <<<"$V"; w beside/tests/test_a.py <<<$'from helper import value\n\n'"$T"
new package;   w package/tests/__init__.py </dev/null; w package/tests/helper.py <<<"$V"; w package/tests/test_a.py <<<$'from .helper import value\n\n'"$T"
new deep;      w deep/tests/__init__.py </dev/null; w deep/tests/unit/__init__.py </dev/null; w deep/tests/helper.py <<<"$V"; w deep/tests/unit/test_a.py <<<$'from ..helper import value\n\n'"$T"
new flat '[tool.purba]
pythonpath = ["."]'; w flat/mypkg.py <<<"$V"; w flat/tests/test_a.py <<<$'from mypkg import value\n\n'"$T"
new src '[tool.purba]
pythonpath = ["src"]'; w src/src/mypkg/__init__.py <<<"$V"; w src/tests/test_a.py <<<$'from mypkg import value\n\n'"$T"
new order '[tool.purba]
pythonpath = ["b", "a"]'; for d in a b tests; do w order/$d/who.py <<<"NAME = '$d'"; done; w order/b/only.py <<<"NAME = 'b'"; w order/a/only.py <<<"NAME = 'a'"
w order/tests/test_a.py <<'P'
import sys
from pathlib import Path

import only
import who


def test_order() -> None:
    got = [who.NAME, only.NAME, *[Path(folder).name for folder in sys.path[:3]]]
    assert got == ["tests", "b", "tests", "b", "a"]
P
new scr '[tool.purba]
pythonpath = ["scr"]'; w scr/src/mypkg.py <<<"$V"; w scr/tests/test_a.py <<<$'from mypkg import value\n\n'"$T"
new bad '[tool.purba]
pythonpath = ["far", "../beside", "/tmp", 3, "pyproject.toml", "a/lob"]
test-fils = []'; mkdir -p bad/a/lib; w bad/test_a.py <<<$'def test_one() -> None:\n    got = 1\n    assert got == 1\n'
new kinds '[tool.purba]
pythonpath = "src"'; w kinds/test_a.py <<<$'def test_one() -> None:\n    got = 1\n    assert got == 1\n'
new unimported; w unimported/tests/helper.py <<<'raise RuntimeError("nobody imports me")'; w unimported/tests/conftest.py <<<'raise RuntimeError("nobody imports me")'; w unimported/tests/test_a.py <<<$'def test_one() -> None:\n    got = 1\n    assert got == 1\n'
new spawn; w spawn/tests/__init__.py </dev/null
w spawn/tests/test_a.py <<'P'
import multiprocessing
import tempfile
from pathlib import Path


def work(path: str) -> None:
    Path(path).write_text("child")


def ran(method: str) -> str:
    path = str(Path(tempfile.gettempdir()) / f"{method}.txt")
    child = multiprocessing.get_context(method).Process(target=work, args=(path,))
    child.start()
    child.join()
    return Path(path).read_text()


def test_spawn() -> None:
    got = ran("spawn")
    assert got == "child"
P
new replay; w replay/tests/__init__.py </dev/null; w replay/tests/late.py <<<"$V"
w replay/tests/test_a.py <<'P'
import threading


def test_replayed() -> None:
    threading.Thread(target=threading.Event().wait, args=(0.3,)).start()
    from .late import value

    got = value()
    assert got == 1
    assert got == 2
P
new init_raises; w init_raises/tests/__init__.py <<<'raise RuntimeError("no database")'; w init_raises/tests/test_a.py <<<$'def test_one() -> None:\n    got = 1\n    assert got == 1\n'
new init_imports; w init_imports/tests/__init__.py <<<'from . import test_a'; w init_imports/tests/test_a.py <<<$'def test_one() -> None:\n    got = 1\n    assert got == 1\n'
new init_star; w init_star/tests/__init__.py <<<'from .test_a import test_one'; w init_star/tests/test_a.py <<<$'def test_one() -> None:\n    got = 1\n    assert got == 1\n'
new init_warns; w init_warns/tests/__init__.py <<<$'import warnings\nwarnings.simplefilter("ignore")\nwarnings.warn("old", DeprecationWarning)'; w init_warns/tests/test_a.py <<<$'def test_one() -> None:\n    got = 1\n    assert got == 1\n'
new facts; w facts/tests/__init__.py </dev/null
w facts/tests/test_a.py <<'P'
import importlib
import pickle
import sys


class Own:
    pass


def test_facts() -> None:
    me = sys.modules[__name__]
    parent = importlib.import_module("tests")
    got = [
        __name__,
        __package__,
        __spec__.name,
        __spec__.parent,
        repr(me).startswith("<module 'tests.test_a' from '/"),
        parent.test_a is me,
        type(pickle.loads(pickle.dumps(Own()))) is Own,
    ]
    assert got == ["tests.test_a", "tests", "tests.test_a", "tests", True, True, True]
P
new hides_own; w hides_own/tests/inspect.py <<<"$V"; w hides_own/tests/stocks.py <<<$'def lend() -> int:\n    return 1'; w hides_own/tests/test_a.py <<<$'from purba import use\nfrom stocks import lend\n\n\ndef test_one(n: int = use(lend)) -> None:\n    got = n\n    assert got == 1\n'
new dashed; w dashed/my-tests/__init__.py </dev/null; w dashed/my-tests/helper.py <<<"$V"; w dashed/my-tests/test_a.py <<<$'from helper import value\n\n'"$T"
new other; w other/tests/test_b.py <<<$"$V"$'\n\ndef test_b() -> None:\n    got = value()\n    assert got == 1\n'; w other/tests/test_a.py <<<$'from test_b import value\n\n'"$T"
new twins; for d in one two; do w twins/$d/__init__.py </dev/null; w twins/$d/test_twin.py <<<$'def test_name() -> None:\n    got = __name__\n    assert got == "'$d$'.test_twin"\n'; done
# shellcheck source=/dev/null
. "${here}/extra.sh"
one() { cd "$1" || return; [ "$1" = decoy ] && export PYTHONPATH="${PWD}/other"; timeout 20 purba >"../../out/$1" 2>&1; echo "[exit $?]" >>"../../out/$1"; }
export -f one
printf "%s\n" * | xargs -P 8 -I{} bash -c "one {}"
cd "${work}/out" && for f in *; do echo "== ${f}"; sed -e "s#${work}/s#<work>#g" -e "s#${bin}#<bin>#g" -e "s/pid [0-9]*/pid <pid>/" "${f}"; done
