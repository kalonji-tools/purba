import sys

for each in (0, 1, 2, 4, 5):
    sys.monitoring.use_tool_id(each, "other")


def test_one_free() -> None:
    held = [sys.monitoring.get_tool(each) for each in range(6)]
    assert held == ["other", "other", "other", "purba", "other", "other"]
