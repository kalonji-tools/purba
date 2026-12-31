# The scenarios that the first script lacks. probe.sh reads this file.
new again; w again/tests/__init__.py </dev/null; w again/tests/helper.py <<<"$V"
w again/tests/test_a.py <<<$'import threading\n\nfrom .helper import value\n\nthreading.Thread(target=threading.Event().wait, args=(0.5,), daemon=True).start()\n\n'"$T"
new body; w body/tests/helper.py <<<"$V"; w body/tests/test_a.py <<<$'def test_one() -> None:\n    from helper import value\n\n    got = value()\n    assert got == 1\n'
new decoy; w decoy/other/test_a.py <<<$'def work(path: str) -> None:\n    open(path, "w").write("decoy")\n'; cp spawn/tests/test_a.py /dev/null; w decoy/tests/test_a.py < spawn/tests/test_a.py
new helper_raises; w helper_raises/tests/helper.py <<<$'def value() -> int:\n    raise RuntimeError("no row")\n'; w helper_raises/tests/test_a.py <<<$'from helper import value\n\n'"$T"
new init_every; w init_every/tests/__init__.py <<<'from .test_a import *'; w init_every/tests/test_a.py <<<$'def test_one() -> None:\n    got = 1\n    assert got == 1\n'
new patched; w patched/tests/__init__.py </dev/null; w patched/tests/test_a.py <<<$'from unittest.mock import patch\n\nLIMIT = 1\n\n\ndef test_one() -> None:\n    with patch("tests.test_a.LIMIT", 2):\n        got = LIMIT\n    assert got == 2\n'
new root_package; w root_package/__init__.py </dev/null; w root_package/tests/__init__.py </dev/null; w root_package/tests/test_a.py <<<$'def test_one() -> None:\n    got = __name__\n    assert got == "root_package.tests.test_a"\n'
new tie '[tool.purba]
pythonpath = ["libs"]'; mkdir -p tie/lib tie/lids; w tie/test_a.py <<<$'def test_one() -> None:\n    got = 1\n    assert got == 1\n'
for f in ast token; do cp -r hides_own hides_$f; mv hides_$f/tests/inspect.py hides_$f/tests/$f.py; done
