from pathlib import Path


# The first link names nothing, and the second one a folder outside the tree.
def test_links() -> None:
    Path("dangling").symlink_to("nowhere")
    link = Path("link")
    link.symlink_to("../outside")
    got = (link / "made.txt").write_text("a")
    assert got == 1


# `old` names a file outside the tree. No write changes a link.
def test_writes_behind_the_links() -> None:
    got = [Path(name).write_text("longer") for name in ("old", "link/made.txt")]
    assert got == [6, 6]
