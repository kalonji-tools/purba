import pdb
import sys

for each in (0, 1, 2, 4):
    sys.monitoring.use_tool_id(each, "other")


def test_two_free() -> None:
    n = 41
    pdb.Pdb().set_trace()
    n += 1
    assert n == 42
