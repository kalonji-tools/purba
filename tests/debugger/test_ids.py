import sys


def test_ids() -> None:
    held = [sys.monitoring.get_tool(each) for each in range(6)]
    assert held == [None, None, None, "purba", None, None]
