## Probe 9: three claims, each on a wheel built from a named commit

Run with `mise exec -- bash probe10.sh` in a clone that each section checks out clean. Each line that starts with `$` is the exact command that ran. Each wheel goes to its own folder, and each is installed in a new venv. The broken pipe after `pip show` comes from `head`, which closes the pipe after two lines.

1. A test that sets `__exit__` on the class of the kit's `raises` or `warns` passes a block that did not raise or warn, on a wheel from `ed787836` and on one from `0516bb3f`. The same block with no patch fails on both. Selection refuses neither test.
2. At `d3018946`, the two tests of `tests/strictness.bats` at L446 and L527 pass. With the kit's attribute renamed, both fail: each test that purba should refuse passes.

```text
# Tools
$ maturin --version; python --version; bats --version
maturin 1.15.0
Python 3.12.14
Bats 1.14.0
exit=0

# 1. A test that patches __exit__ of the kit's raises or warns, before and after the change
$ cat /tmp/claude-1678/forge-probe/pyproject.toml /tmp/claude-1678/forge-probe/test_forge.py
[tool.purba]
from purba import raises, warns


def test_raises_plain():
    with raises(ValueError, match='x'):
        int('1')


def test_raises_patched():
    type(raises(ValueError, match='x')).__exit__ = lambda self, *exc: None
    with raises(ValueError, match='x'):
        int('1')


def test_warns_plain():
    with warns(UserWarning, match='x'):
        pass


def test_warns_patched():
    type(warns(UserWarning, match='x')).__exit__ = lambda self, *exc: None
    with warns(UserWarning, match='x'):
        pass
exit=0

## at ed787836, status [0]
$ cd /tmp/claude-1678/critique-head && maturin build --quiet --out /tmp/claude-1678/wheel-ed787836 2>&1 | tail -1
📦 Built wheel for abi3 Python ≥ 3.12 to /tmp/claude-1678/wheel-ed787836/purba-0.0.0-cp312-abi3-manylinux_2_34_x86_64.whl
exit=0
$ python -m venv --clear /tmp/claude-1678/venv-ed787836
exit=0
$ /tmp/claude-1678/venv-ed787836/bin/python -m pip install --quiet --no-index --find-links /tmp/claude-1678/wheel-ed787836 purba
exit=0
$ /tmp/claude-1678/venv-ed787836/bin/python -m pip show purba | head -2
Name: purba
Version: 0.0.0
ERROR: Pipe to stdout was broken
Exception ignored in: <_io.TextIOWrapper name='<stdout>' mode='w' encoding='utf-8'>
BrokenPipeError: [Errno 32] Broken pipe
exit=0
$ cd /tmp/claude-1678/forge-probe && rm -rf .purba && /tmp/claude-1678/venv-ed787836/bin/purba test_forge.py
test_forge.py::test_raises_plain failed
    the raises at line 5 expects ValueError matching 'x', and the statement did not raise it
test_forge.py::test_raises_patched passed
test_forge.py::test_warns_plain failed
    the warns at line 16 expects UserWarning matching 'x', and the statement did not warn it
test_forge.py::test_warns_patched passed
4 cases: 2 passed, 2 failed
rerun 2 failed: purba @.purba/failed.q
exit=1

## at 0516bb3f, status [0]
$ cd /tmp/claude-1678/critique-head && maturin build --quiet --out /tmp/claude-1678/wheel-0516bb3f 2>&1 | tail -1
📦 Built wheel for abi3 Python ≥ 3.12 to /tmp/claude-1678/wheel-0516bb3f/purba-0.0.0-cp312-abi3-manylinux_2_34_x86_64.whl
exit=0
$ python -m venv --clear /tmp/claude-1678/venv-0516bb3f
exit=0
$ /tmp/claude-1678/venv-0516bb3f/bin/python -m pip install --quiet --no-index --find-links /tmp/claude-1678/wheel-0516bb3f purba
exit=0
$ /tmp/claude-1678/venv-0516bb3f/bin/python -m pip show purba | head -2
Name: purba
Version: 0.0.0
ERROR: Pipe to stdout was broken
Exception ignored in: <_io.TextIOWrapper name='<stdout>' mode='w' encoding='utf-8'>
BrokenPipeError: [Errno 32] Broken pipe
exit=0
$ cd /tmp/claude-1678/forge-probe && rm -rf .purba && /tmp/claude-1678/venv-0516bb3f/bin/purba test_forge.py
test_forge.py::test_raises_plain failed
    the raises at line 5 expects ValueError matching 'x', and the statement did not raise it
test_forge.py::test_raises_patched passed
test_forge.py::test_warns_plain failed
    the warns at line 16 expects UserWarning matching 'x', and the statement did not warn it
test_forge.py::test_warns_patched passed
4 cases: 2 passed, 2 failed
rerun 2 failed: purba @.purba/failed.q
exit=1

# 2. The two tests of strictness.bats that the spec names, at d3018946, before and after a rename

## at d3018946, status [0]
$ sed -n '446p;527p' tests/strictness.bats
@test "[act-after-piece] is refused, and a suppression with a reason lets the test pass" {
@test "[piece-in-helper] is refused, and a suppression with a reason lets the test pass" {
exit=0
$ cd /tmp/claude-1678/critique-head && maturin build --quiet --out /tmp/claude-1678/wheel-d3018946 2>&1 | tail -1
📦 Built wheel for abi3 Python ≥ 3.12 to /tmp/claude-1678/wheel-d3018946/purba-0.0.0-cp312-abi3-manylinux_2_34_x86_64.whl
exit=0
$ python -m venv --clear /tmp/claude-1678/venv-d3018946
exit=0
$ /tmp/claude-1678/venv-d3018946/bin/python -m pip install --quiet --no-index --find-links /tmp/claude-1678/wheel-d3018946 purba
exit=0
$ /tmp/claude-1678/venv-d3018946/bin/python -m pip show purba | head -2
Name: purba
Version: 0.0.0
ERROR: Pipe to stdout was broken
Exception ignored in: <_io.TextIOWrapper name='<stdout>' mode='w' encoding='utf-8'>
BrokenPipeError: [Errno 32] Broken pipe
exit=0
$ cd /tmp/claude-1678/critique-head && PATH=/tmp/claude-1678/venv-d3018946/bin:$PATH bats --filter '^\[(act-after-piece|piece-in-helper)\] is refused, and a suppression with a reason lets the test pass$' tests/strictness.bats
1..2
ok 1 [act-after-piece] is refused, and a suppression with a reason lets the test pass
ok 2 [piece-in-helper] is refused, and a suppression with a reason lets the test pass
exit=0
$ cd /tmp/claude-1678/critique-head && git diff --unified=0 | grep -E '^[-+] '
-    #[pyo3(name = "__purba_piece__")]
+    #[pyo3(name = "__purba_piece_renamed__")]
-    #[pyo3(name = "__purba_piece__")]
+    #[pyo3(name = "__purba_piece_renamed__")]
exit=0
$ cd /tmp/claude-1678/critique-head && maturin build --quiet --out /tmp/claude-1678/wheel-d3018946-renamed 2>&1 | tail -1
📦 Built wheel for abi3 Python ≥ 3.12 to /tmp/claude-1678/wheel-d3018946-renamed/purba-0.0.0-cp312-abi3-manylinux_2_34_x86_64.whl
exit=0
$ python -m venv --clear /tmp/claude-1678/venv-d3018946-renamed
exit=0
$ /tmp/claude-1678/venv-d3018946-renamed/bin/python -m pip install --quiet --no-index --find-links /tmp/claude-1678/wheel-d3018946-renamed purba
exit=0
$ /tmp/claude-1678/venv-d3018946-renamed/bin/python -m pip show purba | head -2
Name: purba
Version: 0.0.0
ERROR: Pipe to stdout was broken
Exception ignored in: <_io.TextIOWrapper name='<stdout>' mode='w' encoding='utf-8'>
BrokenPipeError: [Errno 32] Broken pipe
exit=0
$ cd /tmp/claude-1678/critique-head && PATH=/tmp/claude-1678/venv-d3018946-renamed/bin:$PATH bats --filter '^\[(act-after-piece|piece-in-helper)\] is refused, and a suppression with a reason lets the test pass$' tests/strictness.bats
1..2
not ok 1 [act-after-piece] is refused, and a suppression with a reason lets the test pass
# (in test file tests/strictness.bats, line 449)
#   `run -4 --separate-stderr purba test_act_after_piece.py' failed, expected exit code 4, got 0
# test_act_after_piece.py::test_refused passed
# 1 case: 1 passed
not ok 2 [piece-in-helper] is refused, and a suppression with a reason lets the test pass
# (in test file tests/strictness.bats, line 530)
#   `run -4 --separate-stderr purba test_piece_in_helper.py' failed, expected exit code 4, got 0
# test_piece_in_helper.py::test_refused passed
# 1 case: 1 passed
exit=1
```
