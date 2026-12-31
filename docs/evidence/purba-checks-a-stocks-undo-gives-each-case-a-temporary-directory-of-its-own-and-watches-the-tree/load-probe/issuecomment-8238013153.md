## Probe 5: a file that the load of a case touched

The tests of [`0ed27cce`](https://github.com/kalonji-tools/purba/commit/0ed27ccea230d998974202d97ba5f24a0fa92a36), on Linux 7.3.9 with CPython 3.14.4 and bats 1.14.0. Each wheel ran `bats --tap tests/file_changed_in_tree.bats`. The new code is not pushed yet.

| the wheel | tests that pass, of 27 |
|---|---|
| `460cee34`, on `main` | 0 |
| `875b88fc`, with the fixes of step 11 | 25 |
| the new code | 27 |

**On `875b88fc`, the two new tests fail, each with a line that a case does not deserve:**

```text
not ok 11 a file that the load of a case makes and its end removes charges no case
+test_server.py::test_reads project error: [file-changed-in-tree] the case removed server.pid: put it back, then remove a copy in a temporary directory
not ok 12 a file that the load of a case changed charges no case, whoever writes it next
+test_settings.py::test_reads project error: [file-changed-in-tree] the case changed settings: put it back, then change a copy in a temporary directory
+test_settings.py::test_changes project error: [file-changed-in-tree] the case changed settings: put it back, then change a copy in a temporary directory
-test_settings.py::test_makes project error: [file-changed-in-tree] the case made made.txt: delete it, then write it in a temporary directory
+test_settings.py::test_makes project error: [file-changed-in-tree] the case made made.txt, and changed settings: undo this, then do it in a temporary directory
```

**The change is one condition.** Of the files that differ since the walk after the load, purba leaves out each that the load touched. Before, it left out only each that was as it was before the load.

```diff
-            let now = is.get(*path);
-            was.get(*path) != now && first.as_ref().is_none_or(|first| first.get(*path) != now)
+            let was = was.get(*path);
+            was != is.get(*path) && first.as_ref().is_none_or(|first| first.get(*path) == was)
```

Probe 4 lists "no file that the load touched is charged" as a wrong variant. That is the rule now. The test that refused it checked that a case that changes a file of its load gets the line, and test 12 now checks the opposite.

### What still gets a line

An `atexit` function of the load can change a file that the load did not touch. purba then charges the case:

```python
import atexit, os
from pathlib import Path
KEEP = os.open("/dev/null", os.O_RDONLY)
LOG = Path("run.log")
def done() -> None:
    with LOG.open("a") as t:
        t.write("end\n")
atexit.register(done)

def test_one() -> None:
    got = 1
    assert got == 1

def test_two() -> None:
    got = 1
    assert got == 1
```

```text
test_m.py::test_one passed
test_m.py::test_one project error: [file-changed-in-tree] the case changed run.log: put it back, then change a copy in a temporary directory
test_m.py::test_two passed
test_m.py::test_two project error: [file-changed-in-tree] the case changed run.log: put it back, then change a copy in a temporary directory
```

purba cannot tell this function from one that the case registers, and [the test of an `atexit` function](https://github.com/kalonji-tools/purba/blob/0ed27ccea230d998974202d97ba5f24a0fa92a36/tests/file_changed_in_tree.bats#L149) needs the line for that one.

**What did not run:** macOS, and another CPython with the new code.

Assisted-by: Claude:claude-opus-5-6
